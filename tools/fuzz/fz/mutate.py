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

THREE OUTCOMES (Sec 8.1), which the harness must keep distinct.  Each is decided by
two OBJECTIVE facts -- did the oracle write a complete pan.*, and what was its exit
status -- never by looking for a message, because `cpp` writes notes to stderr on
perfectly clean models and "something was printed" is therefore not evidence:

    fatal      no artifacts        (SPIN unlinks pan.* / pan.pre / _spin_nvr.tmp)
    non_fatal  artifacts, exit != 0
    warning    artifacts, exit 0

EVERY INJECTOR DECLARES BOTH AXES, and both are checked against what the oracle
actually did across a campaign:

    expect_substr   the oracle message it must provoke.  An injector that never
                    provokes it is reported BROKEN -- the check that would have
                    caught fuzz_v2's F4.
    outcome         which of the three above.  An injector that never produces it
                    is reported MISDECLARED.

`outcome` was declared on every injector from the start and read by NOTHING, so
three injectors sat in the list claiming to be `fatal` while the oracle exited 0
and wrote a full artifact set.  Wiring the field found all three by itself.

`expect_signal` exists for the one case a message cannot express: an injector whose
target is an oracle CRASH with no diagnostic at all.  Declaring 0 there would be
indistinguishable from "nobody has looked yet", which is the state F11d existed to
end -- every injector now declares one or the other.

BOTH checks ask "did it EVER", not "does it always", and the declared value is the
MAJORITY behaviour measured over the real generated corpus.  That is not laxness:
where a text-level fault lands decides whether pan.* was already on disk when SPIN
gave up, so the same injector is genuinely `fatal` on a three-line model and
`non_fatal` on a forty-line one.  "Never once produced it" is the defect worth
reporting, and it is what the check reports.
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
    # The signal the oracle must die from, for the injectors whose target IS a
    # crash and which therefore have no message to match.  0 = expects a message.
    expect_signal: int = 0


@dataclasses.dataclass(frozen=True)
class TextInjector:
    """Applied to the RENDERED model, for faults with no IR representation.

    Was a `dict[str, tuple[str, str, Callable]]`, which is why it carried no
    `outcome` at all: `mutate` hardcoded "fatal" for all thirteen, and three of
    them exit 0 with a full artifact set.  A tuple cannot grow a field; a record
    can.
    """

    id: str
    site: str
    expect_substr: str
    apply: Callable[[str, random.Random], str | None]
    outcome: str = "fatal"
    expect_signal: int = 0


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
    s.stmts.insert(0, ir.Assign(ir.Var("fuzz_missing"), ir.Const(1)))
    return c


def _undeclared_chan(m, rng):
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.insert(0, ir.Send(ir.Var("fuzz_noq"), (ir.Const(1),)))
    return c


def _undeclared_proc(m, rng):
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.insert(0, ir.ExprStmt(ir.Run("FuzzNoProc", ())))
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
    s.stmts.append(ir.Goto("fuzz_nowhere"))
    return c


def _label_misplaced(m, rng):
    for p in m.procs:
        if p.locals_:
            c = _clone(m)
            for q in c.procs:
                if q.name == p.name:
                    q.body.stmts.insert(
                        0, ir.Labelled("fuzz_lbl", ir.Decl(ir.Type("byte"), "fuzz_ld"))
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
    p.params = p.params + (ir.Param(ir.Type("byte"), "fuzz_ap[2]"),)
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
    c.procs[0].active = "fuzz_nonconst"
    c.procs[0].params = ()
    return c


def _dstep_remote(m, rng):
    if not m.procs:
        return None
    c = _clone(m)
    target = c.procs[0]
    if not target.body.stmts:
        return None
    lab = "fuzz_rl"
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
    s.stmts.append(ir.Labelled("fuzz_out", ir.Word("skip")))
    s.stmts.insert(0, ir.Wrapper("d_step", ir.Seq([ir.Goto("fuzz_out")])))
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
    s.stmts.insert(0, ir.InlineCall("fuzz_noinline", ()))
    return c


def _remote_bad_label(m, rng):
    if not m.procs:
        return None
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.append(ir.ExprStmt(ir.Remote(c.procs[0].name, ir.Const(0), "fuzz_nolabel", True)))
    return c


def _mtype_unknown(m, rng):
    c = _clone(m)
    s = _first_seq(c)
    if s is None:
        return None
    s.stmts.insert(0, ir.Printm(ir.MtypeConst("fuzz_nomtype")))
    return c


def _array_list_late(m, rng):
    if not m.procs:
        return None
    c = _clone(m)
    p = c.procs[0]
    p.body.stmts.append(ir.Decl(ir.Type("byte"), "fuzz_la", 3, (1, 2, 3)))
    p.body.stmts.append(ir.Assign(ir.Var("fuzz_la", ir.Const(0)), ir.Const(1)))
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
    c.procs[0].body.stmts.insert(0, ir.CCode("__FUZZ_TYPEDEF__"))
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
#
# Every `expect_substr` and `outcome` below was MEASURED against the frozen oracle
# over 6 models each, not guessed; the three `warning`s are the ones that used to
# claim `fatal`.
TEXT_INJECTORS: list[TextInjector] = [
    TextInjector(
        "lex.unterminated_string",
        "spinlex.c:1550",
        "string not terminated",
        lambda t, r: t.replace('printf("', 'printf("oops\n', 1) if 'printf("' in t else None,
    ),
    TextInjector(
        "lex.unterminated_comment",
        "cpp (main.c preprocess)",
        "preprocessing failed",
        lambda t, r: t + "\n/* dangling\n",
    ),
    TextInjector(
        # NOT a rejected character: `$` OPENS a $...$ ltl-definition string in C's
        # lexer (spinlex.c:1554-1558), so a lone one runs to EOF and fatals there.
        # 6/6 models, the same message every time.
        "lex.bad_char",
        "spinlex.c:1554-1558",
        "ltl definition not terminated",
        lambda t, r: t.replace(";", "; $ ", 1) if ";" in t else None,
    ),
    TextInjector(
        # cpp swallows the NUL with a warning and SPIN never sees it: exit 0, full
        # artifact set.  Declared `fatal` for as long as nothing checked `outcome`.
        "lex.nul_byte",
        "cpp",
        "null character",
        lambda t, r: t.replace("\n", "\n\x00", 1),
        outcome="warning",
    ),
    TextInjector("syntax.delete_token", "yacc", "syntax error", lambda t, r: _drop_random_token(t, r)),
    TextInjector(
        "syntax.duplicate_token",
        "yacc",
        "syntax error",
        lambda t, r: t.replace("=", "= =", 1) if "=" in t else None,
    ),
    TextInjector(
        "syntax.token_swap",
        "yacc",
        "syntax error",
        lambda t, r: t.replace("proctype", "protype", 1) if "proctype" in t else None,
    ),
    TextInjector("preproc.unbalanced_if", "cpp", "preprocessing failed", lambda t, r: "#if 1\n" + t),
    TextInjector(
        "preproc.missing_include",
        "cpp",
        "preprocessing failed",
        lambda t, r: '#include "fuzz_absent_file.pml"\n' + t,
    ),
    TextInjector("preproc.bad_macro", "cpp", "preprocessing failed", lambda t, r: "#define\n" + t),
    TextInjector(
        # 4/6 syntax error; the other 2 reach the same spinlex.c:1714 SIGABRT as
        # typedef.in_proctype.  Declared on the majority behaviour.
        "depth.deep_nesting",
        "parser recursion",
        "syntax error",
        lambda t, r: t.replace("{", "{" + "{" * 400, 1).replace("}", "}" + "}" * 400, 1),
    ),
    TextInjector(
        # C reads it, complains about the range, and carries on: exit 0, artifacts.
        "size.huge_const",
        "spinlex.c:1584",
        "value out of range",
        lambda t, r: t.replace("= 1", "= 999999999999999999999", 1) if "= 1" in t else None,
        outcome="warning",
    ),
    TextInjector(
        # 4/6 syntax error; the other 2 land on a declaration and produce a legal
        # (huge) array, exit 0.  NEVER fatal: the error lands late enough in a
        # generated model that pan.* is already on disk, so it is non_fatal 4/6 and
        # warning 2/6.  (On a three-line model the same fault IS fatal -- which is
        # why the outcome is declared from measurement over the real corpus and not
        # from a hand-written minimal case.)
        "size.huge_array",
        "overflow",
        "syntax error",
        lambda t, r: t.replace(";", "[100000];", 1) if ";" in t else None,
        outcome="non_fatal",
    ),
]


def _drop_random_token(t: str, r: random.Random) -> str | None:
    toks = t.split(" ")
    if len(toks) < 4:
        return None
    i = r.randrange(1, len(toks) - 1)
    del toks[i]
    return " ".join(toks)


# `chan.arity_under` USED TO BE HERE and was deleted, not declared.  It truncated a
# send's argument list, and C accepts that at generation time: too FEW parameters is
# a RUNTIME check compiled into the verifier (`pangen1.c:1531` emits
# `uerror("too few parameters in send stmnt")`), while only too MANY is a
# generation-time `fatal` (`pangen2.c:2649`).  Measured: 6/6 models exit 0 with a
# complete pan.*, and minimally `chan q = [2] of {byte,byte}; active proctype P(){q!1}`
# does too.  So it injected no fault, and every draw of it reported invalid-lane
# coverage for a run over a VALID model.  The shape is worth generating; it is not a
# fault, and it does not belong in a list of faults.
IR_INJECTORS: list[Injector] = [
    Injector("undeclared.var", "spin.y:561", "undeclared variable", _undeclared_var),
    Injector("undeclared.chan", "spin.y:561", "undeclared variable", _undeclared_chan),
    Injector("undeclared.proc", "spin.y run", "not found", _undeclared_proc),
    Injector("redeclare.global", "symbol table", "redeclaration", _redeclare_global),
    Injector("redeclare.local", "symbol table", "redeclaration", _redeclare_local),
    # Measured non_fatal 6/6: C reports the redeclaration, exits 1, and STILL writes
    # a complete pan.*.  It claimed `fatal` for as long as nothing read the field.
    Injector("label.duplicate", "W23", "redeclared", _label_duplicate, "non_fatal"),
    Injector("label.undefined_goto", "flow.c:688 get_lab", "undefined label", _undefined_goto),
    Injector("label.misplaced", "spin.y:374 nottop", "label preceding declaration", _label_misplaced),
    Injector("chan.arity_over", "pangen2.c:2649", "too many pars in send", _chan_arity_over),
    Injector("chan.arith", "spin.y:664", "arithmetic on chan", _chan_arith),
    Injector("chan.hidden", "pangen1.c:864 dohidden", "cannot hide channels", _chan_hidden),
    Injector("proc.array_param", "pangen1.c:1170 put_pinit", "array in parameter list", _proc_array_param),
    Injector("active.too_many", "spin.y:172", "max nr of processes is 255", _active_too_many, "non_fatal"),
    Injector("active.nonconst", "spin.y:177", "undeclared variable", _active_nonconst),
    Injector("dstep.remote_ref", "filterbad", "remote reference in d_step", _dstep_remote),
    Injector("dstep.goto_out", "filterbad", "jump into d_step sequence", _dstep_goto_out),
    Injector("break.outside_loop", "break_dest", "misplaced break statement", _break_outside_loop),
    # The oracle SEGFAULTS -- no message at all, no artifacts, core dumped.  Second
    # oracle crash in the corpus after typedef.in_proctype's SIGABRT, and unlike that
    # one it says nothing on the way down, so the expectation has to be the signal.
    # Minimal: `byte g; active proctype P(){ g = 1; return 1 }`.  The port prints
    # `spin: return statement outside inline`.  ROADMAP "Explicitly DO NOT DO" #9.
    Injector("return.outside_inline", "spin.y return_statement", "", _return_outside_inline,
             expect_signal=11),
    Injector("inline.arity", "pickup_inline", "wrong nr of params on call of", _inline_arity),
    # C has no dedicated diagnostic for an unknown inline name -- it is simply a
    # parse failure -- so "syntax error" IS the faithful expectation here.
    Injector("inline.undefined", "pickup_inline", "syntax error", _inline_undefined),
    Injector("remote.bad_label", "sched.c:1133 remotelab", "unknown label", _remote_bad_label),
    # Likewise: C resolves an unknown mtype constant through the symbol table, so it
    # surfaces as an undeclared variable rather than an mtype-specific message.
    Injector("mtype.unknown", "mtype table", "undeclared variable", _mtype_unknown),
    Injector("array.list_init_late", "pangen2.c:3170", "array list initializer", _array_list_late, "non_fatal"),
    Injector("block.empty", "body_end_loc", "syntax error", _block_empty),
    Injector("else.with_io", "flow.c:433", "dubious use of 'else'", _else_with_io, "warning"),
    # Aborts C at spinlex.c:1714 (`scope_level > 0`).  It DOES print the assertion on
    # the way down, so a substring is checkable and is preferred to the signal.
    Injector("typedef.in_proctype", "spin.y:261", "Assertion `scope_level > 0' failed",
             _typedef_in_proctype),
]

ALL_INJECTORS: list[Injector | TextInjector] = [*IR_INJECTORS, *TEXT_INJECTORS]
ALL_IDS = [i.id for i in ALL_INJECTORS]

_BY_ID = {i.id: i for i in ALL_INJECTORS}


def expectation(injector_id: str) -> tuple[str, int, str]:
    """`(expect_substr, expect_signal, outcome)` for an injector id.

    One lookup for both tables.  campaign.py open-coded it as a scan of
    IR_INJECTORS falling back to `TEXT_INJECTORS.get(id, ("", "", None))[1]`, so a
    typo'd id silently produced "expects nothing" -- which the BROKEN check reads as
    "satisfied".  An unknown id now raises.
    """
    i = _BY_ID[injector_id]
    return i.expect_substr, i.expect_signal, i.outcome


# EVERY injector declares an expectation -- a message or a signal.  Enforced here
# rather than reported in a footer, because an injector that declares neither
# AUTO-PASSES the BROKEN check: it is indistinguishable from one that works, which
# is the state F11d existed to end.  25 of 40 were in it.
_UNDECLARED = [i.id for i in ALL_INJECTORS if not i.expect_substr and not i.expect_signal]
if _UNDECLARED:  # pragma: no cover - import-time contract
    raise AssertionError(
        "fault injectors with no declared expectation (they would auto-pass the "
        f"BROKEN check): {', '.join(_UNDECLARED)}"
    )


def observed_outcome(wrote_artifacts: bool, exit_code: int | None) -> str:
    """Which of the three outcomes the oracle actually produced.

    Deliberately blind to whether anything was PRINTED: `cpp` writes notes to stderr
    on clean models, so "it said something" cannot separate `warning` from a plain
    accept.  Whether the declared message appeared is the other axis, and it has its
    own check.
    """
    if not wrote_artifacts:
        return "fatal"
    return "non_fatal" if exit_code != 0 else "warning"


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
            text = text.replace("c_code { __FUZZ_TYPEDEF__ }", "typedef FT { byte a }")
        return Mutant(inj.id, inj.site, inj.expect_substr, text, out, inj.outcome)

    ti = rng.choice(TEXT_INJECTORS)
    text = ti.apply(base_text, rng)
    if text is None or text == base_text:
        return None
    # `ti.outcome`, not the literal "fatal" this used to pass: three of the thirteen
    # exit 0 with a full artifact set, and hardcoding the outcome here is precisely
    # how that went unnoticed.
    return Mutant(ti.id, ti.site, ti.expect_substr, text, None, ti.outcome)
