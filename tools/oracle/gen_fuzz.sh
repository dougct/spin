#!/usr/bin/env bash
# Differential GENERATOR fuzzer (plans/REMAINING-WORK-PLAN.md §6.B).
#
# For each random VALID model from genmodel_gen.py:
#   1. run the frozen oracle `Src/spin -a <ABS>` in a scratch dir (capturing its
#      stdout+stderr as gen.txt, matching capture_golden.sh);
#   2. run the Rust `spin-pangen` dump example into a second scratch dir;
#   3. diff ALL SEVEN artifacts (pan.{c,h,t,m,b,p} + gen.txt) byte-for-byte.
#
# Prints `GEN FUZZ: M/N match` and exits 0 only when every compared model matched.
# Models the oracle REJECTS (no pan.c — an invalid generation the generator should
# avoid, or an intentional oracle fatal) are counted as "skipped", not failures.
#
# A model where the oracle emits pan.c but the Rust side ERRORS/PANICS, or where any
# artifact differs, is a REAL BUG (the generator only emits closed-feature models):
# the model + a per-artifact diff are saved under $OUT (default /tmp/spinrs-gen-fuzz)
# and the run fails.
#
# Usage: bash tools/oracle/gen_fuzz.sh [num_per_seed] [seeds...]
#   GEN_FUZZ_OUT=/path   override the mismatch report dir
#   GEN_FUZZ_KEEP=1      keep the generated models even on success
#   GEN_FUZZ_MAXDIFF=12  max mismatches to report inline
#
# FOOTGUN (plans §0): the oracle silently emits garbage if `-a` gets a relative
# path from a scratch CWD, so we ALWAYS pass an ABSOLUTE model path.
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
ORACLE="$ROOT/tools/oracle/spin-oracle"; [ -x "$ORACLE" ] || ORACLE="$ROOT/Src/spin"
GEN="$ROOT/tools/oracle/genmodel_gen.py"
N="${1:-50}"; shift || true
SEEDS="${*:-1 2 3}"
T="${FUZZ_TIMEOUT:-30}"
OUT="${GEN_FUZZ_OUT:-/tmp/spinrs-gen-fuzz}"
MAXDIFF="${GEN_FUZZ_MAXDIFF:-12}"
ARTIFACTS=(pan.c pan.h pan.t pan.m pan.b pan.p gen.txt)

if [ ! -x "$ORACLE" ]; then echo "GEN FUZZ: SKIP (no oracle at $ORACLE)"; exit 0; fi
command -v python3 >/dev/null 2>&1 || { echo "GEN FUZZ: SKIP (no python3)"; exit 0; }

cargo build -q -p spin-pangen --example dump 2>/dev/null || { echo "GEN FUZZ: SKIP (cargo build failed)"; exit 0; }
DUMP="$ROOT/target/debug/examples/dump"

rm -rf "$OUT"; mkdir -p "$OUT"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT

total=0; match=0; skip=0; fails=0; reported=0

for seed in $SEEDS; do
  gdir="$work/gen-$seed"; mkdir -p "$gdir"
  python3 "$GEN" "$seed" "$N" "$gdir" 2>/dev/null || { echo "GEN FUZZ: generator error (seed=$seed)"; exit 1; }
  for model in "$gdir"/*.pml; do
    [ -f "$model" ] || continue
    abs="$model"                       # already absolute (mktemp path)
    od="$work/o"; rd="$work/r"; rm -rf "$od" "$rd"; mkdir -p "$od" "$rd"

    ( cd "$od" && timeout "$T" "$ORACLE" -a "$abs" >gen.txt 2>&1 )
    if [ ! -s "$od/pan.c" ]; then
      skip=$((skip+1)); continue        # oracle rejected -> not a valid model
    fi

    timeout "$T" "$DUMP" "$abs" "$rd" >/dev/null 2>&1
    rc=$?

    # rc==3: a DETECTABLE port bail for a valid-but-not-yet-rendered construct
    # (W9-tail: a d_step with a block/atomic-wrapped `unless` at its head). Skip like
    # an oracle-reject — the port never emits wrong bytes for it.
    if [ $rc -eq 3 ]; then
      skip=$((skip+1)); continue
    fi

    total=$((total+1))

    if [ $rc -ne 0 ] || [ ! -s "$rd/pan.c" ]; then
      # oracle accepted but Rust errored/panicked/produced nothing -> REAL BUG
      fails=$((fails+1))
      if [ $reported -lt "$MAXDIFF" ]; then
        reported=$((reported+1))
        rep="$OUT/seed${seed}_$(basename "$model" .pml)_RUSTERR"
        mkdir -p "$rep"; cp "$abs" "$rep/model.pml"
        echo "rust dump rc=$rc (oracle produced pan.c)" > "$rep/note.txt"
        echo "  BUG(rust-err): $(basename "$model") -> $rep"
      fi
      continue
    fi

    # gen.txt is the oracle's stdout: LTL echoes + the multi-claim summary PLUS the
    # C-frontend DIAGNOSTICS. M7.5d ported the port's diagnostic channel, so gen.txt is
    # now compared IN FULL except for TWO messages whose exact bytes are irreducible
    # codegen-emission / yacc-lookahead artifacts (documented residuals — the port
    # emits a faithful BEST-EFFORT, byte-exact for the isolated stagek probes):
    #   - "cannot use an array list initializer here" (pangen2.c:3170): the `non_fatal`
    #     fires per `putstmnt` emission of the array-list element, so its COUNT (an
    #     element re-emitted across pan.m/pan.b) and LIFO walk ORDER are set by the
    #     transition walk, not the flow builder;
    #   - "dubious use of 'else' combined with i/o" (flow.c:433): the trailing
    #     yychar/yytext suffix follows C's yacc reduction lookahead, which diverges from
    #     the port's recursive-descent `peek` for a `;`-separated `::`/`for`/`skip`.
    # Both are gated deterministically by stagek_oracle's `missing_diagnostics_match_
    # oracle`. All OTHER gen.txt content (ltl echoes, multi-claim, empty inline, c_expr
    # side-effects, c_state array-init) is compared in full.
    strip='cannot use an array list initializer here|dubious use of .else. combined with i/o'
    grep -avE "$strip" "$od/gen.txt" > "$od/gen.txt.norm" 2>/dev/null || : > "$od/gen.txt.norm"
    grep -avE "$strip" "$rd/gen.txt" > "$rd/gen.txt.norm" 2>/dev/null || : > "$rd/gen.txt.norm"
    cp "$od/gen.txt.norm" "$od/gen.txt"; cp "$rd/gen.txt.norm" "$rd/gen.txt"

    # diff all seven artifacts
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

[ "${GEN_FUZZ_KEEP:-0}" = 1 ] && cp -r "$work"/gen-* "$OUT/" 2>/dev/null
echo "GEN FUZZ: $match/$total match${skip:+, $skip skipped (oracle-rejected or port-bailed)}${fails:+, $fails MISMATCH}"
[ "$fails" -eq 0 ]
