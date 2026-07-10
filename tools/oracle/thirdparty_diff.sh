#!/usr/bin/env bash
# thirdparty_diff.sh — differential `spin -a` generation for ONE third-party model.
#
#   thirdparty_diff.sh <model.prm> [-DNAME=VAL ...]
#
# Runs the frozen C oracle (`spin -a`) in scratch dir A and the spin-rs pangen
# `dump_def` example in scratch dir B, both with the IDENTICAL cpp `-D` defines,
# diffs all SEVEN generator artifacts (pan.{c,h,t,m,b,p} + gen.txt), and prints a
# one-word classification token followed by the model name:
#
#   MATCH         — byte-identical on all 7 artifacts.
#   RUST-BAIL     — oracle emits full artifacts but spin-rs cleanly declines
#                   (dump_def errors / empty pan.c) — an unported feature, NOT a bug.
#   MISMATCH      — both sides emit full artifacts but they differ → a REAL BUG.
#                   Per-artifact diffs are saved under tests/thirdparty/report/<model>/.
#   ORACLE-REJECT — the oracle itself does not produce pan.c (invalid 6.5.2 input
#                   even with the given defines) → excluded from the diff set.
#
# Exit status: 0 = MATCH or RUST-BAIL or ORACLE-REJECT (informational classes);
#              1 = MISMATCH (a real divergence). This lets a caller `|| fail`.
#
# FOOTGUN (plans §0): the oracle silently emits garbage if `-a` is handed a
# relative path from a scratch CWD, so we ALWAYS pass an ABSOLUTE model path.
# The oracle stores each `-D` token verbatim (main.c:908) — we forward the SAME
# tokens to both sides so the comparison is valid.
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
MODEL="${1:?usage: thirdparty_diff.sh <model.prm> [-DNAME=VAL ...]}"; shift
DEFS=("$@")                        # e.g. -DN=2 -DM=3  (may be empty)

# Canonical absolute model path (footgun guard).
case "$MODEL" in /*) ;; *) MODEL="$ROOT/$MODEL";; esac
MODEL="$(cd "$(dirname "$MODEL")" && pwd)/$(basename "$MODEL")"
BASE="$(basename "$MODEL")"

# Prefer the committed 6.5.2 oracle; fall back to the frozen main-tree source of truth.
ORACLE="$ROOT/tools/oracle/spin-oracle"
[ -x "$ORACLE" ] || ORACLE="/home/dougct/Spin/Src/spin"

TIMEOUT="${THIRDPARTY_TIMEOUT:-120}"
ARTIFACTS=(pan.c pan.h pan.t pan.m pan.b pan.p gen.txt)

A="$(mktemp -d)"; B="$(mktemp -d)"; trap 'rm -rf "$A" "$B"' EXIT

# 1. Oracle (scratch A) — absolute model path, identical defines. gen.txt is the
#    oracle's stdout+stderr echo, captured the same way as the corpus goldens
#    (tools/oracle/capture_golden.sh: `> gen.txt 2>&1`).
( cd "$A" && timeout "$TIMEOUT" "$ORACLE" -a "${DEFS[@]}" "$MODEL" >gen.txt 2>&1 </dev/null )
rm -f "$A/pan.pre" "$A/_spin_nvr.tmp"

# 2. spin-rs (scratch B) — dump_def forwards the same -D tokens to cpp. Invoke the
#    PRE-BUILT binary directly rather than `cargo run` per call: in a tight per-model
#    loop, repeated `cargo run` invocations contend on the target build lock and an
#    occasional nonzero exit is misread as a RUST-BAIL. Build once if missing; a
#    caller that changed `src` must `cargo build -p spin-pangen --example dump_def` first.
DUMP_DEF="$ROOT/target/debug/examples/dump_def"
[ -x "$DUMP_DEF" ] || cargo build -q -p spin-pangen --example dump_def 2>/dev/null
# Retry on an ABNORMAL (signal) termination — rc>=128 means the process was killed
# (SIGKILL/OOM under parallel load, SIGSEGV, …), NOT a clean Rust refusal. Retrying
# keeps a loaded machine from corrupting the classification into a false RUST-BAIL.
RUST_RC=0
for _try in 1 2 3; do
  rm -f "$B/pan.c"
  "$DUMP_DEF" "${DEFS[@]}" "$MODEL" "$B" >/dev/null 2>"$B/dump_def.err"
  RUST_RC=$?
  [ "$RUST_RC" -lt 128 ] && break
  sleep 1
done
if [ "$RUST_RC" -ge 128 ]; then
  echo "ERROR thirdparty $BASE  -- dump_def killed (signal $((RUST_RC-128))); machine overloaded?"
  exit 2
fi

# Classify. A model that the oracle cannot compile leaves no (or empty) pan.c.
if [ ! -s "$A/pan.c" ]; then
  echo "ORACLE-REJECT thirdparty $BASE"
  exit 0
fi
# spin-rs declines: the dumper errored, or wrote no/empty pan.c.
if [ "$RUST_RC" != 0 ] || [ ! -s "$B/pan.c" ]; then
  reason="$(sed -n 's/.*panicked at [^:]*:[0-9]*:[0-9]*://p' "$B/dump_def.err" | head -1)"
  [ -z "$reason" ] && reason="$(grep -m1 -i 'error\|unsupported\|not.*support\|todo\|unimplemented' "$B/dump_def.err")"
  echo "RUST-BAIL thirdparty $BASE  ${reason:+-- $reason}"
  exit 0
fi

# Both sides produced full artifacts — diff all seven.
diffs=()
for f in "${ARTIFACTS[@]}"; do
  cmp -s "$A/$f" "$B/$f" || diffs+=("$f")
done
if [ "${#diffs[@]}" = 0 ]; then
  echo "MATCH thirdparty $BASE"
  exit 0
fi

# MISMATCH — a real bug. Persist the model + per-artifact diffs for triage.
REPORT="$ROOT/tests/thirdparty/report/$BASE"
mkdir -p "$REPORT"
{ echo "model:   $MODEL"; echo "defines: ${DEFS[*]:-<none>}"; echo "diffs:   ${diffs[*]}"; } >"$REPORT/SUMMARY.txt"
for f in "${diffs[@]}"; do
  diff -u "$A/$f" "$B/$f" >"$REPORT/$f.diff" 2>&1 || true
done
echo "MISMATCH thirdparty $BASE  -- differing: ${diffs[*]}  (report: tests/thirdparty/report/$BASE/)"
exit 1
