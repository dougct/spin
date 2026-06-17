#!/usr/bin/env bash
# Differential fuzz: generate random LTL formulas, diff spin-rs vs the C oracle.
# Usage: bash tools/oracle/ltl_fuzz.sh [num_per_seed] [seeds...]
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
ORACLE="$ROOT/tools/oracle/spin-oracle"
cargo build -q -p spin-ltl --example ltl 2>/dev/null
RS="$ROOT/target/debug/examples/ltl"
N="${1:-200}"; shift || true
SEEDS="${*:-1 2 3}"
total=0; match=0; fails=()
for seed in $SEEDS; do
  while IFS= read -r F; do
    total=$((total+1))
    o=$("$ORACLE" -f "$F" </dev/null 2>&1); r=$("$RS" "$F" 2>&1)
    if [[ "$o" == "$r" ]]; then match=$((match+1)); else [[ ${#fails[@]} -lt 12 ]] && fails+=("$F"); fi
  done < <(python3 "$ROOT/tools/oracle/genltl.py" "$seed" "$N")
done
echo "FUZZ: $match/$total match"
for f in "${fails[@]}"; do echo "  DIFF: $f"; done
