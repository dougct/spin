#!/usr/bin/env bash
# Self-equivalence baseline: running the whole corpus against the oracle itself
# must be 100% MATCH. This is the green floor every spin-rs phase is measured by.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"
out="$(bash tools/oracle/diff_all.sh tools/oracle/spin-oracle pp)"
echo "$out" | grep -q "ALL MATCH" || { echo "FAIL: $out"; exit 1; }
echo "PASS"
