#!/usr/bin/env bash
# Capture golden outputs from the frozen C oracle for every corpus model.
# For each model we record the oracle output under each mode we will port:
#   pp.txt          - pretty-print / reproduce source : spin -pp < model.pml
#   sim.txt         - bounded, fixed-seed simulation  : spin -n1 -u200 model.pml
#   gen.txt + pan.* - verifier generation             : spin -a model.pml
#
# NOTE: bare `spin model.pml` runs an *unbounded* random simulation (it does NOT
# reproduce source). The genuine pretty-printer is `-pp`, which reads from stdin.
#
# Each model runs with its golden dir as CWD because Spin writes a transient
# `pan.pre` preprocessor file into the CWD; isolating per-model avoids collisions
# and keeps the repo root clean. `pan.pre` is dropped after capture.
#
# STREAMS ARE CAPTURED SEPARATELY (ROADMAP 0b). They used to be folded together
# with `2>&1` "so captures are deterministic", which had it backwards on both
# counts. Merging is the non-deterministic direction -- C's stdout is fully
# buffered to a file while stderr is unbuffered, so the interleaving is a
# property of libc's flush points, not of Spin. And a merged capture cannot see
# a diagnostic MOVE between streams: the same bytes land in the same file either
# way, so the golden still matches. Which stream a diagnostic goes to is itself a
# tracked finding (N1/PD-Q, ROADMAP 1.3).
#
# `<mode>.err` is written ONLY when stderr is non-empty. Today it never is -- 0b
# measured 0 of 312 (78 models x {pp,sim} x both binaries) -- so an unconditional
# capture would add 312 empty files and call it coverage. diff_run.sh asserts
# emptiness when the file is absent, which is the same claim without the noise.
#
# Robustness: every oracle invocation gets `</dev/null` (some models, e.g.
# wordcount.pml, read a `STDIN` channel and would otherwise block forever) and a
# `timeout` safety net (the `-u` step bound does not stop a model blocked on I/O).
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
ORACLE="$ROOT/tools/oracle/spin-oracle"
TIMEOUT="${SPIN_ORACLE_TIMEOUT:-120}"  # seconds per invocation (gen of models with
                                       # many ltl claims, e.g. patterns.pml, takes ~1min)
while read -r f; do
  [[ "$f" =~ ^#|^$ ]] && continue
  out="$ROOT/tests/golden/$(basename "$f")"
  mkdir -p "$out"
  ( cd "$out"
    # Pretty-print / reproduce source (reads the model from stdin).
    timeout "$TIMEOUT" "$ORACLE" -pp < "$ROOT/$f"           > pp.txt  2> pp.err  || true
    # Bounded, fixed-seed random simulation for determinism.
    timeout "$TIMEOUT" "$ORACLE" -n1 -u200 "$ROOT/$f" </dev/null > sim.txt 2> sim.err || true
    # Same, plus -p verbose per-step statement trace (E3 part 2a).
    timeout "$TIMEOUT" "$ORACLE" -p -n1 -u200 "$ROOT/$f" </dev/null > sim-p.txt 2> sim-p.err || true
    # Verifier generation: emits pan.c (+ pan.h/.t/.b/.m) into the CWD.
    timeout "$TIMEOUT" "$ORACLE" -a "$ROOT/$f" </dev/null   > gen.txt 2> gen.err || true
    rm -f pan.pre _spin_nvr.tmp   # transient preprocessor / never-claim artifacts
    # Keep only the streams that carry something; see the header note.
    for e in pp.err sim.err sim-p.err gen.err; do [ -s "$e" ] || rm -f "$e"; done
  )
done < "$ROOT/tests/corpus/MANIFEST.txt"
echo "golden captured under tests/golden/"
