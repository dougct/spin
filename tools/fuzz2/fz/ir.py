"""The typed Promela IR (FUZZ-V2-PLAN Sec 5.2).

Why an IR and not string templates (Sec 5.1, condensed):

 1. Shrinking is impossible without it.  Delta-debugging Promela *text* breaks
    ';'/'->' separator rules, orphans `goto` targets and removes declarations later
    statements reference.  Over the IR, "delete statement i", "replace subtree with
    skip", "unwrap this atomic" are validity-preserving by construction (shrink.py).
 2. Validity is an invariant, not a hope: `Send` cannot be constructed with args
    that do not match the channel signature, `Break` cannot be constructed outside
    a loop (build.py threads a `Scope`).  fuzz_v2 bolted validity on afterwards with
    a regex that silently never fired.
 3. Exact feature accounting: coverage is a fold over the tree (`feats()`), not a
    regex scan of the text.
 4. Free metamorphic pairs: one IR, several renderers (render.py).

Every node carries the feature ids it realises, so `coverage` and `steered` counts
are derived from the same structure the generator built.
"""

from __future__ import annotations

import dataclasses
from typing import Iterable

# --------------------------------------------------------------------------
# Types
# --------------------------------------------------------------------------

SCALARS = ("bit", "bool", "byte", "short", "int", "pid", "mtype", "unsigned")


@dataclasses.dataclass(frozen=True)
class Type:
    base: str  # one of SCALARS, "chan", or a typedef name
    bits: int | None = None  # `unsigned x : N`
    subtype: str | None = None  # `mtype:Colour`
    carries: tuple[str, ...] = ()  # chan payload basetypes

    @property
    def is_chan(self) -> bool:
        return self.base == "chan"

    @property
    def is_struct(self) -> bool:
        return self.base not in SCALARS and self.base != "chan"

    def feats(self) -> set[str]:
        # A typedef contributes `type.struct`, NOT `type.<its name>`: a per-model
        # synthetic id can never recur, so it would make the coverage ratchet fire
        # on every run.
        f = {f"type.{self.base}" if self.base in SCALARS or self.base == "chan" else "type.struct"}
        if self.bits is not None:
            f.add("type.unsigned_bits")
        if self.subtype:
            f.add("decl.mtype_named")
        if self.is_chan:
            f.add("type.chan")
            if "chan" in self.carries:
                f.add("type.chan_of_chan")
            if any(c not in SCALARS and c != "chan" for c in self.carries):
                f.add("type.chan_of_struct")
        return f


# --------------------------------------------------------------------------
# Expressions
# --------------------------------------------------------------------------


class Node:
    """Base for everything; `feats` is the coverage contribution of this node only."""

    kind: str = "?"

    def feats(self) -> set[str]:  # pragma: no cover - overridden
        return set()

    def children(self) -> Iterable["Node"]:
        return ()


@dataclasses.dataclass
class Const(Node):
    val: int
    kind: str = "const"

    def feats(self):
        return {"expr.const"} | ({"expr.negative_const"} if self.val < 0 else set())


@dataclasses.dataclass
class MtypeConst(Node):
    name: str
    kind: str = "mtypeconst"

    def feats(self):
        return {"expr.mtype_const"}


@dataclasses.dataclass
class CharLit(Node):
    ch: str
    kind: str = "charlit"

    def feats(self):
        return {"expr.char_literal"}


@dataclasses.dataclass
class Bare(Node):
    """`true` / `false` / `skip` / `_` / `_pid` / `_nr_pr` / `_last` / `_priority`."""

    word: str
    kind: str = "bare"

    def feats(self):
        return {f"expr.{self.word.strip('_') or 'underscore'}"}


@dataclasses.dataclass
class Var(Node):
    """A variable reference: name, optional index, optional field path."""

    name: str
    index: Node | None = None
    fields: tuple[str, ...] = ()
    kind: str = "var"

    def feats(self):
        f = {"expr.var"}
        if self.index is not None:
            f.add("expr.array_index")
        if self.fields:
            f.add("expr.struct_field")
        return f

    def children(self):
        return (self.index,) if self.index is not None else ()


@dataclasses.dataclass
class Bin(Node):
    op: str
    lhs: Node
    rhs: Node
    kind: str = "bin"

    def feats(self):
        return {f"op.{self.op}"}

    def children(self):
        return (self.lhs, self.rhs)


@dataclasses.dataclass
class Un(Node):
    op: str  # "-" | "!" | "~"
    e: Node
    kind: str = "un"

    def feats(self):
        return {f"op.unary{self.op}"}

    def children(self):
        return (self.e,)


@dataclasses.dataclass
class Ternary(Node):
    c: Node
    a: Node
    b: Node
    kind: str = "ternary"

    def feats(self):
        return {"expr.ternary"}

    def children(self):
        return (self.c, self.a, self.b)


@dataclasses.dataclass
class Run(Node):
    proc: str
    args: tuple[Node, ...] = ()
    priority: int | None = None
    kind: str = "run"

    def feats(self):
        return {"expr.run"} | ({"expr.run_priority"} if self.priority else set())

    def children(self):
        return self.args


@dataclasses.dataclass
class Call1(Node):
    """One-argument builtins: len/enabled/pc_value/get_priority + the four probes."""

    fn: str
    e: Node
    kind: str = "call1"

    def feats(self):
        return {f"expr.{self.fn}"}

    def children(self):
        return (self.e,)


@dataclasses.dataclass
class Remote(Node):
    proc: str
    index: Node | None
    target: str
    is_label: bool
    kind: str = "remote"

    def feats(self):
        base = "expr.remote_label" if self.is_label else "expr.remote_var"
        return {base} | ({"expr.remote_indexed"} if self.index is not None else set())

    def children(self):
        return (self.index,) if self.index is not None else ()


@dataclasses.dataclass
class CExpr(Node):
    text: str
    kind: str = "cexpr"

    def feats(self):
        return {"expr.c_expr"}


@dataclasses.dataclass
class Eval(Node):
    e: Node
    kind: str = "eval"

    def feats(self):
        return {"rarg.eval"}

    def children(self):
        return (self.e,)


# --------------------------------------------------------------------------
# Statements
# --------------------------------------------------------------------------


@dataclasses.dataclass
class Assign(Node):
    lhs: Var
    rhs: Node
    kind: str = "assign"

    def feats(self):
        return {"stmt.assign"}

    def children(self):
        return (self.lhs, self.rhs)


@dataclasses.dataclass
class IncrDecr(Node):
    var: Var
    up: bool
    kind: str = "incrdecr"

    def feats(self):
        return {"stmt.incr" if self.up else "stmt.decr"}

    def children(self):
        return (self.var,)


@dataclasses.dataclass
class Send(Node):
    ch: Var
    args: tuple[Node, ...]
    sorted_: bool = False
    paren_form: bool = False  # `q!a(b)` (margs: expr l_par arg r_par)
    kind: str = "send"

    def feats(self):
        f = {"stmt.sorted_send" if self.sorted_ else "stmt.send"}
        if self.paren_form:
            f.add("stmt.margs_paren")
        return f

    def children(self):
        return (self.ch,) + self.args


RECV_KINDS = ("normal", "random", "poll", "rpoll", "sidefree", "rsidefree")


@dataclasses.dataclass
class Recv(Node):
    ch: Var
    args: tuple[Node, ...]
    rkind: str = "normal"
    paren_form: bool = False  # `q?(a,b)`
    kind: str = "recv"

    def feats(self):
        f = {f"stmt.recv_{self.rkind}"}
        if self.paren_form:
            f.add("stmt.rargs_paren")
        return f

    def children(self):
        return (self.ch,) + self.args


@dataclasses.dataclass
class Print(Node):
    fmt: str
    args: tuple[Node, ...] = ()
    kind: str = "print"

    def feats(self):
        f = {"stmt.printf"}
        for c in ("%c", "%x", "%o", "%u", "%e", "%d", "%%"):
            if c in self.fmt:
                f.add(f"printf.{c[1]}")
        if "\\t" in self.fmt or "\\\"" in self.fmt or "\\\\" in self.fmt:
            f.add("printf.escape")
        return f

    def children(self):
        return self.args


@dataclasses.dataclass
class Printm(Node):
    arg: Node
    kind: str = "printm"

    def feats(self):
        return {"stmt.printm_const" if isinstance(self.arg, MtypeConst) else "stmt.printm"}

    def children(self):
        return (self.arg,)


@dataclasses.dataclass
class Assert(Node):
    e: Node
    kind: str = "assert"

    def feats(self):
        return {"stmt.assert"}

    def children(self):
        return (self.e,)


@dataclasses.dataclass
class ExprStmt(Node):
    e: Node
    kind: str = "exprstmt"

    def feats(self):
        return {"stmt.expr_guard"}

    def children(self):
        return (self.e,)


@dataclasses.dataclass
class Word(Node):
    """`skip` / `else` / `break` as a statement."""

    word: str
    kind: str = "word"

    def feats(self):
        return {f"stmt.{self.word}"}


@dataclasses.dataclass
class Goto(Node):
    label: str
    kind: str = "goto"

    def feats(self):
        return {"stmt.goto"}


@dataclasses.dataclass
class Labelled(Node):
    label: str
    stmt: Node | None  # None => bare `L:` (implicit skip)
    kind: str = "labelled"

    def feats(self):
        f = {"stmt.label_bare" if self.stmt is None else "stmt.label"}
        for pfx in ("accept", "end", "progress"):
            if self.label.startswith(pfx):
                f.add(f"label.{pfx}")
        return f

    def children(self):
        return (self.stmt,) if self.stmt is not None else ()


@dataclasses.dataclass
class Seq(Node):
    stmts: list[Node]
    kind: str = "seq"

    def feats(self):
        return set()

    def children(self):
        return tuple(self.stmts)


@dataclasses.dataclass
class Branch(Node):
    """`if`/`do`; `opts` is a list of Seq, each rendered after `::`."""

    is_do: bool
    opts: list[Seq]
    kind: str = "branch"

    def feats(self):
        return {"stmt.do" if self.is_do else "stmt.if"}

    def children(self):
        return tuple(self.opts)


@dataclasses.dataclass
class Wrapper(Node):
    """`atomic {}` / `d_step {}` / bare `{}`."""

    wkind: str  # "atomic" | "d_step" | "block"
    body: Seq
    kind: str = "wrapper"

    def feats(self):
        return {f"stmt.{self.wkind}"}

    def children(self):
        return (self.body,)


@dataclasses.dataclass
class Unless(Node):
    normal: Node
    escape: Node
    kind: str = "unless"

    def feats(self):
        return {"stmt.unless"}

    def children(self):
        return (self.normal, self.escape)


@dataclasses.dataclass
class ForRange(Node):
    var: str
    lo: Node
    hi: Node
    body: Seq
    lead_semi: bool = False  # for_post with a leading ';'
    kind: str = "forrange"

    def feats(self):
        return {"stmt.for_range"} | ({"stmt.for_post_semi"} if self.lead_semi else set())

    def children(self):
        return (self.lo, self.hi, self.body)


@dataclasses.dataclass
class ForIn(Node):
    var: str
    arr: str
    body: Seq
    kind: str = "forin"

    def feats(self):
        return {"stmt.for_in"}

    def children(self):
        return (self.body,)


@dataclasses.dataclass
class Select(Node):
    var: str
    lo: Node
    hi: Node
    kind: str = "select"

    def feats(self):
        return {"stmt.select"}

    def children(self):
        return (self.lo, self.hi)


@dataclasses.dataclass
class InlineCall(Node):
    name: str
    actuals: tuple[Node, ...]
    lhs: Var | None = None
    kind: str = "inlinecall"

    def feats(self):
        return {"stmt.inline_rvalue" if self.lhs else "stmt.inline_call"}

    def children(self):
        return self.actuals


@dataclasses.dataclass
class Return(Node):
    e: Node
    kind: str = "return"

    def feats(self):
        return {"stmt.return"}

    def children(self):
        return (self.e,)


@dataclasses.dataclass
class CCode(Node):
    text: str
    kind: str = "ccode"

    def feats(self):
        return {"stmt.c_code"}


@dataclasses.dataclass
class SetPriority(Node):
    a: Node
    b: Node
    kind: str = "setpriority"

    def feats(self):
        return {"stmt.set_priority"}

    def children(self):
        return (self.a, self.b)


@dataclasses.dataclass
class XU(Node):
    which: str  # "xr" | "xs"
    chans: tuple[str, ...]
    kind: str = "xu"

    def feats(self):
        return {f"decl.{self.which}"}


# --------------------------------------------------------------------------
# Declarations and top-level units
# --------------------------------------------------------------------------


@dataclasses.dataclass
class ChanInit(Node):
    size: int
    carries: tuple[str, ...]
    kind: str = "chaninit"

    def feats(self):
        return {"decl.chan_rendezvous" if self.size == 0 else "decl.chan_buffered"}


@dataclasses.dataclass
class Decl(Node):
    typ: Type
    name: str
    nel: int | str | None = None  # int, or the name of a const var
    init: Node | tuple[int, ...] | ChanInit | None = None
    vis: str | None = None  # "hidden" | "show" | "local"
    kind: str = "decl"

    def feats(self):
        f = set(self.typ.feats()) | {"decl.var"}
        if self.vis:
            f.add(f"decl.{self.vis}")
        if isinstance(self.nel, int):
            f.add("decl.array")
        elif isinstance(self.nel, str):
            f.add("decl.array_name_bound")
        if isinstance(self.init, tuple):
            f.add("decl.array_list_init")
        elif isinstance(self.init, ChanInit):
            f |= self.init.feats()
        elif self.init is not None:
            f.add("decl.scalar_init")
        return f


@dataclasses.dataclass
class MtypeList(Node):
    names: tuple[str, ...]
    subtype: str | None = None
    trailing_comma: bool = False
    kind: str = "mtypelist"

    def feats(self):
        f = {"decl.mtype_named" if self.subtype else "decl.mtype"}
        if self.trailing_comma:
            f.add("decl.mtype_trailing_comma")
        return f


@dataclasses.dataclass
class Typedef(Node):
    name: str
    fields: tuple[Decl, ...]
    kind: str = "typedef"

    def feats(self):
        return {"decl.typedef"}

    def children(self):
        return self.fields


@dataclasses.dataclass
class Param(Node):
    typ: Type
    name: str
    kind: str = "param"

    def feats(self):
        return {"proc.param"}


@dataclasses.dataclass
class InlineDef(Node):
    name: str
    formals: tuple[str, ...]
    body: Seq
    kind: str = "inlinedef"

    def feats(self):
        return {"unit.inline"}

    def children(self):
        return (self.body,)


@dataclasses.dataclass
class Proc(Node):
    name: str
    body: Seq
    deterministic: bool = False  # D_proctype
    active: int | str | None = None
    params: tuple[Param, ...] = ()
    priority: int | None = None
    provided: Node | None = None
    locals_: tuple[Decl, ...] = ()
    kind: str = "proc"

    def feats(self):
        f = {"unit.d_proctype" if self.deterministic else "unit.proctype"}
        if self.active is not None:
            f.add("unit.active" if isinstance(self.active, int) else "unit.active_name")
        if self.priority:
            f.add("proc.priority")
        if self.provided is not None:
            f.add("proc.provided")
        return f

    def children(self):
        return self.locals_ + self.params + (self.body,)


@dataclasses.dataclass
class Init(Node):
    body: Seq
    priority: int | None = None
    locals_: tuple[Decl, ...] = ()
    kind: str = "init"

    def feats(self):
        return {"unit.init"} | ({"unit.init_priority"} if self.priority else set())

    def children(self):
        return self.locals_ + (self.body,)


@dataclasses.dataclass
class Claim(Node):
    ckind: str  # "ltl" | "never" | "trace" | "notrace"
    name: str | None
    formula: str | None = None  # ltl
    body: Seq | None = None  # never/trace/notrace
    kind: str = "claim"

    def feats(self):
        f = {f"unit.{self.ckind}"}
        if self.ckind == "ltl" and self.formula and " W " in self.formula:
            f.add("ltl.weak_until")
        if self.name is None:
            f.add(f"unit.{self.ckind}_unnamed")
        return f

    def children(self):
        return (self.body,) if self.body is not None else ()


@dataclasses.dataclass
class Cpp(Node):
    """A preprocessor directive block emitted verbatim at the top of the model."""

    lines: tuple[str, ...]
    tag: str
    kind: str = "cpp"

    def feats(self):
        return {f"cpp.{self.tag}"}


@dataclasses.dataclass
class CUnit(Node):
    """Top-level c_code / c_decl / c_state / c_track."""

    text: str
    tag: str
    kind: str = "cunit"

    def feats(self):
        return {f"unit.{self.tag}"}


@dataclasses.dataclass
class Model(Node):
    cpp: list[Cpp] = dataclasses.field(default_factory=list)
    mtypes: list[MtypeList] = dataclasses.field(default_factory=list)
    typedefs: list[Typedef] = dataclasses.field(default_factory=list)
    cunits: list[CUnit] = dataclasses.field(default_factory=list)
    globals_: list[Decl] = dataclasses.field(default_factory=list)
    inlines: list[InlineDef] = dataclasses.field(default_factory=list)
    procs: list[Proc] = dataclasses.field(default_factory=list)
    init: Init | None = None
    claims: list[Claim] = dataclasses.field(default_factory=list)
    kind: str = "model"

    def children(self):
        out: list[Node] = []
        out += self.cpp + self.mtypes + self.typedefs + self.cunits
        out += self.globals_ + self.inlines + self.procs
        if self.init is not None:
            out.append(self.init)
        out += self.claims
        return tuple(out)


# --------------------------------------------------------------------------
# Folds
# --------------------------------------------------------------------------


def walk(n: Node, depth: int = 0):
    yield n, depth
    for c in n.children():
        if c is None:
            continue
        yield from walk(c, depth + 1)


def features(n: Node) -> set[str]:
    out: set[str] = set()
    for node, _ in walk(n):
        out |= node.feats()
    return out


def shape_hash(n: Node) -> str:
    """Hash the multiset of (node kind, feature id, depth bucket) -- NOT the text.

    Sec 4.3(b): text hashing counts two models with different identifiers as
    distinct; this counts them as the same *shape*, which is what "distinct shapes /
    total models" needs to mean for the saturation signal to be honest.
    """
    import hashlib

    items: list[str] = []
    for node, depth in walk(n):
        bucket = min(depth, 6)
        for f in sorted(node.feats()) or ["-"]:
            items.append(f"{node.kind}:{f}:{bucket}")
    items.sort()
    return hashlib.sha256("|".join(items).encode()).hexdigest()[:16]
