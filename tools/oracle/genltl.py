#!/usr/bin/env python3
"""Generate random LTL formulas for differential fuzzing of spin-rs vs the oracle.

Usage: genltl.py <seed> [count] [max_depth]

Deterministic in (seed, count, max_depth): the same arguments always emit the
same formulas, so a divergence found in CI can be reproduced locally. The
grammar mirrors what `spin -f` accepts (no weak-until `W`): unary `[] <> X !`,
binary `U V -> <-> && ||`, the constants `true`/`false`, atomic predicates, and
the embedded `c_expr { ... }` form. Deeply-nested formulas can make Spin's GPVW
tableau blow up (exponential); the fuzz harness guards every call with a
timeout and skips such cases, so generating them here is harmless.
"""
import sys
import random

random.seed(int(sys.argv[1]) if len(sys.argv) > 1 else 0)

# A wider atom pool than the original {p,q,r,s} surfaces more distinct-predicate
# orderings through the Canonical sort / cache.
ATOMS = ["p", "q", "r", "s", "a", "b", "c", "d"]
UNARY = ["[]", "<>", "X", "!"]
BINARY = ["U", "V", "->", "<->", "&&", "||"]


def gen(depth):
    if depth <= 0:
        return random.choice(ATOMS + ["true", "false"])
    k = random.random()
    if k < 0.28:  # atomic predicate
        return random.choice(ATOMS)
    elif k < 0.34:  # embedded c_expr predicate
        return "c_expr { %s }" % random.choice(ATOMS)
    elif k < 0.57:  # unary temporal / negation
        return "%s(%s)" % (random.choice(UNARY), gen(depth - 1))
    else:  # binary
        return "(%s %s %s)" % (gen(depth - 1), random.choice(BINARY), gen(depth - 1))


n = int(sys.argv[2]) if len(sys.argv) > 2 else 200
max_depth = int(sys.argv[3]) if len(sys.argv) > 3 else 4
for _ in range(n):
    print(gen(random.randint(1, max_depth)))
