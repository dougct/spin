#!/usr/bin/env bash
# Capture golden pan.* outputs from the frozen C oracle for the §6.D synthetic
# corpus (plans M7.2). Mirrors capture_golden.sh but over tests/synthetic/:
#
#   tests/synthetic/models/<name>.pml   -> tests/synthetic/golden/<name>/pan.{c,h,t,m,b,p}
#
# Only the six compilable artifacts are captured (the synthetic_corpus gate diffs
# exactly those — the same set stagek_oracle uses; gen.txt is a dumper echo
# artifact for these non-echo models). Each model is generated with its GOLDEN
# dir as CWD so the oracle's transient pan.pre / _spin_nvr.tmp stay isolated.
#
# FOOTGUN (plans §0): `spin -a` silently emits garbage if handed a RELATIVE path
# from a scratch CWD, so we always pass the ABSOLUTE model path (the same path
# the synthetic_corpus gate canonicalizes to — it is embedded in the pan.c/.h
# banners and pan.m `// STATE` comments, so it MUST match the checkout at
# /home/dougct/Spin, exactly like tests/golden/).
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
ORACLE="$ROOT/tools/oracle/spin-oracle"; [ -x "$ORACLE" ] || ORACLE="$ROOT/Src/spin"
TIMEOUT="${SPIN_ORACLE_TIMEOUT:-60}"
SYN="$ROOT/tests/synthetic"
ARTS=(pan.c pan.h pan.t pan.m pan.b pan.p)

while read -r name; do
  [[ "$name" =~ ^#|^$ ]] && continue
  model="$SYN/models/$name.pml"
  [ -f "$model" ] || { echo "MISSING model: $model" >&2; exit 1; }
  abs="$(cd "$(dirname "$model")" && pwd)/$(basename "$model")"
  out="$SYN/golden/$name"
  mkdir -p "$out"
  ( cd "$out"
    # Drop ANY prior capture first so a failed/timed-out re-run leaves the
    # artifacts ABSENT (caught by the -s check below) instead of silently
    # validating stale goldens (codex M7 review finding 3).
    rm -f pan.* _spin_nvr.tmp
    timeout "$TIMEOUT" "$ORACLE" -a "$abs" </dev/null >/dev/null 2>&1 || true
    rm -f pan.pre _spin_nvr.tmp
    for a in "${ARTS[@]}"; do
      [ -s "$a" ] || { echo "MISSING $a for $name (oracle failed / timed out?)" >&2; exit 1; }
    done
  )
  echo "captured $name"
done < "$SYN/MANIFEST.txt"
echo "synthetic goldens captured under $SYN/golden/"
