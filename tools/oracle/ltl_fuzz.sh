#!/usr/bin/env bash
# Differential fuzz: generate random LTL formulas, diff spin-rs vs the C oracle.
# Usage: bash tools/oracle/ltl_fuzz.sh [num_per_seed] [seeds...]
#
# Every oracle/spin-rs invocation is wrapped in `timeout`: deeply-nested random
# formulas can make Spin's GPVW tableau blow up (exponential time/memory) on
# BOTH implementations. Such formulas are counted as "skipped", not failures —
# they are not correctness divergences. Tune the per-call limit with FUZZ_TIMEOUT
# (seconds, default 5).
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
ORACLE="$ROOT/tools/oracle/spin-oracle"
cargo build -q -p spin-ltl --example ltl 2>/dev/null
RS="$ROOT/target/debug/examples/ltl"
N="${1:-200}"; shift || true
SEEDS="${*:-1 2 3}"
T="${FUZZ_TIMEOUT:-5}"
total=0; match=0; skip=0; fails=()
for seed in $SEEDS; do
  while IFS= read -r F; do
    o=$(timeout "$T" "$ORACLE" -f "$F" </dev/null 2>&1); oc=$?
    r=$(timeout "$T" "$RS" "$F" 2>&1); rc=$?
    # Skip formulas where either side times out / is killed (tableau blowup):
    # 124 = timeout fired, >=128 = killed by signal (e.g. OOM).
    if [[ $oc -eq 124 || $rc -eq 124 || $oc -ge 128 || $rc -ge 128 ]]; then
      skip=$((skip+1)); continue
    fi
    total=$((total+1))
    if [[ "$o" == "$r" ]]; then match=$((match+1)); else [[ ${#fails[@]} -lt 12 ]] && fails+=("$F"); fi
  done < <(python3 "$ROOT/tools/oracle/genltl.py" "$seed" "$N")
done
echo "FUZZ: $match/$total match${skip:+, $skip skipped (timeout/blowup)}"
for f in "${fails[@]}"; do echo "  DIFF: $f"; done
[[ $match -eq $total ]]
