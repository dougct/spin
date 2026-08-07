#!/usr/bin/env python3
"""fuzz -- standalone entry point.  See tools/fuzz/README.md.

Deliberately independent of `run-tests.sh` and of everything under `tools/oracle/`:
this framework is evaluated end to end on its own before any swap-in.
"""

from __future__ import annotations

import argparse
import os
import pathlib
import shutil
import sys
import time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from fz import DEFAULT_ORACLE, DEFAULT_PORT, GENERATOR_VERSION, scratch_root  # noqa: E402
from fz.lanes import Subjects  # noqa: E402


def _binaries(args, need: tuple[str, ...] = ("oracle", "port")) -> tuple[str, str]:
    """Resolve and validate the subjects this stage actually runs.

    ABSOLUTE, always.  Every lane runs its two sides inside a per-case scratch dir
    (SPIN writes pan.* into the CWD, so the sides must not share one), which means a
    relative binary path stops resolving the moment we chdir.  The failure is silent
    and total: neither side execs, the oracle writes no pan.c, and every model is
    classified `reject` -- one measured run reported 100 % generator-bug and a 0 %
    accept rate purely because `--port target/release/spin` was passed relative.
    A path that cannot be run must stop the run, not quietly reclassify it.

    abspath, not resolve(): normalising the path is the fix, and following symlinks
    is a separate decision we have no reason to make for the caller.

    `need` exists because `accept` is an ORACLE-ONLY test -- cmd_accept discards the
    port -- and validating a binary the stage never execs made the documented
    port-independent lane refuse to run without one.  Validate what you use.
    """
    resolved: dict[str, str] = {}
    for label, given in (
        ("oracle", args.oracle or str(DEFAULT_ORACLE)),
        ("port", args.port or str(DEFAULT_PORT)),
    ):
        path = os.path.abspath(given)
        if label in need:
            if not os.path.isfile(path):
                sys.exit(f"fuzz: {label} binary not found: {given}" + _hint(given, path))
            if not os.access(path, os.X_OK):
                sys.exit(f"fuzz: {label} binary not executable: {path}")
        resolved[label] = path
    return resolved["oracle"], resolved["port"]


def _hint(given: str, path: str) -> str:
    return "" if given == path else f"\n       (resolved from the current directory to {path})"


# --------------------------------------------------------------------------
# `probes` -- Phase 0
# --------------------------------------------------------------------------


def cmd_probes(args) -> int:
    from fz.probes import probe_plan, run_probes
    from fz.probe_corpus import PROBES, sections
    from fz.scope import Registry

    oracle, port = _binaries(args)
    subj = Subjects(oracle, port, timeout=args.timeout)
    groups = tuple(args.lanes.split(","))
    modes = tuple(args.path_modes.split(","))
    # probe_plan is pure and cheap, and run_probes plans identically from the same
    # arguments; `comparisons == len(plan.work)` is asserted by the harness tests so
    # the reported skips cannot drift from the ones actually taken.
    plan = probe_plan(groups, modes, args.only)
    reg = Registry()

    t0 = time.monotonic()
    run = run_probes(
        subj,
        lane_groups=groups,
        path_modes=modes,
        jobs=args.jobs,
        keep=args.keep,
        only=args.only,
        reg=reg,
    )
    dt = time.monotonic() - t0

    results = run.results
    stale = run.stale
    absorbed = [r for r in results if r.absorbed]
    diverged = [r for r in results if r.diffs and not r.absorbed]
    by_sig: dict[str, list] = {}
    for r in diverged:
        by_sig.setdefault(r.sig8, []).append(r)

    if args.verbose or diverged:
        print("--- divergences -------------------------------------------------")
    for sig8, group in sorted(by_sig.items(), key=lambda kv: kv[1][0].probe):
        head = group[0]
        names = sorted({g.probe for g in group})
        print(f"[{sig8}] {head.sig}")
        print(f"        probes: {', '.join(names)}")
        for d in head.diffs[: args.max_diff]:
            first = d.detail.splitlines()
            print(f"        {d.kind}: {first[0] if first else ''}")
            for line in first[1 : args.diff_lines]:
                print(f"          {line}")
        print(f"        repro: {_repro_cmd(head)}")

    if stale:
        print("--- PROBE-STALE (declared expect != oracle behaviour) -----------")
        declared = {p.name: p.expect for p in PROBES}
        for name in stale:
            print(f"  {name}: expect={declared[name]} oracle={run.oracle_class[name]}")

    if run.known.stale:
        print("--- KNOWN-STALE (a scope-out whose repro stopped reproducing) ----")
        for line in run.known.stale:
            print(f"  {line}")

    total = len(results)
    matched = total - len(diverged) - len(absorbed)
    print("-----------------------------------------------------------------")
    print(f"FUZZ PROBES  gen={GENERATOR_VERSION}  {dt:.1f}s  jobs={args.jobs}")
    print(f"  models        : {len(PROBES)}  sections={dict(sorted(sections().items()))}")
    print(f"  comparisons   : {total}  (lanes={groups} path_modes={modes})")
    n_skipped = sum(plan.skipped.values())
    print(
        f"  skipped       : {n_skipped}"
        + (f"  of {plan.total_possible()} possible" if n_skipped else "")
    )
    for reason, n in sorted(plan.skipped.items(), key=lambda kv: -kv[1]):
        print(f"    {n:>6}  {reason}")
    print(f"  matched       : {matched}")
    print(f"  DIVERGENT     : {len(diverged)} in {len(by_sig)} distinct signatures")
    print(
        f"  PROBE-STALE   : {len(stale)}  (classified {len(run.oracle_class)} probes, "
        "every one the run considered)"
    )
    for line in reg.summary_lines(("absorbed",)):
        print(line)
    # The reverse direction, printed unconditionally including both zeroes: an
    # `absorbed` total with no statement about how much of the registry it was
    # allowed to speak for is the same silent cap the registry exists to forbid.
    # Counted in PROBE CITATIONS, not entries: one entry can claim ten probes still
    # diverge, and "1 of 1 entries cross-checked" would hide nine unexamined claims.
    citations = sum(len(reg.known_probes(e)) for e in reg.known_entries())
    print(
        f"  KNOWN-STALE   : {len(run.known.stale)}  "
        f"({citations - len(run.known.unchecked)} of {citations} probe citations "
        f"cross-checked across {len(reg.known_entries())} entries)"
    )
    for line in run.known.unchecked:
        print(f"    not cross-checked: {line}")
    due = reg.due_for_review()
    if due:
        print(f"  SCOPE-OUT REVIEW DUE: {', '.join(due)}")
    # A run that compared NOTHING is a harness defect, not an absence of findings.
    # `--only <typo>` and an unknown `--lanes` value both produced this clean footer
    # and exit 0 -- the F5/F6 failure mode (a check decaying into a no-op) applied to
    # the whole lane at once.  --report-only suppresses FINDINGS; it cannot suppress
    # this, and it cannot suppress staleness, which is equally a defect in the probe
    # rather than in the port.
    if total == 0:
        print("  FATAL         : 0 comparisons -- the lane/probe selection matched no work")
        return 1
    # Both staleness verdicts outrank --report-only for the same reason: they are
    # defects in the HARNESS (a probe that stopped testing what it claims, a
    # scope-out that stopped reproducing), not findings about the port.
    if stale or run.known.stale:
        return 1
    return 0 if args.report_only else (1 if diverged else 0)


def _repro_cmd(r) -> str:
    root = pathlib.Path(__file__).resolve().parent
    return (
        f"python3 {root}/run.py probes --only {r.probe} "
        f"--lanes {'gen' if r.lane.startswith('L1') else 'inspect'} "
        f"--path-modes {r.path_mode} --keep --jobs 1"
    )


# --------------------------------------------------------------------------
# `materialize` -- write the probe corpus out as .pml files for hand repro
# --------------------------------------------------------------------------


def cmd_surface(args) -> int:
    from fz.surface import cases, run_surface

    oracle, port = _binaries(args)
    subj = Subjects(oracle, port, timeout=args.timeout)
    t0 = time.monotonic()
    results = run_surface(subj, jobs=args.jobs, keep=args.keep, only=args.only)
    dt = time.monotonic() - t0

    diverged = [r for r in results if r.diffs]
    if diverged:
        print("--- divergences -------------------------------------------------")
    for r in diverged:
        print(f"[{r.sig8}] {r.case}  argv={' '.join(r.argv)!r}")
        for d in r.diffs[: args.max_diff]:
            head = d.detail.splitlines()
            print(f"        {d.kind}: {head[0] if head else ''}")
            for line in head[1 : args.diff_lines]:
                print(f"          {line}")

    total = len(results)
    print("-----------------------------------------------------------------")
    print(f"FUZZ SURFACE  gen={GENERATOR_VERSION}  {dt:.1f}s  jobs={args.jobs}")
    print(f"  comparisons   : {total}  (of {len(cases())} declared cases)")
    print(f"  matched       : {total - len(diverged)}")
    print(f"  DIVERGENT     : {len(diverged)} in {len({r.sig8 for r in diverged})} distinct signatures")
    # Same rule as `probes`: a lane that compared nothing is a defect in the lane,
    # and --report-only cannot suppress it.
    if total == 0:
        print("  FATAL         : 0 comparisons -- the --only filter matched no case")
        return 1
    return 0 if args.report_only else (1 if diverged else 0)


def cmd_materialize(args) -> int:
    from fz.probe_corpus import PROBES

    out = pathlib.Path(args.dir).resolve()
    models = out / "models"
    if models.exists() and args.clean:
        shutil.rmtree(models)
    models.mkdir(parents=True, exist_ok=True)
    lines = ["# name\texpect\tsection\tdescription"]
    for p in PROBES:
        (models / f"{p.name}.pml").write_text(p.text)
        for rel, text in p.aux:
            (models / rel).write_text(text)
        lines.append(f"{p.name}\t{p.expect}\t{p.section}\t{p.desc}")
    (out / "MANIFEST.txt").write_text("\n".join(lines) + "\n")
    print(f"wrote {len(PROBES)} probes to {models} (+ MANIFEST.txt)")
    return 0


# --------------------------------------------------------------------------
# `selftest` -- the lane self-test that must pass before any campaign starts
# --------------------------------------------------------------------------


def cmd_selftest(args) -> int:
    from fz.selftest import run_selftest

    oracle, port = _binaries(args)
    ok, lines = run_selftest(Subjects(oracle, port, timeout=args.timeout))
    for line in lines:
        print(line)
    return 0 if ok else 1


# --------------------------------------------------------------------------
# `campaign` -- the generator-driven differential campaign
# --------------------------------------------------------------------------


def cmd_campaign(args) -> int:
    from fz.campaign import Config, run_campaign

    oracle, port = _binaries(args)
    cfg = Config(
        profile=args.profile,
        seeds=tuple(int(s) for s in args.seeds.split(",")) if args.seeds else (),
        models=args.models,
        budget_s=args.budget,
        jobs=args.jobs,
        lanes=tuple(args.lanes.split(",")) if args.lanes else (),
        keep=args.keep,
        out=pathlib.Path(args.out).resolve(),
        shrink=not args.no_shrink,
        shrink_budget=args.shrink_budget,
        invalid_frac=args.invalid_frac,
        relative_frac=args.relative_frac,
        timeout=args.timeout,
        max_diff=args.max_diff,
        max_report=args.max_report,
        max_shrink=args.max_shrink,
        verbose=args.verbose,
        update_baseline=args.update_baseline,
        gate=args.gate,
    )
    return run_campaign(Subjects(oracle, port, timeout=args.timeout), cfg)


# --------------------------------------------------------------------------
# `gen` -- dump generated models (generator inspection, no oracle involved)
# --------------------------------------------------------------------------


def cmd_accept(args) -> int:
    from fz.accept import check_determinism, run_accept

    oracle, _port = _binaries(args, need=("oracle",))
    t0 = time.monotonic()
    res = run_accept(
        oracle,
        n=args.models,
        seeds=tuple(int(s) for s in args.seeds.split(",")),
        jobs=args.jobs,
        timeout=args.timeout,
        out=pathlib.Path(args.rejects).resolve() if args.rejects else None,
    )
    dt = time.monotonic() - t0
    if res.reasons:
        print("--- oracle rejections -------------------------------------------")
        for reason, n in res.reasons.most_common(15):
            print(f"  {n:>4}  {reason}")
        for case_id, reason, _t in res.rejected[:3]:
            print(f"  e.g. {case_id}: {reason}")
    bad = [] if args.no_determinism else check_determinism()
    print("-----------------------------------------------------------------")
    print(f"FUZZ GENERATOR SELF-TEST  gen={GENERATOR_VERSION}  {dt:.1f}s  jobs={args.jobs}")
    print(f"  models        : {res.total}")
    # Two numbers, because one of them was being read as the other.  `accepted` is
    # the pass criterion and means "the oracle wrote a full artifact set"; `clean`
    # means it also exited 0.  Reporting only the first let "100 % oracle-accepted"
    # be heard as "the oracle was perfectly happy", which at 4 000 models was
    # 99.45 % true -- 22 models drew a diagnostic, ~6 of them hard Error:s.
    print(f"  oracle-accepted: {res.accepted}  ({res.rate:.2%}, threshold {args.threshold:.2%})")
    print(
        f"  ...of which clean: {res.clean}  ({res.clean_rate:.2%} exited 0; the rest "
        "wrote artifacts AND drew a diagnostic)"
    )
    print(f"  determinism   : {'OK (3 PYTHONHASHSEEDs agree)' if not bad else 'BROKEN: ' + str(bad[:5])}")
    ok = res.rate >= args.threshold and not bad
    print(f"  RESULT        : {'PASS' if ok else 'FAIL'}")
    return 0 if ok else 1


def cmd_gen(args) -> int:
    from fz.build import generate

    out = pathlib.Path(args.dir).resolve()
    out.mkdir(parents=True, exist_ok=True)
    for i in range(args.models):
        m = generate(args.seed, i, lane=args.lane)
        (out / f"m{i:05d}.pml").write_text(m.text)
    print(f"wrote {args.models} models to {out} (seed={args.seed} lane={args.lane})")
    return 0


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(prog="fuzz", description=__doc__)
    ap.add_argument("--oracle", help="path to the frozen C oracle (default tools/oracle/spin-oracle)")
    ap.add_argument("--port", help="path to the shipped Rust CLI (default target/release/spin)")
    ap.add_argument("--jobs", type=int, default=8, help="parallel jobs (default 8; the box is shared)")
    ap.add_argument("--timeout", type=float, default=30.0)
    ap.add_argument("--keep", action="store_true", help="keep scratch dirs")
    ap.add_argument("--verbose", action="store_true")
    ap.add_argument("--max-diff", type=int, default=6, help="max Diff entries printed per finding")
    ap.add_argument("--diff-lines", type=int, default=8)
    sub = ap.add_subparsers(dest="cmd", required=True)

    p = sub.add_parser("probes", help="Phase 0: the static feature-probe corpus")
    p.add_argument("--lanes", default="gen", help="comma list of gen,inspect,pp,sim")
    p.add_argument("--path-modes", default="absolute", help="absolute,relative,deep_relative")
    p.add_argument("--only", help="substring filter on the probe name")
    p.add_argument("--report-only", action="store_true", help="always exit 0")
    p.set_defaults(func=cmd_probes)

    p = sub.add_parser("surface", help="the fixed CLI error surface (L17) and -f formulas (L12)")
    p.add_argument("--only", help="substring filter on the case id")
    p.add_argument("--report-only", action="store_true", help="always exit 0")
    p.set_defaults(func=cmd_surface)

    p = sub.add_parser("materialize", help="write the probe corpus out as .pml + MANIFEST")
    p.add_argument("dir")
    p.add_argument("--clean", action="store_true")
    p.set_defaults(func=cmd_materialize)

    p = sub.add_parser("selftest", help="assert the harness itself is wired correctly")
    p.set_defaults(func=cmd_selftest)

    p = sub.add_parser("campaign", help="the generator-driven differential campaign")
    p.add_argument("--profile", default="smoke", choices=("smoke", "nightly", "soak", "focus"))
    p.add_argument("--seeds", default="", help="comma list; default derives from the profile")
    p.add_argument("--models", type=int, default=0, help="models per seed (0 = profile default)")
    p.add_argument("--budget", type=float, default=0.0, help="wall-clock budget in seconds (0 = none)")
    p.add_argument("--lanes", default="", help="comma list of lane ids/groups; default = profile")
    p.add_argument("--out", default=str(scratch_root() / "findings"))
    p.add_argument("--no-shrink", action="store_true")
    p.add_argument("--shrink-budget", type=int, default=300)
    p.add_argument("--max-shrink", type=int, default=24, help="distinct signatures to shrink")
    p.add_argument("--max-report", type=int, default=20, help="signatures printed in full")
    p.add_argument("--update-baseline", action="store_true", help="rewrite coverage.baseline.json")
    p.add_argument("--invalid-frac", type=float, default=0.15)
    p.add_argument("--relative-frac", type=float, default=0.20)
    p.add_argument(
        "--gate",
        action="store_true",
        help="reproducible mode: disable coverage-biased generation so the same "
        "invocation draws the same models and a green re-run proves a fix",
    )
    p.set_defaults(func=cmd_campaign)

    p = sub.add_parser("accept", help="generator self-test: oracle acceptance + determinism")
    p.add_argument("--models", type=int, default=250, help="models per seed")
    p.add_argument("--seeds", default="1,2")
    p.add_argument("--threshold", type=float, default=0.995)
    p.add_argument("--rejects", default="", help="dir to write rejected models to")
    p.add_argument("--no-determinism", action="store_true")
    p.set_defaults(func=cmd_accept)

    p = sub.add_parser("gen", help="dump generated models without running anything")
    p.add_argument("dir")
    p.add_argument("--seed", type=int, default=1)
    p.add_argument("--models", type=int, default=20)
    p.add_argument("--lane", default="general")
    p.set_defaults(func=cmd_gen)

    args = ap.parse_args(argv)
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
