"""Phase 0 driver: run every feature probe under the universal comparison record.

For each probe, for each selected lane and path_mode, run oracle and port in their
own scratch dirs and compare exit + stdout + stderr + the CWD file set + every file
in the union (`runner.compare`).

Two independent verdicts per probe:

  * STALE   -- the oracle's actual classification (accept / nonfatal / reject) does
               not match the probe's declared `expect`.  The probe has decayed and
               is no longer testing what it claims; that is a harness defect and it
               fails the run.
  * DIVERGE -- oracle and port disagree.  A FINDING, not a bug to fix here.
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
        # The oracle's classification is only meaningful for the `-a` lane.
        ocls = classify(o) if lane is GENERATION else probe.expect
        stale = lane is GENERATION and path_mode == "absolute" and ocls != probe.expect
        sig = signature(f"probe/{lane.id}", diffs) if diffs else ""
        return ProbeResult(
            probe.name,
            probe.section,
            lane.id,
            path_mode,
            ocls,
            probe.expect,
            stale,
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


def run_probes(
    subj: Subjects,
    lane_groups: tuple[str, ...] = ("gen",),
    path_modes: tuple[str, ...] = ("absolute",),
    jobs: int = 8,
    keep: bool = False,
    only: str | None = None,
    scratch: pathlib.Path | None = None,
) -> list[ProbeResult]:
    scratch = scratch or (scratch_root() / "probes")
    scratch.mkdir(parents=True, exist_ok=True)
    work = probe_plan(lane_groups, path_modes, only).work

    results: list[ProbeResult] = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as pool:
        futs = [pool.submit(_run_probe, subj, p, ln, pm, scratch, keep) for p, ln, pm in work]
        for f in concurrent.futures.as_completed(futs):
            results.append(f.result())
    results.sort(key=lambda r: (r.probe, r.lane, r.path_mode))
    return results
