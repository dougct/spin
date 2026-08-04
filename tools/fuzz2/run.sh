#!/usr/bin/env bash
# fuzz2 -- standalone entry point for the differential fuzzing framework.
#
# DELIBERATELY INDEPENDENT of run-tests.sh and of everything under tools/oracle/:
# this framework is evaluated end to end on its own before any swap-in.  See
# tools/fuzz2/README.md for the exact swap-in steps.
#
# Usage:
#   tools/fuzz2/run.sh                       # probes + selftest + accept + smoke
#   tools/fuzz2/run.sh tests                 # harness unit tests, no oracle (~1 s)
#   tools/fuzz2/run.sh probes                # Phase 0 only (~3 s)
#   tools/fuzz2/run.sh selftest              # harness wiring check (~2 s)
#   tools/fuzz2/run.sh accept                # generator self-test (~15 s)
#   tools/fuzz2/run.sh campaign              # the differential campaign
#   tools/fuzz2/run.sh all                   # everything (the default)
#
# Environment (all optional):
#   FUZZ2_JOBS=8        parallel jobs.  DEFAULT 8 -- the box is shared; raising this
#                       is a deliberate act, not a default.
#   FUZZ2_PROFILE=smoke smoke | nightly | soak | focus
#   FUZZ2_SEEDS=1,2,3   comma-separated seeds
#   FUZZ2_MODELS=120    models per seed (0 = the profile default)
#   FUZZ2_BUDGET_S=0    wall-clock budget for the campaign (0 = no cap)
#   FUZZ2_ORACLE=...    default tools/oracle/spin-oracle
#   FUZZ2_PORT=...      default target/release/spin, else target/debug/spin
#   FUZZ2_OUT=...       findings dir (default /dev/shm/fuzz2-$UID/findings)
#   FUZZ2_SCRATCH=...   scratch root (default /dev/shm/fuzz2-$UID)
#   FUZZ2_STRICT=0      1 => a non-zero exit from any stage fails the script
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

JOBS="${FUZZ2_JOBS:-8}"
PROFILE="${FUZZ2_PROFILE:-smoke}"
SEEDS="${FUZZ2_SEEDS:-1,2,3}"
MODELS="${FUZZ2_MODELS:-0}"
BUDGET="${FUZZ2_BUDGET_S:-0}"
STRICT="${FUZZ2_STRICT:-0}"
OUT="${FUZZ2_OUT:-}"

ORACLE="${FUZZ2_ORACLE:-$ROOT/tools/oracle/spin-oracle}"
if [ -n "${FUZZ2_PORT:-}" ]; then
  PORT="$FUZZ2_PORT"
elif [ -x "$ROOT/target/release/spin" ]; then
  PORT="$ROOT/target/release/spin"
else
  PORT="$ROOT/target/debug/spin"
fi

command -v python3 >/dev/null 2>&1 || { echo "fuzz2: SKIP (no python3)"; exit 0; }
python3 - <<'PY' || { echo "fuzz2: SKIP (python3 >= 3.11 required for tomllib)"; exit 0; }
import sys
sys.exit(0 if sys.version_info >= (3, 11) else 1)
PY
[ -x "$ORACLE" ] || { echo "fuzz2: SKIP (no oracle at $ORACLE)"; exit 0; }
if [ ! -x "$PORT" ]; then
  echo "fuzz2: port binary missing at $PORT -- building it"
  (cd "$ROOT" && cargo build --release -p spin-cli) || { echo "fuzz2: SKIP (build failed)"; exit 0; }
  PORT="$ROOT/target/release/spin"
fi

COMMON=(--oracle "$ORACLE" --port "$PORT" --jobs "$JOBS")
RC=0
stage() {
  local name="$1"; shift
  echo
  echo "### fuzz2: $name"
  python3 "$HERE/run.py" "${COMMON[@]}" "$@"
  local rc=$?
  [ "$rc" -ne 0 ] && RC=$rc
  return 0
}

WHAT="${1:-all}"
case "$WHAT" in
  tests)
    echo "### fuzz2: harness unit tests (no oracle, no port)"
    python3 -m unittest discover -s "$HERE/tests" || RC=1
    ;;
  probes)   stage "Phase 0 -- feature probes" probes ;;
  selftest) stage "harness self-test" selftest ;;
  accept)   stage "generator self-test" accept ;;
  campaign)
    ARGS=(campaign --profile "$PROFILE" --seeds "$SEEDS" --budget "$BUDGET")
    [ "$MODELS" != "0" ] && ARGS+=(--models "$MODELS")
    [ -n "$OUT" ] && ARGS+=(--out "$OUT")
    stage "campaign ($PROFILE)" "${ARGS[@]}"
    ;;
  all)
    echo "### fuzz2: harness unit tests (no oracle, no port)"
    python3 -m unittest discover -s "$HERE/tests" 2>&1 | tail -3 || RC=1
    stage "harness self-test" selftest
    stage "Phase 0 -- feature probes" probes --report-only
    stage "generator self-test" accept --models 250 --seeds 1,2
    ARGS=(campaign --profile "$PROFILE" --seeds "$SEEDS" --budget "$BUDGET")
    [ "$MODELS" != "0" ] && ARGS+=(--models "$MODELS")
    [ -n "$OUT" ] && ARGS+=(--out "$OUT")
    stage "campaign ($PROFILE)" "${ARGS[@]}"
    ;;
  *) echo "usage: $0 [tests|probes|selftest|accept|campaign|all]"; exit 2 ;;
esac

echo
if [ "$RC" -eq 0 ]; then
  echo "fuzz2: all stages exited 0"
else
  echo "fuzz2: at least one stage reported findings (exit $RC)"
  echo "       findings are REPORTS, not build failures -- set FUZZ2_STRICT=1 to propagate."
fi
[ "$STRICT" = "1" ] && exit "$RC"
exit 0
