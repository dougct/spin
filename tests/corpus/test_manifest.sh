#!/usr/bin/env bash
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"
n=$(grep -cve '^\s*$' -e '^#' tests/corpus/MANIFEST.txt)
[ "$n" -ge 25 ] || { echo "FAIL: only $n corpus entries"; exit 1; }
while read -r f; do
  [[ "$f" =~ ^#|^$ ]] && continue
  test -f "$f" || { echo "FAIL: missing $f"; exit 1; }
done < tests/corpus/MANIFEST.txt
echo "PASS ($n entries)"
