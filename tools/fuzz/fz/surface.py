"""L17 + L12: the CLI's own surface, compared like every other lane.

No generator and (mostly) no model: what the two binaries do with a missing file, a
directory where a model should be, two models at once, an unknown flag, `--`, empty
stdin, and a handful of `-f` formulas.  Fixed inputs, every run.

WHY THIS EARNS ITS PLACE next to the LTL fuzzer of `run-tests.sh` step 4, which
drives 2 498 random formulas through `-f` and is enormously broader: that lane
compares `2>&1` MERGED and looks only at the two streams.  This one runs the same
universal comparison record as every other lane here -- exit + signal + stdout and
stderr SEPARATELY + the entire CWD file set -- so it can see the two things breadth
cannot: a diagnostic on the wrong stream, and a file one side left behind.  Breadth
and shape are different questions; step 4 keeps the first.

Both `CLI_SURFACE` and `ltl_lane` were defined in lanes.py and called by nothing
(ROADMAP F11e).  This is the caller.

The scope registry is deliberately NOT consulted here.  Its `known` kind requires a
Phase-0 probe reference, and a surface case is not a probe; nothing in this lane
declines to compare anything, so it has nothing to account for.  If that ever
changes, it needs a counter first.
"""

from __future__ import annotations

import concurrent.futures
import dataclasses
import pathlib
import shutil

from . import scratch_root
from .lanes import CLI_SURFACE, Subjects, ltl_lane
from .runner import Diff, Invocation, compare, signature, signature_hash

# Fixed, hand-chosen, and small: this is the SHAPE check, not the breadth check.
# One well-formed formula per operator family, one that the oracle rejects, and one
# whose rejection is a known Stage P divergence (`empty(q)`, ROADMAP 3.9 / PD-P),
# so a regression there shows up in two independent lanes rather than one.
LTL_FORMULAS = (
    "[] p",
    "<> (p U q)",
    "!(p && q) -> X r",
    "[] (p -> <> q)",
    "p W q",
    "[] (len(q) <= 2) && <> empty(q)",
    "[] (",
    "&& p",
)


@dataclasses.dataclass(frozen=True)
class Case:
    id: str
    args: tuple[str, ...]
    plant: dict
    stdin: str | None


def cases() -> list[Case]:
    out = [
        Case(cid, args, dict(opts.get("plant", {})), opts.get("stdin"))
        for cid, args, opts in CLI_SURFACE
    ]
    # `ltl_lane` builds the invocation, so the lane object is genuinely the thing
    # being scheduled; the index only makes the id unique, since ltl_lane names every
    # formula L12.ltl_f.
    for i, formula in enumerate(LTL_FORMULAS):
        lane = ltl_lane(formula)
        out.append(Case(f"{lane.id}.{i:02d}", lane.args, {}, None))
    return out


@dataclasses.dataclass
class SurfaceResult:
    case: str
    argv: tuple[str, ...]
    diffs: list[Diff]
    sig: str
    sig8: str


def _run_case(subj: Subjects, case: Case, scratch: pathlib.Path, keep: bool) -> SurfaceResult:
    case_dir = scratch / case.id.replace("/", "_")
    if case_dir.exists():
        shutil.rmtree(case_dir)
    case_dir.mkdir(parents=True)
    try:
        inv = Invocation(
            args=case.args,
            # An empty model is still written, but in `absolute` mode it lands in
            # case_dir/model/ -- outside the compared CWD -- so a case that names no
            # model really does run against an empty directory.
            model_text=case.stdin or "",
            stdin_model=case.stdin is not None,
            plant=case.plant,
        )
        o, r, _ = subj.run_pair(inv, case_dir)
        diffs = compare(o, r)
        sig = signature(case.id, diffs) if diffs else ""
        return SurfaceResult(case.id, case.args, diffs, sig, signature_hash(sig) if sig else "")
    finally:
        if not keep:
            shutil.rmtree(case_dir, ignore_errors=True)


def run_surface(
    subj: Subjects,
    jobs: int = 8,
    keep: bool = False,
    only: str | None = None,
    scratch: pathlib.Path | None = None,
) -> list[SurfaceResult]:
    scratch = scratch or (scratch_root() / "surface")
    scratch.mkdir(parents=True, exist_ok=True)
    work = [c for c in cases() if not only or only in c.id]
    results: list[SurfaceResult] = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as pool:
        futs = [pool.submit(_run_case, subj, c, scratch, keep) for c in work]
        for f in concurrent.futures.as_completed(futs):
            results.append(f.result())
    results.sort(key=lambda r: r.case)
    return results
