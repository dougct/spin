"""Comparison lanes (FUZZ-V2-PLAN Sec 6.1) and the subject pair that drives them.

A lane is a pure description of *how to invoke both sides*.  All of the actual
comparison lives in `runner.compare`, so a new lane is a few lines of data, not a
new diffing code path.
"""

from __future__ import annotations

import dataclasses
import pathlib

from . import PAN_ARTIFACTS
from .runner import Diff, Invocation, Run, compare, run_one


@dataclasses.dataclass(frozen=True)
class Lane:
    id: str
    args: tuple[str, ...]
    stdin_model: bool = False
    # Relative cost, used only for budgeting/report ordering.
    cost_ms: int = 60
    # Extra CLI tokens this lane needs the port to support; a scope-out on any of
    # them steers the whole lane away (and is counted).
    flags: tuple[str, ...] = ()


def _l(lane_id: str, *args: str, **kw) -> Lane:
    flags = tuple(a for a in args if a.startswith("-") and a != "@MODEL@")
    return Lane(lane_id, tuple(args), flags=flags, **kw)


# --- L1..L9, L13, L17 -------------------------------------------------------
GENERATION = _l("L1.generation", "-a", "@MODEL@")

OPTION_LANES = [
    _l("L2.o1", "-a", "-o1", "@MODEL@"),
    _l("L2.o2", "-a", "-o2", "@MODEL@"),
    _l("L2.o3", "-a", "-o3", "@MODEL@"),
    _l("L2.o4", "-a", "-o4", "@MODEL@"),
    _l("L2.o5", "-a", "-o5", "@MODEL@"),
    _l("L2.o6", "-a", "-o6", "@MODEL@"),
    _l("L2.o7", "-a", "-o7", "@MODEL@"),
    _l("L2.m", "-a", "-m", "@MODEL@"),
    _l("L2.DEF", "-a", "-DFUZZK=1", "@MODEL@"),
    _l("L2.UNDEF", "-a", "-UFUZZK", "@MODEL@"),
]

SEPARATE_LANES = [
    _l("L3.S1", "-a", "-S1", "@MODEL@"),
    _l("L3.S2", "-a", "-S2", "@MODEL@"),
]

INSPECT_LANES = [
    _l("L4.dump", "-d", "@MODEL@", cost_ms=30),
    _l("L5.chanaccess", "-C", "@MODEL@", cost_ms=30),
    _l("L5.chanaccess_g", "-C", "-g", "@MODEL@", cost_ms=30),
    _l("L6.inlineonly", "-I", "@MODEL@", cost_ms=30),
    _l("L8.preprocess", "-Z", "@MODEL@", cost_ms=30),
]

# L9 is the ONLY stdin lane; keeping it a distinct construction stops the
# "stdin is always /dev/null" invariant from silently making it a no-op.
PRETTY = Lane("L9.pp", ("-pp",), stdin_model=True, cost_ms=30, flags=("-pp",))

SIM_DISPLAY_COMBOS = (
    (),
    ("-p",),
    ("-g",),
    ("-s",),
    ("-r",),
    ("-p", "-g"),
    ("-s", "-r"),
    ("-c",),
    ("-b",),
    ("-q1",),
    ("-j2",),
    ("-p", "-l"),
)


def sim_tag(display: tuple[str, ...]) -> str:
    """The lane-id suffix for a display combo.

    ONE definition, shared by the encoder (`sim_lane`) and the decoder
    (`sim_display_by_tag`), because they must not drift -- and they did: the decoder
    rebuilt the flags by splitting the tag character by character, which is right
    only while every flag is a single letter.  `("-q1",)` came back as
    `("-q", "-1")` and `("-j2",)` as `("-j", "-2")`, so a finding from `spin -q1`
    was shrunk, and written into its bundle, against an invocation that could not
    have produced it.
    """
    return "".join(display).replace("-", "") or "plain"


def sim_display_by_tag(tag: str) -> tuple[str, ...] | None:
    """Inverse of `sim_tag`, over the declared combos only.

    The tag is lossy in general -- `("-p", "-g")` and a hypothetical `("-pg",)` both
    render `pg` -- so it is invertible against SIM_DISPLAY_COMBOS and by no other
    means.  A tag that matches no combo returns None rather than a guess.
    """
    for combo in SIM_DISPLAY_COMBOS:
        if sim_tag(combo) == tag:
            return combo
    return None


def sim_lane(seed: int, steps: int, display: tuple[str, ...]) -> Lane:
    return Lane(
        f"L10.sim.n{seed}.{sim_tag(display)}",
        ("-n%d" % seed, "-u%d" % steps) + display + ("@MODEL@",),
        cost_ms=50,
        flags=display,
    )


def ltl_lane(formula: str) -> Lane:
    return Lane("L12.ltl_f", ("-f", formula), cost_ms=14)


CLAIM_LANE = _l("L13.claim", "-a", "-N", "claim.pml", "@MODEL@")


def all_lane_flags() -> set[str]:
    """Every flag token any lane can present to `Registry.lane_blocked`.

    This is the input side of the scope registry's REVERSE cross-check.  The
    registry already checks the forward direction (a `cli` scope-out must still be
    refused by the port).  The reverse -- a flag the campaign emits, that the port
    refuses, with no scope.toml entry -- had no check at all, and cost ~10 % of all
    mismatches (12 signatures / 15 occurrences) as by-design noise reported as port
    defects: SIM_DISPLAY_COMBOS drove `-c` and `-p -l` at a build that refuses both.

    Built by walking the lane objects rather than hand-listing, so a new lane cannot
    introduce a flag that escapes the check.
    """
    flags: set[str] = set()
    for lane in [GENERATION, PRETTY, CLAIM_LANE] + OPTION_LANES + SEPARATE_LANES + list(INSPECT_LANES):
        flags |= set(lane.flags)
    for display in SIM_DISPLAY_COMBOS:
        flags |= set(sim_lane(1, 10, display).flags)
    return flags

# L17: the CLI's own error surface.  Fixed set, every run, no model needed.
CLI_SURFACE: list[tuple[str, tuple[str, ...], dict]] = [
    ("L17.version", ("-V",), {}),
    ("L17.noargs", (), {}),
    ("L17.missing_file", ("-a", "no_such_file.pml"), {}),
    ("L17.empty_file", ("-a", "empty.pml"), {"plant": {"empty.pml": ""}}),
    ("L17.dir_as_file", ("-a", "adir"), {"plant": {"adir/keep": "x"}}),
    ("L17.bad_flag", ("-a", "-Qzz", "t.pml"), {"plant": {"t.pml": "init { skip }\n"}}),
    ("L17.dashdash", ("--",), {}),
    ("L17.a_no_model", ("-a",), {}),
    ("L17.f_empty", ("-f", ""), {}),
    ("L17.F_missing", ("-F", "no_such.ltl"), {}),
    ("L17.two_models", ("-a", "t.pml", "u.pml"), {"plant": {"t.pml": "init { skip }\n", "u.pml": "init { skip }\n"}}),
    ("L17.stdin_pp_empty", ("-pp",), {"stdin": ""}),
]


@dataclasses.dataclass
class Subjects:
    oracle: str
    port: str
    timeout: float = 30.0
    cpu_limit: int | None = 40

    def run_pair(
        self, inv: Invocation, case_dir: pathlib.Path
    ) -> tuple[Run, Run, int]:
        o, h1 = run_one(inv, "oracle", self.oracle, case_dir, self.timeout, self.cpu_limit)
        r, h2 = run_one(inv, "port", self.port, case_dir, self.timeout, self.cpu_limit)
        return o, r, h1 + h2

    def compare_lane(
        self,
        lane: Lane,
        model_text: str,
        case_dir: pathlib.Path,
        path_mode: str = "absolute",
        plant: dict[str, str] | None = None,
    ) -> tuple[list[Diff], Run, Run, int]:
        inv = Invocation(
            args=lane.args,
            model_text=model_text,
            path_mode=path_mode,
            stdin_model=lane.stdin_model,
            plant=plant or {},
        )
        o, r, hits = self.run_pair(inv, case_dir)
        return compare(o, r, PAN_ARTIFACTS), o, r, hits


# --- L14 Stage-J: DELETED, not wired (ROADMAP F11e) --------------------------
#
# `stage_j` compiled each side's pan.c and compared the normalised verifier verdict.
# It was never called; `--stage-j` and the nightly/soak profiles' `stage_j = 0.01`
# did nothing, and the footer said so.
#
# It was deleted rather than wired because in THIS harness it cannot produce a
# verdict the existing comparison has not already produced.  Every lane compares the
# whole CWD file set byte for byte, so pan.c is always compared:
#
#   pan.c identical  -> same C source, same compiler, same flags -> same verdict.
#                       Compiling both sides can only confirm it, at the cost of two
#                       compiles and two model-checking runs per sampled model.
#   pan.c different  -> already a MISMATCH, reported with a minimal repro.
#
# So the byte comparison strictly subsumes it.  What Stage J is genuinely for --
# "does the port's pan.c COMPILE and behave, judged on its own rather than against
# the oracle's bytes" -- is a different question with an existing owner:
# run-tests.sh step 5 (`VERIFY_PAN=1`, crates/spin-pangen's compile_verifier), and
# ROADMAP 0f, which extends exactly that lane beyond the corpus.  Duplicating a
# weaker copy of it here would have been the second implementation, not coverage.
