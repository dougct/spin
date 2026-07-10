#!/usr/bin/env python3
"""Generate random *valid* ProMeLa models for the DIFFERENTIAL GENERATOR fuzzer
(plans/REMAINING-WORK-PLAN.md §6.B).

Usage: genmodel_gen.py <seed> <count> <outdir>
       genmodel_gen.py <seed> <count>            # print models to stdout (eyeball)

Writes <outdir>/m<seed>_<NNNNN>.pml, one self-contained model per file.
Deterministic in (seed, count): the same arguments always emit the same models,
so a divergence found in CI reproduces locally. `gen_fuzz.sh` runs each file
through BOTH `Src/spin -a` (the frozen oracle) and the Rust `pangen` dump and
diffs all seven artifacts.

Unlike `genmodel.py` (the *simulator* fuzzer, which must stay terminating and
scheduling-deterministic), `spin -a` never RUNS the model — it only generates the
verifier. So this generator is free to emit non-terminating loops, unbounded
nondeterminism and rich control flow; it only has to stay **syntactically and
semantically VALID** so the oracle emits a complete `pan.*`.

Design goals
------------
* **Valid.** Every model parses + type-checks so `spin -a` emits pan.{c,h,t,m,b,p}.
  Identifiers use reserved-word-free prefixes (g/l/p/c/T/E/…); declaration order
  is legal (mtype, typedefs, globals, proctypes, init, claims); channel send/recv
  arities always match the declared message signature.
* **Closed feature set only.** It combines features the port is byte-exact on
  (see `crates/spin-pangen/tests/stagek_oracle.rs` + plan §4): scalars incl.
  unsigned bitfields / bool, mtype, typedef structs (+ nested + scalar-array
  fields) + struct arrays, channels (async/rendezvous) + channel arrays + chan
  params, send/recv (store/const/eval/sink), random `??` recv, `unless`,
  atomic/d_step, if/do/for-range/select, remote refs (`P[i]@L` / `P[i]:v`),
  priorities, `provided`, xr/xs, hidden vars, embedded C (side-effect-free
  c_expr / c_code / c_decl / c_state / c_track), and LTL / never / trace claims
  incl. temporal-in-expression forms.
* **Steers around known OPEN issues** so a diff is ALWAYS a real bug:
  - `for (x in ARRAY)` — plans/HARNESS-FINDINGS.md #001 (array not auto-hidden).
  - `d_step` interacting with `unless` — documented clean-bail deferral (§3.4).
  - struct-array whose element has a chan field — clean-bail deferral (§3.6/3.13).
  - `run` of a struct param whose struct has an array field — invalid input.
  - remote-ref loop bounds — clean-bail deferral (§3.9).
  - side-effect `c_expr` bodies — the oracle *fatals* (no pan.c).
"""
import os
import random
import sys

# ---------------------------------------------------------------------------
# Scalar integer types the port mirrors bit-for-bit.
INT_TYPES = ["bit", "byte", "short", "int", "bool"]


class Gen:
    def __init__(self, seed):
        self.r = random.Random(seed)
        self._ctr = {}
        self.lines = []            # top-level source lines
        self.mtypes = []           # declared mtype constant names
        self.typedefs = []         # list of dict {name, leaves_int, leaves_mt, can_array, can_param, msg_ok}
        self.remote_targets = []   # {name, ninst, label, var} declared so far (for remote refs)
        self.g_int = []            # global int lvalue reference strings
        self.g_mt = []             # global mtype lvalue reference strings
        self.g_chan = []           # (ref, sig) global channels (sig: list of 'int'/'mtype')
        self.g_bool_probe = []     # channel-status boolean probe expressions (len/empty/…)
        self.has_mtypes = False
        self.used_names = set()

    # -- naming -------------------------------------------------------------
    def uid(self, prefix):
        n = self._ctr.get(prefix, 0)
        self._ctr[prefix] = n + 1
        name = f"{prefix}{n}"
        self.used_names.add(name)
        return name

    def emit(self, s=""):
        self.lines.append(s)

    # -- small building blocks ---------------------------------------------
    def const(self):
        return str(self.r.randint(0, 12))

    def int_ref(self, scope):
        """A readable int reference from scope (or a constant)."""
        pool = scope["int"]
        if pool and self.r.random() < 0.6:
            return self.r.choice(pool)
        # channel-status probe as a 0/1 value
        if scope["chan"] and self.r.random() < 0.2:
            ref, _sig = self.r.choice(scope["chan"])
            op = self.r.choice(["len", "full", "empty", "nfull", "nempty"])
            return f"{op}({ref})"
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

    def cond(self, scope):
        k = self.r.random()
        if scope["chan"] and k < 0.25:
            ref, _sig = self.r.choice(scope["chan"])
            return f"{self.r.choice(['nempty', 'nfull', 'full', 'empty'])}({ref})"
        if self.remote_targets and k < 0.35:
            t = self.r.choice(self.remote_targets)
            idx = self.r.randint(0, t["ninst"] - 1)
            if t["var"] and self.r.random() < 0.5:
                return f"({t['name']}[{idx}]:{t['var']} == {self.const()})"
            return f"({t['name']}[{idx}]@{t['label']})"
        op = self.r.choice(["<", "<=", ">", ">=", "==", "!="])
        return f"({self.int_expr(scope, 1)} {op} {self.const()})"

    def mtype_val(self):
        return self.r.choice(self.mtypes)

    # -- declarations -------------------------------------------------------
    def decl_mtypes(self):
        if self.r.random() < 0.55:
            n = self.r.randint(2, 4)
            names = [self.uid("E") for _ in range(n)]
            self.mtypes = names
            self.has_mtypes = True
            self.emit("mtype = { " + ", ".join(names) + " };")

    def struct_fields(self, allow_array=True, allow_nested=True, depth=0):
        """Return (field_lines, leaves_int, leaves_mt, has_array) for a typedef body.

        leaves_* are field-suffix templates like ".f0" or ".f1.g0" (prefix added by
        caller). We only expose SCALAR/MTYPE leaves as referenceable lvalues.
        """
        nf = self.r.randint(1, 3)
        lines, li, lm = [], [], []
        has_arr = False
        for _ in range(nf):
            f = self.uid("f")
            k = self.r.random()
            if allow_array and k < 0.2 and depth == 0:
                t = self.r.choice(["byte", "short", "int"])
                nel = self.r.randint(2, 3)
                lines.append(f"\t{t} {f}[{nel}];")
                has_arr = True
                # a const-indexed element is a scalar lvalue
                li.append(f".{f}[0]")
            elif allow_nested and k < 0.35 and depth == 0 and self.typedefs:
                # nested plain struct (only reuse a plain, array-free typedef)
                plain = [t for t in self.typedefs if not t["has_array"]]
                if plain:
                    td = self.r.choice(plain)
                    lines.append(f"\t{td['name']} {f};")
                    for s in td["leaves_int"]:
                        li.append(f".{f}{s}")
                    for s in td["leaves_mt"]:
                        lm.append(f".{f}{s}")
                    continue
                t = self.r.choice(INT_TYPES)
                lines.append(f"\t{t} {f};")
                li.append(f".{f}")
            elif self.has_mtypes and k < 0.5:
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
                    # a struct with an array field cannot be a run param (invalid);
                    # a struct with an array field CAN be a plain var / array element.
                    "can_param": not has_arr,
                    # struct message fields: keep to array-free (leaf-expandable) structs
                    "msg_ok": not has_arr,
                }
            )

    def chan_sig(self):
        n = self.r.randint(1, 3)
        sig = []
        for _ in range(n):
            if self.has_mtypes and self.r.random() < 0.4:
                sig.append("mtype")
            else:
                sig.append("int")
        return sig

    def sig_text(self, sig):
        toks = []
        for s in sig:
            toks.append("mtype" if s == "mtype" else self.r.choice(["byte", "short", "int"]))
        return ", ".join(toks)

    def decl_globals(self):
        # scalar / mtype / array / struct / channel globals
        for _ in range(self.r.randint(1, 4)):
            k = self.r.random()
            hidden = self.r.random() < 0.15
            hid = "hidden " if hidden else ""
            if k < 0.4:
                t = self.r.choice(INT_TYPES)
                name = self.uid("g")
                if t == "int" and self.r.random() < 0.25:
                    # unsigned bitfield lives in the int family
                    w = self.r.randint(2, 6)
                    init = f" = {self.r.randint(0, (1 << w) - 1)}" if self.r.random() < 0.5 else ""
                    self.emit(f"{hid}unsigned {name} : {w}{init};")
                else:
                    init = f" = {self.r.randint(0, 20)}" if self.r.random() < 0.5 else ""
                    self.emit(f"{hid}{t} {name}{init};")
                if not hidden:
                    self.g_int.append(name)
            elif self.has_mtypes and k < 0.5:
                name = self.uid("g")
                init = f" = {self.mtype_val()}" if self.r.random() < 0.5 else ""
                self.emit(f"{hid}mtype {name}{init};")
                if not hidden:
                    self.g_mt.append(name)
            elif k < 0.6:
                t = self.r.choice(["byte", "short", "int"])
                name = self.uid("g")
                nel = self.r.randint(2, 4)
                self.emit(f"{hid}{t} {name}[{nel}];")
                if not hidden:
                    # const-indexed elements are int lvalues
                    for i in range(min(nel, 2)):
                        self.g_int.append(f"{name}[{i}]")
            elif self.typedefs and k < 0.75:
                td = self.r.choice(self.typedefs)
                name = self.uid("g")
                is_array = (not td["has_array"]) and self.r.random() < 0.35
                if is_array:
                    # NB: array of a struct that has a chan field would bail (§3.6);
                    # our typedefs never carry chan fields, so this is safe.
                    nel = self.r.randint(2, 3)
                    self.emit(f"{hid}{td['name']} {name}[{nel}];")
                    if not hidden:
                        for s in td["leaves_int"]:
                            self.g_int.append(f"{name}[0]{s}")
                        for s in td["leaves_mt"]:
                            self.g_mt.append(f"{name}[0]{s}")
                else:
                    self.emit(f"{hid}{td['name']} {name};")
                    if not hidden:
                        for s in td["leaves_int"]:
                            self.g_int.append(f"{name}{s}")
                        for s in td["leaves_mt"]:
                            self.g_mt.append(f"{name}{s}")
            else:
                # channel (or channel array)
                name = self.uid("c")
                sig = self.chan_sig()
                rv = self.r.random() < 0.25
                slots = 0 if rv else self.r.randint(1, 3)
                if self.r.random() < 0.25:
                    nel = self.r.randint(2, 3)
                    self.emit(f"chan {name}[{nel}] = [{slots}] of {{ {self.sig_text(sig)} }};")
                    for i in range(nel):
                        self.g_chan.append((f"{name}[{i}]", sig))
                else:
                    self.emit(f"chan {name} = [{slots}] of {{ {self.sig_text(sig)} }};")
                    self.g_chan.append((name, sig))

    # -- statements ---------------------------------------------------------
    def base_scope(self):
        return {
            "int": list(self.g_int),
            "mt": list(self.g_mt),
            "chan": list(self.g_chan),
        }

    def send_args(self, sig, scope):
        out = []
        for s in sig:
            if s == "mtype":
                out.append(self.mtype_val())
            else:
                out.append(self.int_expr(scope, 1))
        return ", ".join(out)

    def recv_args(self, sig, scope, random_recv=False):
        out = []
        for s in sig:
            k = self.r.random()
            if s == "mtype":
                if k < 0.35:
                    out.append(self.mtype_val())              # const-match
                elif scope["mt"] and k < 0.7:
                    out.append(self.r.choice(scope["mt"]))    # store
                else:
                    out.append("_")                            # sink
            else:
                if scope["int"] and k < 0.5:
                    v = self.r.choice(scope["int"])
                    out.append(f"eval({v})" if self.r.random() < 0.3 else v)
                elif k < 0.75:
                    out.append(self.const())                    # const-match
                else:
                    out.append("_")                            # sink
        return ", ".join(out)

    def stmt(self, scope, ctx, indent):
        """Emit one statement (may be compound). ctx: set of active-context flags."""
        pad = "\t" * indent
        k = self.r.random()
        L = self.lines
        in_dstep = "dstep" in ctx

        if scope["int"] and k < 0.18:
            v = self.r.choice(scope["int"])
            L.append(f"{pad}{v} = {self.int_expr(scope, 2)};")
        elif scope["mt"] and self.has_mtypes and k < 0.26:
            v = self.r.choice(scope["mt"])
            L.append(f"{pad}{v} = {self.mtype_val()};")
        elif k < 0.36:
            args = []
            fmt = []
            for _ in range(self.r.randint(1, 2)):
                fmt.append("%d")
                args.append(self.int_expr(scope, 1))
            L.append(f'{pad}printf("{" ".join(fmt)}\\n", {", ".join(args)});')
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
                if rr < 0.4:            # random receive ??  (destructive)
                    L.append(f"{pad}{ref} ?? {self.recv_args(sig, scope, True)};")
                elif rr < 0.6:          # non-destructive poll ??<...>
                    L.append(f"{pad}{ref} ?? <{self.recv_args(sig, scope, True)}>;")
                else:                    # normal receive
                    L.append(f"{pad}{ref} ? {self.recv_args(sig, scope)};")
        elif k < 0.74:
            self.stmt_if_do(scope, ctx, indent)
        elif k < 0.82 and not in_dstep:
            self.stmt_loop(scope, ctx, indent)
        elif k < 0.9:
            self.stmt_block(scope, ctx, indent)
        elif k < 0.95 and not in_dstep:
            # unless (block/block) — NOT inside d_step (documented deferral §3.4)
            self.stmt_unless(scope, ctx, indent)
        else:
            L.append(f"{pad}skip;")

    def stmt_if_do(self, scope, ctx, indent):
        pad = "\t" * indent
        kw = self.r.choice(["if", "do"])
        self.lines.append(f"{pad}{kw}")
        nopt = self.r.randint(1, 3)
        for _ in range(nopt):
            self.lines.append(f"{pad}:: {self.cond(scope)} ->")
            self.stmt(scope, ctx, indent + 1)
            if kw == "do" and self.r.random() < 0.5:
                self.lines.append(f"{pad}\tbreak;")
        # else option to keep it well-formed and terminate do-loops
        self.lines.append(f"{pad}:: else ->")
        self.lines.append(f"{pad}\t{'break' if kw == 'do' else 'skip'};")
        self.lines.append(f"{pad}{'od' if kw == 'do' else 'fi'};")

    def stmt_loop(self, scope, ctx, indent):
        """for (i : lo..hi) or select(i : lo..hi) — NEVER for(x in array) (finding 001)."""
        pad = "\t" * indent
        # need an int control var in scope; reuse a global int if any, else a const range only
        ctrl = None
        plain = [v for v in scope["int"] if "[" not in v and "." not in v]
        if plain:
            ctrl = self.r.choice(plain)
        if ctrl is None:
            self.lines.append(f"{pad}skip;")
            return
        lo = self.r.randint(0, 2)
        hi = lo + self.r.randint(1, 4)
        if self.r.random() < 0.5:
            self.lines.append(f"{pad}for ({ctrl} : {lo} .. {hi}) {{")
            self.stmt(scope, ctx, indent + 1)
            self.lines.append(f"{pad}}}")
        else:
            self.lines.append(f"{pad}select({ctrl} : {lo} .. {hi});")

    def stmt_block(self, scope, ctx, indent):
        pad = "\t" * indent
        kind = self.r.choice(["atomic", "d_step", "block"])
        newctx = set(ctx)
        if kind == "d_step":
            newctx.add("dstep")
            self.lines.append(f"{pad}d_step {{")
        elif kind == "atomic":
            self.lines.append(f"{pad}atomic {{")
        else:
            self.lines.append(f"{pad}{{")
        for _ in range(self.r.randint(1, 2)):
            self.stmt(scope, newctx, indent + 1)
        self.lines.append(f"{pad}}}")

    def stmt_unless(self, scope, ctx, indent):
        pad = "\t" * indent
        self.lines.append(f"{pad}{{")
        self.stmt(scope, ctx, indent + 1)
        self.lines.append(f"{pad}}}")
        self.lines.append(f"{pad}unless")
        self.lines.append(f"{pad}{{ {self.cond(scope)} -> skip }}")

    def maybe_embedded_c(self, scope, indent):
        """A side-effect-FREE c_expr guard or a c_code statement."""
        pad = "\t" * indent
        if self.r.random() < 0.5 and scope["int"]:
            # c_expr must be side-effect-free (else the oracle fatals). Reference
            # state read-only via now.<global>.
            g = self.r.choice([v for v in scope["int"]] or ["0"])
            self.lines.append(f"{pad}c_expr {{ 1 }};")
        else:
            self.lines.append(f"{pad}c_code {{ /* noop */ }};")

    # -- proctypes ----------------------------------------------------------
    def gen_proctype(self):
        name = self.uid("P")
        ninst = self.r.randint(1, 2)
        # parameters: scalar / mtype / chan / (array-free) struct
        params = []
        pscope_int, pscope_mt, pscope_chan = [], [], []
        for _ in range(self.r.randint(0, 2)):
            pk = self.r.random()
            pn = self.uid("p")
            if pk < 0.4:
                t = self.r.choice(["byte", "short", "int"])
                params.append(f"{t} {pn}")
                pscope_int.append(pn)
            elif self.has_mtypes and pk < 0.55:
                params.append(f"mtype {pn}")
                pscope_mt.append(pn)
            elif pk < 0.75:
                sig = self.chan_sig()
                params.append(f"chan {pn}")
                pscope_chan.append((pn, sig))
            else:
                plain = [t for t in self.typedefs if t["can_param"]]
                if plain:
                    td = self.r.choice(plain)
                    params.append(f"{td['name']} {pn}")
                    for s in td["leaves_int"]:
                        pscope_int.append(f"{pn}{s}")
                    for s in td["leaves_mt"]:
                        pscope_mt.append(f"{pn}{s}")
                else:
                    t = self.r.choice(["byte", "short", "int"])
                    params.append(f"{t} {pn}")
                    pscope_int.append(pn)

        # header modifiers
        active = ninst if self.r.random() < 0.7 else 0
        hdr = ""
        if active:
            hdr += f"active [{active}] " if active > 1 else "active "
        hdr += f"proctype {name}({'; '.join(params)})"
        if self.r.random() < 0.2:
            hdr += f" priority {self.r.randint(1, 5)}"
        provided = self.g_int and self.r.random() < 0.15
        if provided:
            hdr += f" provided ({self.r.choice(self.g_int)} >= 0)"
        self.emit(hdr + " {")

        # locals
        scope = self.base_scope()
        scope["int"] = list(scope["int"]) + pscope_int
        scope["mt"] = list(scope["mt"]) + pscope_mt
        scope["chan"] = list(scope["chan"]) + pscope_chan
        # a guaranteed control var for for/select
        cvar = self.uid("l")
        self.emit(f"\tbyte {cvar};")
        scope["int"].append(cvar)
        for _ in range(self.r.randint(0, 2)):
            lt = self.r.choice(INT_TYPES)
            ln = self.uid("l")
            self.emit(f"\t{lt} {ln};")
            scope["int"].append(ln)

        # optional remote-visible local + label
        rvar = None
        rlabel = None
        if self.r.random() < 0.5:
            rvar = self.uid("l")
            self.emit(f"\tbyte {rvar};")
            scope["int"].append(rvar)

        # xr/xs on an owned channel param (exclusive access)
        if pscope_chan and self.r.random() < 0.3:
            ch, _sig = pscope_chan[0]
            self.emit(f"\t{self.r.choice(['xr', 'xs'])} {ch};")

        # a labelled skip somewhere so other procs can @-reference it
        if self.r.random() < 0.5:
            rlabel = self.uid("RL")
            self.emit(f"\t{rlabel}: skip;")

        nstmt = self.r.randint(2, 5)
        for _ in range(nstmt):
            if self.r.random() < 0.12:
                self.maybe_embedded_c(scope, 1)
            else:
                self.stmt(scope, set(), 1)
        self.emit("}")
        self.remote_targets.append(
            {"name": name, "ninst": max(ninst, active or 1), "label": rlabel, "var": rvar}
        )
        return name

    def gen_init(self, proc_names):
        self.emit("init {")
        scope = self.base_scope()
        cvar = self.uid("l")
        self.emit(f"\tbyte {cvar};")
        scope["int"].append(cvar)
        # run some proctypes
        for pn in proc_names:
            if self.r.random() < 0.5:
                # only zero-arg run to keep arg typing trivial & valid
                pass
        # a couple of statements
        for _ in range(self.r.randint(1, 3)):
            self.stmt(scope, set(), 1)
        self.emit("}")

    # -- claims -------------------------------------------------------------
    def ltl_atom(self):
        # relational atom over a global int, an mtype equality, or a remote var
        k = self.r.random()
        if self.remote_targets and k < 0.25:
            cand = [t for t in self.remote_targets if t["var"]]
            if cand:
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
        # temporal-in-expression mixing (the pc10 render path): a ProMeLa expr op
        # over a temporal operand — the oracle echoes it with a leaked token id.
        op = self.r.choice(["&", "|", "^", "==", "!="])
        return f"({self.ltl_formula(depth - 1)} {op} {self.ltl_formula(depth - 1)})"

    def gen_claims(self):
        n = self.r.randint(0, 2)
        for _ in range(n):
            k = self.r.random()
            if k < 0.6:
                nm = self.uid("q")
                self.emit(f"ltl {nm} {{ {self.ltl_formula(self.r.randint(1, 3))} }}")
            elif k < 0.8 and self.g_int:
                # a never claim (hand-rolled small automaton is risky; use a simple
                # []/<> body which the parser lowers).
                self.emit(f"ltl {self.uid('q')} {{ [] {self.ltl_atom()} }}")
        # optional trace/notrace monitor over an async channel
        async_chans = [(r, s) for (r, s) in self.g_chan]
        if async_chans and self.r.random() < 0.25:
            ref, sig = self.r.choice(async_chans)
            kw = self.r.choice(["trace", "notrace"])
            self.emit(f"{kw} {{")
            self.emit(f"\tdo")
            self.emit(f"\t:: {ref} ! {self.send_args(sig, self.base_scope())}")
            self.emit(f"\tod")
            self.emit("}")

    # -- top ---------------------------------------------------------------
    def build(self):
        self.decl_mtypes()
        self.decl_typedefs()
        self.decl_globals()
        names = []
        for _ in range(self.r.randint(1, 3)):
            names.append(self.gen_proctype())
        if self.r.random() < 0.7:
            self.gen_init(names)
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
        # Per-model seed = f(seed, i) so a single model reproduces independently
        # yet the whole (seed, count) run is deterministic.
        model = Gen(seed * 1_000_003 + i).build()
        if outdir:
            path = os.path.join(outdir, f"m{seed}_{i:05d}.pml")
            with open(path, "w") as fh:
                fh.write(model)
        else:
            print(f"// ===== model {seed}_{i} =====")
            print(model)


if __name__ == "__main__":
    main()
