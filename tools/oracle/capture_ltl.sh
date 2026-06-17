#!/usr/bin/env bash
# Capture never-claim golden output for each LTL formula via the frozen oracle.
#
#   each formula in tests/golden_ltl/formulas.txt
#     -> spin -f "<formula>"  captured to tests/golden_ltl/<sha1-12>.nvr
#   the formula<->file mapping is (re)written to tests/golden_ltl/index.tsv
#
# Hashing the formula (not its line number) keeps golden filenames stable if the
# corpus is reordered. Runs in a temp CWD with </dev/null + timeout, consistent
# with capture_golden.sh.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
ORACLE="$ROOT/tools/oracle/spin-oracle"
GDIR="$ROOT/tests/golden_ltl"
TIMEOUT="${SPIN_ORACLE_TIMEOUT:-60}"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
: > "$GDIR/index.tsv"
while IFS= read -r f; do
  [[ "$f" =~ ^[[:space:]]*# || -z "${f// }" ]] && continue
  h="$(printf '%s' "$f" | sha1sum | cut -c1-12)"
  ( cd "$tmp" && timeout "$TIMEOUT" "$ORACLE" -f "$f" </dev/null > "$GDIR/$h.nvr" 2>&1 || true )
  printf '%s\t%s\n' "$h" "$f" >> "$GDIR/index.tsv"
done < "$GDIR/formulas.txt"
echo "captured $(grep -c . "$GDIR/index.tsv") LTL goldens under tests/golden_ltl/"
