#!/usr/bin/env bash
# Capture `spin -pp` (token-level pretty-print) golden output for each corpus
# model. -pp reads the model on STDIN and runs on RAW source (no cpp), so we feed
# the file directly. Output -> tests/golden_pp/<sha1-12>.pp; path<->hash mapping
# in index.tsv. Runs in a temp CWD with a timeout, like the other capture scripts.
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
ORACLE="$ROOT/tools/oracle/spin-oracle"
GDIR="$ROOT/tests/golden_pp"
TIMEOUT="${SPIN_ORACLE_TIMEOUT:-60}"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
: > "$GDIR/index.tsv"
while IFS= read -r f; do
  rel="${f#$ROOT/}"
  h="$(printf '%s' "$rel" | sha1sum | cut -c1-12)"
  ( cd "$tmp" && timeout "$TIMEOUT" "$ORACLE" -pp < "$f" > "$GDIR/$h.pp" 2>&1 || true )
  printf '%s\t%s\n' "$h" "$rel" >> "$GDIR/index.tsv"
done < <(find "$ROOT/Examples" -name '*.pml' | sort)
echo "captured $(grep -c . "$GDIR/index.tsv") pp goldens under tests/golden_pp/"
