"""The generator: swarm config -> typed IR, VALIDITY BY CONSTRUCTION.

FUZZ-V2-PLAN Sec 5.4.  Three layers, in order:

 1. **Construction invariants** (this file).  A `Scope` is threaded through
    generation and every constructor consults it:
      * `Send` is only built with args matching the channel's declared signature;
      * `Break` is only built when `loop_depth > 0`;
      * a `Goto` only ever names a label that this body WILL emit (labels are
        planned before statements are generated);
      * a `Remote` only names a proctype that exists AND has that label;
      * inside a `d_step` the builder will not emit `goto` / remote refs /
        rendezvous i/o / `unless` (SPIN's `filterbad` family);
      * inside a `never` claim the builder emits side-effect-free guards only.
    fuzz_v2 tried to bolt validity on afterwards with a regex, and the regex
    silently never fired (F4).
 2. A generator self-test (`selftest.py --generator`): 2 000 models, oracle
    acceptance must be >= 99.5 %; rejects are written out with their case id.
 3. A per-case classification that never conflates the two: a model the oracle
    rejects but the generator declared valid is a `GENERATOR_BUG`, counted in its
    own bucket, and does NOT fail the run unless the rate exceeds a threshold.

Determinism (Sec 4.4): the model text is a pure function of
`(GENERATOR_VERSION, lane, seed, index)`.  No wall clock, no PID, no environment
reads anywhere below this line.
"""

from __future__ import annotations

import dataclasses
import random

from . import GENERATOR_VERSION, ir
from .catalog import SIZE_BUDGET, Catalog, ScopeSteer, SwarmConfig, draw_swarm
from .render import render

_CATALOG: Catalog | None = None


def catalog() -> Catalog:
    global _CATALOG
    if _CATALOG is None:
        _CATALOG = Catalog()
    return _CATALOG


SCALAR_TYPES = ("bit", "bool", "byte", "short", "int", "pid", "mtype", "unsigned")
NUMERIC = ("bit", "bool", "byte", "short", "int", "pid", "unsigned")

ARITH_OPS = ("+", "-", "*", "/", "%")
BIT_OPS = ("&", "^", "|", "<<", ">>")
CMP_OPS = (">", "<", ">=", "<=", "==", "!=")
BOOL_OPS = ("&&", "||")


@dataclasses.dataclass
class VarInfo:
    name: str
    typ: ir.Type
    nel: int | None = None
    is_local: bool = False
    write_only: bool = False


@dataclasses.dataclass
class ProcInfo:
    name: str
    labels: tuple[str, ...]
    params: tuple[ir.Param, ...]
    active: bool
    deterministic: bool = False


class Scope:
    """Name -> type, plus the context flags that decide what is constructible."""

    def __init__(self):
        self.vars: dict[str, VarInfo] = {}
        self.chans: dict[str, tuple[str, ...]] = {}  # name -> payload basetypes
        self.arrays: dict[str, int] = {}
        self.structs: dict[str, tuple[ir.Decl, ...]] = {}
        self.mtype_names: list[str] = []
        self.procs: dict[str, ProcInfo] = {}
        self.inlines: dict[str, int] = {}  # name -> arity
        self.labels: list[str] = []
        self.loop_depth = 0
        self.in_for = False
        self.in_dstep = False
        self.in_atomic = False
        self.in_never = False
        self.in_inline = False
        self.has_xu = False
        self.const_vars: list[str] = []

    def snapshot_locals(self) -> tuple:
        # chans/arrays/_size are part of the name environment too: a chan-typed
        # PARAMETER of one proctype must not stay visible to the next one, or the
        # generator emits `undeclared variable: a0`.
        return (dict(self.vars), dict(self.chans), dict(self.arrays), dict(self._size))

    def restore(self, snap: tuple) -> None:
        self.vars, self.chans, self.arrays, self._size = (dict(x) for x in snap)

    def readable(self, want_numeric: bool = True) -> list[VarInfo]:
        out = []
        for v in self.vars.values():
            if v.write_only or v.typ.is_chan or v.typ.is_struct:
                continue
            if want_numeric and v.typ.base not in NUMERIC and v.typ.base != "mtype":
                continue
            out.append(v)
        return out

    def assignable(self) -> list[VarInfo]:
        return [
            v for v in self.vars.values() if not v.typ.is_chan and not v.typ.is_struct
        ]

    def buffered_chans(self) -> list[str]:
        return [n for n, _ in self.chans.items() if self._size.get(n, 1) > 0]

    _size: dict[str, int]



LOOPISH = (ir.ForRange, ir.ForIn, ir.Select)


def _is_loop(n: ir.Node) -> bool:
    """Does control leave `n` via a loop exit (a `break`/back-edge target)?

    This has to see THROUGH wrappers: `atomic { ...; for (...) {...} }` ends in a
    loop just as much as a bare `for` does, so the statement after the atomic is
    still the loop's escape target.
    """
    if isinstance(n, ir.Branch) and n.is_do:
        return True
    if isinstance(n, LOOPISH):
        return True
    if isinstance(n, ir.Labelled) and n.stmt is not None:
        return _is_loop(n.stmt)
    if isinstance(n, ir.Wrapper) and n.body.stmts:
        return _is_loop(n.body.stmts[-1])
    if isinstance(n, ir.Unless):
        return _is_loop(n.normal) or _is_loop(n.escape)
    if isinstance(n, ir.Branch):
        # An `if` whose ANY option ends in a loop leaves that loop's escape target
        # as the statement after `fi`.
        return any(o.stmts and _is_loop(o.stmts[-1]) for o in n.opts)
    return False


def _is_dstep(n: ir.Node) -> bool:
    if isinstance(n, ir.Wrapper) and n.wkind == "d_step":
        return True
    if isinstance(n, ir.Labelled) and n.stmt is not None:
        return _is_dstep(n.stmt)
    return False


def separate_loop_then_dstep(stmts: list) -> list:
    """A loop's `break` targets the statement AFTER `od`.

    If that statement is a `d_step`, the break jumps into the atomic sequence and
    SPIN rejects the model with "jump into d_step sequence".  Insert a `skip` so the
    break has a target of its own.  (`for`/`select` expand to loops too.)
    """
    out: list = []
    for st in stmts:
        if out and _is_loop(out[-1]) and _is_dstep(st):
            out.append(ir.Word("skip"))
        out.append(st)
    return out


class Builder:
    def __init__(self, seed: int, index: int, cfg: SwarmConfig, lane: str = "general"):
        # NOT `hash(lane)`: Python randomises str hashing per process (PYTHONHASHSEED),
        # which would make the generator non-reproducible across runs.  Sec 4.4
        # requires the model text to be a pure function of
        # (GENERATOR_VERSION, lane, seed, index).
        self.rng = random.Random(f"{GENERATOR_VERSION}|build|{lane}|{seed}|{index}")
        self.cfg = cfg
        self.lane = lane
        self.sc = Scope()
        self.sc._size = {}
        self._n = 0
        self.budget = SIZE_BUDGET[cfg.size_class]
        # Files the model `#include`s; the runner places them next to the model, so
        # they follow the model under every path_mode.
        self.aux: dict[str, str] = {}
        self.incname = "fuzz2_inc.pml"
        # Inlines containing `return e`; they may only be called as rvalues.
        self.rvalue_only: set[str] = set()

    # -- naming -----------------------------------------------------------
    def fresh(self, pfx: str) -> str:
        self._n += 1
        return f"{pfx}{self._n}"

    def on(self, fid: str) -> bool:
        return self.cfg.on(fid)

    def mark(self, fid: str) -> None:
        self.cfg.mark(fid)

    def chance(self, p: float) -> bool:
        return self.rng.random() < p

    # ======================================================================
    # Model
    # ======================================================================
    def model(self) -> ir.Model:
        m = ir.Model()
        self._cpp(m)
        self._mtypes(m)
        self._typedefs(m)
        self._cunits(m)
        self._globals(m)
        self._inlines(m)
        self._procs(m)
        self._init(m)
        self._claims(m)
        # A model with no runnable process is legal but boring (and makes the
        # simulation lane a no-op); guarantee at least one runs.
        if not any(p.active for p in m.procs) and m.init is None:
            runs = [
                ir.ExprStmt(ir.Run(p.name, tuple(self._arg_for_param(pa) for pa in p.params)))
                for p in m.procs
                if p.active is None
            ]
            m.init = ir.Init(ir.Seq(runs or [ir.Word("skip")]))
        return m

    # -- preprocessor -----------------------------------------------------
    def _cpp(self, m: ir.Model) -> None:
        if self.on("cpp.define") and self.chance(0.5):
            name = self.fresh("D").upper()
            m.cpp.append(ir.Cpp((f"#define {name} {self.rng.randint(1, 9)}",), "define"))
            self.sc.const_vars.append(name)
            self.mark("cpp.define")
        if self.on("cpp.define_func") and self.chance(0.4):
            m.cpp.append(
                ir.Cpp(("#define MAXF(a,b) ((a) > (b) -> (a) : (b))",), "define_func")
            )
            self.mark("cpp.define_func")
        if self.on("cpp.undef") and self.chance(0.3):
            m.cpp.append(ir.Cpp(("#define TMPK 1", "#undef TMPK", "#define TMPK 2"), "undef"))
            self.mark("cpp.undef")
        if self.on("cpp.line") and self.chance(0.2):
            m.cpp.append(ir.Cpp(('#line 500 "fuzz2_synth.pml"',), "line"))
            self.mark("cpp.line")
        if self.on("cpp.include") and self.chance(0.3):
            inc = self.fresh("gi")
            self.aux[f"{self.incname}"] = f"byte {inc};\n"
            m.cpp.append(ir.Cpp((f'#include "{self.incname}"',), "include"))
            self.sc.vars[inc] = VarInfo(inc, ir.Type("byte"))
            self.mark("cpp.include")
        # A conditional block around a *declaration* keeps the guarded text
        # syntactically self-contained, so the model parses under either branch.
        for tag, head in (
            ("ifdef", "#ifdef FUZZ2_ON"),
            ("ifndef", "#ifndef FUZZ2_OFF"),
            ("if_arith", "#if 2 + 1 > 2"),
        ):
            if self.on(f"cpp.{tag}") and self.chance(0.25):
                a, b = self.fresh("cg"), self.fresh("cg")
                m.cpp.append(
                    ir.Cpp((head, f"byte {a} = 1;", "#else", f"byte {a} = 2;", "#endif"), tag)
                )
                self.sc.vars[a] = VarInfo(a, ir.Type("byte"))
                self.mark(f"cpp.{tag}")
                del b

    # -- mtype ------------------------------------------------------------
    def _mtypes(self, m: ir.Model) -> None:
        if not self.on("decl.mtype"):
            return
        names = [self.fresh("mt") for _ in range(self.rng.randint(2, 4))]
        trailing = self.on("decl.mtype_trailing_comma") and self.chance(0.3)
        m.mtypes.append(ir.MtypeList(tuple(names), None, trailing))
        self.sc.mtype_names += names
        self.mark("decl.mtype")
        if trailing:
            self.mark("decl.mtype_trailing_comma")
        if self.on("decl.mtype_named") and self.chance(0.4):
            sub = self.fresh("Sub").capitalize()
            snames = [self.fresh("sm") for _ in range(2)]
            m.mtypes.append(ir.MtypeList(tuple(snames), sub, False))
            self.sc.mtype_names += snames
            self.mark("decl.mtype_named")

    # -- typedef ----------------------------------------------------------
    def _typedefs(self, m: ir.Model) -> None:
        if not self.on("decl.typedef") or not self.chance(0.5):
            return
        name = "T" + self.fresh("d")
        fields = [ir.Decl(ir.Type("byte"), "fa"), ir.Decl(ir.Type("int"), "fb")]
        if self.chance(0.3):
            fields.append(ir.Decl(ir.Type("byte"), "fc", nel=2))
        m.typedefs.append(ir.Typedef(name, tuple(fields)))
        self.sc.structs[name] = tuple(fields)
        self.mark("decl.typedef")

    # -- embedded C -------------------------------------------------------
    def _cunits(self, m: ir.Model) -> None:
        v = self.fresh("cv")
        if self.on("unit.c_code") and self.chance(0.4):
            m.cunits.append(ir.CUnit("c_code { int %s = 0; };" % v, "c_code"))
            self.mark("unit.c_code")
            if self.on("unit.c_track") and self.chance(0.5):
                m.cunits.append(
                    ir.CUnit('c_track "&%s" "sizeof(int)";' % v, "c_track")
                )
                self.mark("unit.c_track")
        if self.on("unit.c_decl") and self.chance(0.3):
            m.cunits.append(ir.CUnit("c_decl { extern int fuzz2_ext; };", "c_decl"))
            self.mark("unit.c_decl")
        if self.on("unit.c_state") and self.chance(0.3):
            m.cunits.append(ir.CUnit('c_state "int %s_s" "Global";' % v, "c_state"))
            self.mark("unit.c_state")

    # -- globals ----------------------------------------------------------
    def _pick_type(self, allow_chan: bool = True) -> ir.Type:
        opts = [t for t in SCALAR_TYPES if self.on(f"type.{t}")] or ["byte"]
        if self.sc.structs and self.chance(0.15):
            return ir.Type(self.rng.choice(sorted(self.sc.structs)))
        if allow_chan and self.on("type.chan") and self.chance(0.28):
            return self._chan_type()
        base = self.rng.choice(opts)
        if base == "mtype" and not self.sc.mtype_names:
            base = "byte"
        if base == "unsigned":
            bits = self.rng.randint(1, 7) if self.on("type.unsigned_bits") else 3
            self.mark("type.unsigned_bits")
            return ir.Type("unsigned", bits=bits)
        self.mark(f"type.{base}")
        return ir.Type(base)

    def _chan_type(self) -> ir.Type:
        n = self.rng.randint(1, 3)
        carries: list[str] = []
        for _ in range(n):
            if self.on("type.chan_of_chan") and self.chance(0.15):
                carries.append("chan")
                self.mark("type.chan_of_chan")
            elif (
                self.on("type.chan_of_struct")
                and self.sc.structs
                and self.chance(0.15)
            ):
                carries.append(self.rng.choice(sorted(self.sc.structs)))
                self.mark("type.chan_of_struct")
            else:
                c = self.rng.choice(["byte", "short", "int", "bit"])
                if self.sc.mtype_names and self.chance(0.25):
                    c = "mtype"
                carries.append(c)
        self.mark("type.chan")
        return ir.Type("chan", carries=tuple(carries))

    def _mk_decl(self, name: str, typ: ir.Type, glob: bool) -> ir.Decl:
        nel = None
        init: object = None
        # `vardcl: NAME ':' CONST` and `NAME '[' const_expr ']'` are ALTERNATIVES,
        # so a bitfield can never also be an array (`unsigned x : 3[2]` is a syntax
        # error).
        if typ.bits is None and not typ.is_chan and self.on("decl.array") and self.chance(0.22):
            nel = self.rng.randint(2, 4)
            self.mark("decl.array")
            if (
                self.on("decl.array_list_init")
                and typ.base in NUMERIC
                and glob
                and self.chance(0.4)
            ):
                init = tuple(self.rng.randint(0, 3) for _ in range(nel))
                self.mark("decl.array_list_init")
        if typ.is_chan:
            size = 0 if (self.on("decl.chan_rendezvous") and self.chance(0.2)) else self.rng.randint(1, 3)
            if size == 0:
                self.mark("decl.chan_rendezvous")
            else:
                self.mark("decl.chan_buffered")
            init = ir.ChanInit(size, typ.carries)
            self.sc.chans[name] = typ.carries
            self.sc._size[name] = size
        elif init is None and not typ.is_struct and self.on("decl.scalar_init") and self.chance(0.35):
            init = ir.Const(self.rng.randint(0, 3))
            self.mark("decl.scalar_init")
        vis = None
        # SPIN: "bit variable (x) cannot be hidden".
        hideable = typ.base not in ("bit", "bool")
        if glob and hideable and not typ.is_chan and not typ.is_struct:
            for v in ("hidden", "show", "local"):
                if self.on(f"decl.{v}") and self.chance(0.12):
                    vis = v
                    self.mark(f"decl.{v}")
                    break
        d = ir.Decl(typ, name, nel, init, vis)
        self.sc.vars[name] = VarInfo(name, typ, nel, not glob)
        if nel:
            self.sc.arrays[name] = nel
        self.mark("decl.var")
        return d

    def _globals(self, m: ir.Model) -> None:
        n = max(2, self.budget // 3)
        for _ in range(self.rng.randint(2, n)):
            typ = self._pick_type()
            m.globals_.append(self._mk_decl(self.fresh("g"), typ, glob=True))
        if not self.sc.chans and self.on("decl.chan_buffered"):
            m.globals_.append(self._mk_decl(self.fresh("q"), self._chan_type(), glob=True))
        if self.on("decl.array_name_bound") and self.chance(0.15):
            k = self.fresh("kb")
            m.globals_.append(ir.Decl(ir.Type("byte"), k, None, ir.Const(3)))
            self.sc.vars[k] = VarInfo(k, ir.Type("byte"))
            self.sc.const_vars.append(k)
            nm = self.fresh("ab")
            m.globals_.append(ir.Decl(ir.Type("byte"), nm, k))
            self.sc.vars[nm] = VarInfo(nm, ir.Type("byte"), 3)
            self.sc.arrays[nm] = 3
            self.mark("decl.array_name_bound")

    # -- inline -----------------------------------------------------------
    def _inlines(self, m: ir.Model) -> None:
        if not self.on("unit.inline") or not self.chance(0.55):
            return
        for _ in range(self.rng.randint(1, 2)):
            name = self.fresh("inl")
            arity = self.rng.randint(0, 2)
            formals = tuple(f"p{i}" for i in range(arity))
            snap = self.sc.snapshot_locals()
            for f in formals:
                self.sc.vars[f] = VarInfo(f, ir.Type("byte"), is_local=True)
            self.sc.in_inline = True
            stmts: list[ir.Node] = []
            for _ in range(self.rng.randint(1, 3)):
                s = self._simple_stmt()
                if s is not None:
                    stmts.append(s)
            if not stmts:
                stmts = [ir.Word("skip")]
            has_return = False
            if self.on("stmt.return") and formals and self.chance(0.3):
                stmts.append(ir.Return(ir.Var(formals[0])))
                self.mark("stmt.return")
                has_return = True
            self.sc.in_inline = False
            self.sc.restore(snap)
            m.inlines.append(ir.InlineDef(name, formals, ir.Seq(stmts)))
            self.sc.inlines[name] = arity
            # `return e` only makes sense in an inline invoked as an rvalue; called
            # as a plain statement SPIN reports "return statement outside inline".
            if has_return:
                self.rvalue_only.add(name)
            self.mark("unit.inline")

    # -- proctypes --------------------------------------------------------
    def _plan_labels(self, n: int) -> list[str]:
        out = []
        for _ in range(n):
            base = self.fresh("L")
            pfx = ""
            for kind in ("accept", "end", "progress"):
                if self.on(f"label.{kind}") and self.chance(0.18):
                    pfx = kind + "_"
                    self.mark(f"label.{kind}")
                    break
            out.append(pfx + base)
        return out

    def _procs(self, m: ir.Model) -> None:
        count = 1 + (1 if self.budget >= 10 else 0) + (1 if self.budget >= 26 else 0)
        for _ in range(count):
            m.procs.append(self._proc())

    def _proc(self) -> ir.Proc:
        name = "P" + self.fresh("r")
        params: list[ir.Param] = []
        if self.on("proc.param") and self.chance(0.4):
            for _ in range(self.rng.randint(1, 2)):
                t = self.rng.choice(["byte", "short", "int"])
                if self.sc.chans and self.chance(0.25):
                    t = "chan"
                params.append(ir.Param(ir.Type(t), f"a{len(params)}"))
            self.mark("proc.param")

        active: int | str | None = None
        if self.on("unit.active") and (self.chance(0.55) or not params):
            if params:
                active = None
            elif self.on("unit.active_name") and self.sc.const_vars and self.chance(0.2):
                active = self.rng.choice(self.sc.const_vars)
                self.mark("unit.active_name")
            else:
                active = self.rng.choice([1, 1, 1, 2])
                self.mark("unit.active")

        deterministic = self.on("unit.d_proctype") and self.chance(0.15)
        if deterministic:
            self.mark("unit.d_proctype")

        prio = None
        if self.on("proc.priority") and self.chance(0.2):
            prio = self.rng.randint(1, 4)
            self.mark("proc.priority")

        snap = self.sc.snapshot_locals()
        for p in params:
            self.sc.vars[p.name] = VarInfo(p.name, p.typ, is_local=True)
            if p.typ.is_chan and self.sc.chans:
                src = self.rng.choice(sorted(self.sc.chans))
                self.sc.chans[p.name] = self.sc.chans[src]
                self.sc._size[p.name] = self.sc._size[src]

        locals_: list[ir.Decl] = []
        for _ in range(self.rng.randint(0, 2)):
            t = self._pick_type(allow_chan=False)
            locals_.append(self._mk_decl(self.fresh("v"), t, glob=False))

        provided = None
        if self.on("proc.provided") and self.chance(0.15):
            gs = [v for v in self.sc.vars.values() if not v.is_local and v.typ.base in NUMERIC]
            if gs:
                provided = ir.Bin(">=", ir.Var(self.rng.choice(gs).name), ir.Const(0))
                self.mark("proc.provided")

        nlab = self.rng.randint(0, 2) if self.on("stmt.label") else 0
        labels = self._plan_labels(nlab)
        self.sc.labels = list(labels)
        body = self._body(self.budget, labels, deterministic)
        self.sc.labels = []
        self.sc.restore(snap)

        info = ProcInfo(name, tuple(labels), tuple(params), active is not None, deterministic)
        self.sc.procs[name] = info
        return ir.Proc(name, body, deterministic, active, tuple(params), prio, provided, tuple(locals_))

    def _init(self, m: ir.Model) -> None:
        runnable = [p for p in m.procs if p.active is None]
        want = self.on("unit.init") and (self.chance(0.6) or runnable)
        if not want:
            return
        stmts: list[ir.Node] = []
        for p in runnable:
            args = tuple(self._arg_for_param(pa) for pa in p.params)
            prio = None
            if self.on("expr.run_priority") and self.chance(0.2):
                prio = self.rng.randint(1, 3)
                self.mark("expr.run_priority")
            stmts.append(ir.ExprStmt(ir.Run(p.name, args, prio)))
            self.mark("expr.run")
        if not stmts:
            stmts = [ir.Word("skip")]
        prio = None
        if self.on("unit.init_priority") and self.chance(0.2):
            prio = self.rng.randint(1, 3)
            self.mark("unit.init_priority")
        m.init = ir.Init(ir.Seq(stmts), prio)
        self.mark("unit.init")

    def _arg_for_param(self, p: ir.Param) -> ir.Node:
        if p.typ.is_chan:
            if self.sc.chans:
                return ir.Var(self.rng.choice(sorted(self.sc.chans)))
            return ir.Const(0)
        return ir.Const(self.rng.randint(0, 3))

    # -- claims -----------------------------------------------------------
    def _atom(self) -> str:
        gs = [
            v
            for v in self.sc.vars.values()
            if not v.is_local and v.typ.base in NUMERIC and v.nel is None and not v.write_only
        ]
        if not gs:
            return "true"
        v = self.rng.choice(gs)
        return f"({v.name} {self.rng.choice(['<', '>', '==', '!=', '<=', '>='])} {self.rng.randint(0, 3)})"

    def _claims(self, m: ir.Model) -> None:
        if self.on("unit.ltl") and self.chance(0.45):
            for _ in range(self.rng.randint(1, 2)):
                f = self._ltl_formula()
                unnamed = self.on("unit.ltl_unnamed") and self.chance(0.2)
                m.claims.append(ir.Claim("ltl", None if unnamed else self.fresh("c"), f))
                self.mark("unit.ltl")
                if unnamed:
                    self.mark("unit.ltl_unnamed")
                    break  # only one unnamed claim is legal
        elif self.on("unit.never") and self.chance(0.25):
            m.claims.append(self._never())
        if self.on("unit.trace") and self.sc.chans and self.chance(0.15):
            m.claims.append(self._trace("trace"))
        elif self.on("unit.notrace") and self.sc.chans and self.chance(0.15):
            m.claims.append(self._trace("notrace"))

    def _ltl_formula(self) -> str:
        a, b = self._atom(), self._atom()
        pool = [
            f"[] {a}",
            f"<> {a}",
            f"X {a}",
            f"({a} U {b})",
            f"({a} V {b})",
            f"([] {a}) -> (<> {b})",
            f"({a} <-> {b})",
            f"!({a} && {b})",
            f"[] ({a} || {b})",
        ]
        if self.on("ltl.weak_until"):
            pool.append(f"({a} W {b})")
            self.mark("ltl.weak_until")
        return self.rng.choice(pool)

    def _never(self) -> ir.Claim:
        opts: list[ir.Seq] = []
        guards = [ir.ExprStmt(self._never_guard()) for _ in range(self.rng.randint(1, 2))]
        for g in guards:
            opts.append(ir.Seq([g]))
        opts.append(ir.Seq([ir.ExprStmt(ir.Bare("true")), ir.Word("break")]))
        unnamed = not (self.on("unit.never_unnamed") and self.chance(0.3))
        if not unnamed:
            self.mark("unit.never_unnamed")
        self.mark("unit.never")
        return ir.Claim("never", self.fresh("nv") if unnamed else None, None,
                        ir.Seq([ir.Branch(True, opts)]))

    def _never_guard(self) -> ir.Node:
        pool: list[ir.Node] = []
        if self.on("expr.np"):
            pool.append(ir.Bare("np_"))
            self.mark("expr.np")
        if self.on("expr.last"):
            pool.append(ir.Bin("==", ir.Bare("_last"), ir.Const(0)))
            self.mark("expr.last")
        if self.on("expr.enabled"):
            pool.append(ir.Call1("enabled", ir.Const(0)))
            self.mark("expr.enabled")
        if self.on("expr.pc_value"):
            pool.append(ir.Bin("<", ir.Call1("pc_value", ir.Const(0)), ir.Const(3)))
            self.mark("expr.pc_value")
        gs = [
            v
            for v in self.sc.vars.values()
            if not v.is_local and v.typ.base in NUMERIC and v.nel is None and not v.write_only
        ]
        if gs:
            v = self.rng.choice(gs)
            pool.append(ir.Bin("<", ir.Var(v.name), ir.Const(self.rng.randint(1, 4))))
        if not pool:
            pool.append(ir.Bare("true"))
        return self.rng.choice(pool)

    def _trace(self, which: str) -> ir.Claim:
        ch = self.rng.choice(sorted(self.sc.chans))
        args = tuple(self._payload_const(c) for c in self.sc.chans[ch])
        opts = [ir.Seq([ir.Send(ir.Var(ch), args)]), ir.Seq([ir.Recv(ir.Var(ch), args)])]
        self.mark(f"unit.{which}")
        return ir.Claim(which, None, None, ir.Seq([ir.Branch(True, [opts[0]])]))

    def _payload_const(self, base: str) -> ir.Node:
        if base == "mtype" and self.sc.mtype_names:
            return ir.MtypeConst(self.rng.choice(self.sc.mtype_names))
        return ir.Const(self.rng.randint(0, 3))

    # ======================================================================
    # Bodies and statements
    # ======================================================================
    def _body(self, budget: int, labels: list[str], deterministic: bool) -> ir.Seq:
        stmts: list[ir.Node] = []
        if self.on("decl.xr") or self.on("decl.xs"):
            for which in ("xr", "xs"):
                if self.on(f"decl.{which}") and self.sc.chans and self.chance(0.2):
                    stmts.append(ir.XU(which, (self.rng.choice(sorted(self.sc.chans)),)))
                    self.sc.has_xu = True
                    self.mark(f"decl.{which}")
        remaining = max(1, budget)
        pending = list(labels)
        while remaining > 0:
            s = self._stmt(remaining, deterministic)
            if s is None:
                remaining -= 1
                continue
            # A label on a d_step (or on an atomic wrapping one) makes any `goto`
            # to it a "jump into d_step sequence"; keep planned labels off them.
            labelable = not (isinstance(s, ir.Wrapper) and s.wkind == "d_step")
            if pending and labelable and self.chance(0.5):
                lbl = pending.pop(0)
                if self.on("stmt.label_bare") and self.chance(0.25):
                    stmts.append(ir.Labelled(lbl, None))
                    self.mark("stmt.label_bare")
                    stmts.append(s)
                else:
                    stmts.append(ir.Labelled(lbl, s))
                self.mark("stmt.label")
            else:
                stmts.append(s)
            remaining -= 1 + self._weight(s)
        for lbl in pending:
            stmts.append(ir.Labelled(lbl, ir.Word("skip")))
            self.mark("stmt.label")
        if not stmts:
            stmts = [ir.Word("skip")]
        stmts = separate_loop_then_dstep(stmts)
        # A `goto` can only target a label this body actually emitted.
        emitted = {s.label for s in stmts if isinstance(s, ir.Labelled)}
        if emitted and self.on("stmt.goto") and not self.sc.in_dstep and self.chance(0.5):
            stmts.insert(
                self.rng.randrange(len(stmts)), ir.Goto(self.rng.choice(sorted(emitted)))
            )
            self.mark("stmt.goto")
        return ir.Seq(stmts)

    @staticmethod
    def _weight(s: ir.Node) -> int:
        return sum(1 for _ in ir.walk(s)) // 4

    # -- leaf statements --------------------------------------------------
    def _simple_stmt(self) -> ir.Node | None:
        pool: list = []
        if self.on("stmt.assign"):
            pool += [self._assign] * 5
        if self.on("stmt.printf"):
            pool += [self._printf] * 2
        if self.on("stmt.assert"):
            pool += [self._assert] * 2
        if self.on("stmt.incr") or self.on("stmt.decr"):
            pool += [self._incrdecr] * 2
        if self.on("stmt.skip"):
            pool += [lambda: ir.Word("skip")]
        if not pool:
            return ir.Word("skip")
        return self.rng.choice(pool)()

    def _stmt(self, budget: int, deterministic: bool) -> ir.Node | None:
        pool: list[tuple[float, object]] = []
        add = pool.append
        add((5.0, self._assign))
        if self.on("stmt.printf"):
            add((2.0, self._printf))
        if self.on("stmt.assert"):
            add((1.5, self._assert))
        if self.on("stmt.expr_guard"):
            add((1.5, self._guard))
        if self.on("stmt.incr") or self.on("stmt.decr"):
            add((1.5, self._incrdecr))
        if self.sc.chans:
            if self.on("stmt.send") or self.on("stmt.sorted_send"):
                add((3.0, self._send))
            if any(self.on(f"stmt.recv_{k}") for k in ir.RECV_KINDS):
                add((3.0, self._recv))
        if self.on("stmt.printm") and self.sc.mtype_names:
            add((1.0, self._printm))
        if self.on("stmt.set_priority"):
            add((0.6, lambda: ir.SetPriority(ir.Bare("_pid"), ir.Const(self.rng.randint(1, 3)))))
        if self.on("stmt.c_code") and not self.sc.in_never:
            add((0.6, lambda: ir.CCode("/* fuzz2 */;")))
        if self.on("stmt.inline_call") and self.sc.inlines:
            add((2.0, self._inline_call))
        if budget >= 3:
            if self.on("stmt.if"):
                add((3.0, lambda: self._branch(False, budget, deterministic)))
            # A `do` inside a `d_step` needs a `break`, and that break is a jump out
            # of the atomic sequence: "jump into d_step sequence".
            if self.on("stmt.do") and not self.sc.in_dstep:
                add((2.5, lambda: self._branch(True, budget, deterministic)))
            if self.on("stmt.atomic") and not self.sc.in_dstep:
                add((1.5, lambda: self._wrapper("atomic", budget, deterministic)))
            # A `for` expands to a labelled do-loop, so a d_step that is not the
            # whole body puts the loop's back-edge INSIDE it: "jump into d_step
            # sequence".  Keep d_step out of for bodies entirely.
            if (
                self.on("stmt.d_step")
                and not self.sc.in_dstep
                and not self.sc.in_atomic
                and not self.sc.in_for
            ):
                add((1.2, lambda: self._wrapper("d_step", budget, deterministic)))
            if self.on("stmt.block"):
                add((1.2, lambda: self._wrapper("block", budget, deterministic)))
            if self.on("stmt.for_range") and not self.sc.in_dstep:
                add((1.2, lambda: self._for_range(budget, deterministic)))
            if self.on("stmt.for_in") and self.sc.arrays and not self.sc.in_dstep:
                add((1.0, lambda: self._for_in(budget, deterministic)))
            if self.on("stmt.select") and not self.sc.in_dstep:
                add((0.8, self._select))
            if self.on("stmt.unless") and not self.sc.in_dstep:
                add((1.0, lambda: self._unless(budget, deterministic)))
        if not pool:
            return ir.Word("skip")
        total = sum(w for w, _ in pool)
        r = self.rng.random() * total
        acc = 0.0
        for w, fn in pool:
            acc += w
            if r <= acc:
                return fn()
        return pool[-1][1]()

    # -- individual statement constructors --------------------------------
    def _lhs(self) -> ir.Var | None:
        cands = [v for v in self.sc.assignable() if v.typ.base != "mtype" or self.sc.mtype_names]
        if self.on("expr.underscore") and self.chance(0.06):
            self.mark("expr.underscore")
            return ir.Var("_")
        if not cands:
            return None
        v = self.rng.choice(cands)
        idx = None
        if v.nel:
            idx = ir.Const(self.rng.randrange(v.nel))
            self.mark("expr.array_index")
        fields: tuple[str, ...] = ()
        if v.typ.is_struct:
            f = self.sc.structs.get(v.typ.base, ())
            if not f:
                return None
            pick = self.rng.choice(f)
            fields = (pick.name,)
            self.mark("expr.struct_field")
            if pick.nel:
                return ir.Var(v.name, idx, fields + (f"__arr{self.rng.randrange(pick.nel)}",))
        return ir.Var(v.name, idx, fields)

    def _assign(self) -> ir.Node | None:
        lhs = self._lhs()
        if lhs is None:
            return ir.Word("skip")
        if lhs.fields and any(f.startswith("__arr") for f in lhs.fields):
            base = [f for f in lhs.fields if not f.startswith("__arr")]
            idx = int([f for f in lhs.fields if f.startswith("__arr")][0][5:])
            lhs = ir.Var(f"{lhs.name}.{base[0]}", ir.Const(idx))
        self.mark("stmt.assign")
        target_mtype = self.sc.vars.get(lhs.name)
        if target_mtype and target_mtype.typ.base == "mtype" and self.sc.mtype_names:
            self.mark("expr.mtype_const")
            return ir.Assign(lhs, ir.MtypeConst(self.rng.choice(self.sc.mtype_names)))
        return ir.Assign(lhs, self._expr(depth=0))

    def _incrdecr(self) -> ir.Node:
        cands = [
            v
            for v in self.sc.assignable()
            if v.typ.base in NUMERIC and v.name != "_"
        ]
        if not cands:
            return ir.Word("skip")
        v = self.rng.choice(cands)
        idx = ir.Const(self.rng.randrange(v.nel)) if v.nel else None
        up = self.on("stmt.incr") and (not self.on("stmt.decr") or self.chance(0.5))
        self.mark("stmt.incr" if up else "stmt.decr")
        return ir.IncrDecr(ir.Var(v.name, idx), up)

    def _printf(self) -> ir.Node:
        convs = [c for c in "cxoued" if self.on(f"printf.{c}")] or ["d"]
        n = self.rng.randint(0, 2)
        picks = [self.rng.choice(convs) for _ in range(n)]
        fmt = "".join(f"%{c} " for c in picks)
        if self.on("printf.%") and self.chance(0.2):
            fmt += "%% "
            self.mark("printf.%")
        if self.on("printf.escape") and self.chance(0.25):
            fmt = "t\\t" + fmt
            self.mark("printf.escape")
        fmt += "\\n"
        for c in picks:
            self.mark(f"printf.{c}")
        self.mark("stmt.printf")
        return ir.Print(fmt, tuple(self._num_expr() for _ in picks))

    def _printm(self) -> ir.Node:
        mvars = [v for v in self.sc.vars.values() if v.typ.base == "mtype" and not v.nel]
        if self.on("stmt.printm_const") and (self.chance(0.4) or not mvars):
            self.mark("stmt.printm_const")
            return ir.Printm(ir.MtypeConst(self.rng.choice(self.sc.mtype_names)))
        if not mvars:
            return ir.Word("skip")
        self.mark("stmt.printm")
        return ir.Printm(ir.Var(self.rng.choice(mvars).name))

    def _assert(self) -> ir.Node:
        self.mark("stmt.assert")
        return ir.Assert(self._bool_expr())

    def _guard(self) -> ir.Node:
        self.mark("stmt.expr_guard")
        return ir.ExprStmt(self._bool_expr())

    def _inline_call(self) -> ir.Node:
        name = self.rng.choice(sorted(self.sc.inlines))
        arity = self.sc.inlines[name]
        cands = [v for v in self.sc.assignable() if v.typ.base in NUMERIC and not v.nel and v.name != "_"]
        if arity and not cands:
            return ir.Word("skip")
        must_rvalue = name in self.rvalue_only
        if must_rvalue and (not cands or not self.on("stmt.inline_rvalue")):
            return ir.Word("skip")
        actuals = tuple(ir.Var(self.rng.choice(cands).name) for _ in range(arity))
        lhs = None
        if must_rvalue or (self.on("stmt.inline_rvalue") and cands and self.chance(0.25)):
            lhs = ir.Var(self.rng.choice(cands).name)
            self.mark("stmt.inline_rvalue")
        else:
            self.mark("stmt.inline_call")
        return ir.InlineCall(name, actuals, lhs)

    # -- channel i/o (signature-checked by construction) ------------------
    def _pick_chan(self, need_buffered: bool) -> str | None:
        names = sorted(self.sc.chans)
        if need_buffered:
            names = [n for n in names if self.sc._size.get(n, 1) > 0]
        if self.sc.in_dstep:
            # SPIN's filterbad family: rendezvous i/o inside a d_step is an error.
            names = [n for n in names if self.sc._size.get(n, 1) > 0]
        return self.rng.choice(names) if names else None

    def _send(self) -> ir.Node:
        sorted_ = self.on("stmt.sorted_send") and self.chance(0.3)
        ch = self._pick_chan(need_buffered=sorted_)
        if ch is None:
            return ir.Word("skip")
        carries = self.sc.chans[ch]
        args = tuple(self._payload_expr(c) for c in carries)
        paren = (
            self.on("stmt.margs_paren") and len(args) >= 2 and self.chance(0.15)
        )
        if paren:
            self.mark("stmt.margs_paren")
        self.mark("stmt.sorted_send" if sorted_ else "stmt.send")
        return ir.Send(ir.Var(ch), args, sorted_, paren)

    def _recv(self) -> ir.Node:
        kinds = [k for k in ir.RECV_KINDS if self.on(f"stmt.recv_{k}")] or ["normal"]
        rk = self.rng.choice(kinds)
        ch = self._pick_chan(need_buffered=(rk != "normal"))
        if ch is None:
            return ir.Word("skip")
        carries = self.sc.chans[ch]
        # SPIN: "cannot use var ('x') in multiple msg fields" -- one receive may not
        # bind the same variable twice, so the arg list is built against a used-set.
        used: set[str] = set()
        args = tuple(self._rarg(c, used) for c in carries)
        paren = self.on("stmt.rargs_paren") and len(args) >= 2 and self.chance(0.15)
        if paren:
            self.mark("stmt.rargs_paren")
        self.mark(f"stmt.recv_{rk}")
        return ir.Recv(ir.Var(ch), args, rk, paren)

    def _payload_expr(self, base: str) -> ir.Node:
        if base == "chan":
            others = [n for n in sorted(self.sc.chans)]
            return ir.Var(self.rng.choice(others)) if others else ir.Const(0)
        if base in self.sc.structs:
            sv = [v for v in self.sc.vars.values() if v.typ.base == base and not v.nel]
            return ir.Var(sv[0].name) if sv else ir.Const(0)
        if base == "mtype" and self.sc.mtype_names:
            self.mark("expr.mtype_const")
            return ir.MtypeConst(self.rng.choice(self.sc.mtype_names))
        return self._num_expr()

    def _rarg(self, base: str, used: set[str]) -> ir.Node:
        if base == "chan" or base in self.sc.structs:
            cands = [
                v
                for v in self.sc.vars.values()
                if (v.typ.is_chan if base == "chan" else v.typ.base == base)
                and not v.nel
                and v.name not in used
            ]
            if not cands:
                return ir.Const(0)
            used.add(cands[0].name)
            return ir.Var(cands[0].name)
        if self.on("rarg.dontcare") and self.chance(0.2):
            self.mark("rarg.dontcare")
            return ir.Bare("_")  # `_` may legally repeat
        if self.on("rarg.neg_const") and base in ("short", "int") and self.chance(0.2):
            self.mark("rarg.neg_const")
            return ir.Const(-self.rng.randint(1, 3))
        cands = [
            v
            for v in self.sc.assignable()
            if v.typ.base in NUMERIC + ("mtype",)
            and not v.nel
            and v.name != "_"
            and v.name not in used
        ]
        if self.on("rarg.eval") and cands and self.chance(0.2):
            # `eval(x)` compares rather than binds, so it does not consume `x`.
            self.mark("rarg.eval")
            return ir.Eval(ir.Var(self.rng.choice(cands).name))
        if not cands:
            return ir.Const(self.rng.randint(0, 2))
        pick = self.rng.choice(cands).name
        used.add(pick)
        return ir.Var(pick)

    # -- compound statements ----------------------------------------------
    def _opt_seq(self, budget: int, deterministic: bool, allow_else: bool) -> ir.Seq:
        stmts: list[ir.Node] = []
        for _ in range(self.rng.randint(1, 2)):
            s = self._stmt(max(1, budget // 3), deterministic)
            if s is not None:
                stmts.append(s)
        if not stmts:
            stmts = [ir.Word("skip")]
        return ir.Seq(separate_loop_then_dstep(stmts))

    def _branch(self, is_do: bool, budget: int, deterministic: bool) -> ir.Node:
        if is_do:
            self.sc.loop_depth += 1
        opts: list[ir.Seq] = []
        n = self.rng.randint(2, 3)
        has_io = False
        for i in range(n):
            guard = self._bool_expr()
            body = self._opt_seq(budget, deterministic, allow_else=False)
            seq = ir.Seq([ir.ExprStmt(guard)] + body.stmts)
            has_io = has_io or any(
                n.kind in ("send", "recv") for n, _ in ir.walk(seq)
            )
            opts.append(seq)
        # `else` combined with i/o is SPIN's flow.c:433 non_fatal -- valid input,
        # but it changes the outcome class; keep it out of the valid lane.
        # With an xr/xs assertion in scope SPIN rejects `else` combined with i/o
        # ANYWHERE in the proctype ("invalid use of 'else' combined with i/o and
        # xr/xs assertions"), not just in this branch -- so drop `else` entirely
        # once the proctype has asserted exclusive access.
        if self.on("stmt.else") and not has_io and not self.sc.has_xu and self.chance(0.45):
            tail: list[ir.Node] = [ir.Word("else")]
            tail += self._opt_seq(budget, deterministic, allow_else=False).stmts
            opts.append(ir.Seq(tail))
            self.mark("stmt.else")
        if is_do:
            brk: list[ir.Node] = (
                [ir.Word("else")]
                if not has_io and not self.sc.has_xu and not self.on("stmt.else")
                else []
            )
            if self.on("stmt.break"):
                opts.append(ir.Seq((brk or [ir.ExprStmt(ir.Bare("true"))]) + [ir.Word("break")]))
                self.mark("stmt.break")
            else:
                opts.append(ir.Seq([ir.ExprStmt(ir.Bare("true")), ir.Word("break")]))
            self.sc.loop_depth -= 1
        self.mark("stmt.do" if is_do else "stmt.if")
        return ir.Branch(is_do, opts)

    def _wrapper(self, wkind: str, budget: int, deterministic: bool) -> ir.Node:
        prev_d, prev_a = self.sc.in_dstep, self.sc.in_atomic
        if wkind == "d_step":
            self.sc.in_dstep = True
        if wkind == "atomic":
            self.sc.in_atomic = True
        stmts: list[ir.Node] = []
        for _ in range(self.rng.randint(1, 3)):
            s = self._stmt(max(1, budget // 3), deterministic)
            if s is not None:
                stmts.append(s)
        self.sc.in_dstep, self.sc.in_atomic = prev_d, prev_a
        if not stmts:
            stmts = [ir.Word("skip")]
        self.mark(f"stmt.{wkind}")
        return ir.Wrapper(wkind, ir.Seq(separate_loop_then_dstep(stmts)))

    def _for_range(self, budget: int, deterministic: bool) -> ir.Node:
        cands = [
            v
            for v in self.sc.assignable()
            if v.typ.base in NUMERIC and not v.nel and v.name != "_"
        ]
        if not cands:
            return ir.Word("skip")
        v = self.rng.choice(cands).name
        lo, hi = 1, self.rng.randint(2, 4)
        self.sc.loop_depth += 1
        prev_for = self.sc.in_for
        self.sc.in_for = True
        body = self._opt_seq(budget, deterministic, allow_else=False)
        self.sc.in_for = prev_for
        self.sc.loop_depth -= 1
        semi = self.on("stmt.for_post_semi") and self.chance(0.2)
        if semi:
            self.mark("stmt.for_post_semi")
        self.mark("stmt.for_range")
        return ir.ForRange(v, ir.Const(lo), ir.Const(hi), body, semi)

    def _for_in(self, budget: int, deterministic: bool) -> ir.Node:
        usable = [
            a
            for a in sorted(self.sc.arrays)
            if (self.sc.vars.get(a) is not None and self.sc.vars[a].typ.base in NUMERIC)
        ]
        if not usable:
            return ir.Word("skip")
        arr = self.rng.choice(usable)
        cands = [
            v
            for v in self.sc.assignable()
            if v.typ.base in NUMERIC and not v.nel and v.name != "_"
        ]
        if not cands:
            return ir.Word("skip")
        v = self.rng.choice(cands).name
        self.sc.loop_depth += 1
        prev_for = self.sc.in_for
        self.sc.in_for = True
        body = self._opt_seq(budget, deterministic, allow_else=False)
        self.sc.in_for = prev_for
        self.sc.loop_depth -= 1
        self.mark("stmt.for_in")
        return ir.ForIn(v, arr, body)

    def _select(self) -> ir.Node:
        cands = [
            v
            for v in self.sc.assignable()
            if v.typ.base in NUMERIC and not v.nel and v.name != "_"
        ]
        if not cands:
            return ir.Word("skip")
        self.mark("stmt.select")
        return ir.Select(self.rng.choice(cands).name, ir.Const(1), ir.Const(self.rng.randint(2, 4)))

    def _unless(self, budget: int, deterministic: bool) -> ir.Node:
        normal = ir.Wrapper("block", self._opt_seq(budget, deterministic, allow_else=False))
        esc_guard = self._bool_expr()
        escape = ir.Wrapper(
            "block", ir.Seq([ir.ExprStmt(esc_guard), ir.Word("skip")])
        )
        self.mark("stmt.unless")
        return ir.Unless(normal, escape)

    # -- expressions -------------------------------------------------------
    def _num_expr(self) -> ir.Node:
        return self._expr(depth=1)

    def _leaf(self) -> ir.Node:
        pool: list = []
        rv = [v for v in self.sc.readable() if v.typ.base in NUMERIC]
        if rv:
            pool += [lambda: self._var_ref(self.rng.choice(rv))] * 4
        pool += [lambda: ir.Const(self.rng.randint(0, 9))] * 3
        if self.on("expr.negative_const"):
            pool.append(lambda: ir.Const(-self.rng.randint(1, 9)))
        if self.on("expr.char_literal"):
            pool.append(lambda: ir.CharLit(self.rng.choice("AZaz09")))
        if self.on("expr.pid"):
            pool.append(lambda: ir.Bare("_pid"))
        if self.on("expr.nr_pr"):
            pool.append(lambda: ir.Bare("_nr_pr"))
        if self.on("expr.priority"):
            pool.append(lambda: ir.Bare("_priority"))
        if self.on("expr.get_priority"):
            pool.append(lambda: ir.Call1("get_priority", ir.Bare("_pid")))
        if self.on("expr.len") and self.sc.chans:
            pool.append(lambda: ir.Call1("len", ir.Var(self.rng.choice(sorted(self.sc.chans)))))
        if self.on("expr.c_expr"):
            pool.append(lambda: ir.CExpr("1"))
        node = self.rng.choice(pool)()
        for f in node.feats():
            if f in self.cfg.catalog:
                self.mark(f)
        return node

    def _var_ref(self, v: VarInfo) -> ir.Node:
        idx = None
        if v.nel:
            idx = ir.Const(self.rng.randrange(v.nel))
            self.mark("expr.array_index")
        self.mark("expr.var")
        return ir.Var(v.name, idx)

    def _expr(self, depth: int) -> ir.Node:
        if depth >= 2 or self.chance(0.45):
            return self._leaf()
        ops = [o for o in ARITH_OPS if self.on(f"op.{o}")]
        ops += [o for o in BIT_OPS if self.on(f"op.{o}")]
        if self.on("expr.ternary") and self.chance(0.12):
            self.mark("expr.ternary")
            return ir.Ternary(self._bool_expr(probe_ok=False), self._leaf(), self._leaf())
        if self.on("op.unary-") and self.chance(0.08):
            self.mark("op.unary-")
            return ir.Un("-", self._leaf())
        if self.on("op.unary~") and self.chance(0.08):
            self.mark("op.unary~")
            return ir.Un("~", self._leaf())
        if not ops:
            return self._leaf()
        op = self.rng.choice(ops)
        self.mark(f"op.{op}")
        rhs = self._expr(depth + 1)
        # `/` and `%` by a literal zero is a runtime division-by-zero, not a parse
        # error -- but it makes the simulation lane compare crashes, so avoid it.
        if op in ("/", "%") and isinstance(rhs, ir.Const) and rhs.val == 0:
            rhs = ir.Const(self.rng.randint(1, 4))
        return ir.Bin(op, self._expr(depth + 1), rhs)

    def _bool_expr(self, probe_ok: bool = True) -> ir.Node:
        # `Probe` (full/nfull/empty/nempty) lives under `Expr`, NOT under `expr`, so
        # it may only appear as a whole guard or joined at the top by &&/||.  Nested
        # in an ordinary expression -- e.g. as a ternary condition -- SPIN reports
        # "syntax error saw 'function-name: nempty'".
        if probe_ok and self.sc.chans and self.chance(0.2):
            probes = [p for p in ("full", "nfull", "empty", "nempty") if self.on(f"expr.{p}")]
            if probes:
                p = self.rng.choice(probes)
                self.mark(f"expr.{p}")
                return ir.Call1(p, ir.Var(self.rng.choice(sorted(self.sc.chans))))
        if probe_ok and self.on("expr.timeout") and self.chance(0.06):
            self.mark("expr.timeout")
            return ir.Bare("timeout")
        if probe_ok and self.sc.procs and self.chance(0.12):
            rem = self._remote()
            if rem is not None:
                return rem
        cmps = [o for o in CMP_OPS if self.on(f"op.{o}")] or ["=="]
        op = self.rng.choice(cmps)
        self.mark(f"op.{op}")
        e = ir.Bin(op, self._leaf(), ir.Const(self.rng.randint(0, 4)))
        if self.on("op.&&") and self.chance(0.18):
            self.mark("op.&&")
            return ir.Bin("&&", e, ir.Bin("<", self._leaf(), ir.Const(9)))
        if self.on("op.||") and self.chance(0.12):
            self.mark("op.||")
            return ir.Bin("||", e, ir.Bin(">=", self._leaf(), ir.Const(0)))
        if self.on("op.unary!") and self.chance(0.12):
            self.mark("op.unary!")
            return ir.Un("!", e)
        return e

    def _remote(self) -> ir.Node | None:
        if self.sc.in_dstep:
            return None  # filterbad: remote reference in d_step
        cands = [p for p in self.sc.procs.values() if p.labels or p.params]
        if not cands:
            return None
        p = self.rng.choice(cands)
        indexed = self.on("expr.remote_indexed") and self.chance(0.6)
        idx = ir.Const(0) if indexed else None
        if indexed:
            self.mark("expr.remote_indexed")
        if p.labels and self.on("expr.remote_label"):
            self.mark("expr.remote_label")
            return ir.Remote(p.name, idx, self.rng.choice(p.labels), True)
        if p.params and self.on("expr.remote_var"):
            self.mark("expr.remote_var")
            return ir.Bin(
                "==", ir.Remote(p.name, idx, p.params[0].name, False), ir.Const(0)
            )
        return None


@dataclasses.dataclass
class Generated:
    text: str
    model: ir.Model
    cfg: SwarmConfig
    seed: int
    index: int
    lane: str
    style: str
    shape: str
    features: set[str]
    aux: dict[str, str] = dataclasses.field(default_factory=dict)

    @property
    def case_id(self) -> str:
        return f"{self.lane}:{self.seed}:{self.index}"


def generate(
    seed: int,
    index: int,
    lane: str = "general",
    steer: ScopeSteer | None = None,
    coverage: dict[str, int] | None = None,
    bias: float = 0.0,
    style: str = "canonical",
) -> Generated:
    """The model text is a pure function of (GENERATOR_VERSION, lane, seed, index)
    -- but ONLY when `bias` is 0.  A non-zero bias reweights the feature draw by
    `coverage`, and the campaign's coverage counter is mutated as results land, so a
    biased draw depends on thread scheduling.  That is deliberate for nightly
    hunting and disqualifying for a gate; see COVERAGE_BIAS in campaign.py.
    """
    rng = random.Random(f"{GENERATOR_VERSION}|{lane}|{seed}|{index}")
    cfg = draw_swarm(rng, catalog(), steer or ScopeSteer(), coverage, bias)
    b = Builder(seed, index, cfg, lane)
    m = b.model()
    text = render(m, style, seed=index)
    return Generated(
        text, m, cfg, seed, index, lane, style, ir.shape_hash(m), ir.features(m), dict(b.aux)
    )
