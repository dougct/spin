#!/usr/bin/env bash
# Differential test driver: run a candidate `spin` binary in one mode on one model
# and diff its output against the captured oracle golden.
#
#   diff_run.sh <candidate-binary> <mode:pp|sim|gen> <model.pml>
#
# Prints "MATCH <mode> <model>" and exits 0 on match; prints "DIFF ..." plus a
# unified diff and exits 1 on mismatch. Used as the self-equivalence baseline
# (candidate == spin-oracle) and, later, to validate spin-rs.
#
# Invocations mirror capture_golden.sh exactly (same flags, stdin, CWD isolation,
# timeout) so the comparison is apples-to-apples:
#   pp       : spin -pp < model.pml       (genuine pretty-printer; reads stdin)
#   sim      : spin -n1 -u200 model.pml   (bounded, fixed-seed simulation)
#   gen      : spin -a model.pml          (verifier generation; compares ONLY pan.c)
#   gen-all  : spin -a model.pml          (compares ALL SEVEN: pan.{c,h,t,m,b,p}
#                                          + gen.txt = captured stdout+stderr) [§6.G]
#   gen-file:<name> : compare only <name> (e.g. gen-file:pan.t); also honors
#                     SPIN_GEN_FILE=pan.t for focused debugging.
set -euo pipefail
CAND="$1"; MODE="$2"; MODEL="$3"
ROOT="$(git rev-parse --show-toplevel)"
TIMEOUT="${SPIN_ORACLE_TIMEOUT:-120}"
# Resolve candidate + model to absolute paths (we execute inside a temp CWD).
case "$CAND"  in /*) ;; *) CAND="$ROOT/$CAND";; esac
case "$MODEL" in /*) MDL="$MODEL";; *) MDL="$ROOT/$MODEL";; esac
golden="$ROOT/tests/golden/$(basename "$MODEL")"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT

# gen-all / gen-file: diff generated artifacts against the captured goldens.
case "$MODE" in
  gen-all|gen-file:*)
    ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -a "$MDL" </dev/null > gen.txt 2>&1 || true )
    if [ "$MODE" = gen-all ]; then
      files="pan.c pan.h pan.t pan.m pan.b pan.p gen.txt"
    else
      files="${MODE#gen-file:}"; files="${SPIN_GEN_FILE:-$files}"
    fi
    fail=0; diffed=""
    for f in $files; do
      # gen.txt lives in $tmp; the pan.* are written to $tmp by `spin -a`.
      cand="$tmp/$f"; [ -f "$cand" ] || cand=/dev/null
      if ! diff -u "$golden/$f" "$cand" >/dev/null 2>&1; then fail=1; diffed="$diffed $f"; fi
    done
    if [ "$fail" = 0 ]; then
      echo "MATCH $MODE $(basename "$MODEL")"
    else
      echo "DIFF $MODE $(basename "$MODEL") [$diffed ]"
      for f in $diffed; do
        cand="$tmp/$f"; [ -f "$cand" ] || cand=/dev/null
        echo "===== $f ====="; diff -u "$golden/$f" "$cand" || true
      done
      exit 1
    fi
    exit 0
    ;;
esac

case "$MODE" in
  pp)  ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -pp < "$MDL"           > out 2>&1 || true ); ref="$golden/pp.txt";;
  sim) ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -n1 -u200 "$MDL" </dev/null > out 2>&1 || true ); ref="$golden/sim.txt";;
  # -p verbose per-step statement trace (E3 part 2a): same bounded seed as `sim`, plus -p.
  sim-p) ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -p -n1 -u200 "$MDL" </dev/null > out 2>&1 || true ); ref="$golden/sim-p.txt";;
  gen) ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -a "$MDL" </dev/null >/dev/null 2>&1 || true; mv -f pan.c out 2>/dev/null || : ); ref="$golden/pan.c";;
  *) echo "unknown mode $MODE"; exit 2;;
esac
if diff -u "$ref" "$tmp/out" >/dev/null 2>&1; then
  echo "MATCH $MODE $(basename "$MODEL")"
else
  echo "DIFF $MODE $(basename "$MODEL")"
  diff -u "$ref" "$tmp/out" || true
  exit 1
fi
