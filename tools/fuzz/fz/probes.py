"""Phase 0 driver: run every feature probe under the universal comparison record.

For each probe, for each selected lane and path_mode, run oracle and port in their
own scratch dirs and compare exit + stdout + stderr + the CWD file set + every file
in the union (`runner.compare`).

Three independent verdicts per probe:

  * STALE   -- the oracle's actual classification (accept / nonfatal / reject) does
               not match the probe's declared `expect`.  The probe has decayed and
               is no longer testing what it claims; that is a harness defect and it
               fails the run.
  * ABSORBED-- oracle and port disagree, and a `known` scope-out already accounts
               for it by name.  Counted and printed, never silent.
  * DIVERGE -- oracle and port disagree, and nothing accounts for it.  A FINDING.

Plus one verdict per `known` scope-out, in the opposite direction: the probe it
cites must STILL diverge (`cross_check_known`).  Without that, absorbing is a
one-way valve -- entries accumulate, gaps get fixed, and the entry goes on hiding
whatever regresses into its signature next.
"""

from __future__ import annotations

import concurrent.futures
import dataclasses
import pathlib
import shutil
from collections import Counter

from . import scratch_root
from .lanes import GENERATION, INSPECT_LANES, PRETTY, Lane, Subjects, sim_lane
from .probe_corpus import PROBES, Probe
from .runner import Diff, Invocation, Run, compare, run_one, signature, signature_hash

PROBE_LANES: dict[str, list[Lane]] = {
    "gen": [GENERATION],
    "inspect": list(INSPECT_LANES),
    "pp": [PRETTY],
    "sim": [sim_lane(1, 200, ()), sim_lane(2, 200, ("-p", "-g"))],
}


def finding_key(lane: Lane, diffs: list[Diff]) -> str:
    """The signature a probe divergence is filed under.

    IDENTICAL to the campaign's key (`runner.signature(lane.id, diffs)`), so one
    `known` scope-out covers the same divergence whichever lane found it.  This lane
    used to prefix the key with `probe/`, which gave the same divergence two
    different signatures and made a scope-out written from one of them structurally
    unable to absorb the other.  A signature names a divergence CLASS; which lane
    ran into it belongs in the report.
    """
    return signature(lane.id, diffs) if diffs else ""


def classify(run: Run) -> str:
    """SPIN's three outcomes (Sec 8.1)."""
    wrote_panc = bool(run.files.get("pan.c"))
    if not wrote_panc:
        return "reject"
    return "accept" if run.exit_code == 0 else "nonfatal"


@dataclasses.dataclass
class ProbeResult:
    probe: str
    section: str
    lane: str
    path_mode: str
    oracle_class: str
    expect: str
    stale: bool
    diffs: list[Diff]
    sig: str
    sig8: str
    # The `known` scope-out that reclassified this divergence, or "".  Filled in by
    # `absorb_known`, single-threaded, after the pool has joined.
    absorbed: str = ""


def _run_probe(
    subj: Subjects,
    probe: Probe,
    lane: Lane,
    path_mode: str,
    scratch: pathlib.Path,
    keep: bool,
) -> ProbeResult:
    case_dir = scratch / f"probe-{probe.name}-{lane.id}-{path_mode}"
    if case_dir.exists():
        shutil.rmtree(case_dir)
    case_dir.mkdir(parents=True)
    try:
        inv = Invocation(
            args=lane.args,
            model_text=probe.text,
            path_mode=path_mode,
            stdin_model=lane.stdin_model,
            aux=probe.aux_files,
        )
        o, r, _ = subj.run_pair(inv, case_dir)
        diffs = compare(o, r)
        # Only the `-a` lane writes pan.c, so only it can classify.  Both fields are
        # overwritten in `run_probes` from the run-wide per-probe classification --
        # staleness is a property of the PROBE, not of whichever cell happens to be
        # in this run.
        ocls = classify(o) if lane is GENERATION else probe.expect
        sig = finding_key(lane, diffs)
        return ProbeResult(
            probe.name,
            probe.section,
            lane.id,
            path_mode,
            ocls,
            probe.expect,
            False,  # filled in by run_probes, run-wide
            diffs,
            sig,
            signature_hash(sig) if sig else "",
        )
    finally:
        if not keep:
            shutil.rmtree(case_dir, ignore_errors=True)


@dataclasses.dataclass
class Plan:
    """What a probe run will and will not compare.

    Kept as a separate, pure function so the skips are a first-class number rather
    than a `continue` nobody counts.  336 comparisons -- 21 declared-reject probes
    x 8 non-gen lanes x 2 path modes -- were dropped silently, so the reported
    2 652 read as the whole matrix when the matrix is 2 988.
    """

    work: list[tuple[Probe, Lane, str]]
    skipped: Counter  # reason -> count

    def total_possible(self) -> int:
        return len(self.work) + sum(self.skipped.values())


def probe_plan(
    lane_groups: tuple[str, ...] = ("gen",),
    path_modes: tuple[str, ...] = ("absolute",),
    only: str | None = None,
) -> Plan:
    probes = [p for p in PROBES if not only or only in p.name]
    work: list[tuple[Probe, Lane, str]] = []
    skipped: Counter = Counter()
    for p in probes:
        for grp in lane_groups:
            for lane in PROBE_LANES[grp]:
                n = len(path_modes)
                if p.lanes and lane.id not in p.lanes:
                    skipped[f"probe restricted to lanes={','.join(p.lanes)}"] += n
                    continue
                # A model the oracle rejects has nothing to inspect/simulate; the
                # `-a` lane already compares the rejection in full.  NOTE this keys
                # on the DECLARED expect, not on what the oracle actually did -- a
                # probe whose declaration has decayed is skipped on the strength of
                # the decayed declaration.  The staleness check is what defends
                # this, which is why it has to cover every cell (F6).
                if p.expect == "reject" and grp not in ("gen",):
                    skipped["expect=reject (declared) on a non-gen lane"] += n
                    continue
                for pm in path_modes:
                    work.append((p, lane, pm))
    return Plan(work, skipped)


def classification_gaps(probes: list[Probe], known: dict[str, str]) -> list[Probe]:
    """Probes the lane matrix did not classify, and which therefore need their own run.

    The invariant this exists to make testable: EVERY probe the run considered gets
    classified, whether or not any cell ran it.  A probe with no cell at all -- a
    declared-reject probe under `--lanes inspect`, say -- must still be checked for
    staleness, because "no cell ran it" is exactly how a decayed probe hides.
    """
    return [p for p in probes if p.name not in known]


def _classify_probe(subj: Subjects, probe: Probe, scratch: pathlib.Path, keep: bool) -> str:
    """The oracle's own verdict on a probe, from a canonical `-a` absolute run."""
    case_dir = scratch / f"class-{probe.name}"
    if case_dir.exists():
        shutil.rmtree(case_dir)
    case_dir.mkdir(parents=True)
    try:
        inv = Invocation(args=GENERATION.args, model_text=probe.text, aux=probe.aux_files)
        o, _ = run_one(inv, "oracle", subj.oracle, case_dir, subj.timeout)
        return classify(o)
    finally:
        if not keep:
            shutil.rmtree(case_dir, ignore_errors=True)


def absorb_known(reg, results: list[ProbeResult]) -> None:
    """Reclassify divergences that a `known` scope-out already accounts for.

    `match_known` was consulted by campaign.py ONLY, so a `known` entry could be
    added, load clean, and leave the probe matrix's DIVERGENT count exactly where it
    was -- the registry's one mechanism, absent from the lane that owns the probes
    the entries are required to cite.

    Run single-threaded after the pool has joined: `match_known` increments a shared
    Counter, and `results` is already sorted, so the per-entry tallies are
    deterministic rather than a function of which worker finished first.
    """
    for r in results:
        if not r.diffs:
            continue
        detail = " ".join(d.detail for d in r.diffs)[:4000]
        r.absorbed = reg.match_known(r.sig, detail, r.probe) or ""


@dataclasses.dataclass
class KnownCheck:
    """The reverse direction of `absorb_known` (ROADMAP F11a).

    A `known` entry claims a divergence still exists.  When the gap is fixed the
    entry stops absorbing anything and silently becomes a hole the next regression
    can hide in -- so the entry whose probe stopped diverging FAILS the run, exactly
    as a `kind = "cli"` scope-out does when the port stops refusing its flag, and as
    TOLERATED_SELFTEST_DIVERGENCE does when a listed pair stops differing.

    `unchecked` is the honest remainder: `--only` / `--lanes` can exclude an entry's
    cited cell, and then this run has no opinion about it.  Named and counted, never
    silently folded into "checked".
    """

    stale: list[str]
    unchecked: list[str]


def cross_check_known(reg, results: list[ProbeResult]) -> KnownCheck:
    by_probe: dict[str, list[ProbeResult]] = {}
    for r in results:
        by_probe.setdefault(r.probe, []).append(r)
    stale: list[str] = []
    unchecked: list[str] = []
    for e in reg.known_entries():
        lane = reg.known_lane(e)
        # EVERY probe the entry claims, not just the cited representative.
        for probe in reg.known_probes(e):
            cells = [r for r in by_probe.get(probe, []) if lane is None or r.lane == lane]
            if not cells:
                unchecked.append(
                    f"{e.id}: probe {probe} on lane {lane or '*'} was not in this selection"
                )
            elif not any(r.absorbed == e.id for r in cells):
                # Deliberately "did THIS entry absorb THIS probe's cell", not "did
                # the entry absorb anything": an entry goes on absorbing some other
                # probe's divergence long after this repro was fixed, and a citation
                # that no longer reproduces is the whole failure mode.
                stale.append(
                    f"{e.id}: probe {probe} on {lane or 'any lane'} no longer produces "
                    f"the divergence this entry absorbs -- drop it from match.probes"
                )
    return KnownCheck(stale, unchecked)


@dataclasses.dataclass
class ProbeRun:
    results: list[ProbeResult]
    plan: Plan
    # probe name -> the oracle's actual classification, for EVERY probe the run
    # considered, including ones no cell ran.
    oracle_class: dict[str, str]
    stale: list[str]
    known: KnownCheck = dataclasses.field(default_factory=lambda: KnownCheck([], []))

    def __iter__(self):
        # Back-compat for callers that treat a run as its result list.
        return iter(self.results)

    def __len__(self) -> int:
        return len(self.results)


def run_probes(
    subj: Subjects,
    lane_groups: tuple[str, ...] = ("gen",),
    path_modes: tuple[str, ...] = ("absolute",),
    jobs: int = 8,
    keep: bool = False,
    only: str | None = None,
    scratch: pathlib.Path | None = None,
    reg=None,
) -> ProbeRun:
    scratch = scratch or (scratch_root() / "probes")
    scratch.mkdir(parents=True, exist_ok=True)
    probes = [p for p in PROBES if not only or only in p.name]
    plan = probe_plan(lane_groups, path_modes, only)

    results: list[ProbeResult] = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as pool:
        futs = [pool.submit(_run_probe, subj, p, ln, pm, scratch, keep) for p, ln, pm in plan.work]
        for f in concurrent.futures.as_completed(futs):
            results.append(f.result())
    results.sort(key=lambda r: (r.probe, r.lane, r.path_mode))

    # -- staleness, over every probe the run considered ----------------------
    # Previously this was evaluated ONLY on the gen lane in absolute path mode, so
    # a probe could decay into a no-op -- the exact failure the mechanism exists to
    # prevent.  Mislabelling one accept->reject was caught by `--lanes gen`, but
    # `--lanes inspect` made it vanish entirely (the declared-reject skip) and
    # `--path-modes relative` reported STALE: 0.
    #
    # Classification is a property of the probe, so it is determined once per
    # probe, for every probe the run considered -- including probes no cell ran.
    # A gen/absolute cell already holds the answer, so reuse it and pay for a
    # dedicated run only where the plan left a gap.
    known = {
        r.probe: r.oracle_class
        for r in results
        if r.lane == GENERATION.id and r.path_mode == "absolute"
    }
    gaps = classification_gaps(probes, known)
    if gaps:
        with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as pool:
            futs = {pool.submit(_classify_probe, subj, p, scratch, keep): p.name for p in gaps}
            for f in concurrent.futures.as_completed(futs):
                known[futs[f]] = f.result()

    expect = {p.name: p.expect for p in probes}
    stale = sorted(n for n, c in known.items() if c != expect[n])
    for r in results:
        r.oracle_class = known.get(r.probe, r.oracle_class)
        r.stale = r.probe in stale

    check = KnownCheck([], [])
    if reg is not None:
        absorb_known(reg, results)
        check = cross_check_known(reg, results)
    return ProbeRun(results, plan, known, stale, check)
