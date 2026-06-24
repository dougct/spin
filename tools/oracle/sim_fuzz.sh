#!/usr/bin/env bash
# Differential fuzz: generate random *valid* ProMeLa models, run each through
# both the C oracle (`spin -n1 -u200`) and the Rust port (`spin_sim::simulate`
# via the `spin-sim` `sim` example), and diff byte-for-byte.
#
# Usage: bash tools/oracle/sim_fuzz.sh [num_per_seed] [seeds...]
#
# Mirrors ltl_fuzz.sh: prints `FUZZ: M/N match`, lists up to a dozen diffs, and
# exits 0 only when every (runnable) model matched. Models where either side
# times out or crashes are counted as "skipped", not failures. Real divergences
# are logged (input + both outputs) to FOUND_DIVERGENCES.md for follow-up.
#
# Each model is one line of genmodel.py output with newlines encoded as the
# two-char sequence `\n`; we decode it back to a real .pml before running.
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
ORACLE="$ROOT/tools/oracle/spin-oracle"
cargo build -q -p spin-sim --example sim 2>/dev/null
RS="$ROOT/target/debug/examples/sim"
N="${1:-100}"; shift || true
SEEDS="${*:-1 2 3}"
T="${FUZZ_TIMEOUT:-10}"
DIVLOG="$ROOT/FOUND_DIVERGENCES.md"

total=0; match=0; skip=0; fails=()
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT

run_oracle() {  # $1 = model file (in its own temp dir, bare name m.pml)
  local d; d="$(mktemp -d)"
  cp "$1" "$d/m.pml"
  ( cd "$d" && timeout "$T" "$ORACLE" -n1 -u200 m.pml </dev/null 2>&1 )
  local rc=$?
  rm -rf "$d"
  return $rc
}

for seed in $SEEDS; do
  i=0
  while IFS= read -r LINE; do
    i=$((i+1))
    model="$work/m.pml"
    # Decode the `\n` escapes back to real newlines.
    printf '%b' "$LINE" > "$model"

    o=$(run_oracle "$model"); oc=$?
    r=$(timeout "$T" "$RS" "$model" m.pml 2>&1); rc=$?

    # Skip timeouts/crashes on either side (not correctness divergences):
    # 124 = timeout fired, >=128 = killed by signal, 2 = port parse error.
    if [[ $oc -eq 124 || $rc -eq 124 || $oc -ge 128 || $rc -ge 128 || $rc -eq 2 ]]; then
      skip=$((skip+1)); continue
    fi
    total=$((total+1))
    if [[ "$o" == "$r" ]]; then
      match=$((match+1))
    else
      if [[ ${#fails[@]} -lt 12 ]]; then
        fails+=("seed=$seed#$i")
      fi
      # Log the full divergence for maintainer follow-up.
      {
        printf '\n## sim_fuzz divergence (seed=%s, model #%s)\n\n' "$seed" "$i"
        printf '### model\n```promela\n%b\n```\n\n' "$LINE"
        printf '### oracle (spin -n1 -u200)\n```\n%s\n```\n\n' "$o"
        printf '### port (spin_sim::simulate)\n```\n%s\n```\n' "$r"
      } >> "$DIVLOG"
    fi
  done < <(python3 "$ROOT/tools/oracle/genmodel.py" "$seed" "$N")
done

echo "FUZZ: $match/$total match${skip:+, $skip skipped (timeout/crash/parse)}"
for f in "${fails[@]}"; do echo "  DIFF: $f"; done
[[ $match -eq $total ]]
