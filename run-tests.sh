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
#   5d. fuzz          — the differential harness in tools/fuzz: the only lane that
#                       compares the WHOLE CWD file set, exit codes and
#                       stdout-vs-stderr separation (FUZZ=0 to skip)
#
# Usage:
#   ./run-tests.sh               # full suite (fuzz: 500 formulas x 5 seeds)
#   FUZZ_N=0    ./run-tests.sh    # skip the LTL formula fuzzer, step 4 (fast)
#   FUZZ_N=2000 ./run-tests.sh    # heavier LTL fuzz pass
#   VERIFY_PAN=1 ./run-tests.sh   # also compile+run all 78 verifiers (Stage J)
#   VERIFY_PAN_VARIANTS=1 ./run-tests.sh  # also the -DSAFETY/-DBFS/-DBITSTATE smoke
#   SIM_FUZZ_N=100 ./run-tests.sh # also differential-fuzz the simulator (D1)
#   INLINE_FUZZ_N=40 ./run-tests.sh # also differential-fuzz the inline expander (D2)
#   FUZZ=0      ./run-tests.sh    # skip the tools/fuzz harness, step 5d (~10 s)
#   FUZZ_NIGHTLY=1 ./run-tests.sh # + the 3 wider fuzz lanes (~52 s, ROADMAP F9)
#
# NOTE two unrelated things are spelled FUZZ_* here: FUZZ_N / FUZZ_TIMEOUT belong to
# the LTL formula fuzzer of step 4 (tools/oracle/ltl_fuzz.sh), while FUZZ / FUZZ_JOBS
# / FUZZ_PROFILE / FUZZ_NIGHTLY / FUZZ_SEEDS / ... belong to the tools/fuzz harness of
# step 5d. FUZZ_N=0 does NOT skip step 5d, and FUZZ=0 does not skip step 4.
#
# Exits non-zero if any step fails. Per-step logs are written under /tmp.
set -uo pipefail
cd "$(dirname "$0")"

FUZZ_N="${FUZZ_N:-500}"
fail=0
# Per-run log + scratch root. Overridable so two gate runs can proceed at once:
# step 7b's live-oracle lanes run each side in "$LOG/scratch-oracle" / "$LOG/scratch-port",
# and the oracle WRITES `pan.*`/`pan.pre`/`_spin_nvr.tmp` into its CWD and READS
# `_spin_nvr.tmp` back. Two runs sharing this root therefore clobber each other's claim
# file and silently produce wrong output -- measured at 0/78 -> 62/78 DIFFER with just one
# extra concurrent oracle process. The default is unchanged, so a lone run behaves exactly
# as before; a second, concurrent run must pass its own (e.g. SPINRS_LOG=/tmp/spinrs-p6).
LOG="${SPINRS_LOG:-/tmp/spinrs-tests}"
mkdir -p "$LOG"
# Absolute, always: diff_streams dereferences $LOG from inside a `cd`-ed subshell (the
# deleted run_isolated never did), so a relative SPINRS_LOG made every 7b lane report
# "78/78 DIFFER" and scattered scratch dirs through the working tree.
LOG="$(cd "$LOG" && pwd -P)"
# The sub-harnesses with their own fixed scratch roots are re-homed under $LOG for the
# same reason, so SPINRS_LOG stays the ONE knob a concurrent run has to set. Each already
# had an override; only the default moves. (sim_fuzz.sh and diff_run.sh use `mktemp -d`
# and were already collision-free.)
export GEN_FUZZ_OUT="${GEN_FUZZ_OUT:-$LOG/gen-fuzz}"
export INLINE_FUZZ_OUT="${INLINE_FUZZ_OUT:-$LOG/inline-fuzz}"
export FUZZ_OUT="${FUZZ_OUT:-$LOG/fuzz-findings}"
# tools/fuzz's WORKING scratch is the one that actually collides: it defaults to
# /dev/shm/fuzz-$UID, which is per-user but NOT per-run, and step 5d unpacks every probe's
# whole CWD there. Keep it on tmpfs -- moving it to $LOG would put the hottest I/O in the
# suite on disk -- but give each run its own subdirectory, tagged from $LOG.
export FUZZ_SCRATCH="${FUZZ_SCRATCH:-/dev/shm/fuzz-$(id -u)-$(printf '%s' "$LOG" | cksum | cut -d" " -f1)}"

# ROADMAP 0d (B25): the canonical gate runs with the Büchi claim cache OFF.
# spin-pangen caches `translate_claim` on disk, keyed by the translator's INPUT and a
# manually-maintained CLAIM_CACHE_VERSION -- not by the translator itself. So a spin_ltl
# regression that forgets to bump that constant is served the PREVIOUS BUILD's never claim,
# and every LTL lane passes on an artifact this build never produced. Warm, the lanes
# cannot fail; that is the defect class this suite keeps finding in itself.
# Set SPIN_LTL_NO_CACHE=0 for fast local iteration -- but the gate's claim is cold.
export SPIN_LTL_NO_CACHE="${SPIN_LTL_NO_CACHE:-1}"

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
# ROADMAP 0a: accept/reject parity on INVALID input. Asserts internally (so step 3 already
# fails on a regression); surfaced here because the diverging count is the Stage P burndown
# number, and a lane whose scope-outs nobody sees reads as full coverage.
cargo test -p spin-cli --test reject_parity -- --nocapture 2>&1 \
    | grep -oE "reject-parity: [0-9]+ rows, [0-9]+ diverging today" | sed 's/^/    /'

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

    # ROADMAP 0f: the same question -- "does the emitted C build?" -- asked OUTSIDE the
    # corpus, over the 166 fuzz probe models plus a checked-in N4 fixture. The corpus is
    # byte-exact, so the lane above can only ever prove that the ORACLE's C compiles;
    # every model whose pan.c the port gets wrong is by construction not in it. Shares
    # VERIFY_PAN (and every VERIFY_* knob) with its sibling: 11 s next to a lane that
    # compiles AND RUNS 156 verifiers is not worth a flag of its own.
    if cargo test -p spin-pangen --test compile_verifier_probes -- --ignored --nocapture \
        >"$LOG/verify_probes.log" 2>&1; then
        # Assert the LITERAL population. "built == processed" would pass just as happily
        # on a probe corpus somebody collapsed to 11 models -- which is exactly how a
        # 166->11 collapse stayed green here once before.
        if grep -q "processed     : 167 " "$LOG/verify_probes.log"; then
            nb=$(grep -oE "built +: [0-9]+" "$LOG/verify_probes.log" | grep -oE '[0-9]+' | tail -1)
            # DERIVED, not spelled out: this line used to carry a hand-written
            # "4 scoped (1.0/1.2/3.7)", and landing 1.0 retired one of those scope-outs
            # without updating it, so the gate cheerfully reported a count that was wrong.
            # The population literal (167) above is the assertion; this is a report, and a
            # report must not carry a second copy of a number the lane already prints.
            ns=$(grep -oE "scoped out +: [0-9]+" "$LOG/verify_probes.log" | grep -oE '[0-9]+' | tail -1)
            pass "probe pan.c compiles: $nb built of 167, ${ns:-?} scoped"
        else
            bad "probe pan.c compile lane: population is not 167 -> $LOG/verify_probes.log"
        fi
    else
        bad "probe pan.c compile lane -> $LOG/verify_probes.log"
        grep -E "FAILURES|STALE|UNKNOWN-MODEL|panicked" "$LOG/verify_probes.log" | head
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

step "5d fuzz differential harness (tools/fuzz, ~10s)"
# The lanes below see three classes of defect the older harnesses structurally
# cannot: the WHOLE CWD file set (the corpus diff compares six fixed filenames, so
# a stray or missing pan.pre / _spin_nvr.tmp is invisible to it), exit codes, and
# stdout-vs-stderr separation. Validated independently in plans/FUZZ-V2-VALIDATION.md:
# nine sabotaged ports were all caught and no reported divergence was a false positive.
#
#   tests     harness unit tests, no oracle, no port          HARD
#   selftest  the two binaries agree on a trivial tuple; the  HARD
#             scope registry cross-checks BOTH directions
#   accept    a GENERATOR test (oracle only), so it is        HARD
#             independent of the port and hard from day one
#   probes    166 feature probes, gen lane                    HARD
#   surface   20 fixed CLI-error and -f formula cases         REPORT-ONLY
#
# probes is HARD as of F11c. All 35 of its divergences / 14 signatures are triaged
# into tools/fuzz/data/scope.toml `known` entries -- 13 naming the plans/ROADMAP.md
# Stage P step that closes them, the 14th the oracle SIGABRT under that file's
# "Explicitly DO NOT DO" #7 -- so a divergence reaching this gate is one nobody has
# looked at, and it fails.
#
# Absorbing is bounded by NAMED PROBES, not by the signature alone: a signature is a
# coarse class (`L1.generation|stdout|stdout|spin:` covers four unrelated probes), so
# signature-only absorbing would have swallowed the next regression that landed in
# the same class. All 35 citations are cross-checked in the other direction on every
# run -- when a Stage P step lands, its entry stops absorbing and the gate FAILS
# until the fixed probe is removed from scope.toml. That is the intended lifecycle.
#
# surface reports 1 divergence over 20 cases today: `L17.empty_file`, ROADMAP 1.3
# (N1/PD-Q, a missing file:line on an empty model). The two PD-S cases that used to
# sit beside it -- `L17.dir_as_file` and `L17.missing_file` -- landed with 6.7 and now
# match byte for byte. All 8 `-f` formula cases match.
#
# Each lane decides its own availability: `tests` is pure Python and always runs;
# the other three SKIP when python3 is older than 3.11 or the oracle is absent.
# There is deliberately no second oracle check here -- duplicating run.sh's would
# drift from it, and would suppress `tests`, which needs no oracle at all.
#
# FUZZ_NIGHTLY=1 adds three wider lanes (~52s) that are too slow to run
# per-commit; see the bottom of this step.
FUZZ="${FUZZ:-1}"
# One verdict reader for BOTH probe lanes (the gate's gen lane and the nightly full
# matrix). Findings are reports; a missing footer or a STALE probe is not.
fuzz_probes_verdict() {
    # $3 = 1 when DIVERGENT is fatal. The gate's gen lane is hard (F11c: all 35 of
    # its divergences are absorbed by named scope-outs); the nightly 4-lane matrix is
    # NOT, because the inspect/pp/sim lanes have never been triaged and the `known`
    # entries all pin `signature = "L1.generation|..."`. Passing hardness in beats
    # two near-identical readers drifting apart.
    local log="$1" label="$2" hard="${3:-0}" div stale cmp kstale
    div=$(sed -n 's/^  DIVERGENT *: *//p' "$log" | head -1)
    stale=$(sed -n 's/^  PROBE-STALE *: *\([0-9]*\).*/\1/p' "$log" | head -1)
    cmp=$(sed -n 's/^  comparisons *: *\([0-9]*\).*/\1/p' "$log" | head -1)
    kstale=$(sed -n 's/^  KNOWN-STALE *: *\([0-9]*\).*/\1/p' "$log" | head -1)
    if [ -z "$stale" ] || [ -z "$div" ] || [ -z "$cmp" ] || [ -z "$kstale" ]; then
        # A footer is only a footer if EVERY counter this verdict rests on is in it.
        # Requiring just one let a log truncated mid-footer read as a pass.
        bad "fuzz $label produced no complete footer -> $log"
        tail -5 "$log"
    elif [ "$cmp" = 0 ]; then
        # A lane that compared nothing is the F5/F6 failure mode applied to the whole
        # lane: `--only <typo>` and an unknown --lanes both printed a clean footer.
        # "0 divergent" out of 0 comparisons is not a pass, it is a lane that vanished.
        bad "fuzz $label made 0 comparisons -- the selection matched no work -> $log"
    elif [ "$stale" != 0 ]; then
        # Staleness IS hard even though divergence is not: a probe whose declared
        # expect no longer matches the oracle has stopped testing what it claims.
        # That is a harness defect, not a port finding, and it is exactly how a
        # probe decays into a no-op.
        bad "fuzz $label: $stale probe(s) STALE -> $log"
        grep -A5 "PROBE-STALE (declared" "$log" | head -6
    elif [ "$kstale" != 0 ]; then
        # Same class as PROBE-STALE, in the registry rather than the corpus: a
        # `known` scope-out whose cited probe stopped diverging has become a hole
        # the next regression hides in. Hard, and hard even under --report-only,
        # because it is a defect in the HARNESS, not a finding about the port.
        #
        # This is ALSO how a Stage P fix announces itself: land 1.0 and
        # known.array_name_bound_false_reject stops absorbing, so the gate fails and
        # names the probe. Delete it from match.probes in tools/fuzz/data/scope.toml.
        bad "fuzz $label: $kstale known scope-out(s) STALE -> $log"
        grep -A5 "KNOWN-STALE (a scope-out" "$log" | head -6
    elif [ "$hard" = 1 ] && [ "${div%% *}" != 0 ]; then
        # HARD as of F11c: every divergence that exists today is absorbed by a named,
        # cross-checked scope-out, so anything reaching here is untriaged.
        bad "fuzz $label: $div -- UNTRIAGED (add a scope.toml \`known\` entry or fix it) -> $log"
        grep -A4 "^\[" "$log" | head -12
    elif [ "$hard" = 1 ]; then
        pass "fuzz $label: 0 divergent, $(sed -n 's/^  absorbed *: *\([0-9]*\).*/\1/p' "$log" | head -1) absorbed by named scope-outs"
    else
        printf '  [INFO] fuzz %s: %s DIVERGENT (report-only; these lanes are not triaged)\n' \
            "$label" "${div:-?}"
    fi
}
# Run one lane into its log and classify the OUTCOME (not the findings):
#   0  a verdict should be read from the log
#   1  the lane declined for a declared environment reason -- already reported
#   2  the harness could not obtain the binaries it was told to compare
# Shared by the per-commit loop and the nightly block; the nightly block had no SKIP
# handling of its own, so FUZZ_NIGHTLY=1 on an oracle-less checkout turned three
# clean skips into three [FAIL]s.
fuzz_run() {
    local log="$1" label="$2"; shift 2
    tools/fuzz/run.sh "$@" >"$log" 2>&1
    if grep -q "fuzz: FATAL" "$log"; then
        bad "fuzz: $(grep -m1 'fuzz: FATAL' "$log" | sed 's/^fuzz: FATAL (//;s/)$//') -> $log"
        return 2
    fi
    if grep -q "fuzz: SKIP" "$log"; then
        printf '  [SKIP] fuzz %s: %s\n' "$label" \
            "$(grep -m1 'fuzz: SKIP' "$log" | sed 's/.*SKIP (//;s/)$//')"
        return 1
    fi
    return 0
}
# Same rule as the probe verdict: the FINDINGS are a report, everything that says the
# run was not a real run is hard.
fuzz_campaign_verdict() {
    local log="$1" mis err cmp
    mis=$(sed -n 's/^  MISMATCH *: *//p' "$log" | head -1)
    err=$(sed -n 's/^  errored *: *\([0-9]*\).*/\1/p' "$log" | head -1)
    cmp=$(sed -n 's/^  compared *: *\([0-9]*\).*/\1/p' "$log" | head -1)
    if [ -z "$mis" ] || [ -z "$err" ] || [ -z "$cmp" ]; then
        # Every counter the verdict rests on must be present. Keying on `errored`
        # alone let a log truncated one line later report "[INFO] ... ?" as a pass.
        bad "fuzz campaign produced no complete footer -> $log"
        tail -5 "$log"
    elif [ "$cmp" = 0 ]; then
        bad "fuzz campaign compared 0 cases -- it did not fail to find bugs, it failed to look -> $log"
    elif [ "$err" != 0 ]; then
        # A comparison the harness could not perform is a harness defect, in the same
        # class as a STALE probe -- and it is the F1 finding: a third of all cases
        # once vanished into a bare `except`, with no counter and no exit code.
        bad "fuzz campaign: $err comparison(s) ERRORED -> $log"
    elif grep -q "GENERATOR-BUG RATE" "$log"; then
        # The campaign's own exit-2 verdict. A generator that emits models the oracle
        # rejects is a HARNESS defect and says nothing about the port, so a run that
        # trips it is not evidence either way -- and it was being read as one.
        bad "fuzz campaign: $(grep -m1 'GENERATOR-BUG RATE' "$log" | sed 's/^ *//') -> $log"
    else
        printf '  [INFO] fuzz campaign (report-only): %s over %s cases\n' "$mis" "$cmp"
    fi
}
if [ "$FUZZ" = 0 ]; then
    printf '  [SKIP] FUZZ=0\n'
elif ! cargo build --release -p spin-cli >"$LOG/fuzz-build.log" 2>&1; then
    # OWN the build rather than letting run.sh do it. run.sh builds only when the
    # binary is ABSENT, never when it is STALE, and this file's only other release
    # build sits behind CLI_DIFF=1 at step 7b -- after this step. A default
    # ./run-tests.sh could therefore compare the oracle against a months-old binary
    # and report [PASS]. A no-op cargo build costs ~0.1 s; being wrong costs a stage.
    bad "spin-cli release build failed -> $LOG/fuzz-build.log"
else
    f2_fatal=0
    # run.sh exits 0 unless FUZZ_STRICT=1, so each verdict is read from its log.
    # That is deliberate: a stage's findings are reports, and which of them the GATE
    # treats as fatal is this file's decision, not the harness's. Every verdict grep
    # below fails CLOSED -- if a footer ever changes shape, the lane reports [FAIL],
    # not a silent pass.
    for f2 in tests selftest accept probes surface; do
        case "$f2" in
            accept)  f2argv=(accept --models 250 --seeds 1,2) ;;
            probes)  f2argv=(probes --lanes gen) ;;
            surface) f2argv=(surface --report-only) ;;
            *)       f2argv=("$f2") ;;
        esac
        fuzz_run "$LOG/fuzz-$f2.log" "$f2" "${f2argv[@]}"; f2rc=$?
        [ "$f2rc" = 2 ] && { f2_fatal=1; break; }
        [ "$f2rc" = 1 ] && continue
        case "$f2" in
            tests)
                # `Ran [1-9]` as well as OK: on python 3.11 -- the documented floor --
                # a discovery that finds NOTHING still prints a bare "OK", which would
                # have read as [PASS] (Ran 0 tests). 3.12 prints NO TESTS RAN.
                if grep -qE "^OK$" "$LOG/fuzz-$f2.log" \
                   && grep -qE "^Ran [1-9][0-9]* tests?" "$LOG/fuzz-$f2.log"; then
                    pass "fuzz harness unit tests ($(grep -oE 'Ran [0-9]+ tests' "$LOG/fuzz-$f2.log" | tail -1))"
                else
                    bad "fuzz harness unit tests -> $LOG/fuzz-$f2.log"
                    grep -E "^(FAILED|ERROR|Ran |NO TESTS)" "$LOG/fuzz-$f2.log" | head
                fi ;;
            selftest)
                if grep -q "SELFTEST: PASS" "$LOG/fuzz-$f2.log"; then
                    pass "fuzz selftest (binaries agree; scope registry cross-checked both ways)"
                else
                    bad "fuzz selftest -> $LOG/fuzz-$f2.log"
                    grep -E "^  \[FAIL\]" "$LOG/fuzz-$f2.log" | head
                fi ;;
            accept)
                if grep -q "RESULT        : PASS" "$LOG/fuzz-$f2.log"; then
                    pass "fuzz accept ($(grep -m1 'oracle-accepted' "$LOG/fuzz-$f2.log" | sed 's/^ *//'))"
                else
                    bad "fuzz accept: the generator emits models the oracle rejects -> $LOG/fuzz-$f2.log"
                    grep -E "oracle-accepted|RESULT" "$LOG/fuzz-$f2.log" | head
                fi ;;
            probes) fuzz_probes_verdict "$LOG/fuzz-$f2.log" "probes (gen)" 1 ;;
            surface)
                # Same policy as probes: findings are reports, a lane that did not
                # run is not. Both counters must be present or the footer changed
                # shape and the grep must fail closed.
                s_div=$(sed -n 's/^  DIVERGENT *: *//p' "$LOG/fuzz-$f2.log" | head -1)
                s_cmp=$(sed -n 's/^  comparisons *: *\([0-9]*\).*/\1/p' "$LOG/fuzz-$f2.log" | head -1)
                if [ -z "$s_div" ] || [ -z "$s_cmp" ]; then
                    bad "fuzz surface produced no complete footer -> $LOG/fuzz-$f2.log"
                    tail -5 "$LOG/fuzz-$f2.log"
                elif [ "$s_cmp" = 0 ]; then
                    bad "fuzz surface made 0 comparisons -> $LOG/fuzz-$f2.log"
                else
                    printf '  [INFO] fuzz surface: %s over %s cases (report-only; ROADMAP 6.7/1.3)\n' \
                        "$s_div" "$s_cmp"
                fi ;;
        esac
    done

    # ---- F9 nightly lanes (opt-in) ------------------------------------------
    # Too slow for a 13-minute per-commit budget, too valuable to lose. Same rule
    # as above: PORT findings are reports, HARNESS defects are hard.
    #
    #   probes, all 4 lanes    7-11s   1326 comparisons, 39 signatures
    #   accept 1000 x 4 seeds  26-28s  4000 models, hard (oracle-only)
    #   campaign, 30s budget   ~31s    hunting; coverage-biased ON on purpose
    #
    # (~52 s in total. It was ~65 s until --no-shrink started being forwarded:
    # run.sh's campaign arm dropped its arguments, so the lane spent a third of
    # its time shrinking findings it had explicitly asked not to shrink.)
    #
    # The probe matrix runs --path-modes absolute only. Measured 2026-08-06 by three
    # independent runs: adding `relative,deep_relative` triples the comparisons
    # (1326 -> 3978) and the wall clock (7-11s -> 21-31s) for ZERO additional
    # signatures -- 39 either way, in every run. The COUNTS are exact and reproduce;
    # the seconds are load-dependent on a shared box, so treat them as an order of
    # magnitude. And "zero extra signatures" is a fact about today's port, not a
    # property of the harness: re-measure before relying on it.
    #
    # The campaign deliberately does NOT pass --gate: coverage-biased generation
    # does not replay, which is a defect in a gate and the entire point in a hunt.
    # Use `--gate` when confirming a fix (see ROADMAP F4).
    if [ "$f2_fatal" = 0 ] && [ "${FUZZ_NIGHTLY:-0}" != 0 ]; then
        if fuzz_run "$LOG/fuzz-nightly-probes.log" "probes (nightly)" \
               probes --lanes gen,inspect,pp,sim --path-modes absolute --report-only; then
            fuzz_probes_verdict "$LOG/fuzz-nightly-probes.log" "probes (nightly, 4 lanes)" 0
        fi

        if fuzz_run "$LOG/fuzz-nightly-accept.log" "accept (nightly)" \
               accept --models 1000 --seeds 1,2,3,4; then
            if grep -q "RESULT        : PASS" "$LOG/fuzz-nightly-accept.log"; then
                pass "fuzz accept nightly ($(grep -m1 'oracle-accepted' "$LOG/fuzz-nightly-accept.log" | sed 's/^ *//'))"
            else
                bad "fuzz accept nightly -> $LOG/fuzz-nightly-accept.log"
                grep -E "oracle-accepted|RESULT" "$LOG/fuzz-nightly-accept.log" | head
            fi
        fi

        if fuzz_run "$LOG/fuzz-nightly-campaign.log" "campaign (nightly)" \
               campaign --budget 30 --no-shrink; then
            fuzz_campaign_verdict "$LOG/fuzz-nightly-campaign.log"
        fi
    fi
fi

step "6 differential generator fuzzer (§6.B HARD GATE)"
# NOTE (ROADMAP F10) steps 6/6b/6c are NOT superseded by step 5d, and must not be
# retired until parity with fuzz is MEASURED rather than assumed. fuzz's generator
# is far broader on grammar (153/164 catalogued features in a 180-model run, against
# these lanes' 45 models per commit containing no goto, inline, xr/xs, poll, timeout,
# _pid, enabled, D_proctype, named mtype, preprocessor directive, embedded C, ++ or
# ternary, and no printf conversion but %d) — but these lanes are SEED-DETERMINISTIC
# and fuzz's campaign is not unless it is run with --gate. Breadth does not replace
# reproducibility; keep both until someone measures the overlap.
#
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
            bad "gen fuzzer mismatch: ${gres:-no output} (see $GEN_FUZZ_OUT + plans/HARNESS-FINDINGS.md)"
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
            bad "inline fuzzer mismatch: ${ires:-no output} (see $INLINE_FUZZ_OUT)"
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
    # ROADMAP 0b: run BOTH sides on the same arguments and compare stdout and stderr
    # SEPARATELY. Folding them with `2>&1` -- which every one of these lanes used to do,
    # via a `run_isolated` helper now deleted -- leaves the comparison blind to a
    # diagnostic MOVING between streams — the same bytes land in the same place either
    # way, so the comparison still matches. Which stream a diagnostic goes to is itself a
    # tracked finding (N1/PD-Q, ROADMAP 1.3), and these lanes are the only ones that see
    # `-d`/`-C`/`-I`/`-f` at all. Returns 0 iff both streams agree.
    # All FOUR dimensions, not two. The adversarial review of Phase 0 caught this helper
    # comparing only the streams: it called a run MATCH when the oracle exited 1 and the
    # port 0, and when the port left `pan.pre` behind and the oracle did not -- on the only
    # lanes in the tree that ever drive `-d`/`-C`/`-I`, which is precisely where PD-1/PD-2
    # live. It also called `wordcount.pml` a MATCH while the ORACLE TIMED OUT (rc 124) and
    # the port exited 0, because both had written the same bytes so far. 0a already
    # established exit status and the CWD fileset as comparison fields; this helper now
    # uses the same four.
    # There is NO fileset allowance. There were two, both counted and pinned to an exact
    # number so they would retire themselves: `_spin_nvr.tmp` after `-d` on a model with
    # an inline ltl (17 models, 6.5/N2/PD-1) and `pan.pre` after `-C`/`-I` (156 and 78,
    # 6.6/PD-2). Both mechanisms are ported, both counts went to zero, and the allowance
    # machinery went with them -- a tolerated difference that no longer happens is a hole,
    # not coverage. The file set is now compared strictly on every lane.
    #   diff_streams <tag> <args...>
    diff_streams() {
        local tag="$1"; shift
        local orc prc
        # Start from an EMPTY CWD on both sides, so the listing afterwards IS "the files
        # this invocation wrote". A before/after delta over persistent dirs looks equivalent
        # and is not: the first model leaves pan.pre behind, so every later model sees it in
        # both snapshots and the delta goes silent -- and the dirs are shared across lanes,
        # so -C's leftovers hid -I's divergence entirely. Measured: that under-counted the
        # pan.pre allowance as 1 of 156, and 0 of 78.
        rm -rf "$ORACLE_CWD" "$PORT_CWD"; mkdir -p "$ORACLE_CWD" "$PORT_CWD"
        ( cd "$ORACLE_CWD" && timeout "$ORACLE_TIMEOUT" "$ORACLE_ABS" "$@" \
            >"$LOG/ds-$tag.o.out" 2>"$LOG/ds-$tag.o.err" ); orc=$?
        ( cd "$PORT_CWD"   && timeout "$ORACLE_TIMEOUT" "$SPIN_ABS"   "$@" \
            >"$LOG/ds-$tag.p.out" 2>"$LOG/ds-$tag.p.err" ); prc=$?
        ( cd "$ORACLE_CWD" && ls -A ) >"$LOG/ds-$tag.o.files" 2>/dev/null
        ( cd "$PORT_CWD"   && ls -A ) >"$LOG/ds-$tag.p.files" 2>/dev/null
        [ "$orc" = "$prc" ] &&
        cmp -s "$LOG/ds-$tag.o.out"   "$LOG/ds-$tag.p.out" &&
        cmp -s "$LOG/ds-$tag.o.err"   "$LOG/ds-$tag.p.err" &&
        cmp -s "$LOG/ds-$tag.o.files" "$LOG/ds-$tag.p.files"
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
            # wordcount.pml: the ORACLE hangs. C's has_stdin path re-raises Tval
            # (sched.c:765) so the model never terminates -- measured >26 min CPU, killed at
            # ORACLE_TIMEOUT with rc 124 while the port exits 0. That is "Explicitly DO NOT
            # DO" #5's family: a C hang the port must NOT reproduce, so the divergence is
            # permanent by design, not a gap. It only became visible when this lane started
            # comparing exit status; before that a timed-out oracle run scored as a MATCH.
            case "$(basename "$f")" in for_example.pml|wordcount.pml) continue;; esac
            gtot=$((gtot+1)); m="$(pwd)/$f"
            diff_streams pg -p -g -n1 -u200 "$m" || gfail=$((gfail+1))
        done < tests/corpus/MANIFEST.txt
        # 77 = the 78 manifest models minus for_example.pml (the documented for-lowering
        # residual skipped just above). A literal, so an empty manifest cannot pass at 0/0.
        if [ "$gfail" = 0 ] && [ "$gtot" = 76 ]; then
            pass "CLI sim -p -g (live oracle): $gtot/76 match (for_example + wordcount skipped)"
        else
            bad "CLI sim -p -g: $gfail/$gtot DIFFER (expected 76 models, got $gtot)"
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
            # wordcount.pml: the ORACLE hangs. C's has_stdin path re-raises Tval
            # (sched.c:765) so the model never terminates -- measured >26 min CPU, killed at
            # ORACLE_TIMEOUT with rc 124 while the port exits 0. That is "Explicitly DO NOT
            # DO" #5's family: a C hang the port must NOT reproduce, so the divergence is
            # permanent by design, not a gap. It only became visible when this lane started
            # comparing exit status; before that a timed-out oracle run scored as a MATCH.
            case "$(basename "$f")" in for_example.pml|wordcount.pml) continue;; esac
            stot=$((stot+1)); m="$(pwd)/$f"
            diff_streams sr -s -r -n1 -u200 "$m" || sfail=$((sfail+1))
        done < tests/corpus/MANIFEST.txt
        if [ "$sfail" = 0 ] && [ "$stot" = 76 ]; then
            pass "CLI sim -s -r (live oracle): $stot/76 match (for_example + wordcount skipped)"
        else
            bad "CLI sim -s -r: $sfail/$stot DIFFER (expected 76 models, got $stot)"
        fi

        # E5-d: `spin -d` (dumptab: symdump + dumplabels + ltl echoes). LIVE-oracle diff over
        # the whole corpus — deterministic (no seed), so a byte-for-byte match is expected
        # (78/78, incl. the two legitimately-empty models p95.1.pml / hello.pml, the for-loop
        # temp models, explicit-never + ltl-generated claim labels, and multi-claim scopes).
        dfail=0; dtot=0
        while read -r f; do
            case "$f" in ''|\#*) continue;; esac
            dtot=$((dtot+1)); m="$(pwd)/$f"
            diff_streams d -d "$m" \
                 || { dfail=$((dfail+1)); printf '    DIFF -d %s\n' "$f"; }
        done < tests/corpus/MANIFEST.txt
        # The literal corpus size, not $dtot/$dtot: an empty manifest prints "0/0 match".
        # NO _spin_nvr.tmp allowance any more: it was 17 (the corpus models with an inline
        # `ltl {}`, on which C leaves the claim file behind -- it only unlinks it in
        # fatal() and on the -run path, main.c:471,1271). 6.5 ported `ltl_list`, so the
        # port writes it too and the file set is compared strictly.
        if [ "$dfail" = 0 ] && [ "$dtot" = 78 ]; then
            pass "CLI -d dumptab (live oracle): $dtot/78 match (full CWD file set, no allowance)"
        else
            bad "CLI -d dumptab: $dfail/$dtot DIFFER (expected 78 models, got $dtot)"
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
            diff_streams C -C "$m" \
                 || { cfail=$((cfail+1)); printf '    DIFF -C %s\n' "$f"; }
            diff_streams Cg -C -g "$m" \
                 || { cgfail=$((cgfail+1)); printf '    DIFF -C -g %s\n' "$f"; }
        done < tests/corpus/MANIFEST.txt
        # Literal 78, not $ctot/$ctot: an empty manifest prints a perfect "0/0 match".
        # NO pan.pre allowance any more: it was 156 (= 78 models x {-C, -C -g}) because C
        # leaves pan.pre on both -- neither mode calls alldone() (main.c:270-272,
        # 1182-1199) -- and the port wrote none. 6.6 ported that, so the FILE SET is now
        # compared strictly, which is stronger than any counted allowance.
        if [ "$cfail" = 0 ] && [ "$cgfail" = 0 ] && [ "$ctot" = 78 ]; then
            pass "CLI -C chanaccess (live oracle): $ctot/78 match (+ -C -g $ctot/78; full CWD file set, no allowance)"
        else
            bad "CLI -C chanaccess: $cfail/$ctot DIFFER (-C -g: $cgfail/$ctot; expected 78 models, got $ctot)"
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
            diff_streams I -I "$m" \
                 || { rfail=$((rfail+1)); printf '    DIFF -I %s\n' "$f"; }
        done < tests/corpus/MANIFEST.txt
        # The 78-model pan.pre allowance is gone with 6.6; the file set is now strict.
        if [ "$rfail" = 0 ] && [ "$rtot" = 78 ]; then
            pass "CLI -I repro_src (live oracle): $rtot/78 match (full CWD file set, no allowance)"
        else
            bad "CLI -I repro_src: $rfail/$rtot DIFFER (expected 78 models, got $rtot)"
        fi

        # E5-a: `spin -f '<formula>'` (standalone LTL -> never claim). LIVE-oracle diff
        # over a formula corpus covering the success path AND every tl_non_fatal error
        # banner family (expected predicate, syntax error, parens, follow, lexer errors,
        # trailing-token acceptance). Byte-exact stdout + exit code.
        ffail=0; ftot=0
        while IFS= read -r form; do
            case "$form" in \#*) continue;; esac
            ftot=$((ftot+1))
            oa="$(tools/oracle/spin-oracle -f "$form" 2>"$LOG/f.o.err")"; oe=$?
            pa="$("$SPIN_BIN" -f "$form" 2>"$LOG/f.p.err")"; pe=$?
            if [ "$oa" != "$pa" ] || [ "$oe" != "$pe" ] \
               || ! cmp -s "$LOG/f.o.err" "$LOG/f.p.err"; then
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
        oa="$(tools/oracle/spin-oracle -F "$crlf" 2>"$LOG/F.o.err")"; oe=$?
        pa="$("$SPIN_BIN" -F "$crlf" 2>"$LOG/F.p.err")"; pe=$?
        [ "$oa" = "$pa" ] && [ "$oe" = "$pe" ] && cmp -s "$LOG/F.o.err" "$LOG/F.p.err" \
            || { ffail=$((ffail+1)); printf '  -F CRLF MISMATCH\n' >>"$LOG/cli_f.log"; }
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
                  && "$IORACLE" -a -f "$form" "$mm" >io.out 2>io.err
                  for e in c h t m b p; do cp pan.$e io_$e 2>/dev/null || rm -f io_$e; done )
                ( cd "$iwork" && rm -f pan.c pan.h pan.t pan.m pan.b pan.p "$b.nvr" \
                  && "$IPORT" -a -f "$form" "$mm" >ip.out 2>ip.err
                  for e in c h t m b p; do cp pan.$e ip_$e 2>/dev/null || rm -f ip_$e; done )
                diff "$iwork/io.out" "$iwork/ip.out" >/dev/null 2>&1 || iok=0
                diff "$iwork/io.err" "$iwork/ip.err" >/dev/null 2>&1 || iok=0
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

    # ROADMAP 0c: the whole corpus invoked the way a user actually invokes it --
    # `cd <dir> && spin -a <basename>`. Since 2.4 (9512133) the port keeps the model path
    # VERBATIM, as C's Fname does, and cpp echoes it into pan.c's S_F_MAP and into every
    # file:line -- so a relative invocation must yield relative artifacts. The checked-in
    # goldens were captured with absolute paths and structurally cannot gate this; it is a
    # live-oracle differential. A regression lock for 2.4, not a bug finder.
    step "7c relative-path corpus lane (ROADMAP 0c)"
    if SPIN_BIN="$SPIN_BIN" cargo test -p spin-cli --test relative_path_corpus \
        -- --ignored --nocapture >"$LOG/relpath.log" 2>&1; then
        res=$(grep -oE "relative-path corpus: [0-9]+/[0-9]+ match" "$LOG/relpath.log" | tail -1)
        # The LITERAL 78/78, not an N==M comparison: a manifest shrunk to two models still
        # prints a perfect "2/2 match", and `${m%/*}` = `${m#*/}` would call that a PASS.
        case "$res" in
            *"78/78 match")
                # No allowance to report any more: 6.5 retired the `_spin_nvr.tmp` one
                # (17 models) and the lane's `compare` is strict on all four axes.
                pass "$res (full CWD file set, no allowance)" ;;
            *)  bad "relative-path corpus: ${res:-no output} -> $LOG/relpath.log" ;;
        esac
    else
        bad "relative-path corpus lane -> $LOG/relpath.log"
        grep -E "DIFF |panicked at|assertion" "$LOG/relpath.log" | head
    fi
fi

step "summary"
if [ "$fail" = 0 ]; then
    printf '  ALL CHECKS PASSED\n'
else
    printf '  SOME CHECKS FAILED (see logs under %s)\n' "$LOG"
fi
exit "$fail"
