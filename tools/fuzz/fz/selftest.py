"""Harness self-test -- must pass before any campaign starts (FUZZ-V2-PLAN Sec 2, F1).

fuzz_v2's single biggest defect was comparing against the wrong candidate binary: a
*test helper* rather than the shipped CLI, which guaranteed ~100 % false positives on
a whole family.  This module asserts, before any campaign runs, that:

  1. both binaries exist, are executable, and report the same `-V` banner;
  2. `oracle X == port X` byte-for-byte on a fixed tuple of trivial models across
     the main lanes -- if this fails, every subsequent "finding" is harness noise;
  3. the scope registry loads, and every `kind = "cli"` entry is CROSS-CHECKED
     against the port (a stale scope-out fails loudly instead of hiding a
     regression);
  4. the generator's catalog and builder have not drifted apart (no unknown ids);
  5. `path_mode = relative` and `deep_relative` are actually exercised -- i.e. the
     model path really does reach the output, so the axis is not a formality.
"""

from __future__ import annotations

import pathlib
import shutil

from . import scratch_root
from .catalog import Catalog
from .lanes import GENERATION, INSPECT_LANES, PRETTY, Subjects, all_lane_flags
from .runner import Invocation, compare, run_one
from .scope import Registry

# The port refuses a flag in two different shapes, from two different layers, and
# BOTH cross-checks below share this predicate so they cannot drift apart:
#
#   spin-cli/src/main.rs:557        "spin: {what} is not yet supported by this build"
#   spin-pangen/src/lib.rs:170      "spin -a: unsupported feature: {what}"
#
# The forward check knew only the second, so registering a Cli::unsupported flag
# made the self-test report the scope-out as stale -- the exact opposite of what
# had happened.
REFUSAL_MARKERS = ("is not yet supported by this build", "unsupported feature")


def refused(blob: str) -> bool:
    return any(m in blob for m in REFUSAL_MARKERS)


SELFTEST_MODELS = {
    "trivial": "byte g;\nactive proctype P() { g = 1 }\n",
    "chan": "chan q = [2] of { byte };\nactive proctype P() { byte v; q!1; q?v }\n",
    "claim": "byte x;\nactive proctype P() { x = 1 }\nltl a { [] (x < 2) }\n",
}

# Every (lane, model) pair allowed to differ on this three-line tuple, and in which
# way.  NOT a tolerance band -- a NAMED registry, cross-checked in both directions
# exactly like the `kind = "cli"` scope-outs below:
#
#   an unlisted divergence  -> FAIL.  Previously any file-level difference was
#       downgraded to a [note], so a "port" that ran the real binary, forwarded its
#       stdout/stderr/exit status and then deleted every pan.* it produced passed
#       the self-test.  The check that was supposed to catch a wrong subject was
#       `"examples" not in subj.port` -- a path-name test, not a subject test.
#   a listed one that no longer diverges -> FAIL.  The gap got fixed; delete the row
#       rather than leaving a hole the next regression can hide in.
#
# All eleven are the same two ROADMAP items: -C/-I leave pan.pre behind (6.6/PD-2),
# and an `ltl {}` model leaves _spin_nvr.tmp (6.5/N2/PD-1).  Both are fileset-only.
TOLERATED_SELFTEST_DIVERGENCE: dict[tuple[str, str], tuple[str, ...]] = {
    ("L5.chanaccess", "trivial"): ("fileset",),
    ("L5.chanaccess_g", "trivial"): ("fileset",),
    ("L6.inlineonly", "trivial"): ("fileset",),
    ("L5.chanaccess", "chan"): ("fileset",),
    ("L5.chanaccess_g", "chan"): ("fileset",),
    ("L6.inlineonly", "chan"): ("fileset",),
    ("L1.generation", "claim"): ("fileset",),
    ("L4.dump", "claim"): ("fileset",),
    ("L5.chanaccess", "claim"): ("fileset",),
    ("L5.chanaccess_g", "claim"): ("fileset",),
    ("L6.inlineonly", "claim"): ("fileset",),
}


def run_selftest(subj: Subjects, keep: bool = False) -> tuple[bool, list[str]]:
    out: list[str] = []
    ok = True
    scratch = scratch_root() / "selftest"
    if scratch.exists():
        shutil.rmtree(scratch)
    scratch.mkdir(parents=True)

    def check(label: str, good: bool, note: str = "") -> None:
        nonlocal ok
        out.append(f"  [{'ok ' if good else 'FAIL'}] {label}{('  -- ' + note) if note else ''}")
        if not good:
            ok = False

    # 1. binaries + banner ---------------------------------------------------
    vers = {}
    for side, binary in (("oracle", subj.oracle), ("port", subj.port)):
        inv = Invocation(args=("-V",), model_text="")
        r, _ = run_one(inv, side, binary, scratch / f"ver-{side}", subj.timeout)
        vers[side] = (r.stdout + r.stderr).decode("utf-8", "replace").strip()
    check("both binaries run -V", bool(vers["oracle"]) and bool(vers["port"]))
    check(
        "same version banner",
        vers["oracle"] == vers["port"],
        f"oracle={vers['oracle']!r} port={vers['port']!r}",
    )

    # 2. the shipped CLI is the subject on BOTH sides -------------------------
    # A cheap sanity screen, NOT subject validation -- the real defence is the
    # tolerated-divergence registry below, which a wrong subject cannot satisfy.
    check(
        "port path does not look like a test helper",
        "examples" not in subj.port,
        subj.port,
    )
    lanes = [GENERATION, PRETTY] + list(INSPECT_LANES)
    notes: list[str] = []
    compared = 0
    seen_tolerated: set[tuple[str, str]] = set()
    for name, text in SELFTEST_MODELS.items():
        for lane in lanes:
            cd = scratch / f"st-{name}-{lane.id}"
            cd.mkdir(parents=True, exist_ok=True)
            diffs, _o, _r, _ = subj.compare_lane(lane, text, cd)
            compared += 1
            if not diffs:
                continue
            kinds = tuple(sorted({d.kind for d in diffs}))
            allowed = TOLERATED_SELFTEST_DIVERGENCE.get((lane.id, name))
            if allowed is not None and kinds == allowed:
                seen_tolerated.add((lane.id, name))
                notes.append(
                    f"  [note] registered divergence: {lane.id} on {name} -> {','.join(kinds)}"
                )
            else:
                check(
                    f"lane {lane.id} on {name}",
                    False,
                    f"differs: {','.join(kinds)}"
                    + ("" if allowed is None else f" (registered as {','.join(allowed)})"),
                )
    # The reverse direction, same as the cli scope-outs: a registered divergence that
    # stopped diverging is a stale entry, and a stale entry is a hole.
    for key in sorted(set(TOLERATED_SELFTEST_DIVERGENCE) - seen_tolerated):
        check(
            f"registered divergence {key[0]} on {key[1]} still diverges",
            False,
            "it no longer does -- delete the TOLERATED_SELFTEST_DIVERGENCE row",
        )
    # NOT `True`.  This assertion used to be the literal constant, so setting
    # `lanes = []` reported "[ok] 0 lanes x 3 models" and SELFTEST: PASS -- which is
    # the string run-tests.sh greps for.  ROADMAP 0e calls this out for corpus_sym.rs.
    check(
        "lane self-test tuple completed",
        compared == len(lanes) * len(SELFTEST_MODELS) and compared > 0,
        f"{compared} comparisons ({len(lanes)} lanes x {len(SELFTEST_MODELS)} models)",
    )
    out += notes

    # 3. scope registry ------------------------------------------------------
    try:
        reg = Registry()
        check("scope.toml loads and validates", True, f"{len(reg.entries)} entries")
    except Exception as exc:  # pragma: no cover - schema failure path
        reg = None
        check("scope.toml loads and validates", False, str(exc))

    if reg is not None:
        probe_args = reg.cli_probe_args()
        for flag, sid in sorted(reg.blocked_flags().items()):
            cd = scratch / f"scope-{sid}"
            cd.mkdir(parents=True, exist_ok=True)
            # Not a fixed `-a`: ROADMAP 6.2 bounded each refusal to the dispatches
            # that actually read the flag, so an entry may name its own lane.
            inv = Invocation(args=probe_args[sid], model_text=SELFTEST_MODELS["trivial"])
            r, _ = run_one(inv, "port", subj.port, cd, subj.timeout)
            blob = (r.stdout + r.stderr).decode("utf-8", "replace")
            check(
                f"scope-out {sid} is still real ({flag})",
                refused(blob),
                "" if refused(blob) else "the port now accepts it -- REMOVE the scope-out",
            )
        # 3b. THE REVERSE DIRECTION.  Above asks "is every registered scope-out
        # still real?"  This asks "is every real one registered?" -- the direction
        # that had no check, and the one that actually cost us: the campaign emitted
        # -c and -p -l against a build that refuses both, so ~10 % of all mismatches
        # (12 signatures / 15 occurrences) were by-design noise filed as port
        # defects.  An unregistered refusal is a harness bug, so it FAILS here
        # rather than surfacing as findings later.
        registered = set(reg.blocked_flags())
        for flag in sorted(all_lane_flags() - registered):
            cd = scratch / f"unreg-{flag.lstrip('-') or 'dash'}"
            cd.mkdir(parents=True, exist_ok=True)
            inv = Invocation(args=("-a", flag, "@MODEL@"), model_text=SELFTEST_MODELS["trivial"])
            r, _ = run_one(inv, "port", subj.port, cd, subj.timeout)
            blob = (r.stdout + r.stderr).decode("utf-8", "replace")
            if refused(blob):
                check(
                    f"lane flag {flag} is refused by the port but NOT registered",
                    False,
                    "add a kind=\"cli\" scope_out for it, or every lane using it "
                    "reports by-design noise as port defects",
                )
        due = reg.due_for_review()
        if due:
            out.append(f"  [warn] SCOPE-OUT REVIEW DUE: {', '.join(due)}")

    # 4. catalog/builder drift ------------------------------------------------
    try:
        from .build import generate

        cat = Catalog()
        unknown: set[str] = set()
        realised: set[str] = set()
        for i in range(120):
            g = generate(7, i)
            unknown |= g.cfg.unknown
            realised |= g.cfg.realised
        check("no builder feature id missing from features.toml", not unknown, ", ".join(sorted(unknown)[:8]))
        never = sorted(set(cat.ids()) - realised)
        out.append(f"  [info] catalog {len(cat.ids())} ids; 120 models realised {len(realised)}")
        if never:
            out.append(f"  [info] not realised in this sample ({len(never)}): {', '.join(never[:12])}")
    except Exception as exc:  # pragma: no cover - generator failure path
        check("generator runs", False, repr(exc))

    # 5. the path_mode axis is real ------------------------------------------
    for pm in ("relative", "deep_relative"):
        cd = scratch / f"pm-{pm}"
        cd.mkdir(parents=True, exist_ok=True)
        inv = Invocation(args=("-a", "@MODEL@"), model_text=SELFTEST_MODELS["trivial"], path_mode=pm)
        o, r, _ = subj.run_pair(inv, cd)
        panc = o.files.get("pan.c", b"")
        check(
            f"path_mode={pm} reaches the output",
            b".pml" in panc,
            "" if b".pml" in panc else "the model path is not visible in pan.c -- axis would be a formality",
        )
        d = compare(o, r)
        if d:
            out.append(
                f"  [note] pre-existing divergence: path_mode={pm} -> "
                f"{','.join(sorted({x.kind for x in d}))}"
            )

    if not keep:
        shutil.rmtree(scratch, ignore_errors=True)
    out.append(f"SELFTEST: {'PASS' if ok else 'FAIL'}")
    return ok, out
