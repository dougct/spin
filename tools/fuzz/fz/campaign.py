"""The campaign driver: profiles, scheduling, dedup, coverage, reporting.

FUZZ-V2-PLAN Sec 4.2 (budgets), Sec 4.3 (diversity), Sec 7.3 (dedup-before-shrink),
Sec 9.4 (the mandatory report footer).

CLASSIFICATION -- three buckets that fuzz_v2 conflated (F5) and that this keeps
strictly apart:

  MISMATCH       oracle and port disagree.  The ONLY thing that fails the run.
  GENERATOR-BUG  the oracle rejected a model the generator declared valid.  The port
                 is not implicated.  Counted in its own bucket; fails only if the
                 RATE exceeds a threshold (default 1 %).
  INCONCLUSIVE   both sides timed out.  Counted, never a failure.  (One side timing
                 out IS a mismatch -- a 100x perf divergence is a real defect.)

`accepted` means "the oracle wrote a complete artifact set", NEVER "the oracle
exited 0": SPIN routinely produces correct artifacts and exits non-zero on any
`non_fatal`.  Exit code is a *compared field*, not a validity classifier.

COVERAGE IS A REPORT AND A RATCHET, NEVER THE PASS CONDITION (Sec 9.4 / F7).
fuzz_v2 failed a clean run because a coverage quota engine no generator could
satisfy returned exit 1.  Here the gate fails on mismatches only; a feature *losing*
coverage relative to the baseline is a printed warning.

CONCURRENCY: a thread pool, not a process pool.  Every worker spends its time in
`subprocess.run` with the GIL released, and -- critically -- this code uses NO
`preexec_fn` anywhere (fuzz_v2 used it from threads, which is documented-unsafe).
Resource limits go through a `sh -c 'ulimit ...'` wrapper in runner.py instead.
"""

from __future__ import annotations

import concurrent.futures
import dataclasses
import json
import pathlib
import random
import re
import shutil
import time
from collections import Counter

from . import GENERATOR_VERSION, PAN_ARTIFACTS, scratch_root
from .build import catalog, generate
from .catalog import ScopeSteer
from .lanes import (
    CLAIM_LANE,
    GENERATION,
    INSPECT_LANES,
    OPTION_LANES,
    PRETTY,
    SEPARATE_LANES,
    SIM_DISPLAY_COMBOS,
    Lane,
    Subjects,
    have_cc,
    sim_display_by_tag,
    sim_lane,
    stage_j,
)
from .mutate import ALL_IDS as INJECTOR_IDS
from .mutate import expectation, mutate, observed_outcome
from .render import render
from .runner import Diff, Invocation, compare, signature, signature_hash
from .scope import Registry

# Per-finding shrink bounds, in seconds.  MAX is the ceiling when there is budget
# to spare; MIN is the floor below which a shrink is not worth starting.
SHRINK_MAX_S = 8.0
SHRINK_MIN_S = 0.5

# Coverage-biased generation (Sec 4.3c) softmaxes the feature draw toward the
# least-covered features, so a bigger run reaches parts the last one missed.  It
# reads `st.coverage`, which the result loop mutates as futures land -- so the draw
# depends on THREAD SCHEDULING.  Two identical invocations produced 39 and 40
# signatures with two findings unique to each; a green re-run therefore did not
# prove a fix, which is disqualifying for a gate.
#
# Under --gate the bias is off, and generation becomes a pure function of
# (GENERATOR_VERSION, seed, index) -- the same property `run.py gen` relies on, so
# a gate case_id replays exactly.  Nightly hunting keeps the live bias, where the
# non-determinism is the point: it is what makes run N+1 explore what run N did not.
COVERAGE_BIAS = 1.0

PROFILES = {
    #             models/seed  seeds              sim  optmode  stagej
    "smoke": dict(models=120, seeds=(1, 2, 3), sim_frac=0.20, opt_frac=0.25, stage_j=0.0),
    "nightly": dict(models=4000, seeds=(1, 2, 3, 4, 5, 6, 7, 8), sim_frac=0.25, opt_frac=0.35, stage_j=0.01),
    "soak": dict(models=100000, seeds=tuple(range(1, 33)), sim_frac=0.25, opt_frac=0.35, stage_j=0.01),
    "focus": dict(models=400, seeds=(1,), sim_frac=0.50, opt_frac=0.50, stage_j=0.0),
}


@dataclasses.dataclass
class Config:
    profile: str = "smoke"
    seeds: tuple[int, ...] = ()
    models: int = 0
    budget_s: float = 0.0
    jobs: int = 8
    lanes: tuple[str, ...] = ()
    keep: bool = False
    out: pathlib.Path = dataclasses.field(default_factory=lambda: scratch_root() / "findings")
    shrink: bool = True
    shrink_budget: int = 300
    # Shrinking is any-time and per-finding, but a campaign can surface >100
    # distinct signatures; cap how many get shrunk so triage cost never dominates a
    # run.  The cap applies by OCCURRENCE COUNT (most frequent first) and the number
    # skipped is printed -- never silent.
    max_shrink: int = 24
    invalid_frac: float = 0.15
    relative_frac: float = 0.20
    stage_j: float = 0.0
    timeout: float = 30.0
    max_diff: int = 6
    max_report: int = 20
    verbose: bool = False
    update_baseline: bool = False
    genbug_threshold: float = 0.01
    # Gate mode: generation must not depend on anything but (GENERATOR_VERSION,
    # seed, index), so the same invocation produces the same models and a green
    # re-run is evidence that a fix worked.  See COVERAGE_BIAS below.
    gate: bool = False

    def resolved(self) -> dict:
        p = dict(PROFILES[self.profile])
        if self.seeds:
            p["seeds"] = self.seeds
        if self.models:
            p["models"] = self.models
        if self.stage_j:
            p["stage_j"] = self.stage_j
        return p


@dataclasses.dataclass
class Finding:
    sig: str
    sig8: str
    lane: str
    case_id: str
    path_mode: str
    diffs: list[Diff]
    text: str
    aux: dict
    model: object | None
    injector: str = ""
    count: int = 1


@dataclasses.dataclass
class Stats:
    cases: int = 0
    invocations: int = 0
    matched: int = 0
    mismatched: int = 0
    genbug: int = 0
    inconclusive: int = 0
    shapes: set = dataclasses.field(default_factory=set)
    models: int = 0
    coverage: Counter = dataclasses.field(default_factory=Counter)
    injector_hit: Counter = dataclasses.field(default_factory=Counter)
    injector_expect_ok: Counter = dataclasses.field(default_factory=Counter)
    injector_outcome_ok: Counter = dataclasses.field(default_factory=Counter)
    outcome: Counter = dataclasses.field(default_factory=Counter)
    normaliser_hits: int = 0
    dup_shapes: int = 0
    # A comparison the harness could not perform.  NOT a mismatch and NOT a match:
    # an unknown.  It must be counted separately from both, because a dropped case
    # is indistinguishable from a passing one in every other number on the report.
    errors: int = 0
    error_kinds: Counter = dataclasses.field(default_factory=Counter)
    # Cases never attempted because --budget ran out.  A truncated run that does
    # not say how much it truncated reads exactly like a complete one.
    budget_skipped: int = 0
    # Invalid-lane draws requested vs actually mutated.  `mutate` declines whenever
    # the chosen injector finds no site; the difference used to vanish.
    invalid_drawn: int = 0
    invalid_applied: int = 0


def _lane_plan(cfg: Config, rng: random.Random, res: dict) -> list[tuple[Lane, str]]:
    """Which lanes this particular model runs, and under which path_mode."""
    plan: list[tuple[Lane, str]] = []
    pm = "absolute"
    if rng.random() < cfg.relative_frac:
        pm = rng.choice(("relative", "deep_relative"))
    plan.append((GENERATION, pm))
    if rng.random() < res["opt_frac"]:
        plan.append((rng.choice(OPTION_LANES), pm))
    if rng.random() < 0.10:
        plan.append((rng.choice(SEPARATE_LANES), pm))
    if rng.random() < 0.20:
        plan.append((rng.choice(INSPECT_LANES), pm))
    if rng.random() < 0.20:
        plan.append((PRETTY, pm))
    if rng.random() < res["sim_frac"]:
        seed = rng.choice((1, 2, 3, 17, 99))
        plan.append((sim_lane(seed, 200, rng.choice(SIM_DISPLAY_COMBOS)), pm))
    return plan


def _select_lanes(cfg: Config, plan):
    if not cfg.lanes:
        return plan
    return [(ln, pm) for ln, pm in plan if any(t in ln.id for t in cfg.lanes)]


# Every lane id `--lanes` could legitimately select.  A token matching none of them
# is a typo, and a typo used to mean "run nothing and exit 0": `--lanes
# definitely-not-a-lane` reported `compared: 0 / MISMATCH: 0` as a clean run.  The
# selector is checked ONCE, up front, against this set rather than per-model -- a
# per-model check cannot distinguish "this model drew no matching lane" (normal, the
# plan is random) from "no lane can ever match" (a typo).
def _all_lane_ids() -> set[str]:
    ids = {GENERATION.id, PRETTY.id}
    for group in (OPTION_LANES, SEPARATE_LANES, INSPECT_LANES):
        ids |= {ln.id for ln in group}
    # sim lanes are built per-model; their ids share one stable prefix.
    ids.add(sim_lane(1, 200, SIM_DISPLAY_COMBOS[0]).id)
    return ids


def _check_lane_selectors(cfg: Config) -> None:
    if not cfg.lanes:
        return
    known = _all_lane_ids()
    bad = [t for t in cfg.lanes if not any(t in i for i in known)]
    if bad:
        raise SystemExit(
            f"fuzz: --lanes matches no lane: {', '.join(bad)}\n"
            f"       known lane ids: {', '.join(sorted(known))}"
        )


def run_campaign(subj: Subjects, cfg: Config) -> int:
    _check_lane_selectors(cfg)
    res = cfg.resolved()
    reg = Registry()
    steer = ScopeSteer(reg.blocked_features())
    st = Stats()
    findings: dict[str, Finding] = {}
    baseline_path = cfg.out.parent / "coverage.baseline.json"
    scratch = scratch_root() / "campaign"
    shutil.rmtree(scratch, ignore_errors=True)
    scratch.mkdir(parents=True, exist_ok=True)
    cfg.out.mkdir(parents=True, exist_ok=True)
    stale_bundles = _clear_stale_bundles(cfg.out)

    t0 = time.monotonic()
    deadline = t0 + cfg.budget_s if cfg.budget_s > 0 else float("inf")
    lock_shapes: set[str] = set()

    work: list[tuple[int, int]] = [
        (seed, i) for seed in res["seeds"] for i in range(res["models"])
    ]

    def one_case(seed: int, index: int) -> tuple[Stats, list[Finding]]:
        local = Stats()
        found: list[Finding] = []
        if time.monotonic() > deadline:
            local.budget_skipped = 1
            return local, found
        rng = random.Random(f"{GENERATOR_VERSION}|plan|{seed}|{index}")
        cov = None if cfg.gate else dict(st.coverage)
        g = generate(seed, index, "general", steer, cov, 0.0 if cfg.gate else COVERAGE_BIAS)
        local.models = 1
        local.shapes.add(g.shape)
        # Only CATALOGUED ids count as coverage.  `ir.features()` also yields
        # per-model synthetic ids (e.g. `type.<typedef name>`); letting those into
        # the ratchet would make NEW-UNCOVERED fire on every run for names that can
        # never recur.
        cat_ids = catalog().features
        for f in g.features:
            if f in cat_ids:
                local.coverage[f] += 1

        invalid = rng.random() < cfg.invalid_frac
        text, aux, injector, model = g.text, g.aux, "", g.model
        if invalid:
            # Both outcomes are counted. `mutate` returns None when the chosen
            # injector finds no site, when a text injector is a no-op, and when
            # render() throws -- and the draw simply reverted to the valid model with
            # nothing said. Measured over one smoke plan: 56 draws, 47 applied, 9
            # dropped silently. The invalid lane was 16% smaller than it reported.
            local.invalid_drawn += 1
            mu = mutate(g.model, g.text, rng)
            if mu is None:
                invalid = False
            else:
                local.invalid_applied += 1
                text, injector, model = mu.text, mu.injector, mu.model
                local.injector_hit[injector] += 1

        plan = _select_lanes(cfg, _lane_plan(cfg, rng, res))
        case_dir = scratch / f"c-{seed}-{index}"
        case_dir.mkdir(parents=True, exist_ok=True)
        try:
            for lane, pm in plan:
                sid = reg.lane_blocked(lane.flags)
                if sid is not None:
                    continue  # steered, and COUNTED in reg.steered
                inv = Invocation(
                    args=lane.args,
                    model_text=text,
                    path_mode=pm,
                    stdin_model=lane.stdin_model,
                    aux=aux,
                )
                try:
                    o, r, hits = subj.run_pair(inv, case_dir)
                except Exception as exc:
                    # A harness failure, not a port verdict.  This used to `continue`
                    # with no counter, and because `cases`/`invocations` are bumped
                    # BELOW, the dropped comparison left no trace anywhere on the
                    # report -- not even in `models`, which is bumped per case.
                    # Fault injection (OSError every 3rd call) made 21 of 64 cases
                    # vanish while the run still exited 0.  Count it, name it, and
                    # let the caller fail the run.
                    local.errors += 1
                    local.error_kinds[f"{lane.id}:{type(exc).__name__}"] += 1
                    continue
                local.invocations += 2
                local.cases += 1
                local.normaliser_hits += hits
                if o.timed_out and r.timed_out:
                    local.inconclusive += 1
                    continue

                wrote = bool(o.files.get("pan.c"))
                if lane is GENERATION:
                    local.outcome[
                        "reject" if not wrote else ("accept" if o.exit_code == 0 else "non_fatal")
                    ] += 1
                    if invalid:
                        blob = (o.stdout + o.stderr).decode("utf-8", "replace")
                        want, want_sig, want_outcome = expectation(injector)
                        # NO free pass for an injector that declares nothing -- that
                        # branch used to be `elif not want: ok += 1`, so 25 of the 40
                        # injectors satisfied the BROKEN check by declaring nothing.
                        # mutate.py now refuses to import such an injector at all.
                        if (want and want in blob) or (want_sig and o.signal == want_sig):
                            local.injector_expect_ok[injector] += 1
                        if observed_outcome(wrote, o.exit_code) == want_outcome:
                            local.injector_outcome_ok[injector] += 1
                    elif not wrote:
                        # `accepted` = "the oracle wrote a complete artifact set".
                        local.genbug += 1
                        continue

                diffs = compare(o, r, PAN_ARTIFACTS)
                if not diffs:
                    local.matched += 1
                    continue
                sig = signature(lane.id, diffs)
                detail = " ".join(d.detail for d in diffs)[:4000]
                if reg.match_known(sig, detail) is not None:
                    local.matched += 1  # absorbed, and COUNTED in reg.absorbed
                    continue
                local.mismatched += 1
                found.append(
                    Finding(
                        sig,
                        signature_hash(sig),
                        lane.id,
                        f"{g.case_id}{'/' + injector if injector else ''}",
                        pm,
                        diffs,
                        text,
                        aux,
                        model,
                        injector,
                    )
                )
        finally:
            if not cfg.keep:
                shutil.rmtree(case_dir, ignore_errors=True)
        return local, found

    with concurrent.futures.ThreadPoolExecutor(max_workers=cfg.jobs) as pool:
        futs = {pool.submit(one_case, s, i): (s, i) for s, i in work}
        for fut in concurrent.futures.as_completed(futs):
            # as_completed yields cancelled futures too, and .result() on one raises
            # CancelledError -- which would abort the run with a traceback instead of
            # a report, losing every finding already collected.  Latent until the
            # budget path started cancelling reliably: with many fast no-op cases the
            # cancel() calls all lose the race and return False, so this only bites
            # when the deadline lands while work is genuinely pending.
            if fut.cancelled():
                st.budget_skipped += 1
                continue
            local, found = fut.result()
            st.cases += local.cases
            st.invocations += local.invocations
            st.matched += local.matched
            st.mismatched += local.mismatched
            st.genbug += local.genbug
            st.inconclusive += local.inconclusive
            st.models += local.models
            st.normaliser_hits += local.normaliser_hits
            st.errors += local.errors
            st.error_kinds.update(local.error_kinds)
            st.budget_skipped += local.budget_skipped
            st.invalid_drawn += local.invalid_drawn
            st.invalid_applied += local.invalid_applied
            before = len(st.shapes)
            st.shapes |= local.shapes
            if len(st.shapes) == before and local.shapes:
                st.dup_shapes += 1
            st.coverage.update(local.coverage)
            st.injector_hit.update(local.injector_hit)
            st.injector_expect_ok.update(local.injector_expect_ok)
            st.injector_outcome_ok.update(local.injector_outcome_ok)
            st.outcome.update(local.outcome)
            # DEDUP BEFORE SHRINK (Sec 7.3): 200 identical findings must cost one
            # shrink, not 200.
            for f in found:
                if f.sig8 in findings:
                    findings[f.sig8].count += 1
                else:
                    findings[f.sig8] = f
            if time.monotonic() > deadline:
                for other in futs:
                    other.cancel()

    # -- shrink one representative per distinct signature --------------------
    # Shrinking is INSIDE the deadline.  It used to sit outside it, which made
    # `--budget` bound only the comparison phase: a measured `--budget 5` took
    # 60.3 s, because up to --max-shrink findings each got their own 8 s.  Since
    # shrinking is any-time -- it returns the best model found so far -- honouring
    # the deadline costs nothing but a smaller reduction on the last few findings.
    shrunk: dict[str, str] = {}
    shrunk_diffs: dict[str, list[Diff]] = {}
    shrink_skipped = 0
    shrink_skipped_budget = 0
    shrink_failed = 0
    if cfg.shrink:
        ranked = sorted(findings.items(), key=lambda kv: -kv[1].count)
        for n, (sig8, f) in enumerate(ranked):
            if f.model is None or n >= cfg.max_shrink:
                shrink_skipped += 1
                continue
            # Below SHRINK_MIN_S there is no useful reduction to be had, only the
            # cost of starting one, so stop rather than pretend.
            remaining = deadline - time.monotonic()
            if remaining < SHRINK_MIN_S:
                shrink_skipped_budget += 1
                continue
            txt, dfs = _shrink_finding(subj, f, cfg, scratch, min(SHRINK_MAX_S, remaining))
            if txt is None:
                # Attempted, did not reduce.  Counted separately: lumping it into
                # `skipped` made `shrunk N of M (K skipped)` not add up, and lumping
                # it into neither is how it came to be reported as "22 of 118 (95
                # skipped)" -- one short, with no hint that 1 had been tried and lost.
                shrink_failed += 1
                continue
            shrunk[sig8] = txt
            if dfs is not None:
                shrunk_diffs[sig8] = dfs

    _write_bundles(cfg, findings, shrunk, subj, shrunk_diffs)
    # Fold the builder-side steering tally back into the registry before reporting:
    # `kind = "feature"` steering is counted by the ScopeSteer adapter, and the footer
    # reads the registry. Without this a feature scope-out that fired printed 0.
    reg.note_steered(steer.steered)
    lines = _report(
        cfg, res, st, reg, findings, shrunk, time.monotonic() - t0, baseline_path,
        shrink_skipped, shrink_skipped_budget, shrink_failed, stale_bundles,
    )
    for ln in lines:
        print(ln)
    shutil.rmtree(scratch, ignore_errors=True)
    del lock_shapes

    # Checked FIRST, and it outranks both of the verdicts below.  If comparisons
    # went missing we do not know whether the run found everything there was to
    # find, so "0 mismatches" is not a result we are entitled to report.
    if st.errors:
        print(
            f"  HARNESS ERRORS {st.errors} -- {st.errors} comparison(s) could not be "
            "performed, so this run proves nothing about the port."
        )
        return 3

    # A campaign that compared NOTHING proves nothing, and used to say so with exit 0
    # and a footer full of zeroes.  Same class as HARNESS ERRORS above: the run did
    # not fail to find bugs, it failed to look.
    #
    # `budget_skipped` is the exception, and the reason this is not a bare
    # `cases == 0`: a run the deadline truncated to nothing has ALREADY said so, by
    # name and with a count, in the BUDGET CUT line -- that is F2 working, not a lane
    # going quiet.  What must fail is 0 cases with nothing to explain them, which is
    # what `--lanes <typo>` produced.
    if st.cases == 0 and not st.budget_skipped:
        print(
            "  NO WORK -- 0 cases compared and the budget did not cut them.  A "
            "campaign that never ran a comparison is not a green run; check --lanes."
        )
        return 3

    genbug_rate = st.genbug / max(1, st.models)
    if genbug_rate > cfg.genbug_threshold:
        print(
            f"  GENERATOR-BUG RATE {genbug_rate:.2%} exceeds the {cfg.genbug_threshold:.0%} "
            "threshold -- this is a GENERATOR defect, not a port defect."
        )
        return 2
    # The gate fails on MISMATCHES ONLY.  Coverage is a report + ratchet (F7).
    return 1 if findings else 0


def _expectation_kinds() -> tuple[int, int]:
    """(injectors declaring a message, injectors declaring a signal).

    NOT "how many declare anything" -- that is now an import-time contract in
    mutate.py, so printing it would be a number that cannot move.  These two say
    WHICH kind of expectation the BROKEN check is testing, and they can.
    """
    from .mutate import ALL_INJECTORS

    return (
        sum(1 for i in ALL_INJECTORS if i.expect_substr),
        sum(1 for i in ALL_INJECTORS if not i.expect_substr and i.expect_signal),
    )


_BUNDLE_DIR = re.compile(r"^[0-9a-f]{8}$")


def _clear_stale_bundles(out: pathlib.Path) -> int:
    """Remove bundles from previous runs, and say how many.

    The findings dir was never cleared: 240 bundles accumulated across two port
    builds, so `ls findings/` mixed live findings with ones fixed weeks earlier.
    That is not just untidy -- during F4 verification a stale bundle was picked up
    by signature and compared against a fresh model, which looked like a
    reproducibility failure until the bundle's date gave it away.

    Only directories whose name is exactly an 8-hex signature are removed, never
    `out` itself, so pointing --out at a directory holding anything else cannot
    destroy it.
    """
    n = 0
    for child in sorted(out.iterdir()):
        if child.is_dir() and _BUNDLE_DIR.match(child.name):
            shutil.rmtree(child, ignore_errors=True)
            n += 1
    return n


def _shrink_finding(
    subj: Subjects, f: Finding, cfg: Config, scratch: pathlib.Path,
    max_seconds: float = SHRINK_MAX_S,
) -> tuple[str | None, list[Diff] | None]:
    """Returns (minimal model text, ITS diffs) -- both, or neither.

    The diffs matter: the bundle used to pair `minimal.pml` with the ORIGINAL
    model's diff.txt.  For finding d13e2ffc the two described different root
    causes, so a reviewer reading the bundle was reading about a different bug from
    the one the minimal model reproduces.
    """
    from .shrink import shrink

    lane = _lane_by_id(f.lane)
    if lane is None:
        return None, None
    target = f.sig
    sdir = scratch / f"shrink-{f.sig8}"
    sdir.mkdir(parents=True, exist_ok=True)
    counter = {"n": 0}
    # Diffs of every candidate that still reproduced, keyed by its text.  shrink()
    # re-verifies its final choice through this same predicate, so the winner's
    # entry is always present -- no extra invocation needed to recover it.
    seen: dict[str, list[Diff]] = {}

    def still(model) -> bool:
        counter["n"] += 1
        txt = render(model)
        inv = Invocation(
            args=lane.args, model_text=txt, path_mode=f.path_mode,
            stdin_model=lane.stdin_model, aux=f.aux,
        )
        cd = sdir / f"a{counter['n']}"
        cd.mkdir(exist_ok=True)
        try:
            o, r, _ = subj.run_pair(inv, cd)
            d = compare(o, r, PAN_ARTIFACTS)
            ok = bool(d) and signature(lane.id, d) == target
            if ok:
                seen[txt] = d
            return ok
        finally:
            shutil.rmtree(cd, ignore_errors=True)

    try:
        res = shrink(f.model, still, cfg.shrink_budget, max_seconds=max_seconds)
    except Exception:  # pragma: no cover
        return None, None
    finally:
        shutil.rmtree(sdir, ignore_errors=True)
    if not res.verified:
        return None, None
    txt = render(res.model)
    return txt, seen.get(txt)


def _lane_by_id(lane_id: str) -> Lane | None:
    pool = [GENERATION, PRETTY, CLAIM_LANE] + OPTION_LANES + SEPARATE_LANES + list(INSPECT_LANES)
    for ln in pool:
        if ln.id == lane_id:
            return ln
    if lane_id.startswith("L10.sim."):
        _, _, rest = lane_id.partition("L10.sim.")
        seed_s, _, tag = rest.partition(".")
        # Decode through the table that ENCODED it (lanes.sim_display_by_tag), never
        # by splitting the tag -- see sim_tag's docstring for what that cost.
        display = sim_display_by_tag(tag)
        if display is None:
            return None
        return sim_lane(int(seed_s[1:]), 200, display)
    return None


def _write_bundles(
    cfg: Config, findings: dict[str, Finding], shrunk: dict[str, str], subj: Subjects,
    shrunk_diffs: dict[str, list[Diff]] | None = None,
) -> None:
    shrunk_diffs = shrunk_diffs or {}
    for sig8, f in findings.items():
        d = cfg.out / sig8
        d.mkdir(parents=True, exist_ok=True)
        (d / "original.pml").write_text(f.text)
        minimal = shrunk.get(sig8, f.text)
        (d / "minimal.pml").write_text(minimal)
        for rel, txt in f.aux.items():
            (d / rel).write_text(txt)
        # diff.txt must describe the model sitting next to it.  It used to always
        # be the ORIGINAL's diff even when minimal.pml was the shrunk model.
        diffs = shrunk_diffs.get(sig8, f.diffs)
        first = next((x for x in diffs if x.kind.startswith("file:")), diffs[0])
        (d / "diff.txt").write_text(
            f"# diff of {'minimal.pml' if sig8 in shrunk_diffs else 'original.pml'}\n"
            + "\n".join(str(x) for x in diffs)[:200_000]
        )
        (d / "record.json").write_text(
            json.dumps(
                {
                    "signature": f.sig,
                    "signature8": sig8,
                    "lane": f.lane,
                    "argv": list(_lane_by_id(f.lane).args) if _lane_by_id(f.lane) else [],
                    "path_mode": f.path_mode,
                    "case_id": f.case_id,
                    "injector": f.injector,
                    "occurrences": f.count,
                    "diff_kinds": sorted({x.kind for x in f.diffs}),
                    "first_diff": first.kind,
                    "generator_version": GENERATOR_VERSION,
                    "oracle": subj.oracle,
                    "port": subj.port,
                    "shrunk": sig8 in shrunk,
                },
                indent=2,
            )
        )
        # repro.sh must run standalone with only the two binaries -- a reviewer
        # should never need the harness to reproduce (fuzz_v2's replay.sh called
        # back into its own 1152-line campaign script).
        lane = _lane_by_id(f.lane)
        args = " ".join(lane.args if lane else ("-a", "@MODEL@"))
        stdin_bit = ' < "$MODEL"' if lane and lane.stdin_model else ""
        aux_copy = "".join(
            '  cp "$HERE/%s" "$1/%s"\n' % (rel, rel) for rel in sorted(f.aux)
        )
        # The path_mode is part of the finding: a `relative` divergence does NOT
        # reproduce under an absolute path (that is exactly audit blind spot 1), so
        # repro.sh must stage the model the same way the campaign did.
        if f.path_mode == "absolute":
            # NO aux copy here.  In absolute mode the model is used where it lies, so
            # `$HERE/inc0.pml` -- which the bundle already contains -- is exactly the
            # `#include` target.  Rewriting the destination to $HERE turned the copy
            # into `cp X X`, which under `set -eu` aborts repro.sh before either
            # binary runs: the one artefact documented as needing only the two
            # binaries was broken for every finding with an `#include`.
            stage = (
                "stage() {\n"
                '  mkdir -p "$1"\n'
                '  MODEL="$HERE/minimal.pml"\n'
                "}\n"
            )
        else:
            sub = "" if f.path_mode == "relative" else "sub/dir/"
            stage = (
                "stage() {\n"
                '  mkdir -p "$1/%s"\n'
                '  cp "$HERE/minimal.pml" "$1/%sminimal.pml"\n'
                "%s"
                '  MODEL="%sminimal.pml"\n'
                "}\n" % (sub, sub, aux_copy.replace('"$1/', '"$1/%s' % sub), sub)
            )
        (d / "repro.sh").write_text(
            "#!/bin/sh\n"
            "# fuzz finding %s\n"
            "#   lane=%s  path_mode=%s  occurrences=%d\n"
            "#   %s\n"
            "# Each side runs in its OWN scratch dir: SPIN writes pan.* / pan.pre /\n"
            "# _spin_nvr.tmp into the current working directory, so a shared dir would\n"
            "# make the two sides corrupt each other.\n"
            "set -eu\n"
            'HERE="$(cd "$(dirname "$0")" && pwd)"\n'
            "O=%s\nP=%s\n"
            'rm -rf "$HERE/o" "$HERE/r"\n'
            "%s"
            'run() {  # $1=dir  $2=binary\n'
            '  stage "$1"\n'
            '  ARGS=$(printf %%s "%s" | sed "s|@MODEL@|$MODEL|")\n'
            '  (cd "$1" && "$2" $ARGS%s >stdout.txt 2>stderr.txt; echo $? >exit.txt) || true\n'
            "}\n"
            'run "$HERE/o" "$O"\n'
            'run "$HERE/r" "$P"\n'
            'echo "exit  : $(cat "$HERE/o/exit.txt") vs $(cat "$HERE/r/exit.txt")"\n'
            'echo "files : $(ls "$HERE/o" | tr "\\n" " ")| $(ls "$HERE/r" | tr "\\n" " ")"\n'
            'diff -ru "$HERE/o" "$HERE/r" | head -60\n'
            % (
                sig8, f.lane, f.path_mode, f.count, f.sig,
                subj.oracle, subj.port, stage, args, stdin_bit,
            )
        )
        (d / "repro.sh").chmod(0o755)


def _family(f: Finding) -> str:
    """A coarser grouping than the shrink signature, for the human summary.

    The shrink predicate needs a fingerprint fine enough not to drift onto another
    bug; a reviewer needs one coarse enough to see that 60 signatures are really
    four problems.  Those are different jobs, so they are different keys.
    """
    kinds = sorted({d.kind.split(":")[0] for d in f.diffs})
    first = next((d.kind for d in f.diffs if d.kind.startswith("file:")), kinds[0])
    return f"{f.lane.split('.')[0]}|{','.join(kinds)}|{first}"


def _report(
    cfg, res, st: Stats, reg: Registry, findings, shrunk, dt, baseline_path,
    shrink_skipped: int = 0, shrink_skipped_budget: int = 0,
    shrink_failed: int = 0, stale_bundles: int = 0,
) -> list[str]:
    cat = catalog()
    total_ids = len(cat.ids())
    covered = sum(1 for k in cat.ids() if st.coverage.get(k, 0) > 0)
    unrealised = sorted(k for k in cat.ids() if st.coverage.get(k, 0) == 0)

    new_uncovered: list[str] = []
    baseline = {}
    if baseline_path.exists():
        try:
            baseline = json.loads(baseline_path.read_text())
        except Exception:  # pragma: no cover
            baseline = {}
        if baseline.get("generator_version") != GENERATOR_VERSION:
            new_uncovered = ["<baseline invalidated: GENERATOR_VERSION changed>"]
        else:
            new_uncovered = [
                k for k, v in baseline.get("coverage", {}).items()
                if v > 0 and st.coverage.get(k, 0) == 0
            ]

    out: list[str] = []
    if findings:
        fams: dict[str, list] = {}
        for f in findings.values():
            fams.setdefault(_family(f), []).append(f)
        out.append("--- MISMATCH FAMILIES -----------------------------------------")
        for fam, group in sorted(fams.items(), key=lambda kv: -sum(x.count for x in kv[1])):
            occ = sum(x.count for x in group)
            rep = min(group, key=lambda x: len(x.text))
            out.append(f"  {occ:>5} occ / {len(group):>3} sigs  {fam}")
            out.append(f"        smallest repro: sh {cfg.out / rep.sig8}/repro.sh")
        out.append("--- MISMATCHES (per signature) --------------------------------")
        shown = 0
        for sig8, f in sorted(findings.items(), key=lambda kv: -kv[1].count):
            shown += 1
            if shown > cfg.max_report:
                out.append(
                    f"  ... and {len(findings) - cfg.max_report} more signatures "
                    f"(every one is bundled under {cfg.out})"
                )
                break
            mark = "shrunk" if sig8 in shrunk else "NOT shrunk"
            out.append(f"[{sig8}] x{f.count}  {f.sig}   ({mark})")
            out.append(f"        case={f.case_id} path_mode={f.path_mode}")
            for d in f.diffs[: cfg.max_diff]:
                head = d.detail.splitlines()
                out.append(f"        {d.kind}: {head[0] if head else ''}")
                for line in head[1:6]:
                    out.append(f"          {line}")
            out.append(f"        repro: sh {cfg.out / sig8}/repro.sh")

    broken = [
        i for i, n in st.injector_hit.items()
        if n >= 3 and st.injector_expect_ok.get(i, 0) == 0
    ]
    if broken:
        out.append("--- BROKEN INJECTORS (never provoked their expected message) ---")
        for i in sorted(broken):
            out.append(f"  {i}: {st.injector_hit[i]} attempts, 0 matched the expectation")
    # The other declared axis.  `outcome` was carried by every injector from the
    # start and read by nothing, so three of them claimed `fatal` while the oracle
    # exited 0 with a full artifact set; wiring this found all three.
    misdeclared = [
        i for i, n in st.injector_hit.items()
        if n >= 3 and st.injector_outcome_ok.get(i, 0) == 0
    ]
    if misdeclared:
        out.append("--- MISDECLARED OUTCOMES (declared fatal/non_fatal/warning) ----")
        for i in sorted(misdeclared):
            out.append(
                f"  {i}: {st.injector_hit[i]} attempts, 0 produced the declared "
                f"{expectation(i)[2]!r} outcome"
            )

    dedup_ratio = len(st.shapes) / max(1, st.models)
    out.append("-----------------------------------------------------------------")
    out.append(
        f"FUZZ {cfg.profile}  gen={GENERATOR_VERSION}  {dt:.1f}s  jobs={cfg.jobs}"
        + (f"  budget={cfg.budget_s:.0f}s" if cfg.budget_s else "")
        + ("  GATE (reproducible)" if cfg.gate else "  hunting (coverage-biased)")
    )
    if not cfg.gate:
        out.append(
            "  NOTE: coverage-biased generation reads a counter the result loop "
            "mutates, so this run does NOT replay -- use --gate to prove a fix."
        )
    elif cfg.budget_s:
        # --gate fixes the generator; the deadline still decides WHICH cases get
        # to run, and that depends on machine speed.  Say so rather than let
        # `GATE (reproducible)` overstate it.
        out.append(
            "  NOTE: --gate with --budget replays the MODELS but not necessarily "
            "the SUBSET; a slower machine attempts fewer."
        )
    out.append(f"  models        : {st.models:>6}  (seeds={list(res['seeds'])} x {res['models']})")
    if st.budget_skipped:
        # The overshoot is bounded by whatever was already in flight when the
        # deadline passed -- an in-progress case owns two live subprocesses and is
        # not cancellable -- so the worst case is one case's lanes x --timeout.
        out.append(
            f"  BUDGET CUT    : {st.budget_skipped:>6} of "
            f"{len(res['seeds']) * res['models']} models never attempted "
            f"(--budget {cfg.budget_s:.0f}s); this run is a SAMPLE, not a sweep"
        )
    out.append(f"  compared      : {st.cases:>6} cases / {st.invocations} invocations")
    out.append(f"  matched       : {st.matched:>6}")
    # Printed unconditionally, including the 0.  A line that only appears when
    # something is wrong trains the reader to skim for its absence, and its absence
    # is exactly what a truncated log looks like.
    out.append(
        f"  errored       : {st.errors:>6}  (comparisons the harness could not perform)"
        + ("" if not st.errors else "  <-- THE RUN IS NOT TRUSTWORTHY")
    )
    for kind, n in sorted(st.error_kinds.items(), key=lambda kv: -kv[1]):
        out.append(f"    {n:>6}  {kind}")
    out.append(
        f"  MISMATCH      : {st.mismatched:>6} in {len(findings)} distinct signatures"
        f" / {len({_family(f) for f in findings.values()})} families"
    )
    # Every finding is in exactly one of these buckets, so the four add up to
    # len(findings).  They did not before: a finding that was ATTEMPTED and did not
    # reduce fell into no bucket at all, which is how "22 of 118 (95 skipped)" came
    # to be one short.
    out.append(
        f"  shrunk        : {len(shrunk):>6} of {len(findings)}"
        f"  ({shrink_skipped} skipped: --max-shrink={cfg.max_shrink}, or no IR"
        + (f"; {shrink_skipped_budget} skipped: out of budget" if shrink_skipped_budget else "")
        + (f"; {shrink_failed} attempted, no reduction" if shrink_failed else "")
        + ")"
    )
    accounted = len(shrunk) + shrink_skipped + shrink_skipped_budget + shrink_failed
    if cfg.shrink and accounted != len(findings):  # pragma: no cover - invariant
        out.append(
            f"  BUG: shrink buckets account for {accounted} of {len(findings)} findings"
        )
    if stale_bundles:
        out.append(f"  cleared       : {stale_bundles:>6}  stale bundles from earlier runs")
    out += reg.summary_lines()
    out.append(f"  normalised    : {st.normaliser_hits:>6}  (scratch-prefix rewrites, both sides)")
    acc = st.outcome.get("accept", 0) + st.outcome.get("non_fatal", 0)
    tot = acc + st.outcome.get("reject", 0)
    out.append(
        f"  oracle outcome: accept={st.outcome.get('accept', 0)} "
        f"non_fatal={st.outcome.get('non_fatal', 0)} reject={st.outcome.get('reject', 0)}"
        + (f"  (accept-rate {acc / tot:.1%})" if tot else "")
    )
    out.append(
        f"  generator-bug : {st.genbug:>6}  ({st.genbug / max(1, st.models):.2%}, "
        f"threshold {cfg.genbug_threshold:.0%})"
    )
    out.append(f"  inconclusive  : {st.inconclusive:>6}  (both-timeout)")
    out.append(f"  distinct shapes: {len(st.shapes)}/{st.models} ({dedup_ratio:.1%})")
    out.append(f"  coverage      : {covered}/{total_ids} features seen, {len(unrealised)} unrealised")
    if unrealised:
        out.append(f"    unrealised  : {', '.join(unrealised[:14])}" + (" ..." if len(unrealised) > 14 else ""))
    inj_seen = len(st.injector_hit)
    # Every injector declares an expectation (mutate.py enforces it at import), so
    # "N/M exercised" no longer overstates what was checked -- what it still cannot
    # say is which KIND, so say that instead.
    by_msg, by_sig = _expectation_kinds()
    out.append(
        f"  injectors     : {inj_seen}/{len(INJECTOR_IDS)} exercised; expectations "
        f"declared: {by_msg} message, {by_sig} signal"
    )
    # The invalid lane is smaller than --invalid-frac asks for whenever an injector
    # finds no site in the drawn model.  That is expected; being silent about it is
    # not -- the declined draws simply reverted to the valid model and the lane
    # under-tested by however much, invisibly.
    out.append(
        f"  invalid lane  : {st.invalid_applied:>6} applied of {st.invalid_drawn} drawn"
        + (
            f"  ({st.invalid_drawn - st.invalid_applied} declined: no site for the "
            "chosen injector)"
            if st.invalid_drawn > st.invalid_applied
            else ""
        )
    )
    if baseline_path.exists():
        out.append(
            f"  NEW-UNCOVERED : {len(new_uncovered)}"
            + (f"  {new_uncovered[:8]}" if new_uncovered else "")
        )
    if res.get("stage_j"):
        # `lanes.stage_j` exists and works, but the campaign never calls it, so
        # --stage-j (and the nightly/soak profiles, which set it to 0.01) silently
        # did nothing while the report implied a cc check was the only obstacle.
        # Say what is true; wiring it is its own change.
        out.append(
            f"  stage-j       : NOT WIRED -- requested {res['stage_j']:.0%} of models, "
            "ran 0.  lanes.stage_j is not called by the campaign"
            + ("" if have_cc() else "; also no cc on PATH")
        )
    if dedup_ratio < 0.9 and st.models >= 100:
        out.append(
            f"  NOTE: distinct-shape ratio {dedup_ratio:.1%} < 90% -- the generator has "
            "saturated; grow the catalog rather than the model count."
        )

    # The ratchet baseline is only rewritten on request.  Rewriting it every run
    # makes NEW-UNCOVERED compare a run against itself, which is worse than useless:
    # a small run would always "lose" coverage relative to the last big one.
    if cfg.update_baseline:
        baseline_path.parent.mkdir(parents=True, exist_ok=True)
        baseline_path.write_text(
            json.dumps(
                {"generator_version": GENERATOR_VERSION, "coverage": dict(st.coverage)},
                indent=1,
            )
        )
        out.append(f"  baseline      : updated ({baseline_path})")
    elif not baseline_path.exists():
        out.append("  NEW-UNCOVERED : (no baseline; run with --update-baseline to create one)")
    return out
