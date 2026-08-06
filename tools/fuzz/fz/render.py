"""IR -> Promela text.  Several renderers over one IR (FUZZ-V2-PLAN Sec 5.1 (4)).

Styles:

  canonical   ';' separators, two-space indent -- the reference rendering
  arrow       '->' instead of ';' wherever the grammar allows (semi:770)
  noise       whitespace + comment noise injected between tokens
  cpp         integer constants wrapped in generated `#define`s

`canonical` vs `arrow` / `noise` / `cpp` are METAMORPHIC pairs: the oracle must
produce identical `pan.*` for all four (only `#line`/comment-bearing artefacts may
legitimately move, which is why the metamorphic lane compares oracle-to-oracle and
port-to-port first, then cross).  L15 is the only lane that can find a bug without
the oracle disagreeing -- i.e. the port being *self-consistently* wrong.
"""

from __future__ import annotations

import random

from . import ir

STYLES = ("canonical", "arrow", "noise", "cpp")


class Renderer:
    def __init__(self, style: str = "canonical", seed: int = 0):
        self.style = style
        self.rng = random.Random(seed)
        self.defines: dict[int, str] = {}
        self._nd = 0

    # -- helpers ----------------------------------------------------------
    def sep(self) -> str:
        return " -> " if self.style == "arrow" else "; "

    def gap(self) -> str:
        if self.style != "noise":
            return " "
        return self.rng.choice([" ", "  ", "\t", " /* n */ ", "  \t "])

    def num(self, v: int) -> str:
        if self.style != "cpp" or v < 0 or v > 255:
            return str(v)
        if v not in self.defines:
            self._nd += 1
            self.defines[v] = f"K{self._nd}_{v}"
        return self.defines[v]

    # -- expressions ------------------------------------------------------
    def expr(self, n: ir.Node) -> str:
        k = n.kind
        if k == "const":
            return self.num(n.val) if n.val >= 0 else f"({n.val})"
        if k == "mtypeconst":
            return n.name
        if k == "charlit":
            return f"'{n.ch}'"
        if k == "bare":
            return n.word
        if k == "var":
            s = n.name
            if n.index is not None:
                s += f"[{self.expr(n.index)}]"
            for f in n.fields:
                s += f".{f}"
            return s
        if k == "bin":
            return f"({self.expr(n.lhs)}{self.gap()}{n.op}{self.gap()}{self.expr(n.rhs)})"
        if k == "un":
            return f"({n.op}{self.expr(n.e)})"
        if k == "ternary":
            return f"({self.expr(n.c)} -> {self.expr(n.a)} : {self.expr(n.b)})"
        if k == "run":
            args = ",".join(self.expr(a) for a in n.args)
            s = f"run {n.proc}({args})"
            if n.priority:
                s += f" priority {n.priority}"
            return s
        if k == "call1":
            return f"{n.fn}({self.expr(n.e)})"
        if k == "remote":
            idx = f"[{self.expr(n.index)}]" if n.index is not None else ""
            joiner = "@" if n.is_label else ":"
            return f"({n.proc}{idx}{joiner}{n.target})"
        if k == "cexpr":
            return "c_expr { %s }" % n.text
        if k == "eval":
            return f"eval({self.expr(n.e)})"
        raise TypeError(f"render.expr: unhandled {k}")  # pragma: no cover

    # -- statements -------------------------------------------------------
    def stmt(self, n: ir.Node, ind: int) -> list[str]:
        pad = "  " * ind
        k = n.kind
        if k == "assign":
            return [f"{pad}{self.expr(n.lhs)} = {self.expr(n.rhs)}"]
        if k == "incrdecr":
            return [f"{pad}{self.expr(n.var)}{'++' if n.up else '--'}"]
        if k == "send":
            op = "!!" if n.sorted_ else "!"
            if n.paren_form and len(n.args) >= 2:
                head = self.expr(n.args[0])
                rest = ",".join(self.expr(a) for a in n.args[1:])
                return [f"{pad}{self.expr(n.ch)}{op}{head}({rest})"]
            return [f"{pad}{self.expr(n.ch)}{op}{','.join(self.expr(a) for a in n.args)}"]
        if k == "recv":
            # `rarg: '-' CONST %prec UMIN` -- a negative receive argument is NOT
            # parenthesised; `q?(-1),v` is a syntax error while `q?-1,v` parses.
            body = ",".join(
                (str(a.val) if isinstance(a, ir.Const) else self.expr(a)) for a in n.args
            )
            if n.paren_form:
                body = f"({body})"
            op = {"normal": "?", "random": "??", "poll": "?", "rpoll": "??",
                  "sidefree": "?", "rsidefree": "??"}[n.rkind]
            if n.rkind in ("poll", "rpoll"):
                body = f"<{body}>"
            elif n.rkind in ("sidefree", "rsidefree"):
                body = f"[{body}]"
            return [f"{pad}{self.expr(n.ch)}{op}{body}"]
        if k == "print":
            args = "".join(", " + self.expr(a) for a in n.args)
            return [f'{pad}printf("{n.fmt}"{args})']
        if k == "printm":
            return [f"{pad}printm({self.expr(n.arg)})"]
        if k == "assert":
            return [f"{pad}assert({self.expr(n.e)})"]
        if k == "exprstmt":
            return [f"{pad}{self.expr(n.e)}"]
        if k == "word":
            return [f"{pad}{n.word}"]
        if k == "goto":
            return [f"{pad}goto {n.label}"]
        if k == "labelled":
            if n.stmt is None:
                return [f"{pad}{n.label}:"]
            inner = self.stmt(n.stmt, ind)
            inner[0] = f"{pad}{n.label}: {inner[0].lstrip()}"
            return inner
        if k == "branch":
            head = "do" if n.is_do else "if"
            tail = "od" if n.is_do else "fi"
            out = [f"{pad}{head}"]
            for opt in n.opts:
                body = self.seq(opt, ind + 1)
                if body:
                    body[0] = f"{pad}:: {body[0].lstrip()}"
                else:  # pragma: no cover - builder never emits an empty option
                    body = [f"{pad}:: skip"]
                out += body
            out.append(f"{pad}{tail}")
            return out
        if k == "wrapper":
            open_ = {"atomic": "atomic {", "d_step": "d_step {", "block": "{"}[n.wkind]
            return [f"{pad}{open_}"] + self.seq(n.body, ind + 1) + [f"{pad}}}"]
        if k == "unless":
            a = self.stmt(n.normal, ind)
            b = self.stmt(n.escape, ind)
            b[0] = f"{pad}unless {b[0].lstrip()}"
            return a + b
        if k == "forrange":
            semi = " ;" if n.lead_semi else ""
            return (
                [f"{pad}for ({n.var} : {self.expr(n.lo)} .. {self.expr(n.hi)}){semi} {{"]
                + self.seq(n.body, ind + 1)
                + [f"{pad}}}"]
            )
        if k == "forin":
            return (
                [f"{pad}for ({n.var} in {n.arr}) {{"]
                + self.seq(n.body, ind + 1)
                + [f"{pad}}}"]
            )
        if k == "select":
            return [f"{pad}select ({n.var} : {self.expr(n.lo)} .. {self.expr(n.hi)})"]
        if k == "inlinecall":
            actuals = ",".join(self.expr(a) for a in n.actuals)
            lead = f"{self.expr(n.lhs)} = " if n.lhs is not None else ""
            return [f"{pad}{lead}{n.name}({actuals})"]
        if k == "return":
            return [f"{pad}return {self.expr(n.e)}"]
        if k == "ccode":
            return ["%sc_code { %s }" % (pad, n.text)]
        if k == "setpriority":
            return [f"{pad}set_priority({self.expr(n.a)}, {self.expr(n.b)})"]
        if k == "xu":
            return [f"{pad}{n.which} {', '.join(n.chans)}"]
        if k == "decl":
            return [pad + self.decl(n)]
        raise TypeError(f"render.stmt: unhandled {k}")  # pragma: no cover

    def seq(self, s: ir.Seq, ind: int) -> list[str]:
        out: list[str] = []
        lines_per: list[list[str]] = [self.stmt(st, ind) for st in s.stmts]
        for i, block in enumerate(lines_per):
            last = i == len(lines_per) - 1
            if not last:
                # A `->` separator is only legal after a simple statement; after a
                # closing brace / od / fi SPIN accepts both, but keep ';' there so
                # the `arrow` rendering stays inside the grammar.
                simple = len(block) == 1 and not block[-1].rstrip().endswith((":",))
                block[-1] += " ->" if (self.style == "arrow" and simple) else ";"
            out += block
        if self.style == "noise" and out:
            out = [ln + ("  // c" if self.rng.random() < 0.25 else "") for ln in out]
        return out

    # -- declarations -----------------------------------------------------
    def decl(self, d: ir.Decl) -> str:
        t = d.typ
        base = t.base
        if t.subtype:
            base = f"mtype:{t.subtype}"
        s = f"{d.vis} " if d.vis else ""
        s += base
        s += f" {d.name}"
        if t.bits is not None:
            s += f" : {t.bits}"
        if isinstance(d.nel, int):
            s += f"[{d.nel}]"
        elif isinstance(d.nel, str):
            s += f"[{d.nel}]"
        if isinstance(d.init, tuple):
            s += " = { " + ", ".join(self.num(v) for v in d.init) + " }"
        elif isinstance(d.init, ir.ChanInit):
            s += f" = [{d.init.size}] of {{ {', '.join(d.init.carries)} }}"
        elif d.init is not None:
            s += f" = {self.expr(d.init)}"
        return s

    # -- units ------------------------------------------------------------
    def model(self, m: ir.Model) -> str:
        body: list[str] = []
        for c in m.cpp:
            body += list(c.lines)
        for ml in m.mtypes:
            sub = f":{ml.subtype}" if ml.subtype else ""
            names = ", ".join(ml.names) + ("," if ml.trailing_comma else "")
            body.append(f"mtype{sub} = {{ {names} }};")
        for td in m.typedefs:
            body.append(f"typedef {td.name} {{")
            body.append(";\n".join("  " + self.decl(f) for f in td.fields))
            body.append("};")
        for cu in m.cunits:
            body.append(cu.text)
        for g in m.globals_:
            body.append(self.decl(g) + ";")
        for inl in m.inlines:
            body.append(f"inline {inl.name}({', '.join(inl.formals)}) {{")
            body += self.seq(inl.body, 1)
            body.append("}")
        for p in m.procs:
            body += self.proc(p)
        if m.init is not None:
            head = "init" + (f" priority {m.init.priority}" if m.init.priority else "")
            body.append(head + " {")
            body += [f"  {self.decl(d)};" for d in m.init.locals_]
            body += self.seq(m.init.body, 1)
            body.append("}")
        for c in m.claims:
            body += self.claim(c)

        head: list[str] = []
        if self.defines:
            head = [f"#define {name} {val}" for val, name in sorted(self.defines.items())]
        return "\n".join(head + body) + "\n"

    def proc(self, p: ir.Proc) -> list[str]:
        head = ""
        if p.active is not None:
            head += "active " if p.active == 1 else f"active [{p.active}] "
        head += "D_proctype " if p.deterministic else "proctype "
        # `decl_lst: one_decl | one_decl SEMI decl_lst` with `var_list: ivar | ivar
        # ',' var_list` -- a ',' continues the SAME type, so parameters of
        # different types must be separated by ';'.  `(int a, short b)` is a syntax
        # error ("saw 'data typename'").
        chunks: list[str] = []
        for pa in p.params:
            if chunks and chunks[-1][0] == pa.typ.base:
                chunks[-1] = (chunks[-1][0], chunks[-1][1] + [pa.name])
            else:
                chunks.append((pa.typ.base, [pa.name]))
        params = "; ".join(f"{base} {', '.join(names)}" for base, names in chunks)
        head += f"{p.name}({params})"
        if p.priority:
            head += f" priority {p.priority}"
        if p.provided is not None:
            head += f" provided ({self.expr(p.provided)})"
        out = [head + " {"]
        out += [f"  {self.decl(d)};" for d in p.locals_]
        out += self.seq(p.body, 1)
        out.append("}")
        return out

    def claim(self, c: ir.Claim) -> list[str]:
        if c.ckind == "ltl":
            name = f" {c.name}" if c.name else ""
            return [f"ltl{name} {{ {c.formula} }}"]
        name = f" {c.name}" if c.name else ""
        return [f"{c.ckind}{name} {{"] + self.seq(c.body, 1) + ["}"]


def render(m: ir.Model, style: str = "canonical", seed: int = 0) -> str:
    """Render `m`.  The `cpp` style needs two passes: collect defines, then emit."""
    r = Renderer(style, seed)
    if style == "cpp":
        r.model(m)  # pass 1: populate r.defines
        r2 = Renderer(style, seed)
        r2.defines = dict(r.defines)
        r2._nd = r._nd
        return r2.model(m)
    return r.model(m)
