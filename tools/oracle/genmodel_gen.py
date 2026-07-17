#!/usr/bin/env python3
"""Generate random *valid* ProMeLa models for the DIFFERENTIAL GENERATOR fuzzer
(plans/REMAINING-WORK-PLAN.md §6.B).

Usage: genmodel_gen.py <seed> <count> <outdir>
       genmodel_gen.py <seed> <count>            # print models to stdout (eyeball)

Writes <outdir>/m<seed>_<NNNNN>.pml, one self-contained model per file.
Deterministic in (seed, count) [and the GENFUZZ_* env knobs below]: the same
arguments always emit the same models, so a divergence found in CI reproduces
locally. `gen_fuzz.sh` runs each file through BOTH `Src/spin -a` (the frozen
oracle) and the Rust `pangen` dump and diffs all seven artifacts.

Unlike `genmodel.py` (the *simulator* fuzzer, which must stay terminating and
scheduling-deterministic), `spin -a` never RUNS the model — it only generates the
verifier. So this generator is free to emit non-terminating loops, unbounded
nondeterminism and rich control flow; it only has to stay **syntactically and
semantically VALID** so the oracle emits a complete `pan.*`.

Feature set
-----------
By default it combines features the port is BYTE-EXACT on (see
`crates/spin-pangen/tests/stagek_oracle.rs` + plan §4): scalars incl. unsigned
bitfields / bool, mtype, typedef structs (+ nested + scalar-array fields +
nested struct-ARRAY fields, §3.13-tail/M7.5b) + struct arrays, channels
(async/rendezvous) + channel arrays + chan params,
send/recv (store/const/eval/sink), random `??` recv, `unless`, atomic/d_step,
if/do/for-range/select, remote refs (`P[i]@L` / `P[i]:v`), priorities,
`provided`, xr/xs, hidden vars, and LTL / never / trace claims incl.
temporal-in-expression forms.

It **steers around KNOWN OPEN issues** (plans/HARNESS-FINDINGS.md) so a diff is
ALWAYS a real bug — with opt-in knobs to re-enable them (non-vacuity levers):

  * GENFUZZ_EMBEDDED_C=1   include side-effect-free embedded C (c_expr/c_code).
                           OFF by default — finding #002 (dead-var resets not
                           gated on has_code) makes it diverge on most models.
  * GENFUZZ_FORIN_ARRAY=1  include `for (x in ARRAY)`. OFF by default — finding
                           #001 (array not auto-hidden) makes it diverge.

It always avoids constructs that are documented clean-bail deferrals or invalid
input: `d_step` interacting with `unless` (§3.4), chan fields inside typedefs
(the fuzzer's typedefs are chan-free — struct-field channels are covered by the
stagek probes, not here), `run` of a struct param with an array field (invalid),
and remote-ref loop bounds (§3.9).
"""
import os
import random
import sys

INT_TYPES = ["bit", "byte", "short", "int", "bool"]
CTRL_TYPES = ("byte", "short", "int")            # valid for/select control vars
# `bool` is a 1-bit type in SPIN, so it (like `bit`) "cannot be hidden".
HIDEABLE_SCALAR = ("byte", "short", "int")

INCLUDE_EMBEDDED_C = os.environ.get("GENFUZZ_EMBEDDED_C", "0") == "1"
INCLUDE_FORIN_ARRAY = os.environ.get("GENFUZZ_FORIN_ARRAY", "0") == "1"
# `priority` and `unless` are valid closed features with OPEN divergences on novel
# models (plans/HARNESS-FINDINGS.md #004 + #005), so they are opt-in like the two
# above — keeping the default generator a clean zero-diff gate.
INCLUDE_PRIORITY = os.environ.get("GENFUZZ_PRIORITY", "0") == "1"
INCLUDE_UNLESS = os.environ.get("GENFUZZ_UNLESS", "0") == "1"


class Gen:
    def __init__(self, seed):
        self.r = random.Random(seed)
        self._ctr = {}
        self.lines = []
        self.mtypes = []
        self.typedefs = []
        self.remote_targets = []   # {name, ninst, label|None, var|None}
        self.g_int = []            # global int lvalue reference strings
        self.g_mt = []             # global mtype lvalue reference strings
        self.g_chan = []           # (ref, sig) global channels (all, incl. array elems)
        self.g_simple_chans = []   # (name, sig) simple global chan VARS (run-arg capable)
        self.g_struct_vars = []    # (name, typedef) global struct VARS (run-arg capable)
        self.g_arrays = []         # scalar-array names (for GENFUZZ_FORIN_ARRAY)
        self.runnable = []         # [(name, [arg,...])] proctypes to `run` from init
        self.has_mtypes = False

    # -- naming -------------------------------------------------------------
    def uid(self, prefix):
        n = self._ctr.get(prefix, 0)
        self._ctr[prefix] = n + 1
        return f"{prefix}{n}"

    def emit(self, s=""):
        self.lines.append(s)

    # -- small building blocks ---------------------------------------------
    def const(self):
        return str(self.r.randint(0, 12))

    def int_ref(self, scope):
        pool = scope["int"]
        if pool and self.r.random() < 0.6:
            return self.r.choice(pool)
        # `len(chan)` is the ONLY channel status op usable as an integer operand;
        # full/empty/nfull/nempty are boolean predicates (valid only as a
        # standalone guard — see cond()).
        if scope["chan"] and self.r.random() < 0.2:
            ref, _sig = self.r.choice(scope["chan"])
            return f"len({ref})"
        return self.const()

    def int_expr(self, scope, depth=2):
        if depth <= 0 or self.r.random() < 0.45:
            return self.int_ref(scope)
        op = self.r.choice(["+", "-", "*", "&", "|", "^", "<<", ">>"])
        a = self.int_expr(scope, depth - 1)
        b = self.int_expr(scope, depth - 1)
        if op in ("<<", ">>"):
            b = str(self.r.randint(0, 5))
        return f"({a} {op} {b})"

    def remote_cond(self):
        """A remote-ref atom, or None if no valid target exists."""
        vt = [t for t in self.remote_targets if t["var"]]
        lt = [t for t in self.remote_targets if t["label"]]
        if vt and (not lt or self.r.random() < 0.5):
            t = self.r.choice(vt)
            idx = self.r.randint(0, t["ninst"] - 1)
            return f"({t['name']}[{idx}]:{t['var']} == {self.const()})"
        if lt:
            t = self.r.choice(lt)
            idx = self.r.randint(0, t["ninst"] - 1)
            return f"({t['name']}[{idx}]@{t['label']})"
        return None

    def cond(self, scope):
        k = self.r.random()
        if scope["chan"] and k < 0.25:
            ref, _sig = self.r.choice(scope["chan"])
            return f"{self.r.choice(['nempty', 'nfull', 'full', 'empty'])}({ref})"
        if self.remote_targets and k < 0.35:
            rc = self.remote_cond()
            if rc is not None:
                return rc
        op = self.r.choice(["<", "<=", ">", ">=", "==", "!="])
        return f"({self.int_expr(scope, 1)} {op} {self.const()})"

    def mtype_val(self):
        return self.r.choice(self.mtypes)

    # -- declarations -------------------------------------------------------
    def decl_mtypes(self):
        if self.r.random() < 0.55:
            names = [self.uid("E") for _ in range(self.r.randint(2, 4))]
            self.mtypes = names
            self.has_mtypes = True
            self.emit("mtype = { " + ", ".join(names) + " };")

    def struct_fields(self, depth=0):
        nf = self.r.randint(1, 3)
        lines, li, lm = [], [], []
        has_arr = False
        for _ in range(nf):
            f = self.uid("f")
            k = self.r.random()
            if k < 0.2 and depth == 0:
                t = self.r.choice(["byte", "short", "int"])
                nel = self.r.randint(2, 3)
                lines.append(f"\t{t} {f}[{nel}];")
                has_arr = True
                li.append(f".{f}[0]")
            elif k < 0.30 and depth == 0 and self.typedefs:
                plain = [t for t in self.typedefs if not t["has_array"]]
                if plain:
                    td = self.r.choice(plain)
                    lines.append(f"\t{td['name']} {f};")
                    li += [f".{f}{s}" for s in td["leaves_int"]]
                    lm += [f".{f}{s}" for s in td["leaves_mt"]]
                    continue
                t = self.r.choice(INT_TYPES)
                lines.append(f"\t{t} {f};")
                li.append(f".{f}")
            elif k < 0.40 and depth == 0 and self.typedefs:
                # M7.5b: a nested struct-ARRAY field (`In inr[2]`). C's
                # `walk_struct`/`c_struct`/`ini_struct` loop the field's own `nel` at each
                # nesting level; each element's leaves are addressed `.inr[i]<leaf>`.
                plain = [t for t in self.typedefs if not t["has_array"]]
                if plain:
                    td = self.r.choice(plain)
                    nel = self.r.randint(2, 3)
                    lines.append(f"\t{td['name']} {f}[{nel}];")
                    has_arr = True
                    for i in range(nel):
                        li += [f".{f}[{i}]{s}" for s in td["leaves_int"]]
                        lm += [f".{f}[{i}]{s}" for s in td["leaves_mt"]]
                    continue
                t = self.r.choice(INT_TYPES)
                lines.append(f"\t{t} {f};")
                li.append(f".{f}")
            elif self.has_mtypes and k < 0.55:
                lines.append(f"\tmtype {f};")
                lm.append(f".{f}")
            else:
                t = self.r.choice(INT_TYPES)
                lines.append(f"\t{t} {f};")
                li.append(f".{f}")
        return lines, li, lm, has_arr

    def decl_typedefs(self):
        for _ in range(self.r.randint(0, 2)):
            name = self.uid("T")
            body, li, lm, has_arr = self.struct_fields()
            self.emit(f"typedef {name} {{")
            for b in body:
                self.emit(b)
            self.emit("}")
            self.typedefs.append(
                {
                    "name": name,
                    "leaves_int": li,
                    "leaves_mt": lm,
                    "has_array": has_arr,
                    "can_param": not has_arr,   # array field in a param struct is invalid
                }
            )

    def chan_sig(self):
        sig = []
        for _ in range(self.r.randint(1, 3)):
            sig.append("mtype" if (self.has_mtypes and self.r.random() < 0.4) else "int")
        return sig

    def sig_text(self, sig):
        return ", ".join(
            "mtype" if s == "mtype" else self.r.choice(["byte", "short", "int"]) for s in sig
        )

    def decl_globals(self):
        for _ in range(self.r.randint(1, 4)):
            k = self.r.random()
            want_hidden = self.r.random() < 0.15
            if k < 0.4:
                t = self.r.choice(INT_TYPES)
                name = self.uid("g")
                if t == "int" and self.r.random() < 0.25:
                    w = self.r.randint(2, 6)
                    hid = "hidden " if want_hidden else ""
                    init = f" = {self.r.randint(0, (1 << w) - 1)}" if self.r.random() < 0.5 else ""
                    self.emit(f"{hid}unsigned {name} : {w}{init};")
                    if not want_hidden:
                        self.g_int.append(name)
                else:
                    hidden = want_hidden and t in HIDEABLE_SCALAR
                    hid = "hidden " if hidden else ""
                    init = f" = {self.r.randint(0, 20)}" if self.r.random() < 0.5 else ""
                    self.emit(f"{hid}{t} {name}{init};")
                    if not hidden:
                        self.g_int.append(name)
            elif self.has_mtypes and k < 0.5:
                name = self.uid("g")
                hid = "hidden " if want_hidden else ""
                init = f" = {self.mtype_val()}" if self.r.random() < 0.5 else ""
                self.emit(f"{hid}mtype {name}{init};")
                if not want_hidden:
                    self.g_mt.append(name)
            elif k < 0.6:
                t = self.r.choice(["byte", "short", "int"])
                name = self.uid("g")
                nel = self.r.randint(2, 4)
                hid = "hidden " if want_hidden else ""
                self.emit(f"{hid}{t} {name}[{nel}];")
                if not want_hidden:
                    self.g_arrays.append(name)
                    for i in range(min(nel, 2)):
                        self.g_int.append(f"{name}[{i}]")
            elif self.typedefs and k < 0.75:
                td = self.r.choice(self.typedefs)
                name = self.uid("g")
                hid = "hidden " if want_hidden else ""
                # array of a plain (chan-free, our typedefs never carry chans) struct
                if (not td["has_array"]) and self.r.random() < 0.35:
                    nel = self.r.randint(2, 3)
                    self.emit(f"{hid}{td['name']} {name}[{nel}];")
                    if not want_hidden:
                        self.g_int += [f"{name}[0]{s}" for s in td["leaves_int"]]
                        self.g_mt += [f"{name}[0]{s}" for s in td["leaves_mt"]]
                else:
                    self.emit(f"{hid}{td['name']} {name};")
                    if not want_hidden:
                        self.g_int += [f"{name}{s}" for s in td["leaves_int"]]
                        self.g_mt += [f"{name}{s}" for s in td["leaves_mt"]]
                        if td["can_param"]:
                            self.g_struct_vars.append((name, td))
            else:
                name = self.uid("c")
                sig = self.chan_sig()
                slots = 0 if self.r.random() < 0.25 else self.r.randint(1, 3)
                if self.r.random() < 0.25:
                    nel = self.r.randint(2, 3)
                    self.emit(f"chan {name}[{nel}] = [{slots}] of {{ {self.sig_text(sig)} }};")
                    for i in range(nel):
                        self.g_chan.append((f"{name}[{i}]", sig))
                else:
                    self.emit(f"chan {name} = [{slots}] of {{ {self.sig_text(sig)} }};")
                    self.g_chan.append((name, sig))
                    self.g_simple_chans.append((name, sig))

    # -- statements ---------------------------------------------------------
    def base_scope(self):
        return {
            "int": list(self.g_int),
            "mt": list(self.g_mt),
            "chan": list(self.g_chan),
            "ctrl": [],
            "arrays": list(self.g_arrays),
        }

    def send_args(self, sig, scope):
        out = []
        for s in sig:
            out.append(self.mtype_val() if s == "mtype" else self.int_expr(scope, 1))
        return ", ".join(out)

    def recv_args(self, sig, scope):
        out = []
        for s in sig:
            k = self.r.random()
            if s == "mtype":
                if k < 0.35:
                    out.append(self.mtype_val())
                elif scope["mt"] and k < 0.7:
                    out.append(self.r.choice(scope["mt"]))
                else:
                    out.append("_")
            else:
                if scope["int"] and k < 0.5:
                    v = self.r.choice(scope["int"])
                    out.append(f"eval({v})" if self.r.random() < 0.3 else v)
                elif k < 0.75:
                    out.append(self.const())
                else:
                    out.append("_")
        return ", ".join(out)

    def stmt(self, scope, ctx, indent):
        pad = "\t" * indent
        k = self.r.random()
        L = self.lines
        in_dstep = "dstep" in ctx

        if scope["int"] and k < 0.18:
            L.append(f"{pad}{self.r.choice(scope['int'])} = {self.int_expr(scope, 2)};")
        elif scope["mt"] and self.has_mtypes and k < 0.26:
            L.append(f"{pad}{self.r.choice(scope['mt'])} = {self.mtype_val()};")
        elif k < 0.36:
            fmt = " ".join("%d" for _ in range(self.r.randint(1, 2)))
            n = len(fmt.split())
            args = ", ".join(self.int_expr(scope, 1) for _ in range(n))
            L.append(f'{pad}printf("{fmt}\\n", {args});')
        elif scope["mt"] and k < 0.40:
            L.append(f"{pad}printm({self.r.choice(scope['mt'])});")
        elif k < 0.48:
            L.append(f"{pad}assert({self.cond(scope)});")
        elif scope["chan"] and k < 0.62:
            ref, sig = self.r.choice(scope["chan"])
            if self.r.random() < 0.5:
                L.append(f"{pad}{ref} ! {self.send_args(sig, scope)};")
            else:
                rr = self.r.random()
                if rr < 0.4:
                    L.append(f"{pad}{ref} ?? {self.recv_args(sig, scope)};")
                elif rr < 0.6:
                    L.append(f"{pad}{ref} ?? <{self.recv_args(sig, scope)}>;")
                else:
                    L.append(f"{pad}{ref} ? {self.recv_args(sig, scope)};")
        elif k < 0.74:
            self.stmt_if_do(scope, ctx, indent)
        elif k < 0.82 and not in_dstep:
            self.stmt_loop(scope, ctx, indent)
        elif k < 0.9:
            self.stmt_block(scope, ctx, indent)
        elif k < 0.95 and not in_dstep and INCLUDE_UNLESS:
            self.stmt_unless(scope, ctx, indent)
        else:
            L.append(f"{pad}skip;")

    def stmt_if_do(self, scope, ctx, indent):
        pad = "\t" * indent
        kw = self.r.choice(["if", "do"])
        self.lines.append(f"{pad}{kw}")
        for _ in range(self.r.randint(1, 3)):
            self.lines.append(f"{pad}:: {self.cond(scope)} ->")
            self.stmt(scope, ctx, indent + 1)
            if kw == "do" and self.r.random() < 0.5:
                self.lines.append(f"{pad}\tbreak;")
        self.lines.append(f"{pad}:: else ->")
        self.lines.append(f"{pad}\t{'break' if kw == 'do' else 'skip'};")
        self.lines.append(f"{pad}{'od' if kw == 'do' else 'fi'};")

    def stmt_loop(self, scope, ctx, indent):
        """for (i : lo..hi) / select(i : lo..hi) / (opt-in) for (i in ARRAY)."""
        pad = "\t" * indent
        if not scope["ctrl"]:
            self.lines.append(f"{pad}skip;")
            return
        ctrl = self.r.choice(scope["ctrl"])
        # The body sees a scope WITHOUT `ctrl` in its control pool: reusing the same
        # variable as a nested for/select control var is valid but degenerate and
        # diverges on src_ln (plans/HARNESS-FINDINGS.md #005).
        body_scope = dict(scope)
        body_scope["ctrl"] = [c for c in scope["ctrl"] if c != ctrl]
        if INCLUDE_FORIN_ARRAY and scope["arrays"] and self.r.random() < 0.4:
            arr = self.r.choice(scope["arrays"])           # finding #001 lever
            self.lines.append(f"{pad}for ({ctrl} in {arr}) {{")
            self.stmt(body_scope, ctx, indent + 1)
            self.lines.append(f"{pad}}}")
            return
        lo = self.r.randint(0, 2)
        hi = lo + self.r.randint(1, 4)
        if self.r.random() < 0.5:
            self.lines.append(f"{pad}for ({ctrl} : {lo} .. {hi}) {{")
            self.stmt(body_scope, ctx, indent + 1)
            self.lines.append(f"{pad}}}")
        else:
            self.lines.append(f"{pad}select({ctrl} : {lo} .. {hi});")

    def plain_cond(self, scope):
        """A relational condition with NO remote ref (remote refs are invalid in
        d_step) and no bare i/o guard."""
        op = self.r.choice(["<", "<=", ">", ">=", "==", "!="])
        return f"({self.int_expr(scope, 1)} {op} {self.const()})"

    def simple_stmt(self, scope, indent):
        """A non-control-flow statement, safe inside a d_step (no jumps/breaks, no
        remote refs)."""
        pad = "\t" * indent
        k = self.r.random()
        if scope["int"] and k < 0.35:
            self.lines.append(f"{pad}{self.r.choice(scope['int'])} = {self.int_expr(scope, 2)};")
        elif scope["mt"] and self.has_mtypes and k < 0.45:
            self.lines.append(f"{pad}{self.r.choice(scope['mt'])} = {self.mtype_val()};")
        elif k < 0.6:
            self.lines.append(f'{pad}printf("%d\\n", {self.int_expr(scope, 1)});')
        elif k < 0.72:
            self.lines.append(f"{pad}assert({self.plain_cond(scope)});")
        elif scope["chan"] and k < 0.9:
            ref, sig = self.r.choice(scope["chan"])
            if self.r.random() < 0.5:
                self.lines.append(f"{pad}{ref} ! {self.send_args(sig, scope)};")
            else:
                self.lines.append(f"{pad}{ref} ? {self.recv_args(sig, scope)};")
        else:
            self.lines.append(f"{pad}skip;")

    def stmt_block(self, scope, ctx, indent):
        pad = "\t" * indent
        kinds = ["atomic", "d_step", "block"]
        # M7.5f closed all four `d_step`/`atomic` × `unless` shapes (direct/labeled
        # atomic, direct/labeled d_step, unless-inside-d_step) byte-exact, so the old
        # `no_dstep` steer around `d_step {…} unless …` is gone — the unless normal body
        # may now be a `d_step`. The ONE d_step×unless shape still bailed is a MID-STREAM
        # `unless` inside a d_step body (C's `putCode` `e->sub` fan-out, dstep.c:397); that
        # cannot arise here because a d_step body is built from `simple_stmt` (never an
        # `unless`), so the generator's "a diff is always a real bug" invariant holds.
        kind = self.r.choice(kinds)
        if kind == "d_step":
            # d_step forbids jumps (break/goto) and misplaced control flow; keep its
            # body to simple straight-line statements (control-flow d_steps are
            # covered byte-exact by stagek_oracle.rs's dstep probes). The FIRST
            # statement is a putcode-handled kind (assign/skip) so we avoid the
            # putcode default-arm token gap (plans/HARNESS-FINDINGS.md #003).
            self.lines.append(f"{pad}d_step {{")
            # M2 (finding 011) coverage: sometimes the d_step's FIRST element is a nested
            # block, optionally followed by a trailing statement — the `d_step { {…} stmt }`
            # goto-to-tail shape (commit bc8465b). A block is a putcode-handled first
            # element (M2/016 fixed), so this stays byte-exact. Otherwise the first element
            # is an assign/skip (a putcode-handled kind, avoiding the #003 default-arm gap).
            if self.r.random() < 0.25:
                self.lines.append(f"{pad}\t{{")
                for _ in range(self.r.randint(1, 2)):
                    self.simple_stmt(scope, indent + 2)
                self.lines.append(f"{pad}\t}}")
            elif scope["int"]:
                self.lines.append(
                    f"{pad}\t{self.r.choice(scope['int'])} = {self.int_expr(scope, 1)};"
                )
            else:
                self.lines.append(f"{pad}\tskip;")
            for _ in range(self.r.randint(0, 2)):
                self.simple_stmt(scope, indent + 1)
            self.lines.append(f"{pad}}}")
            return
        self.lines.append(f"{pad}atomic {{" if kind == "atomic" else f"{pad}{{")
        for _ in range(self.r.randint(1, 2)):
            self.stmt(scope, ctx, indent + 1)
        self.lines.append(f"{pad}}}")

    def stmt_unless(self, scope, ctx, indent):
        pad = "\t" * indent
        self.lines.append(f"{pad}{{")
        # The normal body may now be a `d_step`/`atomic`/block/nested-unless — all of the
        # `× unless` shapes are ported byte-exact (M7.5f). A d_step body is `simple_stmt`
        # (no nested unless), so the still-unported mid-stream-unless-in-d_step fan-out
        # cannot be generated.
        self.stmt(scope, ctx, indent + 1)
        self.lines.append(f"{pad}}}")
        self.lines.append(f"{pad}unless")
        self.lines.append(f"{pad}{{ {self.cond(scope)} -> skip }}")

    def stmt_embedded_c(self, scope, indent):
        pad = "\t" * indent
        if self.r.random() < 0.5:
            # c_expr guard — MUST be side-effect-free (else the oracle fatals).
            self.lines.append(f"{pad}c_expr {{ 1 }};")
        else:
            self.lines.append(f"{pad}c_code {{ int _cz = 0; (void) _cz; }};")

    # -- proctypes ----------------------------------------------------------
    def local_array_list_decl(self, scope, indent):
        """A local array declared with a `= {list}` initialiser AFTER the first body
        statement — i.e. at `!initialization_ok` (§3.15 / M7.5a, closed). C
        `non_fatal`-warns ("cannot use an array list initializer here") but STILL emits
        an inline `a[0] = ,list` element (spin.y:447) + keeps the startup list-init, so
        the oracle writes a complete pan.* (exit 1). gen_fuzz compares it: its reject
        check is an EMPTY pan.c, not the exit code, and it strips `Error:`/`warning:`
        from gen.txt. A closed feature, so default-on (part of the zero-diff gate)."""
        pad = "\t" * indent
        t = self.r.choice(["byte", "short", "int"])
        name = self.uid("l")
        nel = self.r.randint(1, 4)
        # Vary the list length vs `nel` to exercise all three C shapes (review F1-F4):
        # a SINGLE value `{c}` is a bare CONST (broadcast), a SHORT list reuses the last
        # value for trailing slots, and a full-length list is one-per-slot.
        nvals = self.r.randint(1, nel)
        vals = ", ".join(str(self.r.randint(0, 20)) for _ in range(nvals))
        self.emit(f"{pad}{t} {name}[{nel}] = {{{vals}}};")
        # Let later statements read the first elements. Kept OUT of scope["arrays"] so
        # the opt-in `for (x in ARRAY)` knob (finding #001) can't pick it up.
        for i in range(min(nel, 2)):
            scope["int"].append(f"{name}[{i}]")

    def gen_proctype(self):
        name = self.uid("P")
        ninst = self.r.randint(1, 2)
        params = []
        run_args = []          # concrete args to pass in `run` (parallel to params)
        needs_run = False      # chan/struct params force an explicit `run` (arity)
        pscope_int, pscope_mt, pscope_chan, pscope_ctrl = [], [], [], []
        for _ in range(self.r.randint(0, 2)):
            pk = self.r.random()
            pn = self.uid("p")
            if pk < 0.4:
                t = self.r.choice(["byte", "short", "int"])
                params.append(f"{t} {pn}")
                pscope_int.append(pn)
                pscope_ctrl.append(pn)
                run_args.append(self.const())
            elif self.has_mtypes and pk < 0.55:
                params.append(f"mtype {pn}")
                pscope_mt.append(pn)
                run_args.append(self.mtype_val())
            elif pk < 0.75 and self.g_simple_chans:
                # a chan param needs an explicit `run P(concrete_chan)` so the oracle
                # can resolve the message arity; reuse a real global chan's signature.
                gname, gsig = self.r.choice(self.g_simple_chans)
                params.append(f"chan {pn}")
                pscope_chan.append((pn, gsig))
                run_args.append(gname)
                needs_run = True
            elif pk < 0.9 and self.g_struct_vars:
                # a struct param expands to scalar leaves (§3.7); pass a global var.
                gname, td = self.r.choice(self.g_struct_vars)
                params.append(f"{td['name']} {pn}")
                pscope_int += [f"{pn}{s}" for s in td["leaves_int"]]
                pscope_mt += [f"{pn}{s}" for s in td["leaves_mt"]]
                run_args.append(gname)
                needs_run = True
            else:
                t = self.r.choice(["byte", "short", "int"])
                params.append(f"{t} {pn}")
                pscope_int.append(pn)
                pscope_ctrl.append(pn)
                run_args.append(self.const())

        # A proctype with chan/struct params must be run explicitly (never active).
        active = 0 if needs_run else (ninst if self.r.random() < 0.7 else 0)
        hdr = ""
        if active:
            hdr += f"active [{active}] " if active > 1 else "active "
        hdr += f"proctype {name}({'; '.join(params)})"
        # A header `priority N` is only honored for ACTIVE auto-start; on a
        # non-active proctype the oracle ignores it (uses the run weight) —
        # plans/HARNESS-FINDINGS.md #004 — so only attach it when active. Gated
        # opt-in (priority has open divergences on active+run interactions, #005).
        if INCLUDE_PRIORITY and active and self.r.random() < 0.3:
            hdr += f" priority {self.r.randint(1, 5)}"
        if self.g_int and self.r.random() < 0.15:
            hdr += f" provided ({self.r.choice(self.g_int)} >= 0)"
        self.emit(hdr + " {")

        scope = self.base_scope()
        scope["int"] += pscope_int
        scope["mt"] += pscope_mt
        scope["chan"] += pscope_chan
        scope["ctrl"] = list(pscope_ctrl)

        cvar = self.uid("l")
        self.emit(f"\tbyte {cvar};")
        scope["int"].append(cvar)
        scope["ctrl"].append(cvar)
        for _ in range(self.r.randint(0, 2)):
            lt = self.r.choice(INT_TYPES)
            ln = self.uid("l")
            self.emit(f"\t{lt} {ln};")
            scope["int"].append(ln)
            if lt in CTRL_TYPES:
                scope["ctrl"].append(ln)

        rvar = None
        if self.r.random() < 0.5:
            rvar = self.uid("l")
            self.emit(f"\tbyte {rvar};")
            scope["int"].append(rvar)
            scope["ctrl"].append(rvar)

        if needs_run or self.r.random() < 0.4:
            self.runnable.append((name, run_args))

        rlabel = None
        if self.r.random() < 0.5:
            rlabel = self.uid("RL")
            self.emit(f"\t{rlabel}: skip;")

        for si in range(self.r.randint(2, 5)):
            if INCLUDE_EMBEDDED_C and self.r.random() < 0.2:
                self.stmt_embedded_c(scope, 1)
            else:
                self.stmt(scope, set(), 1)
            # After the first body statement `init_ok` is false; sometimes declare a
            # local array with a `= {list}` initialiser here (M7.5a, closed feature).
            if si == 0 and self.r.random() < 0.3:
                self.local_array_list_decl(scope, 1)
        self.emit("}")
        self.remote_targets.append(
            {"name": name, "ninst": max(ninst, active or 1), "label": rlabel, "var": rvar}
        )
        return name

    def gen_init(self):
        self.emit("init {")
        scope = self.base_scope()
        cvar = self.uid("l")
        self.emit(f"\tbyte {cvar};")
        scope["int"].append(cvar)
        scope["ctrl"].append(cvar)
        # Run the proctypes that need concrete args (chan/struct params) plus a few
        # extras, with type-matched actuals.
        if self.runnable:
            self.emit("\tatomic {")
            for pname, args in self.runnable:
                # an explicit run priority (honored as the process's weight)
                rp = (
                    f" priority {self.r.randint(1, 5)}"
                    if (INCLUDE_PRIORITY and self.r.random() < 0.3)
                    else ""
                )
                self.emit(f"\t\trun {pname}({', '.join(args)}){rp};")
            self.emit("\t}")
        for _ in range(self.r.randint(1, 3)):
            self.stmt(scope, set(), 1)
        self.emit("}")

    # -- claims -------------------------------------------------------------
    def ltl_atom(self):
        k = self.r.random()
        cand = [t for t in self.remote_targets if t["var"]]
        if cand and k < 0.25:
            t = self.r.choice(cand)
            idx = self.r.randint(0, t["ninst"] - 1)
            return f"({t['name']}[{idx}]:{t['var']} == {self.const()})"
        if self.g_mt and self.has_mtypes and k < 0.4:
            return f"({self.r.choice(self.g_mt)} == {self.mtype_val()})"
        if self.g_int:
            op = self.r.choice(["<", "<=", ">", ">=", "==", "!="])
            return f"({self.r.choice(self.g_int)} {op} {self.const()})"
        return f"({self.const()} == {self.const()})"

    def ltl_formula(self, depth):
        if depth <= 0 or self.r.random() < 0.3:
            return self.ltl_atom()
        k = self.r.random()
        if k < 0.35:
            return f"{self.r.choice(['[]', '<>', '!', 'X'])} ({self.ltl_formula(depth - 1)})"
        if k < 0.7:
            op = self.r.choice(["U", "V", "->", "<->", "&&", "||"])
            return f"({self.ltl_formula(depth - 1)} {op} {self.ltl_formula(depth - 1)})"
        # temporal-in-expression mixing (the pc10 render path).
        op = self.r.choice(["&", "|", "^", "==", "!="])
        return f"({self.ltl_formula(depth - 1)} {op} {self.ltl_formula(depth - 1)})"

    def gen_claims(self):
        for _ in range(self.r.randint(0, 2)):
            k = self.r.random()
            if k < 0.7:
                self.emit(f"ltl {self.uid('q')} {{ {self.ltl_formula(self.r.randint(1, 3))} }}")
            elif self.g_int:
                self.emit(f"ltl {self.uid('q')} {{ [] {self.ltl_atom()} }}")
        if self.g_chan and self.r.random() < 0.25:
            ref, sig = self.r.choice(self.g_chan)
            kw = self.r.choice(["trace", "notrace"])
            self.emit(f"{kw} {{")
            self.emit("\tdo")
            self.emit(f"\t:: {ref} ! {self.send_args(sig, self.base_scope())}")
            self.emit("\tod")
            self.emit("}")

    # -- top ---------------------------------------------------------------
    def build(self):
        self.decl_mtypes()
        self.decl_typedefs()
        self.decl_globals()
        for _ in range(self.r.randint(1, 3)):
            self.gen_proctype()
        # init is required whenever a proctype must be run explicitly (chan/struct
        # params); otherwise it's optional.
        if self.runnable or self.r.random() < 0.7:
            self.gen_init()
        self.gen_claims()
        return "\n".join(self.lines) + "\n"


def main():
    if len(sys.argv) < 3:
        sys.stderr.write("usage: genmodel_gen.py <seed> <count> [outdir]\n")
        sys.exit(2)
    seed = int(sys.argv[1])
    count = int(sys.argv[2])
    outdir = sys.argv[3] if len(sys.argv) > 3 else None
    if outdir:
        os.makedirs(outdir, exist_ok=True)
    for i in range(count):
        model = Gen(seed * 1_000_003 + i).build()
        if outdir:
            with open(os.path.join(outdir, f"m{seed}_{i:05d}.pml"), "w") as fh:
                fh.write(model)
        else:
            print(f"// ===== model {seed}_{i} =====")
            print(model)


if __name__ == "__main__":
    main()
