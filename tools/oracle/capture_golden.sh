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
# Diagnostics are folded into stdout (2>&1) so captures are deterministic.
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
    timeout "$TIMEOUT" "$ORACLE" -pp < "$ROOT/$f"           > pp.txt  2>&1 || true
    # Bounded, fixed-seed random simulation for determinism.
    timeout "$TIMEOUT" "$ORACLE" -n1 -u200 "$ROOT/$f" </dev/null > sim.txt 2>&1 || true
    # Same, plus -p verbose per-step statement trace (E3 part 2a).
    timeout "$TIMEOUT" "$ORACLE" -p -n1 -u200 "$ROOT/$f" </dev/null > sim-p.txt 2>&1 || true
    # Verifier generation: emits pan.c (+ pan.h/.t/.b/.m) into the CWD.
    timeout "$TIMEOUT" "$ORACLE" -a "$ROOT/$f" </dev/null   > gen.txt 2>&1 || true
    rm -f pan.pre _spin_nvr.tmp   # transient preprocessor / never-claim artifacts
  )
done < "$ROOT/tests/corpus/MANIFEST.txt"
echo "golden captured under tests/golden/"
