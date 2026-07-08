#!/usr/bin/env bash
# Differential fuzz of the inline-`ltl {}` ECHO render (spin.y::recursive +
# pangen3.c::comwork), the path the patterns.pml `pc10` fix touches. For each
# random mixed formula (temporal ops interleaved with ProMeLa-expression ops):
#   * oracle: wrap it in a minimal model, run `spin -a`, take the `ltl p:` echo
#     line printed at parse time (before never-claim generation);
#   * spin-rs: `spin_pangen::ltl_echo` (parse_ltl + comwork render, no claims).
# Then diff. A formula the oracle rejects (no `ltl p:` line) is skipped, not a
# failure — we only compare formulas both sides parse.
#
# Usage: bash tools/oracle/ltl_echo_fuzz.sh [num_per_seed] [seeds...]
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
ORACLE="$ROOT/tools/oracle/spin-oracle"
[ -x "$ORACLE" ] || ORACLE="$ROOT/Src/spin"
cargo build -q -p spin-pangen --example ltl_echo 2>/dev/null
RS="$ROOT/target/debug/examples/ltl_echo"
N="${1:-200}"; shift || true
SEEDS="${*:-1 2 3}"
T="${FUZZ_TIMEOUT:-5}"
scratch="$(mktemp -d)"; trap 'rm -rf "$scratch"' EXIT

total=0; match=0; skip=0; fails=()
for seed in $SEEDS; do
  # Collect this seed's formulas, render all Rust echoes in one process.
  mapfile -t forms < <(python3 "$ROOT/tools/oracle/genltl_mixed.py" "$seed" "$N")
  mapfile -t rustechoes < <(printf '%s\n' "${forms[@]}" | "$RS")
  for i in "${!forms[@]}"; do
    F="${forms[$i]}"
    printf 'byte P, Q, R, S, T;\nchan q = [1] of { byte };\nltl p { %s }\n' "$F" > "$scratch/m.pml"
    # Oracle echo is printed during parsing; grab it even if a later stage errors.
    o=$(cd "$scratch" && timeout "$T" "$ORACLE" -a "$scratch/m.pml" 2>/dev/null | sed -n 's/^ltl p: //p')
    [ -z "$o" ] && { skip=$((skip+1)); continue; }   # oracle rejected -> skip
    r="${rustechoes[$i]}"
    total=$((total+1))
    if [ "$o" = "$r" ]; then match=$((match+1));
    else [ ${#fails[@]} -lt 12 ] && fails+=("$F"$'\n    oracle: '"$o"$'\n    spinrs: '"$r"); fi
  done
done
echo "ECHO FUZZ: $match/$total match${skip:+, $skip skipped (oracle-rejected)}"
for f in "${fails[@]}"; do echo "  DIFF: $f"; done
[ "$match" -eq "$total" ]
