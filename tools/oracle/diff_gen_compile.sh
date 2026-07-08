#!/usr/bin/env bash
# Stage J probe: verifier verdict-equivalence for ONE model.
#
#   diff_gen_compile.sh <model.pml> [mode]
#
# Generates the verifier two ways (live oracle vs spin-rs pangen), compiles both
# the SAME way, runs each with a per-model timeout and `</dev/null`, normalizes
# away only the volatile lines (tools/oracle/pan_normalize.sh), and diffs the
# semantic verification summary. Prints "MATCH gen-run <model>" / exits 0 on
# match; "DIFF gen-run <model>" + a unified diff / exits 1 on mismatch.
#
# Compile: `cc -O2 -DMEMLIM=N -o pan pan.c`, degrading to -O1 then -O0 if -O2
# exceeds VERIFY_CC_TIMEOUT (GCC's optimizer is superlinear on SPIN's giant
# generated move-switch — e.g. patterns.pml's 50-claim, 500KB+ pan.c never finishes
# -O1/-O2). The optimization level does not affect the verification VERDICT, and
# both sides use the identical level, so the comparison stays valid. Override with
# VERIFY_OPT (e.g. VERIFY_OPT=-O0) to pin a level.
#
# -DMEMLIM=N (VERIFY_MEMLIM, default 512 MB) caps memory so intractable models
# (the pftp protocols explore >10M states / many GB) abort at the SAME deterministic
# point on both sides rather than OOMing the machine; models that fit still reach a
# full verdict. This is a resource cap, not a semantic mode change. mode selects the
# compile variant — the corpus gate only uses `default`; -D* variants are Stage-J
# follow-ups (plans §1/§5):
#   default | safety(-DSAFETY) | bfs(-DBFS) | bitstate(-DBITSTATE)
#
# FOOTGUN (plans §0): the oracle silently emits garbage if `-a` is handed a
# relative path from a scratch CWD, so we ALWAYS pass an ABSOLUTE model path.
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
MODEL="$1"; MODE="${2:-default}"
case "$MODEL" in /*) ;; *) MODEL="$ROOT/$MODEL";; esac
MODEL="$(cd "$(dirname "$MODEL")" && pwd)/$(basename "$MODEL")"   # canonical absolute
ORACLE="$ROOT/tools/oracle/spin-oracle"; [ -x "$ORACLE" ] || ORACLE="$ROOT/Src/spin"
NORM="$ROOT/tools/oracle/pan_normalize.sh"
TIMEOUT="${VERIFY_TIMEOUT:-120}"
CC_TIMEOUT="${VERIFY_CC_TIMEOUT:-45}"
MEMLIM="${VERIFY_MEMLIM:-512}"
CC="${CC:-cc}"
case "$MODE" in
  default)  DEF="-DMEMLIM=$MEMLIM";;
  safety)   DEF="-DMEMLIM=$MEMLIM -DSAFETY";;
  bfs)      DEF="-DMEMLIM=$MEMLIM -DBFS";;
  bitstate) DEF="-DMEMLIM=$MEMLIM -DBITSTATE";;
  *) echo "unknown mode $MODE" >&2; exit 2;;
esac

A="$(mktemp -d)"; B="$(mktemp -d)"; trap 'rm -rf "$A" "$B"' EXIT

# 1. oracle (scratch A) — absolute model path (footgun).
( cd "$A" && timeout "$TIMEOUT" "$ORACLE" -a "$MODEL" >/dev/null 2>&1 )
# 2. spin-rs (scratch B) — the pangen `dump` example writes pan.* into B.
cargo build -q -p spin-pangen --example dump 2>/dev/null
cargo run -q -p spin-pangen --example dump -- "$MODEL" "$B" >/dev/null 2>&1

# Compile <dir>/pan.c at optimization level $1 (with a per-compile timeout).
# Return: 0 ok, 124 timeout, other = real compile error.
# $CC is intentionally unquoted (allow `CC="ccache cc"`); $DEF is intentionally
# unquoted so an empty default-mode value expands to NO argument (a quoted "" would
# reach cc as a bogus empty input filename).
# shellcheck disable=SC2086
compile_at() { ( cd "$1" && timeout "$CC_TIMEOUT" $CC "$2" $DEF -o pan pan.c ) >"$1/cc.log" 2>&1; }

# Pick the highest optimization level that compiles $1 within the timeout.
pick_opt() {
  local d="$1" opt rc
  local ladder=(-O2 -O1 -O0); [ -n "${VERIFY_OPT:-}" ] && ladder=("$VERIFY_OPT")
  for opt in "${ladder[@]}"; do
    compile_at "$d" "$opt"; rc=$?
    [ "$rc" = 0 ] && { echo "$opt"; return 0; }
    [ "$rc" = 124 ] || return 1     # real compile error -> stop
  done
  return 1
}

run_side() {  # <dir> <opt> -> writes $dir/run.norm; echoes status token
  local d="$1" opt="$2"
  [ -s "$d/pan.c" ] || { echo NOGEN; return; }
  if [ -z "$opt" ]; then compile_at "$d" -O2 >/dev/null 2>&1 || { echo CCFAIL; return; }
  else compile_at "$d" "$opt" >/dev/null 2>&1 || { echo CCFAIL; return; }; fi
  ( cd "$d" && timeout "$TIMEOUT" ./pan </dev/null >run.out 2>&1 )   # nonzero exit = found error, OK
  [ $? = 124 ] && { echo TIMEOUT; return; }
  bash "$NORM" <"$d/run.out" >"$d/run.norm"; echo OK
}

# Choose the level on the oracle side; reuse the SAME level on the Rust side.
OPT="$(pick_opt "$A")" || OPT=""
sa="$(run_side "$A" "$OPT")"; sb="$(run_side "$B" "$OPT")"
if [ "$sa" != OK ] || [ "$sb" != OK ]; then
  echo "DIFF gen-run $(basename "$MODEL")  [oracle=$sa spin-rs=$sb opt=${OPT:-none}]"
  [ "$sa" = CCFAIL ] && { echo "-- oracle cc.log --"; sed -n '1,20p' "$A/cc.log"; }
  [ "$sb" = CCFAIL ] && { echo "-- spin-rs cc.log --"; sed -n '1,20p' "$B/cc.log"; }
  exit 1
fi
if diff -u "$A/run.norm" "$B/run.norm" >/dev/null 2>&1; then
  echo "MATCH gen-run $(basename "$MODEL")  [opt=${OPT:-none}]"
else
  echo "DIFF gen-run $(basename "$MODEL")  [opt=${OPT:-none}]"
  diff -u "$A/run.norm" "$B/run.norm" | sed -n '1,80p'
  exit 1
fi
