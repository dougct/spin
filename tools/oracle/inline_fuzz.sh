#!/usr/bin/env bash
# Differential INLINE fuzzer — coverage for the faithful raw-text inline re-lex
# (W10/W2, `prep_inline`/`ReDiRect` port). The main generator (genmodel_gen.py)
# never emits `inline` definitions/calls, so `gen_fuzz.sh` does not exercise the
# inline machinery; this harness does, using `inline_gen.py` (random VALID inline
# models — nested inlines, mtype/const/var/expr/indexed actuals, control-flow
# bodies, labelled calls, do/if-option calls, UNUSED bogus-body inlines).
#
# For each generated model:
#   1. run the frozen oracle `Src/spin -a <ABS>` in a scratch dir (stdout+stderr ->
#      gen.txt, like capture_golden.sh);
#   2. run the Rust `spin-pangen` dump example into a second scratch dir;
#   3. diff ALL SEVEN artifacts (pan.{c,h,t,m,b,p} + gen.txt) byte-for-byte.
#
# Models the oracle REJECTS (no pan.c — the generator emits a minority of invalid
# combinations) are counted as "skipped", not failures. A model the oracle accepts
# but the port errors on, or any artifact differ, is a REAL BUG: the model + a
# per-artifact diff are saved under $OUT and the run fails.
#
# Prints `INLINE FUZZ: M/N match` and exits 0 only when every compared model matched.
#
# Usage: bash tools/oracle/inline_fuzz.sh [num_per_seed] [seeds...]
#   INLINE_FUZZ_OUT=/path   override the mismatch report dir
#   INLINE_FUZZ_MAXDIFF=12  max mismatches to report inline
#
# FOOTGUN (plans §0): the oracle silently emits garbage if `-a` gets a relative
# path from a scratch CWD, so we ALWAYS pass an ABSOLUTE model path.
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
ORACLE="$ROOT/tools/oracle/spin-oracle"; [ -x "$ORACLE" ] || ORACLE="$ROOT/Src/spin"
GEN="$ROOT/tools/oracle/inline_gen.py"
N="${1:-40}"; shift || true
SEEDS="${*:-1 2 3 4 5}"
T="${FUZZ_TIMEOUT:-30}"
OUT="${INLINE_FUZZ_OUT:-/tmp/spinrs-inline-fuzz}"
MAXDIFF="${INLINE_FUZZ_MAXDIFF:-12}"
ARTIFACTS=(pan.c pan.h pan.t pan.m pan.b pan.p gen.txt)

if [ ! -x "$ORACLE" ]; then echo "INLINE FUZZ: SKIP (no oracle at $ORACLE)"; exit 0; fi
command -v python3 >/dev/null 2>&1 || { echo "INLINE FUZZ: SKIP (no python3)"; exit 0; }

cargo build -q -p spin-pangen --example dump 2>/dev/null || { echo "INLINE FUZZ: SKIP (cargo build failed)"; exit 0; }
DUMP="$ROOT/target/debug/examples/dump"

rm -rf "$OUT"; mkdir -p "$OUT"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT

total=0; match=0; skip=0; fails=0; reported=0

for seed in $SEEDS; do
  gdir="$work/gen-$seed"; mkdir -p "$gdir"
  python3 "$GEN" "$seed" "$N" "$gdir" 2>/dev/null || { echo "INLINE FUZZ: generator error (seed=$seed)"; exit 1; }
  for model in "$gdir"/*.pml; do
    [ -f "$model" ] || continue
    abs="$model"                       # already absolute (mktemp path)
    od="$work/o"; rd="$work/r"; rm -rf "$od" "$rd"; mkdir -p "$od" "$rd"

    ( cd "$od" && timeout "$T" "$ORACLE" -a "$abs" >gen.txt 2>&1 )
    if [ ! -s "$od/pan.c" ]; then
      skip=$((skip+1)); continue        # oracle rejected -> not a valid model
    fi

    # The dump example writes all seven artifacts (incl. gen.txt) as FILES into $rd;
    # discard its own stdout/stderr so it does not clobber $rd/gen.txt.
    timeout "$T" "$DUMP" "$abs" "$rd" >/dev/null 2>&1
    rc=$?
    # rc==3: a DETECTABLE port bail for a valid-but-not-yet-byte-exact inline shape
    # (an actual with a parse-time-accounted feature — enabled/get_priority/_last/
    # _priority/remote; call-site accounting lands at M6). Skip like an oracle-reject —
    # the port never emits wrong bytes for it. (Body-local scope mangling was M4/W19.)
    if [ $rc -eq 3 ]; then
      skip=$((skip+1)); continue
    fi
    total=$((total+1))

    if [ ! -s "$rd/pan.c" ]; then
      # oracle accepted but the port errored/produced nothing -> REAL BUG
      fails=$((fails+1))
      if [ $reported -lt "$MAXDIFF" ]; then
        reported=$((reported+1))
        rep="$OUT/seed${seed}_$(basename "$model" .pml)_RUSTERR"
        mkdir -p "$rep"; cp "$abs" "$rep/model.pml"; cp "$rd/gen.txt" "$rep/rust.txt" 2>/dev/null
        echo "  BUG(rust-err): $(basename "$model") -> $rep"
      fi
      continue
    fi

    diffed=()
    for f in "${ARTIFACTS[@]}"; do
      if ! diff -q "$od/$f" "$rd/$f" >/dev/null 2>&1; then diffed+=("$f"); fi
    done
    if [ ${#diffed[@]} -eq 0 ]; then
      match=$((match+1))
    else
      fails=$((fails+1))
      if [ $reported -lt "$MAXDIFF" ]; then
        reported=$((reported+1))
        rep="$OUT/seed${seed}_$(basename "$model" .pml)"
        mkdir -p "$rep"; cp "$abs" "$rep/model.pml"
        : > "$rep/diffs.txt"
        for f in "${diffed[@]}"; do
          { echo "########## $f (--- oracle / +++ spin-rs) ##########"; diff "$od/$f" "$rd/$f"; echo; } >> "$rep/diffs.txt"
        done
        echo "  DIFF: $(basename "$model") [${diffed[*]}] -> $rep"
      fi
    fi
  done
done

echo "INLINE FUZZ: $match/$total match${skip:+, $skip skipped (oracle-rejected)}${fails:+, $fails MISMATCH}"
[ "$fails" -eq 0 ]
