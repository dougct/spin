#!/usr/bin/env bash
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"
test -x tools/oracle/spin-oracle || { echo "FAIL: spin-oracle missing"; exit 1; }
tools/oracle/spin-oracle -V | grep -q "Spin Version 6.5.2" || { echo "FAIL: wrong version"; exit 1; }
echo "PASS"
