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

# ROADMAP 0b: stdout and stderr are compared SEPARATELY. A merged `2>&1` capture
# cannot see a diagnostic move between streams -- the same bytes land in the same
# file either way -- and stream attribution is itself a tracked finding (N1/PD-Q,
# ROADMAP 1.3). The goldens carry `<mode>.err` only when the oracle actually wrote
# to stderr; absent means "must be empty", which is the same assertion without 312
# empty files in the tree.
# A `.err` golden is present only when the oracle really wrote to stderr; absent
# means "must be empty", expressed as a diff against /dev/null.
#   golden_side <file> -> the path to compare the candidate against
golden_side() {
  case "$1" in
    *.err) [ -f "$golden/$1" ] && printf '%s' "$golden/$1" || printf '/dev/null' ;;
    *)     printf '%s' "$golden/$1" ;;
  esac
}

# gen-all / gen-file: diff generated artifacts against the captured goldens.
case "$MODE" in
  gen-all|gen-file:*)
    ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -a "$MDL" </dev/null > gen.txt 2> gen.err || true )
    if [ "$MODE" = gen-all ]; then
      files="pan.c pan.h pan.t pan.m pan.b pan.p gen.txt gen.err"
    else
      files="${MODE#gen-file:}"; files="${SPIN_GEN_FILE:-$files}"
    fi
    fail=0; diffed=""
    for f in $files; do
      # gen.txt/gen.err live in $tmp; the pan.* are written to $tmp by `spin -a`.
      cand="$tmp/$f"; [ -f "$cand" ] || cand=/dev/null
      if ! diff -u "$(golden_side "$f")" "$cand" >/dev/null 2>&1; then fail=1; diffed="$diffed $f"; fi
    done
    if [ "$fail" = 0 ]; then
      echo "MATCH $MODE $(basename "$MODEL")"
    else
      echo "DIFF $MODE $(basename "$MODEL") [$diffed ]"
      for f in $diffed; do
        cand="$tmp/$f"; [ -f "$cand" ] || cand=/dev/null
        echo "===== $f ====="; diff -u "$(golden_side "$f")" "$cand" || true
      done
      exit 1
    fi
    exit 0
    ;;
esac

# `eref` is the stderr reference; empty means this mode does not compare stderr
# (only `gen`, which pulls pan.c out of the CWD rather than reading a stream).
eref=""
case "$MODE" in
  pp)  ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -pp < "$MDL"           > out 2> err || true ); ref="$golden/pp.txt"; eref="$(golden_side pp.err)";;
  sim) ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -n1 -u200 "$MDL" </dev/null > out 2> err || true ); ref="$golden/sim.txt"; eref="$(golden_side sim.err)";;
  # -p verbose per-step statement trace (E3 part 2a): same bounded seed as `sim`, plus -p.
  sim-p) ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -p -n1 -u200 "$MDL" </dev/null > out 2> err || true ); ref="$golden/sim-p.txt"; eref="$(golden_side sim-p.err)";;
  gen) ( cd "$tmp" && timeout "$TIMEOUT" "$CAND" -a "$MDL" </dev/null >/dev/null 2>&1 || true; mv -f pan.c out 2>/dev/null || : ); ref="$golden/pan.c";;
  *) echo "unknown mode $MODE"; exit 2;;
esac
ok=1
diff -u "$ref" "$tmp/out" >/dev/null 2>&1 || ok=0
[ -z "$eref" ] || diff -u "$eref" "$tmp/err" >/dev/null 2>&1 || ok=0
if [ "$ok" = 1 ]; then
  echo "MATCH $MODE $(basename "$MODEL")"
else
  echo "DIFF $MODE $(basename "$MODEL")"
  diff -u "$ref" "$tmp/out" || true
  if [ -n "$eref" ] && ! diff -u "$eref" "$tmp/err" >/dev/null 2>&1; then
    echo "===== stderr ====="; diff -u "$eref" "$tmp/err" || true
  fi
  exit 1
fi
