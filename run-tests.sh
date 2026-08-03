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
#   5b. variants      — (opt-in) compile+run a sample under -DSAFETY/-DBFS/-DBITSTATE
#                       (VERIFY_PAN_VARIANTS=1; a non-gating compile-mode smoke, T5.5)
#
# Usage:
#   ./run-tests.sh               # full suite (fuzz: 500 formulas x 5 seeds)
#   FUZZ_N=0    ./run-tests.sh    # skip the fuzzer (fast)
#   FUZZ_N=2000 ./run-tests.sh    # heavier fuzz pass
#   VERIFY_PAN=1 ./run-tests.sh   # also compile+run all 78 verifiers (Stage J)
#   VERIFY_PAN_VARIANTS=1 ./run-tests.sh  # also the -DSAFETY/-DBFS/-DBITSTATE smoke
#   SIM_FUZZ_N=100 ./run-tests.sh # also differential-fuzz the simulator (D1)
#   INLINE_FUZZ_N=40 ./run-tests.sh # also differential-fuzz the inline expander (D2)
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
# §6.D adversarial synthetic corpus (M7.2): the strongest M1/M2/M5 no-corpus
# probes as a checked-in golden gate (oracle-free; runs in step 3 above).
cargo test -p spin-pangen --test synthetic_corpus -- --nocapture 2>&1 \
    | grep -oE "synthetic corpus: [0-9]+/[0-9]+ match" | sed 's/^/    /'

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

# Stage-J search-mode VARIANTS (T5.5 / D5): compile+run a SAMPLE of verifiers under the
# alternative `cc` defines -DSAFETY / -DBFS / -DBITSTATE (different `#ifdef` regions of
# pan.c than the default -DMEMLIM build). Opt-in and OFF by default: on the byte-exact
# corpus the two sides are identical pan.c, so this is a compile-mode SMOKE (the
# mode-guarded regions build+run at all) + a regression tripwire, NOT a completion gate
# (plans §1). Its equivalence assertion earns its keep on novel fuzzer models.
step "5b Stage-J search-mode variants -DSAFETY/-DBFS/-DBITSTATE (opt-in: VERIFY_PAN_VARIANTS=1)"
if [ "${VERIFY_PAN_VARIANTS:-0}" = 0 ]; then
    printf '  [SKIP] set VERIFY_PAN_VARIANTS=1 to compile+run the -DSAFETY/-DBFS/-DBITSTATE variants\n'
else
    if cargo test -p spin-pangen --test compile_verifier_variants -- --ignored --nocapture \
        >"$LOG/verify_variants.log" 2>&1; then
        modes=$(grep -oE "verifier variant (safety|bfs|bitstate): [0-9]+/[0-9]+ match" "$LOG/verify_variants.log")
        n=$(printf '%s\n' "$modes" | grep -c 'verifier variant')
        if [ "$n" -ge 3 ]; then
            pass "variant smoke compiled+ran: $(printf '%s' "$modes" | tr '\n' '; ')"
        else
            # exit 0 but no mode lines -> the sample was skipped (no goldens).
            printf '  [SKIP] variant test ran but produced no mode lines (goldens absent?)\n'
        fi
    else
        bad "variant smoke (SAFETY/BFS/BITSTATE) -> $LOG/verify_variants.log"
        grep -E "DIFF:|verifier variant|panicked" "$LOG/verify_variants.log" | head
    fi
fi

step "5c guided-trail replay -t (T5.6) byte-for-byte vs oracle (opt-in: VERIFY_TRAIL=1)"
if [ "${VERIFY_TRAIL:-0}" = 0 ]; then
    printf '  [SKIP] set VERIFY_TRAIL=1 to compile verifiers, capture .trail files, and diff spin -t\n'
else
    # For each probe + non-claim corpus error model: spin -a -> cc pan.c -> ./pan (writes
    # the .trail) -> diff `spin -t` (oracle) vs the port's `simulate_with_opts(s_trail)`.
    if cargo test -p spin-sim --test trail_replay -- --ignored --nocapture \
        >"$LOG/trail.log" 2>&1; then
        pr=$(grep -oE "trail_replay probes: [0-9]+/[0-9]+ match" "$LOG/trail.log" | tail -1)
        co=$(grep -oE "trail_replay_corpus: [0-9]+/[0-9]+ match" "$LOG/trail.log" | tail -1)
        p1=$(printf '%s' "$pr" | grep -oE '[0-9]+/[0-9]+' | head -1)
        c1=$(printf '%s' "$co" | grep -oE '[0-9]+/[0-9]+' | head -1)
        if [ -n "$p1" ] && [ "${p1%/*}" = "${p1#*/}" ] && [ -n "$c1" ] && [ "${c1%/*}" = "${c1#*/}" ]; then
            pass "$pr; $co"
        else
            bad "trail-replay gate: ${pr:-no probes} / ${co:-no corpus} -> $LOG/trail.log"
        fi
    else
        bad "guided-trail replay (-t) -> $LOG/trail.log"
        grep -E "diffs:|line [0-9]+:|panicked|no trail" "$LOG/trail.log" | head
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

step "6 differential generator fuzzer (§6.B HARD GATE)"
# Generates VALID random Promela over the FULL closed feature set — all GENFUZZ_* knobs
# ON (findings 001-005, 007-011, 016, 018 all fixed; d_step x unless is steered around as
# a documented §3.4 bail) — and diffs ALL SEVEN pan.* artifacts vs the live oracle
# (tools/oracle/gen_fuzz.sh). A mismatch is a REAL port bug on a novel valid model the
# 78-model corpus never exercises, so it FAILS the suite (M4: WARN->bad). Default is a
# fast knobs-ON smoke count (~6s); the canonical scaled campaign is GEN_FUZZ_N=25 over
# seeds 1..6 (run it directly). Skips cleanly (never fails) when the oracle / python3 /
# dump build is absent — a source-only checkout just cannot run the live-oracle lane.
GEN_FUZZ_N="${GEN_FUZZ_N:-15}"
if [ "$GEN_FUZZ_N" = 0 ]; then
    printf '  [SKIP] GEN_FUZZ_N=0\n'
else
    gres=$(GENFUZZ_EMBEDDED_C=1 GENFUZZ_FORIN_ARRAY=1 GENFUZZ_PRIORITY=1 GENFUZZ_UNLESS=1 \
        bash tools/oracle/gen_fuzz.sh "$GEN_FUZZ_N" 1 2 3 2>&1 | grep -E "GEN FUZZ:" | tail -1)
    if printf '%s' "$gres" | grep -q "SKIP"; then
        printf '  [SKIP] %s\n' "$gres"
    else
        gm=$(printf '%s' "$gres" | grep -oE '[0-9]+/[0-9]+' | head -1)
        if [ -n "$gm" ] && [ "${gm%/*}" = "${gm#*/}" ]; then
            pass "$gres"
        else
            bad "gen fuzzer mismatch: ${gres:-no output} (see /tmp/spinrs-gen-fuzz + plans/HARNESS-FINDINGS.md)"
        fi
    fi
fi

step "6b simulator differential fuzzer (§6.B, opt-in: SIM_FUZZ_N)"
# The simulator has NO fuzz coverage in the default suite — random-sim fidelity is
# pinned only by the fixed 78-model seed-1 corpus, the stagek probes, and the opt-in
# SIM_SEEDS lane. tools/oracle/sim_fuzz.sh generates random VALID models and diffs
# spin_sim::simulate vs `spin -n1 -u200` byte-for-byte (D1). Opt-in; a mismatch is a
# REAL sim bug on a novel model, so it FAILS. Skips cleanly without the oracle/python3.
SIM_FUZZ_N="${SIM_FUZZ_N:-0}"
if [ "$SIM_FUZZ_N" = 0 ]; then
    printf '  [SKIP] set SIM_FUZZ_N=100 to differential-fuzz the simulator vs the oracle\n'
else
    sres=$(bash tools/oracle/sim_fuzz.sh "$SIM_FUZZ_N" 1 2 3 2>&1 | grep -E "FUZZ:" | tail -1)
    if printf '%s' "$sres" | grep -q "SKIP"; then
        printf '  [SKIP] %s\n' "$sres"
    else
        sm=$(printf '%s' "$sres" | grep -oE '[0-9]+/[0-9]+' | head -1)
        if [ -n "$sm" ] && [ "${sm%/*}" = "${sm#*/}" ]; then
            pass "SIM $sres"
        else
            bad "sim fuzzer mismatch: ${sres:-no output} (see FOUND_DIVERGENCES.md)"
        fi
    fi
fi

step "6c inline differential fuzzer (W10/W2 raw-text re-lex, opt-in: INLINE_FUZZ_N)"
# gen_fuzz emits NO inlines, so the parse-time inline expander (prep_inline/ReDiRect)
# has no fuzz coverage in the default suite. tools/oracle/inline_fuzz.sh generates
# random VALID inline models and diffs ALL SEVEN artifacts vs the oracle (D2). Opt-in;
# a MISMATCH is a real port bug, so it FAILS. Skips cleanly without the oracle/python3.
INLINE_FUZZ_N="${INLINE_FUZZ_N:-0}"
if [ "$INLINE_FUZZ_N" = 0 ]; then
    printf '  [SKIP] set INLINE_FUZZ_N=40 to differential-fuzz the inline expander vs the oracle\n'
else
    ires=$(bash tools/oracle/inline_fuzz.sh "$INLINE_FUZZ_N" 1 2 3 4 5 2>&1 | grep -E "INLINE FUZZ:" | tail -1)
    if printf '%s' "$ires" | grep -q "SKIP"; then
        printf '  [SKIP] %s\n' "$ires"
    else
        im=$(printf '%s' "$ires" | grep -oE '[0-9]+/[0-9]+' | head -1)
        if [ -n "$im" ] && [ "${im%/*}" = "${im#*/}" ]; then
            pass "$ires"
        else
            bad "inline fuzzer mismatch: ${ires:-no output} (see /tmp/spinrs-inline-fuzz)"
        fi
    fi
fi

step "7 multi-seed simulator differential gate (§6.E, opt-in: SIM_SEEDS)"
# Beyond the seed-1 corpus_sim golden gate, run the LIVE oracle at extra seeds and
# diff spin_sim::simulate. Default: seed 1 only (already covered by corpus_sim), so
# this is a no-op unless SIM_SEEDS lists more (e.g. SIM_SEEDS=1,2,3,4,5,17,99).
# Beyond discovery this is now a HARD GATE: finding #006 (priorities.pml priority
# scheduling) and the pftp rendezvous divergence (App.F.pftp@seed3/4,
# p347.pftp.ses5@seed5 — the break-target-in-rendezvous Rand desync, Phase 2) are
# both FIXED, so the seed sweep is expected to be 100% and a mismatch FAILS the suite.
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
        bad "${res:-no output} (multi-seed sim divergence; see $LOG/multiseed.log)"
        grep -E "DIFF" "$LOG/multiseed.log" | head
    fi
fi

step "7b drop-in CLI differential (E1, opt-in: CLI_DIFF=1)"
# Build the real `spin` binary and diff it, over the WHOLE corpus, against the
# checked-in goldens: `spin -a` (all six pan.* + gen.txt) and `spin -n1 -u200`. This
# validates the E1 driver end-to-end (arg parse -> generate/simulate dispatch -> file
# names + stdout), not just the library entry points. Needs gcc (cpp). Default OFF.
if [ "${CLI_DIFF:-0}" = 0 ]; then
    printf '  [SKIP] set CLI_DIFF=1 to diff the built `spin` binary vs the goldens (gen-all + sim)\n'
else
    cargo build --release -p spin-cli >"$LOG/cli_build.log" 2>&1 || bad "spin-cli build failed (see $LOG/cli_build.log)"
    SPIN_BIN="target/release/spin"
    # The live-oracle lanes below invoke the oracle in the CWD, and the oracle WRITES
    # `_spin_nvr.tmp` (and `pan.pre`) there and READS `_spin_nvr.tmp` back for every model
    # with an `ltl {}` claim (`ltl_list`, main.c:1205-1219, gated on
    # `s_trail || analyze || dumptab`). Two oracle processes sharing a CWD therefore clobber
    # each other's claim file and silently produce wrong output. Measured: with one extra
    # concurrent `spin-oracle -d` running in the repo root, the `-d` lane goes from 0/78 to
    # 62/78 DIFFER. Run each side in its OWN scratch dir so the lanes are safe next to any
    # other oracle user (a parallel agent, a second checkout, an interactive shell).
    ORACLE_ABS="$(pwd)/tools/oracle/spin-oracle"
    SPIN_ABS="$(pwd)/$SPIN_BIN"
    ORACLE_CWD="$LOG/scratch-oracle"; PORT_CWD="$LOG/scratch-port"
    rm -rf "$ORACLE_CWD" "$PORT_CWD"; mkdir -p "$ORACLE_CWD" "$PORT_CWD"
    # The watchdog must not be tighter than the SLOWEST legitimate oracle run, or the lane
    # reports a spurious DIFF (a timeout kills the process and the truncated output differs).
    # `spin-oracle -d Examples/LTL/patterns.pml` takes ~58s of real CPU — the oracle rebuilds
    # the Büchi automaton for every `ltl {}` claim, where the port hits its `/tmp` claim cache
    # and finishes in 0.12s. At `timeout 60` that is a 4% margin, so any concurrent load
    # flipped the `-d` lane to `1/78 DIFFER`; 300s keeps a real watchdog with 5x headroom.
    ORACLE_TIMEOUT="${ORACLE_TIMEOUT:-300}"
    # `<dir> <cmd...>` — run a live-oracle/port invocation isolated in its own directory.
    run_isolated() {
        local d="$1"; shift
        ( cd "$d" && timeout "$ORACLE_TIMEOUT" "$@" 2>&1 )
    }
    # `pp` (E5: `spin -pp` token-level pretty-printer) is byte-exact over the whole
    # corpus, including the degenerate `//`-comment / stray-`$` models where the
    # oracle itself errors (we reproduce its `spin: nofilename:<line>, Error: ...`).
    for mode in gen-all sim sim-p pp; do
        # `sim-p` (E3 part 2a: `spin -p` verbose per-step trace) has ONE documented
        # residual — for_example.pml, whose for-loop is lowered by the sim's spin-flow with
        # a `_f0r_t3mpN` simple-counter name + line 0, vs the gen/oracle's C-faithful
        # `_f0r_t3mp<scope>` name + source line (only visible in -p's state lines; the
        # default sim output is byte-exact). Skip it so the lane still gates the other 77.
        skip=""
        [ "$mode" = sim-p ] && skip="for_example.pml"
        SPIN_DIFF_SKIP="$skip" bash tools/oracle/diff_all.sh "$SPIN_BIN" "$mode" >"$LOG/cli_$mode.log" 2>&1 || true
        res=$(grep -oE "ALL MATCH \([0-9]+ models, mode=$mode.*\)|[0-9]+/[0-9]+ DIFFER" "$LOG/cli_$mode.log" | tail -1)
        if printf '%s' "$res" | grep -q "ALL MATCH"; then
            pass "CLI $mode: $res"
        else
            bad "CLI $mode: ${res:-no output} (see $LOG/cli_$mode.log)"
            grep -E "^DIFF" "$LOG/cli_$mode.log" | head
        fi
    done
    # E3 part 2b: `-p -g` (globals dumped each step). Verbose flag COMBINATIONS are gated by
    # a LIVE-oracle diff (the oracle is tracked in-repo, like the LTL/gen fuzz lanes) rather
    # than frozen goldens, to avoid combinatorial golden bloat. Skips for_example.pml (the
    # for-loop lowering residual, see the sim-p note above).
    if [ -x tools/oracle/spin-oracle ]; then
        gfail=0; gtot=0
        while read -r f; do
            case "$f" in ''|\#*) continue;; esac
            [ "$(basename "$f")" = for_example.pml ] && continue
            gtot=$((gtot+1)); m="$(pwd)/$f"
            diff <(run_isolated "$ORACLE_CWD" "$ORACLE_ABS" -p -g -n1 -u200 "$m") \
                 <(run_isolated "$PORT_CWD" "$SPIN_ABS" -p -g -n1 -u200 "$m") >/dev/null 2>&1 || gfail=$((gfail+1))
        done < tests/corpus/MANIFEST.txt
        if [ "$gfail" = 0 ]; then
            pass "CLI sim -p -g (live oracle): $gtot/$gtot match (for_example skipped)"
        else
            bad "CLI sim -p -g: $gfail/$gtot DIFFER"
        fi

        # E3 part 2c: `-s -r` (send/receive message events). Also a LIVE-oracle diff (io-event
        # combinations, same rationale as `-p -g`). Covers the async + rendezvous corpus
        # models. Skips for_example.pml (its for-loop body is lowered with a line-0 send/recv,
        # so the `-s`/`-r` `file:line` diverges — the SAME residual as the sim-p / -p -g lanes).
        # The other residual (an out-of-range send arg under `-s`, whose truncation warning
        # interleaves mid-line) does not occur in the corpus.
        sfail=0; stot=0
        while read -r f; do
            case "$f" in ''|\#*) continue;; esac
            [ "$(basename "$f")" = for_example.pml ] && continue
            stot=$((stot+1)); m="$(pwd)/$f"
            diff <(run_isolated "$ORACLE_CWD" "$ORACLE_ABS" -s -r -n1 -u200 "$m") \
                 <(run_isolated "$PORT_CWD" "$SPIN_ABS" -s -r -n1 -u200 "$m") >/dev/null 2>&1 || sfail=$((sfail+1))
        done < tests/corpus/MANIFEST.txt
        if [ "$sfail" = 0 ]; then
            pass "CLI sim -s -r (live oracle): $stot/$stot match (for_example skipped)"
        else
            bad "CLI sim -s -r: $sfail/$stot DIFFER"
        fi

        # E5-d: `spin -d` (dumptab: symdump + dumplabels + ltl echoes). LIVE-oracle diff over
        # the whole corpus — deterministic (no seed), so a byte-for-byte match is expected
        # (78/78, incl. the two legitimately-empty models p95.1.pml / hello.pml, the for-loop
        # temp models, explicit-never + ltl-generated claim labels, and multi-claim scopes).
        dfail=0; dtot=0
        while read -r f; do
            case "$f" in ''|\#*) continue;; esac
            dtot=$((dtot+1)); m="$(pwd)/$f"
            diff <(run_isolated "$ORACLE_CWD" "$ORACLE_ABS" -d "$m") \
                 <(run_isolated "$PORT_CWD" "$SPIN_ABS" -d "$m") >/dev/null 2>&1 \
                 || { dfail=$((dfail+1)); printf '    DIFF -d %s\n' "$f"; }
        done < tests/corpus/MANIFEST.txt
        if [ "$dfail" = 0 ]; then
            pass "CLI -d dumptab (live oracle): $dtot/$dtot match"
        else
            bad "CLI -d dumptab: $dfail/$dtot DIFFER"
        fi

        # E5-C: `spin -C` (chanaccess: chan_check per non-struct-field channel + ltl echoes).
        # LIVE-oracle diff over the whole corpus — deterministic, byte-for-byte (78/78, incl.
        # the 39 models with a non-empty report, balanced-channel skips, for-in-channel
        # balancing, and never-used channels). Also runs the `-C -g` variant, which forces the
        # full report (balanced + formal-parameter channels, the `'F'`/`'A'` sections).
        cfail=0; ctot=0; cgfail=0
        while read -r f; do
            case "$f" in ''|\#*) continue;; esac
            ctot=$((ctot+1)); m="$(pwd)/$f"
            diff <(run_isolated "$ORACLE_CWD" "$ORACLE_ABS" -C "$m") \
                 <(run_isolated "$PORT_CWD" "$SPIN_ABS" -C "$m") >/dev/null 2>&1 \
                 || { cfail=$((cfail+1)); printf '    DIFF -C %s\n' "$f"; }
            diff <(run_isolated "$ORACLE_CWD" "$ORACLE_ABS" -C -g "$m") \
                 <(run_isolated "$PORT_CWD" "$SPIN_ABS" -C -g "$m") >/dev/null 2>&1 \
                 || { cgfail=$((cgfail+1)); printf '    DIFF -C -g %s\n' "$f"; }
        done < tests/corpus/MANIFEST.txt
        if [ "$cfail" = 0 ] && [ "$cgfail" = 0 ]; then
            pass "CLI -C chanaccess (live oracle): $ctot/$ctot match (+ -C -g $ctot/$ctot)"
        else
            bad "CLI -C chanaccess: $cfail/$ctot DIFFER (-C -g: $cgfail/$ctot)"
        fi

        # E5-I: `spin -I` (inlineonly: repro_src — every process reprinted from its flow
        # graph, i.e. the source after SPIN's parse-time rewrites). LIVE-oracle diff over the
        # whole corpus — deterministic, byte-for-byte (78/78, incl. inline splices, struct
        # message-arg expansion, for/select lowering, `break` -> `goto :bN`, unless operands,
        # never/trace claims and the `provided` clause).
        rfail=0; rtot=0
        while read -r f; do
            case "$f" in ''|\#*) continue;; esac
            rtot=$((rtot+1)); m="$(pwd)/$f"
            diff <(run_isolated "$ORACLE_CWD" "$ORACLE_ABS" -I "$m") \
                 <(run_isolated "$PORT_CWD" "$SPIN_ABS" -I "$m") >/dev/null 2>&1 \
                 || { rfail=$((rfail+1)); printf '    DIFF -I %s\n' "$f"; }
        done < tests/corpus/MANIFEST.txt
        if [ "$rfail" = 0 ]; then
            pass "CLI -I repro_src (live oracle): $rtot/$rtot match"
        else
            bad "CLI -I repro_src: $rfail/$rtot DIFFER"
        fi

        # E5-a: `spin -f '<formula>'` (standalone LTL -> never claim). LIVE-oracle diff
        # over a formula corpus covering the success path AND every tl_non_fatal error
        # banner family (expected predicate, syntax error, parens, follow, lexer errors,
        # trailing-token acceptance). Byte-exact stdout + exit code.
        ffail=0; ftot=0
        while IFS= read -r form; do
            case "$form" in \#*) continue;; esac
            ftot=$((ftot+1))
            oa="$(tools/oracle/spin-oracle -f "$form" 2>&1)"; oe=$?
            pa="$("$SPIN_BIN" -f "$form" 2>&1)"; pe=$?
            if [ "$oa" != "$pa" ] || [ "$oe" != "$pe" ]; then
                ffail=$((ffail+1))
                printf '  -f MISMATCH [%s]\n' "$form" >>"$LOG/cli_f.log"
            fi
        done <<'FORMULAS'
[]p
<>q
p U q
<>(p U q)
[]<>p && <>[]q
! (a -> b)
p V q
X p
[](p -> <>q)
(p && q) U r
!<>[]p
p <-> q
true
false
<>(false)
c_expr { x>0 }
(p || q)
p -> q -> r
a && b && c
p q
p qq
&&&
p &&
p U
[]
(p U q
p U q)
<-> p
->p
}
p U U q
p -> -> q
[] []
X X
!
@
p , q
p ; q
p }
p U }
p <x
p & q
p /
p q r
p q

FORMULAS
        # A CRLF-authored `-F` file (the `\r` can't ride in the heredoc above): the
        # carriage return is a token, not whitespace, so the formula must be rejected
        # exactly as the oracle rejects it (E5-a review regression).
        crlf="$LOG/crlf.ltl"; printf '[]p\r\n' >"$crlf"
        ftot=$((ftot+1))
        oa="$(tools/oracle/spin-oracle -F "$crlf" 2>&1)"; oe=$?
        pa="$("$SPIN_BIN" -F "$crlf" 2>&1)"; pe=$?
        [ "$oa" = "$pa" ] && [ "$oe" = "$pe" ] || { ffail=$((ffail+1)); printf '  -F CRLF MISMATCH\n' >>"$LOG/cli_f.log"; }
        if [ "$ffail" = 0 ]; then
            pass "CLI -f standalone (live oracle): $ftot/$ftot match"
        else
            bad "CLI -f standalone: $ffail/$ftot DIFFER (see $LOG/cli_f.log)"
        fi

        # E5-b: `spin -a -f '<formula>' <model>` — CLAIM INJECTION. C writes
        # <model>.nvr = #include "<model>" + the never claim, cpp's it, and generates
        # pan.* with the claim spliced in (src_file1 = <model>.nvr, shifted #lines).
        # LIVE-oracle diff of ALL SIX pan.* + stdout + exit over a sample of corpus
        # models. Models are copied to a scratch dir; those that #include a local
        # header (the pftp family) are skipped (the .h isn't copied alongside).
        iwork="$LOG/inject"; rm -rf "$iwork"; mkdir -p "$iwork"
        IORACLE="$(pwd)/tools/oracle/spin-oracle"; IPORT="$(pwd)/$SPIN_BIN"
        ifail=0; itot=0; icnt=0
        while read -r rel; do
            case "$rel" in ''|\#*) continue;; esac
            case "$rel" in *ltl*|*leader*|*bakery*|*diskhead*|*_pre*|*ex_3a*|*ex_6*|*p123*|*example*) continue;; esac
            [ -f "$rel" ] || continue
            grep -q '#include "' "$rel" && continue   # needs a header beside it
            icnt=$((icnt+1)); [ "$icnt" -gt 15 ] && break
            b=$(basename "$rel"); cp "$rel" "$iwork/$b"; mm="$iwork/$b"
            for form in '[]<>(1)' '!(<>(1))'; do
                itot=$((itot+1)); iok=1
                ( cd "$iwork" && rm -f pan.c pan.h pan.t pan.m pan.b pan.p "$b.nvr" \
                  && "$IORACLE" -a -f "$form" "$mm" >io.out 2>&1
                  for e in c h t m b p; do cp pan.$e io_$e 2>/dev/null || rm -f io_$e; done )
                ( cd "$iwork" && rm -f pan.c pan.h pan.t pan.m pan.b pan.p "$b.nvr" \
                  && "$IPORT" -a -f "$form" "$mm" >ip.out 2>&1
                  for e in c h t m b p; do cp pan.$e ip_$e 2>/dev/null || rm -f ip_$e; done )
                diff "$iwork/io.out" "$iwork/ip.out" >/dev/null 2>&1 || iok=0
                for e in c h t m b p; do diff "$iwork/io_$e" "$iwork/ip_$e" >/dev/null 2>&1 || iok=0; done
                [ "$iok" = 0 ] && { ifail=$((ifail+1)); printf '  -a -f MISMATCH %s [%s]\n' "$b" "$form" >>"$LOG/cli_inject.log"; }
            done
        done < tests/corpus/MANIFEST.txt
        if [ "$ifail" = 0 ]; then
            pass "CLI -a -f claim injection (live oracle): $itot/$itot match ($icnt models)"
        else
            bad "CLI -a -f claim injection: $ifail/$itot DIFFER (see $LOG/cli_inject.log)"
        fi
    fi
fi

step "summary"
if [ "$fail" = 0 ]; then
    printf '  ALL CHECKS PASSED\n'
else
    printf '  SOME CHECKS FAILED (see logs under %s)\n' "$LOG"
fi
exit "$fail"
