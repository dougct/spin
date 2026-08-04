"""Delta-debugging over the IR (FUZZ-V2-PLAN Sec 7).

Requirement: a mismatch on a 300-line model must arrive as a small repro with the
divergence preserved, AUTOMATICALLY, before a bundle is written.

THE PREDICATE (Sec 7.1) -- the single most important detail, and where naive
implementations fail.  The shrinker's target is a COARSE fingerprint of the original
divergence:

    (lane, sorted diff kinds, first differing artifact, first-hunk line kind)

* Using the exact byte diff as the predicate stalls the shrinker immediately: every
  reduction moves line numbers, so no candidate ever "still diverges".
* Using "some difference exists" lets it drift onto a *different*, usually already
  known, bug.

REDUCTION PASSES are all validity-preserving *by construction* over the IR, which is
the whole reason the IR exists: "delete statement i" over text breaks ';' / '->'
separator rules, orphans a `goto` target, or removes a declaration that a later
statement references.

BUDGET: the shrinker is ANY-TIME.  It returns the best model found so far and never
blocks a campaign; caps are attempts and wall clock, whichever comes first.

DEDUP BEFORE SHRINK is enforced by the caller (campaign.py): a campaign with 200
identical findings must spend 20 s once, not 200 times.
"""

from __future__ import annotations

import copy
import dataclasses
import time
from typing import Callable

from . import ir

Predicate = Callable[[ir.Model], bool]


@dataclasses.dataclass
class ShrinkResult:
    model: ir.Model
    attempts: int
    seconds: float
    lines_before: int
    lines_after: int
    verified: bool


# ---------------------------------------------------------------------------
# Candidate transforms.  Each returns a NEW model (deep-copied) or None.
# ---------------------------------------------------------------------------


def _seqs(m: ir.Model) -> list[ir.Seq]:
    return [n for n, _ in ir.walk(m) if isinstance(n, ir.Seq)]


def _drop_claims(m: ir.Model) -> list[ir.Model]:
    out = []
    for i in range(len(m.claims)):
        c = copy.deepcopy(m)
        del c.claims[i]
        out.append(c)
    return out


def _drop_procs(m: ir.Model) -> list[ir.Model]:
    out = []
    for i, p in enumerate(m.procs):
        c = copy.deepcopy(m)
        name = c.procs[i].name
        del c.procs[i]
        # ... and every `run` that referenced it, or the model stops parsing.
        for s in _seqs(c):
            s.stmts = [
                st
                for st in s.stmts
                if not (
                    isinstance(st, ir.ExprStmt)
                    and isinstance(st.e, ir.Run)
                    and st.e.proc == name
                )
            ]
        if c.init is not None and not c.init.body.stmts:
            c.init.body.stmts = [ir.Word("skip")]
        if not c.procs and c.init is None:
            continue
        out.append(c)
    return out


def _drop_inlines(m: ir.Model) -> list[ir.Model]:
    out = []
    for i, d in enumerate(m.inlines):
        c = copy.deepcopy(m)
        name = c.inlines[i].name
        if any(
            isinstance(n, ir.InlineCall) and n.name == name for n, _ in ir.walk(c)
        ):
            continue
        del c.inlines[i]
        out.append(c)
    return out


def _drop_statements(m: ir.Model, chunk: int) -> list[ir.Model]:
    """ddmin over the flattened statement list of each body."""
    out = []
    seqs = _seqs(m)
    for si in range(len(seqs)):
        n = len(seqs[si].stmts)
        for start in range(0, n, chunk):
            if n - min(chunk, n - start) < 1:
                continue
            c = copy.deepcopy(m)
            target = _seqs(c)[si]
            keep = target.stmts[:start] + target.stmts[start + chunk :]
            if not keep:
                continue
            # A `goto` whose target this removes would not parse.
            gone = {s.label for s in target.stmts[start : start + chunk] if isinstance(s, ir.Labelled)}
            if gone and any(
                isinstance(x, ir.Goto) and x.label in gone for x, _ in ir.walk(c)
            ):
                continue
            target.stmts = keep
            out.append(c)
    return out


def _drop_globals(m: ir.Model) -> list[ir.Model]:
    out = []
    for i, d in enumerate(m.globals_):
        c = copy.deepcopy(m)
        name = c.globals_[i].name
        del c.globals_[i]
        # Recursively drop every statement referencing it (Sec 7.2 pass 4).
        for s in _seqs(c):
            s.stmts = [st for st in s.stmts if not _mentions(st, name)]
            if not s.stmts:
                s.stmts = [ir.Word("skip")]
        if any(_mentions(n, name) for n, _ in ir.walk(c) if not isinstance(n, ir.Seq)):
            continue
        if any(name in (cl.formula or "") for cl in c.claims):
            continue
        out.append(c)
    return out


def _mentions(n: ir.Node, name: str) -> bool:
    for node, _ in ir.walk(n):
        if isinstance(node, ir.Var) and node.name.split(".")[0] == name:
            return True
        if isinstance(node, ir.XU) and name in node.chans:
            return True
        if isinstance(node, ir.ForIn) and (node.arr == name or node.var == name):
            return True
        if isinstance(node, (ir.ForRange, ir.Select)) and node.var == name:
            return True
    return False


def _unwrap(m: ir.Model) -> list[ir.Model]:
    """atomic{S}->S, d_step{S}->S, {S}->S, X unless Y->X, for(..){S}->S, if->opt0."""
    out = []
    seqs = _seqs(m)
    for si in range(len(seqs)):
        for i, st in enumerate(seqs[si].stmts):
            repl: list[ir.Node] | None = None
            if isinstance(st, ir.Wrapper):
                repl = list(st.body.stmts)
            elif isinstance(st, ir.Unless):
                repl = [st.normal]
            elif isinstance(st, (ir.ForRange, ir.ForIn)):
                repl = list(st.body.stmts)
            elif isinstance(st, ir.Branch) and st.opts:
                repl = list(st.opts[0].stmts)
            elif isinstance(st, ir.Labelled) and st.stmt is not None:
                if not any(
                    isinstance(x, ir.Goto) and x.label == st.label for x, _ in ir.walk(m)
                ):
                    repl = [st.stmt]
            if repl is None:
                continue
            # A `break` only parses inside a loop; unwrapping one would orphan it.
            if any(
                isinstance(x, ir.Word) and x.word == "break" for r in repl for x, _ in ir.walk(r)
            ):
                continue
            if any(isinstance(x, ir.Word) and x.word == "else" for x, _ in ir.walk(repl[0])):
                continue
            c = copy.deepcopy(m)
            tgt = _seqs(c)[si]
            tgt.stmts[i : i + 1] = copy.deepcopy(repl)
            out.append(c)
    return out


def _simplify_exprs(m: ir.Model) -> list[ir.Model]:
    out = []
    nodes = [n for n, _ in ir.walk(m)]
    for idx, n in enumerate(nodes):
        if isinstance(n, ir.Bin):
            for side in ("lhs", "rhs"):
                c = copy.deepcopy(m)
                tgt = [x for x, _ in ir.walk(c)][idx]
                _replace(c, tgt, getattr(tgt, side))
                out.append(c)
        elif isinstance(n, (ir.Un, ir.Ternary)) or (
            isinstance(n, ir.Const) and n.val not in (0, 1)
        ):
            c = copy.deepcopy(m)
            tgt = [x for x, _ in ir.walk(c)][idx]
            _replace(c, tgt, ir.Const(0))
            out.append(c)
        elif isinstance(n, ir.Print) and n.args:
            c = copy.deepcopy(m)
            tgt = [x for x, _ in ir.walk(c)][idx]
            tgt.args = tgt.args[:-1]
            tgt.fmt = tgt.fmt.replace("%d ", "", 1).replace("%c ", "", 1)
            out.append(c)
    return out


def _replace(root: ir.Node, old: ir.Node, new: ir.Node) -> bool:
    for node, _ in ir.walk(root):
        for f in dataclasses.fields(node) if dataclasses.is_dataclass(node) else []:
            v = getattr(node, f.name, None)
            if v is old:
                setattr(node, f.name, new)
                return True
            if isinstance(v, tuple) and old in v:
                setattr(node, f.name, tuple(new if x is old else x for x in v))
                return True
            if isinstance(v, list) and old in v:
                v[v.index(old)] = new
                return True
    return False


def _simplify_decls(m: ir.Model) -> list[ir.Model]:
    out = []
    for i, d in enumerate(m.globals_):
        if d.init is not None:
            c = copy.deepcopy(m)
            c.globals_[i].init = None
            if not c.globals_[i].typ.is_chan:
                out.append(c)
        if d.vis:
            c = copy.deepcopy(m)
            c.globals_[i].vis = None
            out.append(c)
        if d.typ.base in ("int", "short") and not d.typ.is_chan:
            c = copy.deepcopy(m)
            c.globals_[i].typ = ir.Type("byte")
            out.append(c)
    for i, p in enumerate(m.procs):
        if p.priority:
            c = copy.deepcopy(m)
            c.procs[i].priority = None
            out.append(c)
        if p.provided is not None:
            c = copy.deepcopy(m)
            c.procs[i].provided = None
            out.append(c)
        if p.locals_:
            c = copy.deepcopy(m)
            c.procs[i].locals_ = p.locals_[:-1]
            if not any(_mentions(x, p.locals_[-1].name) for x in [c.procs[i].body]):
                out.append(c)
    return out


def _drop_cpp(m: ir.Model) -> list[ir.Model]:
    return [
        c
        for c in (
            (lambda i: (lambda cc: (cc.cpp.pop(i), cc)[1])(copy.deepcopy(m)))(i)
            for i in range(len(m.cpp))
        )
    ]


PASSES: list[tuple[str, Callable[[ir.Model], list[ir.Model]]]] = [
    ("drop_claims", _drop_claims),
    ("drop_procs", _drop_procs),
    ("drop_stmts8", lambda m: _drop_statements(m, 8)),
    ("drop_stmts4", lambda m: _drop_statements(m, 4)),
    ("drop_stmts2", lambda m: _drop_statements(m, 2)),
    ("drop_stmts1", lambda m: _drop_statements(m, 1)),
    ("drop_cpp", _drop_cpp),
    ("drop_inlines", _drop_inlines),
    ("drop_globals", _drop_globals),
    ("unwrap", _unwrap),
    ("simplify_exprs", _simplify_exprs),
    ("simplify_decls", _simplify_decls),
]


def _lines(m: ir.Model) -> int:
    from .render import render

    return len(render(m).splitlines())


def shrink(
    m: ir.Model,
    still_diverges: Predicate,
    max_attempts: int = 300,
    max_seconds: float = 8.0,
) -> ShrinkResult:
    t0 = time.monotonic()
    best = m
    before = _lines(m)
    attempts = 0

    progress = True
    while progress:
        progress = False
        for _name, gen in PASSES:
            if attempts >= max_attempts or time.monotonic() - t0 > max_seconds:
                progress = False
                break
            for cand in gen(best):
                if attempts >= max_attempts or time.monotonic() - t0 > max_seconds:
                    break
                attempts += 1
                try:
                    if still_diverges(cand):
                        best = cand
                        progress = True
                        break
                except Exception:  # pragma: no cover - a candidate that fails to
                    continue      # render is simply not a reduction

    # Sec 7.3: re-verify the final model once, and record whether it held.
    verified = False
    try:
        verified = still_diverges(best)
    except Exception:  # pragma: no cover
        verified = False
    return ShrinkResult(best, attempts, time.monotonic() - t0, before, _lines(best), verified)
