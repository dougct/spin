#!/usr/bin/env bash
# Self-consistency check for diff_run.sh: the oracle compared against its own
# golden must report MATCH (pretty-print of hello.pml).
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"
bash tools/oracle/diff_run.sh tools/oracle/spin-oracle pp Examples/hello.pml \
  | grep -q "MATCH" || { echo "FAIL: driver did not report MATCH"; exit 1; }
echo "PASS"
