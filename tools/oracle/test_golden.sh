#!/usr/bin/env bash
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"
test -s tests/golden/hello.pml/pp.txt || { echo "FAIL: no golden for hello.pml pretty-print"; exit 1; }
test -s tests/golden/hello.pml/pan.c || { echo "FAIL: no golden pan.c for hello.pml"; exit 1; }
echo "PASS"
