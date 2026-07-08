#!/usr/bin/env python3
"""Generate random *mixed* LTL formula bodies for the differential echo fuzzer.

Usage: genltl_mixed.py <seed> [count] [max_depth]

Unlike genltl.py (which stays well-formed for `spin -f`), this deliberately mixes
temporal operators with ProMeLa-*expression* operators (bitwise/arith/relational)
so that a temporal node can end up as an operand of, say, a bitwise `&` — the case
C's `spin.y::recursive` hands to `comwork`, whose `default:` leaks the operator's
raw token number (e.g. `!R & X(q)` -> `(!(R)&337)`). This exercises the exact
mechanism the patterns.pml `pc10` fix ports, on inputs far beyond the corpus.

Atoms are the byte vars P Q R S T (declared by the driver's model), plus small
integer constants. Temporal nesting is intentionally shallow (the leak only needs
one temporal node beneath a ProMeLa operator) so `spin -a`'s never-claim tableau
does not blow up while we compare the parse-time echo.
"""
import random
import sys

seed = int(sys.argv[1]) if len(sys.argv) > 1 else 0
count = int(sys.argv[2]) if len(sys.argv) > 2 else 200
max_depth = int(sys.argv[3]) if len(sys.argv) > 3 else 4
random.seed(seed)

ATOMS = ["P", "Q", "R", "S", "T"]
CONSTS = ["0", "1", "2", "3"]
TEMP_UN = ["[]", "<>", "X", "!"]
TEMP_BIN = ["U", "V", "->", "<->", "&&", "||"]
# ProMeLa-expression operators — these route operands through comwork; a temporal
# operand under one of these is what leaks its token number.
EXPR_BIN = ["&", "|", "^", "+", "-", "==", "!=", "<", ">", "<=", ">=", "<<", ">>", "*"]
EXPR_UN = ["~", "-"]


def leaf():
    return random.choice(ATOMS + CONSTS)


# Builtins whose argument is a grammar `expr` slot rendered by comwork (so a
# temporal arg leaks its token cleanly, and `spin -a` still generates): enabled /
# pc_value / get_priority, plus the `eval(...)` receive-poll form.
BUILTIN = ["enabled", "pc_value", "get_priority"]


def gen(depth):
    if depth <= 0:
        return leaf()
    k = random.random()
    if k < 0.18:
        return leaf()
    if k < 0.36:
        return "%s(%s)" % (random.choice(TEMP_UN), gen(depth - 1))
    if k < 0.50:
        return "(%s %s %s)" % (gen(depth - 1), random.choice(TEMP_BIN), gen(depth - 1))
    if k < 0.62:
        return "%s(%s)" % (random.choice(EXPR_UN), gen(depth - 1))
    if k < 0.72:
        # A builtin arg is an `expr` slot: a temporal operand leaks (enabled(337)).
        return "%s(%s)" % (random.choice(BUILTIN), gen(depth - 1))
    if k < 0.78:
        # A receive-poll `eval(...)` arg is likewise an `expr` slot.
        return "q??[eval(%s)]" % gen(depth - 1)
    # A ProMeLa binary op whose operands may themselves be temporal — the leak case.
    return "(%s %s %s)" % (gen(depth - 1), random.choice(EXPR_BIN), gen(depth - 1))


for _ in range(count):
    print(gen(random.randint(1, max_depth)))
