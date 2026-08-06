#!/usr/bin/env bash
# fuzz -- standalone entry point for the differential fuzzing framework.
#
# DELIBERATELY INDEPENDENT of run-tests.sh and of everything under tools/oracle/:
# this framework is evaluated end to end on its own before any swap-in.  See
# tools/fuzz/README.md for the exact swap-in steps.
#
# Usage:
#   tools/fuzz/run.sh                       # probes + selftest + accept + smoke
#   tools/fuzz/run.sh tests                 # harness unit tests, no oracle (~1 s)
#   tools/fuzz/run.sh probes                # Phase 0 only (~3 s)
#   tools/fuzz/run.sh surface               # the fixed CLI/-f surface (<1 s)
#   tools/fuzz/run.sh selftest              # harness wiring check (~2 s)
#   tools/fuzz/run.sh accept                # generator self-test (~15 s)
#   tools/fuzz/run.sh campaign              # the differential campaign
#   tools/fuzz/run.sh all                   # everything (the default)
#
# Environment (all optional):
#   FUZZ_JOBS=8        parallel jobs.  DEFAULT 8 -- the box is shared; raising this
#                       is a deliberate act, not a default.
#   FUZZ_PROFILE=smoke smoke | nightly | soak | focus
#   FUZZ_SEEDS=1,2,3   comma-separated seeds
#   FUZZ_MODELS=120    models per seed (0 = the profile default)
#   FUZZ_BUDGET_S=0    wall-clock budget for the campaign (0 = no cap)
#   FUZZ_ORACLE=...    default tools/oracle/spin-oracle
#   FUZZ_PORT=...      default target/release/spin, else target/debug/spin
#   FUZZ_OUT=...       findings dir (default /dev/shm/fuzz-$UID/findings)
#   FUZZ_SCRATCH=...   scratch root (default /dev/shm/fuzz-$UID)
#   FUZZ_STRICT=0      1 => a non-zero exit from any stage fails the script
#
# Every stage prints its own footer with the mandatory scope-out accounting.
set -uo pipefail

# Reap anything we spawn.  A previous session leaked background busy-loops that
# starved this machine for 20 hours; nothing here runs detached, and this trap is
# the belt to those braces.  It kills only OUR background jobs -- `kill 0` would
# signal the whole process group, including any `timeout`/CI wrapper above us.
_reap() { local p; p="$(jobs -p 2>/dev/null)"; [ -n "$p" ] && kill $p 2>/dev/null; return 0; }
trap _reap EXIT INT TERM

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"

JOBS="${FUZZ_JOBS:-8}"
PROFILE="${FUZZ_PROFILE:-smoke}"
SEEDS="${FUZZ_SEEDS:-1,2,3}"
MODELS="${FUZZ_MODELS:-0}"
BUDGET="${FUZZ_BUDGET_S:-0}"
STRICT="${FUZZ_STRICT:-0}"
OUT="${FUZZ_OUT:-}"

ORACLE="${FUZZ_ORACLE:-$ROOT/tools/oracle/spin-oracle}"
if [ -n "${FUZZ_PORT:-}" ]; then
  PORT="$FUZZ_PORT"
elif [ -x "$ROOT/target/release/spin" ]; then
  PORT="$ROOT/target/release/spin"
else
  PORT="$ROOT/target/debug/spin"
fi

command -v python3 >/dev/null 2>&1 || { echo "fuzz: SKIP (no python3)"; exit 0; }
python3 - <<'PY' || { echo "fuzz: SKIP (python3 >= 3.11 required for tomllib)"; exit 0; }
import sys
sys.exit(0 if sys.version_info >= (3, 11) else 1)
PY
RC=0
unit_tests() {
  echo "### fuzz: harness unit tests (no oracle, no port)"
  python3 -m unittest discover -s "$HERE/tests" "$@" || RC=1
}
stage() {
  local name="$1"; shift
  echo
  echo "### fuzz: $name"
  python3 "$HERE/run.py" "${COMMON[@]}" "$@"
  local rc=$?
  [ "$rc" -ne 0 ] && RC=$rc
  return 0
}

# Extra args are FORWARDED to the stage.  They used to be silently dropped, so
# `run.sh accept --models 250` quietly ran the default model count -- the caller
# got a real answer to a question it had not asked.
WHAT="${1:-all}"
[ $# -gt 0 ] && shift

# Validate what the stage actually runs, nothing more.  A preflight that ran ahead of
# the dispatch demanded both binaries from every stage, and two stages need fewer:
#
#   tests   NEITHER -- pure Python over the harness's own code, compares nothing.
#           It printed SKIP and ran 0 of its 33 unit tests on any checkout without an
#           oracle, i.e. the suite silently evaporated.
#   accept  ORACLE ONLY -- cmd_accept discards the port (run.py).  This is exactly the
#           property that makes it hard from day one in the gate, so demanding a port
#           contradicted the reason it is there.
#
# Everything else compares two binaries and needs both.
RUN_TESTS_FIRST=0
case "$WHAT" in
  tests)  NEEDS_ORACLE=0; NEEDS_PORT=0 ;;
  accept) NEEDS_ORACLE=1; NEEDS_PORT=0 ;;
  all)    NEEDS_ORACLE=1; NEEDS_PORT=1; RUN_TESTS_FIRST=1 ;;
  *)      NEEDS_ORACLE=1; NEEDS_PORT=1 ;;
esac

# `all` OPENS with the unit tests, which need neither binary.  Run them ahead of the
# preflight, or `all` reproduces on its own the bug `tests` was just fixed for: a
# source-only checkout skipping 33 tests it could have run.
[ "$RUN_TESTS_FIRST" = 1 ] && unit_tests

# A binary the caller NAMED is a different case from one we merely defaulted to.
# Defaults may be absent -- a source-only checkout legitimately has no oracle, and
# that is a SKIP.  An explicit FUZZ_ORACLE/FUZZ_PORT that is not there is a caller
# error: substituting a different binary (as this did, silently falling back to
# target/release/spin) answers a question nobody asked.  Same rule as F1b.
if [ "$NEEDS_ORACLE" = 1 ] && [ ! -x "$ORACLE" ]; then
  [ -n "${FUZZ_ORACLE:-}" ] && {
    echo "fuzz: FATAL (FUZZ_ORACLE=$ORACLE is not executable)"; exit 2; }
  echo "fuzz: SKIP (no oracle at $ORACLE)"; exit 0
fi
if [ "$NEEDS_PORT" = 1 ] && [ ! -x "$PORT" ]; then
  [ -n "${FUZZ_PORT:-}" ] && {
    echo "fuzz: FATAL (FUZZ_PORT=$PORT is not executable)"; exit 2; }
  echo "fuzz: port binary missing at $PORT -- building it"
  # NOT a SKIP either.  A skip says "this environment cannot answer the question"
  # and is read as benign; a failed build says the question has no answer yet and
  # the caller must be told.  Conflating them turned a broken tree into a green gate.
  (cd "$ROOT" && cargo build --release -p spin-cli) \
    || { echo "fuzz: FATAL (cannot build the port at $PORT)"; exit 2; }
  PORT="$ROOT/target/release/spin"
fi
COMMON=(--oracle "$ORACLE" --port "$PORT" --jobs "$JOBS")

case "$WHAT" in
  tests)    unit_tests "$@" ;;
  probes)   stage "Phase 0 -- feature probes" probes "$@" ;;
  surface)  stage "CLI surface (L17) + -f formulas (L12)" surface "$@" ;;
  selftest) stage "harness self-test" selftest "$@" ;;
  accept)   stage "generator self-test" accept "$@" ;;
  campaign)
    ARGS=(campaign --profile "$PROFILE" --seeds "$SEEDS" --budget "$BUDGET")
    [ "$MODELS" != "0" ] && ARGS+=(--models "$MODELS")
    [ -n "$OUT" ] && ARGS+=(--out "$OUT")
    # "$@" LAST so an explicit flag wins over the env-derived default (argparse keeps
    # the last occurrence).  This arm was the one that kept dropping its arguments:
    # `run.sh campaign --no-shrink` shrank anyway, which is how the nightly lane was
    # measured at 31 s doing work it had asked not to do.
    stage "campaign ($PROFILE)" "${ARGS[@]}" "$@"
    ;;
  all)
    # unit_tests already ran, above the preflight.
    stage "harness self-test" selftest
    stage "Phase 0 -- feature probes" probes --report-only
    stage "CLI surface (L17) + -f formulas (L12)" surface --report-only
    stage "generator self-test" accept --models 250 --seeds 1,2
    ARGS=(campaign --profile "$PROFILE" --seeds "$SEEDS" --budget "$BUDGET")
    [ "$MODELS" != "0" ] && ARGS+=(--models "$MODELS")
    [ -n "$OUT" ] && ARGS+=(--out "$OUT")
    stage "campaign ($PROFILE)" "${ARGS[@]}"
    ;;
  *) echo "usage: $0 [tests|probes|surface|selftest|accept|campaign|all]"; exit 2 ;;
esac

echo
if [ "$RC" -eq 0 ]; then
  echo "fuzz: all stages exited 0"
else
  echo "fuzz: at least one stage reported findings (exit $RC)"
  echo "       findings are REPORTS, not build failures -- set FUZZ_STRICT=1 to propagate."
fi
[ "$STRICT" = "1" ] && exit "$RC"
exit 0
