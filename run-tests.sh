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

# §6.F oracle-version drift guard: every "byte-exact vs the oracle" claim (the corpus
# goldens, Stage-J, the third-party ratchet, the fuzzers) assumes the frozen Spin 6.5.2
# (2025-09-18). If an oracle binary on disk is a DIFFERENT build, those comparisons
# silently regress. Assert the EXACT version string for whichever oracle binaries are
# present; a wrong version is a hard FAIL, an absent binary is fine (a source-only
# checkout / worktree just skips the live-oracle lanes).
step "0 oracle-version drift guard (§6.F)"
EXPECT_VER="Spin Version 6.5.2 -- 18 September 2025"
oracle_seen=0
for ob in Src/spin tools/oracle/spin-oracle; do
    [ -x "$ob" ] || continue
    oracle_seen=1
    got=$("$ob" -V 2>&1 | head -1)
    if [ "$got" = "$EXPECT_VER" ]; then
        pass "$ob is '$EXPECT_VER'"
    else
        bad "$ob VERSION DRIFT: got '$got', expected '$EXPECT_VER'"
    fi
done
[ "$oracle_seen" = 0 ] && printf '  [SKIP] no oracle binary present (Src/spin / tools/oracle/spin-oracle)\n'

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
    printf '  [SKIP] set THIRDPARTY_GEN=1 to diff the third-party corpora vs the oracle\n'
else
    # Runs each model in every tests/thirdparty/<corpus>/ (albl HSF-SPIN + futexes)
    # through `spin -a` on both the oracle and the Rust port and asserts its
    # classification matches that corpus's manifest.tsv baseline (a MATCH must never
    # regress). See plans/HARNESS-FINDINGS.md for the MISMATCHes.
    if THIRDPARTY_GEN=1 cargo test -p spin-pangen --test thirdparty_gen -- --nocapture \
        >"$LOG/thirdparty.log" 2>&1; then
        res=$(grep -oE "classification: \{.*\}" "$LOG/thirdparty.log" | tail -1)
        pass "third-party corpus baseline held ${res:+($res)}"
    else
        bad "third-party corpus drifted from manifest.tsv -> $LOG/thirdparty.log"
        grep -E "baseline .* but now|classification|panicked" "$LOG/thirdparty.log" | head
    fi
fi

step "6 differential generator fuzzer (§6.B, opt-in: GEN_FUZZ_N>0)"
# Generates VALID random Promela over the closed feature set and diffs ALL SEVEN
# pan.* artifacts vs the live oracle (tools/oracle/gen_fuzz.sh). Default OFF (0):
# it currently REPORTS open findings (plans/HARNESS-FINDINGS.md #001-#005 — real
# port bugs on novel valid models that the 78-model corpus never exercised), so it
# is a bug-finding lane, not yet a blocking gate. Mismatches are surfaced as a
# WARNING (they do not fail the suite) until those findings are fixed in
# crates/*/src; then flip WARN->bad to promote it to a hard gate. The opt-in knobs
# GENFUZZ_{EMBEDDED_C,FORIN_ARRAY,PRIORITY,UNLESS}=1 re-enable each parked feature.
GEN_FUZZ_N="${GEN_FUZZ_N:-0}"
if [ "$GEN_FUZZ_N" = 0 ]; then
    printf '  [SKIP] set GEN_FUZZ_N>0 to fuzz `spin -a` on random valid models\n'
else
    gres=$(bash tools/oracle/gen_fuzz.sh "$GEN_FUZZ_N" 1 2 3 2>&1 | grep -E "GEN FUZZ:" | tail -1)
    gm=$(printf '%s' "$gres" | grep -oE '[0-9]+/[0-9]+' | head -1)
    if [ -n "$gm" ] && [ "${gm%/*}" = "${gm#*/}" ]; then
        pass "$gres"
    else
        printf '  [WARN] %s (open findings 001-005; see /tmp/spinrs-gen-fuzz + plans/HARNESS-FINDINGS.md)\n' "${gres:-no output}"
    fi
fi

step "7 multi-seed simulator differential gate (§6.E, opt-in: SIM_SEEDS)"
# Beyond the seed-1 corpus_sim golden gate, run the LIVE oracle at extra seeds and
# diff spin_sim::simulate. Default: seed 1 only (already covered by corpus_sim), so
# this is a no-op unless SIM_SEEDS lists more (e.g. SIM_SEEDS=1,2,3,4,5,17,99).
# Like the §6.B fuzzer this is a bug-DISCOVERY lane. Finding #006 (priorities.pml
# priority-scheduling) is now FIXED; the lane still surfaces a SEPARATE pre-existing
# divergence on the pftp models (App.F.pftp@seed3/4, p347.pftp.ses5@seed5 — a
# rendezvous-path issue, NOT priority), so a mismatch stays a WARNING (does not fail
# the suite) until that is fixed in crates/*/src; then flip WARN->bad to promote it.
if [ -z "${SIM_SEEDS:-}" ]; then
    printf '  [SKIP] set SIM_SEEDS=1,2,3,4,5,17,99 to differential-check extra sim seeds\n'
else
    SIM_SEEDS="$SIM_SEEDS" cargo test -p spin-sim --test multi_seed_sim -- --ignored --nocapture \
        >"$LOG/multiseed.log" 2>&1 || true
    res=$(grep -oE "multi-seed sim: [0-9]+/[0-9]+ match" "$LOG/multiseed.log" | tail -1)
    m=$(printf '%s' "$res" | grep -oE '[0-9]+/[0-9]+' | head -1)
    if [ -n "$m" ] && [ "${m%/*}" = "${m#*/}" ]; then
        pass "$res"
    else
        printf '  [WARN] %s (open pftp sim divergence; see %s)\n' "${res:-no output}" "$LOG/multiseed.log"
        grep -E "DIFF" "$LOG/multiseed.log" | head
    fi
fi

step "summary"
if [ "$fail" = 0 ]; then
    printf '  ALL CHECKS PASSED\n'
else
    printf '  SOME CHECKS FAILED (see logs under %s)\n' "$LOG"
fi
exit "$fail"
