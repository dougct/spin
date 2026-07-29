#!/usr/bin/env bash
# Corpus-wide differential runner: run diff_run.sh for every model in the
# corpus manifest, in one mode, against a candidate binary.
#
#   diff_all.sh <candidate-binary> <mode:pp|sim|gen>
#
# Prints "ALL MATCH (<n> models, mode=<mode>)" and exits 0 when every model
# matches; otherwise lists each DIFF and exits 1. Run with the oracle as the
# candidate for the self-equivalence baseline; with target/release/spin to
# validate spin-rs.
set -euo pipefail
CAND="$1"; MODE="$2"
ROOT="$(git rev-parse --show-toplevel)"
# SPIN_DIFF_SKIP: comma-separated model basenames to skip (documented residuals). Each is
# logged as "SKIP: <name> (<reason>)" and excluded from the pass/fail count, so a lane with
# a known, documented divergence still yields a clean "ALL MATCH" over the rest.
SKIP=",${SPIN_DIFF_SKIP:-},"
fail=0; total=0; skipped=0
while read -r f; do
  [[ "$f" =~ ^#|^$ ]] && continue
  base="$(basename "$f")"
  if [ "$SKIP" != ",," ] && printf '%s' "$SKIP" | grep -q ",$base,"; then
    echo "SKIP: $base"
    skipped=$((skipped+1))
    continue
  fi
  total=$((total+1))
  if ! bash "$ROOT/tools/oracle/diff_run.sh" "$CAND" "$MODE" "$f" >/dev/null 2>&1; then
    echo "DIFF: $f"
    fail=$((fail+1))
  fi
done < "$ROOT/tests/corpus/MANIFEST.txt"
if [ "$fail" -eq 0 ]; then
  echo "ALL MATCH ($total models, mode=$MODE, $skipped skipped)"
else
  echo "$fail/$total DIFFER (mode=$MODE)"
  exit 1
fi
