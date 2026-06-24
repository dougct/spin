#!/usr/bin/env python3
"""Generate random *valid* ProMeLa models for differential fuzzing of spin-rs
vs the C oracle (`spin -n1 -u200`).

Usage: genmodel.py <seed> [count]

Deterministic in (seed, count): the same arguments always emit the same models,
so a divergence found in CI can be reproduced locally. Each line of output is one
self-contained model with newlines encoded as the literal two-character sequence
``\n`` (so one model = one line); ``sim_fuzz.sh`` decodes it back before running.

Design goals
------------
* **Valid & terminating.** Every generated model parses, type-checks, and runs to
  a bounded end state under ``-u200`` on BOTH implementations. We deliberately
  stay inside the port's well-supported feature set and avoid forms known to be
  partial/divergent (struct/typedef, ``for``-in, channel ``select``/priority,
  STDIN, ``c_code``/``c_expr`` bodies, ``%e`` on uninitialised mtype edge cases,
  rendezvous timing races, ``unless``). The point is to exercise the *common*
  paths heavily, not the corners.
* **Determinism of output.** Models avoid scheduling nondeterminism that would
  make stdout depend on RNG interleaving in ways the two RNGs might order
  differently. Multi-proc models use only ``atomic`` printf bursts or fully
  data-deterministic loops so the textual output is stable. (The simulator RNG is
  the ported Park-Miller, so deterministic models match exactly.)
"""
import sys
import random

SEED = int(sys.argv[1]) if len(sys.argv) > 1 else 0
COUNT = int(sys.argv[2]) if len(sys.argv) > 2 else 100
random.seed(SEED)

# Integer scalar types whose arithmetic/masking the port mirrors exactly.
INT_TYPES = ["byte", "short", "int", "bit"]


# Variables are tracked as (name, type) pairs so generation can stay inside the
# port's matching feature set. Two type properties matter for divergence-free
# generation:
#   * `bit` wraps mod 2, so `bit` is never used as a counting-loop counter (a
#     `bit < 4` guard never terminates -> unbounded loop, which surfaces D3).
#   * A signed var (`short`/`int`) can hold a negative value; `%x`/`%o`/`%u` of a
#     negative operand surfaces D2 (32- vs 64-bit width). So those specs only ever
#     get a non-negative constant or an always-non-negative `byte`/`bit` var.
NONNEG_TYPES = ("byte", "bit")  # reads are always 0..255 / 0..1


def names_of(vars_):
    return [n for (n, _t) in vars_]


def nonneg_names(vars_):
    return [n for (n, t) in vars_ if t in NONNEG_TYPES]


def lit(t):
    """A literal that fits type `t` (kept small to stay deterministic)."""
    if t == "bit":
        return random.randint(0, 1)
    if t == "byte":
        return random.randint(0, 60)
    return random.randint(-40, 90)


def small_expr(vars_, depth=2):
    """A side-effect-free integer expression over declared vars and constants."""
    nm = names_of(vars_)
    if depth <= 0 or not nm or random.random() < 0.4:
        if nm and random.random() < 0.5:
            return random.choice(nm)
        return str(random.randint(0, 12))
    op = random.choice(["+", "-", "*", "%", "&", "|", "^", "<<", ">>"])
    a = small_expr(vars_, depth - 1)
    b = small_expr(vars_, depth - 1)
    if op in ("%",):  # avoid divide-by-zero: force a nonzero divisor
        b = str(random.randint(1, 9))
    if op in ("<<", ">>"):  # keep shift amounts small/sane
        b = str(random.randint(0, 5))
    return "(%s %s %s)" % (a, op, b)


def cond(vars_):
    """A boolean condition over declared vars."""
    op = random.choice(["<", "<=", ">", ">=", "==", "!="])
    return "%s %s %s" % (
        small_expr(vars_, 1),
        op,
        str(random.randint(0, 8)),
    )


def gen_printf(vars_):
    """A printf with a random mix of format specs over declared vars/consts.

    Two known port divergences (see FOUND_DIVERGENCES.md) are steered around so
    they don't show up as fuzz noise:
      * D1 — ``%c`` of a value >= 128 emits UTF-8, not a raw byte. So ``%c`` only
        ever gets a *printable-ASCII constant* (33..126).
      * D2 — ``%x``/``%o``/``%u`` of a *negative* operand render 64-bit-wide. So
        those specs only get a non-negative constant or an always-non-negative
        ``byte``/``bit`` variable. ``%d`` (signed) takes any var/constant freely.
    """
    specs = ["%d", "%d", "%x", "%o", "%u", "%c"]
    nm = names_of(vars_)
    nn = nonneg_names(vars_)
    n = random.randint(1, 3)
    chosen = [random.choice(specs) for _ in range(n)]
    fmt = " ".join(chosen)
    args = []
    for spec in chosen:
        if spec == "%c":
            args.append(str(random.randint(33, 126)))
        elif spec in ("%x", "%o", "%u"):
            if nn and random.random() < 0.6:
                args.append(random.choice(nn))
            else:
                args.append(str(random.randint(0, 200)))
        elif nm and random.random() < 0.6:  # %d: signed, any var ok
            args.append(random.choice(nm))
        else:
            args.append(str(random.randint(33, 120)))
    # The literal `\n` inside the printf format string must survive shell `%b`
    # decoding in sim_fuzz.sh, so it is emitted as a double-escaped `\\n`.
    return 'printf("%s\\\\n", %s)' % (fmt, ", ".join(args))


def gen_body(vars_, indent, allow_loop=True):
    """A sequence of statements (list of source lines).

    `vars_` is a list of (name, type) pairs. Counting loops use only a non-`bit`
    counter so the guard is always reachable (a `bit < 4` guard never terminates,
    which would surface D3); the loop is therefore always bounded/terminating.
    """
    lines = []
    nm = names_of(vars_)
    # Counters that can actually reach a small bound (not `bit`).
    counters = [n for (n, t) in vars_ if t != "bit"]
    nstmts = random.randint(1, 4)
    for _ in range(nstmts):
        k = random.random()
        if nm and k < 0.35:  # assignment
            v = random.choice(nm)
            lines.append("%s%s = %s;" % (indent, v, small_expr(vars_, 2)))
        elif nm and k < 0.45:  # increment/decrement
            v = random.choice(nm)
            lines.append("%s%s%s;" % (indent, v, random.choice(["++", "--"])))
        elif k < 0.62:  # printf
            lines.append("%s%s;" % (indent, gen_printf(vars_)))
        elif k < 0.78 and nm:  # if/fi (deterministic: guard + else)
            lines.append("%sif" % indent)
            lines.append("%s:: %s -> %s" % (indent, cond(vars_), gen_printf(vars_)))
            lines.append("%s:: else -> %s" % (indent, gen_printf(vars_)))
            lines.append("%sfi;" % indent)
        elif k < 0.9 and counters and allow_loop:  # bounded counting do-loop
            v = random.choice(counters)
            bound = random.randint(1, 4)
            lines.append("%s%s = 0;" % (indent, v))
            lines.append("%sdo" % indent)
            lines.append("%s:: %s < %d -> %s++" % (indent, v, bound, v))
            lines.append("%s:: else -> break" % indent)
            lines.append("%sod;" % indent)
        else:  # assert that always holds (silent) or skip
            if random.random() < 0.5 and nm:
                v = random.choice(nm)
                lines.append("%sassert(%s == %s);" % (indent, v, v))
            else:
                lines.append("%sskip;" % indent)
    return lines


def gen_atomic_burst(vars_, indent):
    """An atomic { ... } block of deterministic statements (safe for multi-proc)."""
    inner = gen_body(vars_, indent + "  ", allow_loop=False)
    return ["%satomic {" % indent] + inner + ["%s};" % indent]


def gen_model():
    lines = []
    glob = []  # list of (name, type)
    # 1-3 globals of varied integer type.
    nglob = random.randint(1, 3)
    for i in range(nglob):
        t = random.choice(INT_TYPES)
        name = "g%d" % i
        if random.random() < 0.5:
            lines.append("%s %s = %d;" % (t, name, lit(t)))
        else:
            lines.append("%s %s;" % (t, name))
        glob.append((name, t))
    # Optionally a small global array (deterministic indexing).
    if random.random() < 0.4:
        lines.append("byte arr[3];")
    # A channel + send/recv exercised by init (kept simple & bounded).
    use_chan = random.random() < 0.45
    if use_chan:
        lines.append("chan ch = [2] of { byte };")

    # 0-1 extra proctype that does an atomic deterministic burst.
    extra_proc = random.random() < 0.45
    if extra_proc:
        lines.append("proctype Worker() {")
        lines.append("  byte w = 0;")
        for ln in gen_atomic_burst(glob + [("w", "byte")], "  "):
            lines.append(ln)
        lines.append("}")

    # init: declare a couple of locals, do work, optionally run the worker and
    # use the channel.
    lines.append("init {")
    locals_ = []
    for i in range(random.randint(0, 2)):
        t = random.choice(INT_TYPES)
        name = "l%d" % i
        lines.append("  %s %s;" % (t, name))
        locals_.append((name, t))
    allv = glob + locals_
    if extra_proc:
        lines.append("  atomic { run Worker() };")
    if use_chan:
        # bounded send then drain
        lines.append("  ch!%d;" % random.randint(0, 50))
        lines.append("  ch!%d;" % random.randint(0, 50))
        lines.append("  byte rv;")
        lines.append("  do")
        lines.append("  :: ch?rv -> printf(\"r %d\\\\n\", rv)")
        lines.append("  :: empty(ch) -> break")
        lines.append("  od;")
    for ln in gen_body(allv, "  "):
        lines.append(ln)
    lines.append("}")
    return "\\n".join(lines) + "\\n"


for _ in range(COUNT):
    print(gen_model())
