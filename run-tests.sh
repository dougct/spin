#!/usr/bin/env bash
#
# Run the full spin-rs (Rust workspace) test suite in one shot:
#   1. rustfmt        — formatting is clean
#   2. clippy         — no warnings (treated as errors)
#   3. cargo test     — unit + integration tests AND the byte-for-byte golden
#                       corpus gates (corpus_lex / corpus_parse / corpus_pp /
#                       corpus_sym / corpus_flow / corpus_sim, plus the LTL
#                       golden gate) across the whole workspace
#   4. LTL fuzzer     — random LTL formulas, oracle-differential (tools/oracle)
#   5. Stage J        — (opt-in) compile+run every generated verifier and compare
#                       the verdict/counts to the oracle (VERIFY_PAN=1)
#
# Usage:
#   ./run-tests.sh               # full suite (fuzz: 500 formulas x 5 seeds)
#   FUZZ_N=0    ./run-tests.sh    # skip the fuzzer (fast)
#   FUZZ_N=2000 ./run-tests.sh    # heavier fuzz pass
#   VERIFY_PAN=1 ./run-tests.sh   # also compile+run all 78 verifiers (Stage J)
#
# Exits non-zero if any step fails. Per-step logs are written under /tmp.
set -uo pipefail
cd "$(dirname "$0")"

FUZZ_N="${FUZZ_N:-500}"
fail=0
LOG=/tmp/spinrs-tests
mkdir -p "$LOG"

step() { printf '\n=== %s ===\n' "$1"; }
pass() { printf '  [PASS] %s\n' "$1"; }
bad()  { printf '  [FAIL] %s\n' "$1"; fail=1; }

# The template source-drift guard (spin-pangen templates_guard.rs runs
# tools/transcribe_templates.py --check/--selftest) skips gracefully when python3
# is absent. In this canonical lane that would be a silent no-op, so warn loudly
# (batch-1 review R7). The byte-exact corpus gate still protects the output.
if ! command -v python3 >/dev/null 2>&1; then
    printf '  [WARN] python3 not found -> template source-drift guard is INACTIVE\n'
fi

step "1/4 rustfmt --check"
if cargo fmt --all -- --check >"$LOG/fmt.log" 2>&1; then
    pass "formatting clean"
else
    bad "rustfmt found diffs -> $LOG/fmt.log"
fi

step "2/4 clippy (workspace, all targets, -D warnings)"
if cargo clippy --workspace --all-targets -- -D warnings >"$LOG/clippy.log" 2>&1; then
    pass "no warnings"
else
    bad "clippy warnings/errors -> $LOG/clippy.log"
fi

step "3/4 cargo test --workspace (unit + integration + golden corpus gates)"
if cargo test --workspace >"$LOG/test.log" 2>&1; then
    n=$(grep -cE "test result: ok" "$LOG/test.log")
    pass "$n test binaries green"
else
    bad "test failures -> $LOG/test.log"
    grep -E "test result: FAILED|^test .* FAILED" "$LOG/test.log" | head
fi

# Surface the headline differential gate numbers (these assert internally, so a
# regression already fails step 3; this just makes the coverage visible).
step "    headline corpus gates"
cargo test -p spin-sim --test corpus_sim -- --nocapture 2>&1 \
    | grep -oE "sim corpus: [0-9]+/[0-9]+ match" | sed 's/^/    /'
cargo test -p spin-pp --test corpus_pp 2>&1 \
    | grep -qE "test result: ok" && echo "    pp corpus: pretty-print matches oracle"
cargo test -p spin-pangen --test corpus_gen -- --nocapture 2>&1 \
    | grep -oE "gen corpus (pan\.[a-z]|gen\.txt): [0-9]+/[0-9]+ match" | sed 's/^/    /'
cargo test -p spin-pangen --test panh_section -- --nocapture 2>&1 \
    | grep -oE "pan.h H1-H4 prefix: [0-9]+/[0-9]+ match" | sed 's/^/    /'
cargo test -p spin-pangen --test panc_section -- --nocapture 2>&1 \
    | grep -oE "pan.c C1-C6 prefix: [0-9]+/[0-9]+ match" | sed 's/^/    /'

step "4/4 LTL fuzzer (random formulas, oracle differential)"
if [ "$FUZZ_N" = 0 ]; then
    printf '  [SKIP] FUZZ_N=0\n'
else
    res=$(bash tools/oracle/ltl_fuzz.sh "$FUZZ_N" 1 2 3 4 5 2>&1 | grep -E "FUZZ:" | tail -1)
    m=$(printf '%s' "$res" | grep -oE '[0-9]+/[0-9]+' | head -1)
    if [ -n "$m" ] && [ "${m%/*}" = "${m#*/}" ]; then
        pass "$res"
    else
        bad "fuzz mismatch: ${res:-no output}"
    fi
    # Inline-`ltl {}` ECHO differential (spin.y::recursive + comwork), covering the
    # temporal-in-ProMeLa-expression token-number leak (the patterns.pml pc10 path)
    # on random temporal/expression-mixed formulas.
    eres=$(bash tools/oracle/ltl_echo_fuzz.sh "$FUZZ_N" 1 2 3 4 5 2>&1 | grep -E "ECHO FUZZ:" | tail -1)
    em=$(printf '%s' "$eres" | grep -oE '[0-9]+/[0-9]+' | head -1)
    if [ -n "$em" ] && [ "${em%/*}" = "${em#*/}" ]; then
        pass "$eres"
    else
        bad "echo fuzz mismatch: ${eres:-no output}"
    fi
fi

step "5/5 Stage J verifier verdict-equivalence (opt-in: VERIFY_PAN=1)"
if [ "${VERIFY_PAN:-0}" = 0 ]; then
    printf '  [SKIP] set VERIFY_PAN=1 to compile+run all 78 verifiers vs the oracle\n'
else
    # Compiles+runs 156 C verifiers (oracle golden + spin-rs) and diffs the
    # normalized verification summary; also the non-vacuity perturbation tripwire.
    if cargo test -p spin-pangen --test compile_verifier -- --ignored --nocapture \
        >"$LOG/verify.log" 2>&1; then
        res=$(grep -oE "verifier corpus default: [0-9]+/[0-9]+ match" "$LOG/verify.log" | tail -1)
        m=$(printf '%s' "$res" | grep -oE '[0-9]+/[0-9]+' | head -1)
        if [ -n "$m" ] && [ "${m%/*}" = "${m#*/}" ]; then
            pass "$res"
        else
            bad "verifier gate: ${res:-no output} -> $LOG/verify.log"
        fi
    else
        bad "verifier verdict-equivalence -> $LOG/verify.log"
        grep -E "DIFF:|verifier corpus default|panicked" "$LOG/verify.log" | head
    fi
fi

step "third-party differential corpus (opt-in: THIRDPARTY_GEN=1)"
if [ "${THIRDPARTY_GEN:-0}" = 0 ]; then
    printf '  [SKIP] set THIRDPARTY_GEN=1 to diff the 35 HSF-SPIN models vs the oracle\n'
else
    # Runs each tests/thirdparty/albl model through `spin -a` on both the oracle and
    # the Rust port and asserts its classification matches the manifest.tsv baseline
    # (a MATCH must never regress). See plans/HARNESS-FINDINGS.md for the MISMATCHes.
    if THIRDPARTY_GEN=1 cargo test -p spin-pangen --test thirdparty_gen -- --nocapture \
        >"$LOG/thirdparty.log" 2>&1; then
        res=$(grep -oE "classification: \{.*\}" "$LOG/thirdparty.log" | tail -1)
        pass "third-party corpus baseline held ${res:+($res)}"
    else
        bad "third-party corpus drifted from manifest.tsv -> $LOG/thirdparty.log"
        grep -E "baseline .* but now|classification|panicked" "$LOG/thirdparty.log" | head
    fi
fi

step "summary"
if [ "$fail" = 0 ]; then
    printf '  ALL CHECKS PASSED\n'
else
    printf '  SOME CHECKS FAILED (see logs under %s)\n' "$LOG"
fi
exit "$fail"
