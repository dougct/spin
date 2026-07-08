#!/usr/bin/env bash
# Canonical Stage-J normalization filter: stdin -> stdout.
#
# A compiled `pan` verifier's report is deterministic for a given binary and
# input EXCEPT for non-semantic, wall-clock/platform-dependent lines:
#   * wall-clock elapsed time (`pan: elapsed time N seconds`) and `pan: rate ...`;
#   * the "Stats on memory usage (in Megabytes)" block (malloc/page rounding);
#   * the periodic `Depth=... States=... t=... R=...` progress checkpoints (their
#     States/Transitions are deterministic but Memory/t/R are wall-clock — and the
#     authoritative deterministic counts are repeated in the final summary anyway).
# Everything else — the search-mode banner, the verdict/error text, any `reached
# -DMEMLIM bound` / `Search not completed` block, State-vector, depth reached,
# errors, states stored/matched, transitions, atomic steps, hash conflicts, and
# every `unreached in ...` summary block — is semantic and MUST be compared. We
# delete ONLY the volatile lines and keep the rest verbatim (blank-line structure
# included, so a spurious/missing section still diffs).
#
# The Stage-J run is memory-bounded (`cc -DMEMLIM=N`) so intractable models (e.g.
# the pftp protocols explore >10M states) abort at the SAME deterministic point on
# both sides instead of running the machine out of RAM.
#
# This is the single source of truth for the normalization; the Rust gate
# (crates/spin-pangen/tests/compile_verifier.rs) mirrors these exact patterns.
grep -vE 'pan: elapsed time|pan: rate|Stats on memory usage|memory usage for states|memory used for|total actual memory usage|^Depth='
