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
#   pp  : spin -pp < model.pml          (genuine pretty-printer; reads stdin)
#   sim : spin -n1 -u200 model.pml      (bounded, fixed-seed simulation)
#   gen : spin -a model.pml             (verifier generation; compares pan.c)
set -euo pipefail
CAND="$1"; MODE="$2"; MODEL="$3"
ROOT="$(git rev-parse --show-toplevel)"
TIMEOUT="${SPIN_ORACLE_TIMEOUT:-120}"
# Resolve candidate + model to absolute paths (we execute inside a temp CWD).
case "$CAND"  in /*) ;; *) CAND="$ROOT/$CAND";; esac
case "$MODEL" in /*) MDL="$MODEL";; *) MDL="$ROOT/$MODEL";; esac
golden="$ROOT/tests/golden/$(basename "$MODEL")"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
case "$MODE" in
  pp)  ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -pp < "$MDL"           > out 2>&1 || true ); ref="$golden/pp.txt";;
  sim) ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -n1 -u200 "$MDL" </dev/null > out 2>&1 || true ); ref="$golden/sim.txt";;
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
