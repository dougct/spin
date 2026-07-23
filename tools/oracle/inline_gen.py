#!/usr/bin/env python3
"""Random VALID inline-model generator for the differential inline fuzzer.

The main generator (`genmodel_gen.py`) never emits `inline` definitions/calls, so
the faithful raw-text inline re-lex (W10/W2 — `prep_inline`/`ReDiRect` port) is not
exercised by `gen_fuzz.sh`. This generator fills that gap: each model combines
randomised-but-VALID inline definitions and call sites so `Src/spin -a` accepts them
(models the oracle rejects are counted as skips by the harness), stressing the corners
the 5 corpus inline models don't: nested inlines, mtype/const/var/expr/indexed
actuals (mtype→number), multi-line bodies, control flow in bodies, labelled inline
calls, inline calls as do/if options (trailing-join), and UNUSED bogus-body inlines
(W10). Output is intentionally conservative-by-construction: used inlines only READ
their formals (so any actual kind is type-valid) unless the actual is guaranteed a
variable.

Usage: inline_gen.py <seed> <count> <outdir>  — writes <outdir>/m<seed>_<i>.pml
"""
import os
import random
import sys

MTYPES = ["mA", "mB", "mC", "mD"]


def rand_actual(rng, locals_, mtype_on):
    """A type-valid rvalue actual: const, mtype, a local var, arr[idx], or an expr."""
    choices = ["const", "var", "expr", "expr_bare", "parens"]
    if mtype_on:
        choices.append("mtype")
    if locals_:
        choices.append("indexed")
    # A parse-time-accounted feature actual (`enabled`/`get_priority`) — C counts it once
    # per call regardless of body use (W20/M6); the port now reproduces that additive
    # accounting, so these MATCH byte-for-byte (were an exit-3 skip before M6).
    if rng.random() < 0.12:
        choices.append("feature")
    k = rng.choice(choices)
    if k == "feature":
        return rng.choice(["enabled(0)", "get_priority(0)"])
    if k == "const":
        return str(rng.randint(0, 5))
    if k == "mtype":
        return rng.choice(MTYPES)
    if k == "var":
        return rng.choice(locals_) if locals_ else str(rng.randint(0, 5))
    if k == "indexed":
        return f"arr[{rng.randint(0, 2)}]"
    if k == "parens":
        # A redundant-paren actual `(v)` — C's IArg capture KEEPS the inner parens
        # (spinlex.c:1975), so the raw splice preserves `(v)`. In a READ context this is
        # accepted; it is never passed to a WRITE body (those get bare vars).
        v = rng.choice(locals_) if locals_ else str(rng.randint(1, 4))
        return f"({v})"
    # expr / expr_bare — a compound actual, PARENTHESIZED or BARE. The bare form spliced
    # into a larger body expr (e.g. `gv = p * 2` → `gv = a+b * 2`) is where raw-text
    # substitution (C) diverges from AST re-parenthesization — the W22/§0.5 precedence
    # fidelity the M5 IArg capture must reproduce byte-for-byte.
    a = rng.choice(locals_) if locals_ else str(rng.randint(1, 4))
    b = str(rng.randint(1, 4))
    op = rng.choice(["+", "-", "*"])
    return f"{a} {op} {b}" if k == "expr_bare" else f"({a} {op} {b})"


def body_read(rng, params, gvar):
    """A body that only READS its params (valid with any actual kind)."""
    stmts = []
    # Occasionally declare a LOCAL — C scope-mangles it per call site (`_1_1_loc`,
    # `_1_2_loc`, …); the parse-time in-scope expansion (M4/W19) reproduces that, so
    # these now MATCH byte-for-byte (were skipped as an exit-3 bail before M4).
    if rng.random() < 0.15:
        stmts.append("int loc; loc = 0")
    for p in params:
        shape = rng.choice(["assign", "mul_expr", "print", "guard_if", "send", "cond"])
        if shape == "assign":
            stmts.append(f"{gvar} = {p}")
        elif shape == "mul_expr":
            # formal used inside a LARGER expr: `gv = p * 2 + 1`. With a bare compound
            # actual (`a+b`) this is `gv = a+b * 2 + 1` = `gv = a+(b*2)+1` — raw-splice
            # precedence, the M5/W22 fidelity point (AST re-parenthesization would differ).
            stmts.append(f"{gvar} = {p} * 2 + 1")
        elif shape == "print":
            stmts.append(f'printf("v=%d\\n", {p})')
        elif shape == "guard_if":
            stmts.append(f"if\n:: {p} > 0 -> {gvar} = 1\n:: else -> {gvar} = 2\nfi")
        elif shape == "send":
            stmts.append(f"gch!{p}")
        else:  # cond expr
            stmts.append(f"{gvar} = ({p} > 0 -> {p} : 0)")
    if not stmts:
        stmts.append(f"{gvar} = 1")
    return stmts


def body_write(params, gvar):
    """A body that WRITES its params (valid only when actuals are variables)."""
    return [f"{p} = {gvar}" for p in params] or [f"{gvar} = 1"]


BOGUS_BODIES = ["", " ; ", " x = = 1 ", " else ", " 1 2 3 ", " fi ", " :: skip "]


def gen_model(rng):
    lines = []
    mtype_on = rng.random() < 0.6
    if mtype_on:
        n = rng.randint(2, len(MTYPES))
        lines.append("mtype = { " + ", ".join(MTYPES[:n]) + " }")
    lines.append("int arr[3];")
    lines.append("byte gv;")
    lines.append("chan gch = [2] of { int };")

    # A pool of inline defs; some used, some unused-with-bogus-body (W10).
    ninl = rng.randint(1, 3)
    defs = []  # (name, params, writes)
    for i in range(ninl):
        name = f"inl{i}"
        npar = rng.randint(0, 3)
        params = [f"p{j}" for j in range(npar)]
        writes = rng.random() < 0.35 and npar > 0
        defs.append((name, params, writes))
        body = body_write(params, "gv") if writes else body_read(rng, params, "gv")
        # multi-line vs single-line body (line-number fidelity)
        sep = ";\n\t" if rng.random() < 0.5 else "; "
        lines.append(f"inline {name}({', '.join(params)}) {{\n\t{sep.join(body)}\n}}")

    # An UNUSED inline with an arbitrary (often bogus) body — W10: never parsed.
    if rng.random() < 0.5:
        lines.append(f"inline unused() {{{rng.choice(BOGUS_BODIES)}}}")

    # A proctype that calls the used inlines. Labels are drawn from a per-model
    # counter (never repeated): a DUPLICATE label is a separate, pre-existing
    # missing-diagnostic gap ("label X redeclared", Tier 4) orthogonal to the inline
    # mechanism this fuzzer targets — keep the two from colliding.
    proc = ["active proctype P() {", "\tint a = 1; int b = 2;"]
    call_locals = ["a", "b"]
    label_ctr = [0]
    nstmt = rng.randint(1, 4)
    for _ in range(nstmt):
        name, params, writes = rng.choice(defs)
        if writes:
            actuals = [rng.choice(call_locals) for _ in params]  # must be vars
        else:
            actuals = [rand_actual(rng, call_locals, mtype_on) for _ in params]
        call = f"{name}({', '.join(actuals)})"
        shape = rng.choice(["bare", "labelled", "in_do", "nested_seq"])
        if shape == "labelled":
            label_ctr[0] += 1
            proc.append(f"\tL{label_ctr[0]}: {call}")
        elif shape == "in_do":
            proc.append(f"\tdo\n\t:: {call}\n\t:: else -> break\n\tod")
        else:
            proc.append(f"\t{call}")
    proc.append("}")
    lines.append("\n".join(proc))
    return "\n".join(lines) + "\n"


def main():
    if len(sys.argv) != 4:
        print("usage: inline_gen.py <seed> <count> <outdir>", file=sys.stderr)
        sys.exit(2)
    seed, count, outdir = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
    os.makedirs(outdir, exist_ok=True)
    rng = random.Random(seed)
    for i in range(count):
        with open(os.path.join(outdir, f"m{seed}_{i}.pml"), "w") as f:
            f.write(gen_model(rng))


if __name__ == "__main__":
    main()
