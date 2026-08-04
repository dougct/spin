"""The invalid-input lane: fault injectors (FUZZ-V2-PLAN Sec 8).

STRATEGY (Sec 8.2): *mutate valid, don't generate invalid*.  Generating invalid
Promela from scratch produces lexical garbage that dies on the first token.  Instead
take a valid IR and apply EXACTLY ONE fault injector, so the error sits deep inside
an otherwise well-formed model and actually reaches the `fatal()` it targets.  One
fault per model keeps attribution unambiguous.

WHY EXACT BYTES (Sec 8.3): fuzz_v2 compared invalid-input diagnostics through a
lossy category bucket (`syntax`, `undeclared`, ...).  That is the wrong call for a
byte-exact port -- it would have passed the plan's `p09` probe, where both sides say
"syntax" but the message text AND the stream differ.  This lane compares the exact
bytes of stdout and stderr, the exit code, and the file set.

THREE OUTCOMES (Sec 8.1), which the harness must keep distinct:

    fatal      message, exit 1, and SPIN UNLINKS pan.* / pan.pre / _spin_nvr.tmp
    non_fatal  message, exit 1, and a complete pan.* is STILL WRITTEN
    warning    message, exit 0, artifacts written

The `fatal` cleanup path is itself a comparison surface nothing currently checks, so
`stale_artifacts=True` pre-populates the scratch dir with a stale `pan.c` /
`pan.pre` / `_spin_nvr.tmp` before the run: SPIN is normally invoked repeatedly in
one directory, and "what survives a fatal" must match on both sides.

EACH INJECTOR DECLARES `expect_substr` -- the oracle message it is supposed to
provoke.  An injector whose oracle message never matches its expectation across a
campaign is BROKEN and is reported as such, not silently counted as covered.  That
is the check that would have caught fuzz_v2's F4.
"""

from __future__ import annotations

import copy
import dataclasses
import random
from typing import Callable

from . import ir


@dataclasses.dataclass(frozen=True)
class Injector:
    id: str
    site: str  # the C call site it targets
    expect_substr: str  # a substring the ORACLE's diagnostic must contain
    apply: Callable[[ir.Model, random.Random], ir.Model | None]
    outcome: str = "fatal"  # fatal | non_fatal | warning


def _seqs(m: ir.Model) -> list[ir.Seq]:
    return [n for n, _ in ir.walk(m) if isinstance(n, ir.Seq)]


def _first_seq(m: ir.Model) -> ir.Seq | None:
    for p in m.procs:
        if p.body.stmts:
            return p.body
    return m.init.body if m.init is not None else None


def _clone(m: ir.Model) -> ir.Model:
    return copy.deepcopy(m)


# ---------------------------------------------------------------------------
# Injectors
# ---------------------------------------------------------------------------


def _undeclared_var(m, rng):
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.insert(0, ir.Assign(ir.Var("fuzz2_missing"), ir.Const(1)))
    return c


def _undeclared_chan(m, rng):
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.insert(0, ir.Send(ir.Var("fuzz2_noq"), (ir.Const(1),)))
    return c


def _undeclared_proc(m, rng):
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.insert(0, ir.ExprStmt(ir.Run("Fuzz2NoProc", ())))
    return c


def _redeclare_global(m, rng):
    if not m.globals_:
        return None
    c = _clone(m)
    d = rng.choice(c.globals_)
    c.globals_.append(ir.Decl(ir.Type("byte"), d.name))
    return c


def _redeclare_local(m, rng):
    for p in m.procs:
        if p.locals_:
            c = _clone(m)
            for q in c.procs:
                if q.name == p.name:
                    q.locals_ = q.locals_ + (ir.Decl(ir.Type("byte"), q.locals_[0].name),)
            return c
    return None


def _label_duplicate(m, rng):
    for si, s in enumerate(_seqs(m)):
        labs = [x for x in s.stmts if isinstance(x, ir.Labelled)]
        if labs:
            c = _clone(m)
            t = _seqs(c)[si]
            t.stmts.append(ir.Labelled(labs[0].label, ir.Word("skip")))
            return c
    return None


def _undefined_goto(m, rng):
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.append(ir.Goto("fuzz2_nowhere"))
    return c


def _label_misplaced(m, rng):
    for p in m.procs:
        if p.locals_:
            c = _clone(m)
            for q in c.procs:
                if q.name == p.name:
                    q.body.stmts.insert(
                        0, ir.Labelled("fuzz2_lbl", ir.Decl(ir.Type("byte"), "fuzz2_ld"))
                    )
            return c
    return None


def _chan_arity_over(m, rng):
    for si, s in enumerate(_seqs(m)):
        for i, st in enumerate(s.stmts):
            if isinstance(st, ir.Send):
                c = _clone(m)
                t = _seqs(c)[si].stmts[i]
                t.args = t.args + (ir.Const(9), ir.Const(9))
                return c
    return None


def _chan_arity_under(m, rng):
    for si, s in enumerate(_seqs(m)):
        for i, st in enumerate(s.stmts):
            if isinstance(st, ir.Send) and len(st.args) > 1:
                c = _clone(m)
                t = _seqs(c)[si].stmts[i]
                t.args = t.args[:1]
                return c
    return None


def _chan_arith(m, rng):
    chans = [d.name for d in m.globals_ if d.typ.is_chan]
    if not chans:
        return None
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.insert(0, ir.IncrDecr(ir.Var(rng.choice(chans)), True))
    return c


def _chan_hidden(m, rng):
    for i, d in enumerate(m.globals_):
        if d.typ.is_chan:
            c = _clone(m)
            c.globals_[i].vis = "hidden"
            return c
    return None


def _proc_array_param(m, rng):
    if not m.procs:
        return None
    c = _clone(m)
    p = c.procs[0]
    p.params = p.params + (ir.Param(ir.Type("byte"), "fuzz2_ap[2]"),)
    p.active = None
    return c


def _active_too_many(m, rng):
    if not m.procs:
        return None
    c = _clone(m)
    c.procs[0].active = 300
    c.procs[0].params = ()
    return c


def _active_nonconst(m, rng):
    if not m.procs:
        return None
    c = _clone(m)
    c.procs[0].active = "fuzz2_nonconst"
    c.procs[0].params = ()
    return c


def _dstep_remote(m, rng):
    if not m.procs:
        return None
    c = _clone(m)
    target = c.procs[0]
    if not target.body.stmts:
        return None
    lab = "fuzz2_rl"
    target.body.stmts.insert(0, ir.Labelled(lab, ir.Word("skip")))
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.append(
        ir.Wrapper(
            "d_step",
            ir.Seq([ir.ExprStmt(ir.Remote(target.name, ir.Const(0), lab, True)), ir.Word("skip")]),
        )
    )
    return c


def _dstep_goto_out(m, rng):
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.append(ir.Labelled("fuzz2_out", ir.Word("skip")))
    s.stmts.insert(0, ir.Wrapper("d_step", ir.Seq([ir.Goto("fuzz2_out")])))
    return c


def _break_outside_loop(m, rng):
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.append(ir.Word("break"))
    return c


def _return_outside_inline(m, rng):
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.append(ir.Return(ir.Const(1)))
    return c


def _inline_arity(m, rng):
    if not m.inlines:
        return None
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    d = c.inlines[0]
    s.stmts.insert(0, ir.InlineCall(d.name, tuple(ir.Const(0) for _ in range(len(d.formals) + 2))))
    return c


def _inline_undefined(m, rng):
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.insert(0, ir.InlineCall("fuzz2_noinline", ()))
    return c


def _remote_bad_label(m, rng):
    if not m.procs:
        return None
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.append(ir.ExprStmt(ir.Remote(c.procs[0].name, ir.Const(0), "fuzz2_nolabel", True)))
    return c


def _mtype_unknown(m, rng):
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.insert(0, ir.Printm(ir.MtypeConst("fuzz2_nomtype")))
    return c


def _array_list_late(m, rng):
    if not m.procs:
        return None
    c = _clone(m)
    p = c.procs[0]
    p.body.stmts.append(ir.Decl(ir.Type("byte"), "fuzz2_la", 3, (1, 2, 3)))
    p.body.stmts.append(ir.Assign(ir.Var("fuzz2_la", ir.Const(0)), ir.Const(1)))
    return c


def _block_empty(m, rng):
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.insert(0, ir.Wrapper("block", ir.Seq([])))
    return c


def _typedef_in_proctype(m, rng):
    if not m.procs:
        return None
    c = _clone(m)
    c.procs[0].body.stmts.insert(0, ir.CCode("__FUZZ2_TYPEDEF__"))
    return c


def _else_with_io(m, rng):
    chans = [d.name for d in m.globals_ if d.typ.is_chan]
    if not chans:
        return None
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    ch = rng.choice(chans)
    s.stmts.insert(
        0,
        ir.Branch(
            False,
            [
                ir.Seq([ir.Recv(ir.Var(ch), (ir.Bare("_"),))]),
                ir.Seq([ir.Word("else"), ir.Word("skip")]),
            ],
        ),
    )
    return c


# Text-level injectors: applied to the RENDERED model, for faults that have no IR
# representation (a lexical fault is not a tree edit).  They are still one-fault-
# per-model and still attributed by id.
TEXT_INJECTORS: dict[str, tuple[str, str, Callable[[str, random.Random], str | None]]] = {
    "lex.unterminated_string": (
        "spinlex.c",
        "not terminated",
        lambda t, r: t.replace('printf("', 'printf("oops\n', 1) if 'printf("' in t else None,
    ),
    "lex.unterminated_comment": (
        "spinlex.c",
        "",
        lambda t, r: t + "\n/* dangling\n",
    ),
    "lex.bad_char": (
        "spinlex.c",
        "",
        lambda t, r: t.replace(";", "; $ ", 1) if ";" in t else None,
    ),
    "lex.nul_byte": ("spinlex.c", "", lambda t, r: t.replace("\n", "\n\x00", 1)),
    "syntax.delete_token": (
        "yacc",
        "syntax error",
        lambda t, r: _drop_random_token(t, r),
    ),
    "syntax.duplicate_token": (
        "yacc",
        "syntax error",
        lambda t, r: t.replace("=", "= =", 1) if "=" in t else None,
    ),
    "syntax.token_swap": (
        "yacc",
        "syntax error",
        lambda t, r: t.replace("proctype", "protype", 1) if "proctype" in t else None,
    ),
    "preproc.unbalanced_if": ("cpp", "", lambda t, r: "#if 1\n" + t),
    "preproc.missing_include": (
        "cpp",
        "",
        lambda t, r: '#include "fuzz2_absent_file.pml"\n' + t,
    ),
    "preproc.bad_macro": ("cpp", "", lambda t, r: "#define\n" + t),
    "depth.deep_nesting": (
        "parser recursion",
        "",
        lambda t, r: t.replace("{", "{" + "{" * 400, 1).replace("}", "}" + "}" * 400, 1),
    ),
    "size.huge_const": (
        "overflow",
        "",
        lambda t, r: t.replace("= 1", "= 999999999999999999999", 1) if "= 1" in t else None,
    ),
    "size.huge_array": (
        "overflow",
        "",
        lambda t, r: t.replace(";", "[100000];", 1) if ";" in t else None,
    ),
}


def _drop_random_token(t: str, r: random.Random) -> str | None:
    toks = t.split(" ")
    if len(toks) < 4:
        return None
    i = r.randrange(1, len(toks) - 1)
    del toks[i]
    return " ".join(toks)


IR_INJECTORS: list[Injector] = [
    Injector("undeclared.var", "spin.y:561", "undeclared variable", _undeclared_var),
    Injector("undeclared.chan", "spin.y:561", "undeclared variable", _undeclared_chan),
    Injector("undeclared.proc", "spin.y run", "", _undeclared_proc),
    Injector("redeclare.global", "symbol table", "redeclaration", _redeclare_global),
    Injector("redeclare.local", "symbol table", "redeclaration", _redeclare_local),
    Injector("label.duplicate", "W23", "", _label_duplicate),
    Injector("label.undefined_goto", "flow.c:688 get_lab", "", _undefined_goto),
    Injector("label.misplaced", "spin.y:374 nottop", "label preceding declaration", _label_misplaced),
    Injector("chan.arity_over", "spin.y margs", "", _chan_arity_over),
    Injector("chan.arity_under", "spin.y margs", "", _chan_arity_under),
    Injector("chan.arith", "spin.y:664", "arithmetic on chan", _chan_arith),
    Injector("chan.hidden", "pangen1.c:864 dohidden", "", _chan_hidden),
    Injector("proc.array_param", "pangen1.c:1170 put_pinit", "", _proc_array_param),
    Injector("active.too_many", "spin.y:172", "max nr of processes is 255", _active_too_many, "non_fatal"),
    Injector("active.nonconst", "spin.y:177", "undeclared variable", _active_nonconst),
    Injector("dstep.remote_ref", "filterbad", "remote reference in d_step", _dstep_remote),
    Injector("dstep.goto_out", "filterbad", "", _dstep_goto_out),
    Injector("break.outside_loop", "break_dest", "", _break_outside_loop),
    Injector("return.outside_inline", "return_statement", "", _return_outside_inline),
    Injector("inline.arity", "pickup_inline", "", _inline_arity),
    Injector("inline.undefined", "pickup_inline", "", _inline_undefined),
    Injector("remote.bad_label", "sched.c:1133 remotelab", "", _remote_bad_label),
    Injector("mtype.unknown", "mtype table", "", _mtype_unknown),
    Injector("array.list_init_late", "pangen2.c:3170", "array list initializer", _array_list_late, "non_fatal"),
    Injector("block.empty", "body_end_loc", "", _block_empty),
    Injector("else.with_io", "flow.c:433", "dubious use of 'else'", _else_with_io, "warning"),
    Injector("typedef.in_proctype", "spin.y:261", "", _typedef_in_proctype),
]

ALL_IDS = [i.id for i in IR_INJECTORS] + sorted(TEXT_INJECTORS)


@dataclasses.dataclass
class Mutant:
    injector: str
    site: str
    expect_substr: str
    text: str
    model: ir.Model | None
    outcome: str


def mutate(base_model: ir.Model, base_text: str, rng: random.Random) -> Mutant | None:
    """Apply EXACTLY ONE fault injector, chosen uniformly at random."""
    from .render import render

    if rng.random() < 0.65:
        inj = rng.choice(IR_INJECTORS)
        out = inj.apply(base_model, rng)
        if out is None:
            return None
        try:
            text = render(out)
        except Exception:  # pragma: no cover
            return None
        if inj.id == "typedef.in_proctype":
            text = text.replace("c_code { __FUZZ2_TYPEDEF__ }", "typedef FT { byte a }")
        return Mutant(inj.id, inj.site, inj.expect_substr, text, out, inj.outcome)

    tid = rng.choice(sorted(TEXT_INJECTORS))
    site, expect, fn = TEXT_INJECTORS[tid]
    text = fn(base_text, rng)
    if text is None or text == base_text:
        return None
    return Mutant(tid, site, expect, text, None, "fatal")
