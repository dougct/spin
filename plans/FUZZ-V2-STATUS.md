# FUZZ-V2 implementation status

Implementing `plans/FUZZ-V2-PLAN.md`.  All work is isolated under `tools/fuzz2/`
(new tree, nothing existing is modified).  Entry point: `tools/fuzz2/run.sh`.

Base commit: `02531cf`.  Binaries diffed: `tools/oracle/spin-oracle` (frozen C 6.5.2)
vs `target/release/spin` (the shipped Rust CLI -- *not* a test helper; that was
fuzz_v2's F1).

## Progress log

- **[done] Phase 1 -- universal comparison record** (`fz/runner.py`, 351 lines).
  `Run` = exit code + signal + stdout + stderr (separately) + the ENTIRE CWD tree +
  duration.  `compare()` diffs the *union* of whatever each side wrote, not a fixed
  list of seven names.  `path_mode` axis: absolute / relative / deep_relative.
  Every invocation gets its own freshly-created scratch dir (the `pan.pre` /
  `_spin_nvr.tmp` concurrency-corruption property).  Scrubbed env, `sh -c ulimit`
  wrapper instead of `preexec_fn`, RLIMIT_FSIZE left generous.
- **[done] Phase 0 -- static feature-probe corpus** (`fz/probe_corpus.py`,
  `fz/probes.py`).  166 probes over every `NONE`/`THIN` row of the plan's Sec 3.
  Each declares `expect` (accept / nonfatal / reject) which is *checked against the
  oracle every run* -- a probe that decays into a no-op is reported `PROBE-STALE`
  and fails the run.  First green run: 166 probes, 2.1 s at 8 jobs, 0 stale,
  **37 divergent comparisons in 15 distinct signatures**.
- **[done] Lane definitions** (`fz/lanes.py`): L1 generation, L2 options
  (-o1..-o7/-m/-D/-U), L3 -S1/-S2, L4 -d, L5 -C/-C -g, L6 -I, L8 -Z, L9 -pp (the
  only stdin lane), L10 simulation with display-flag combos, L13 -N, L17 the CLI's
  own error surface, plus L14 Stage-J verdict normalisation.
- **[done] Typed IR** (`fz/ir.py`, 799 lines): Sec 5.2 in full, plus `features()`
  (coverage as a fold over the tree, not a regex scan) and `shape_hash()` (the
  multiset of (node kind, feature id, depth bucket) -- not the text).
- **[done] Renderers** (`fz/render.py`): canonical / arrow / noise / cpp -- the four
  metamorphic renderings of one IR.
- **[done] Feature catalog** (`data/features.toml` + `fz/catalog.py`): 160 feature
  ids, `requires`/`conflicts` satisfied structurally, swarm draw (Sec 4.3a),
  coverage-guided weighting (4.3c), size distribution weighted small (4.3d).
- **[done] Builder** (`fz/build.py`): validity by construction.  **Generator
  self-test: 2000 models, 100.00 % oracle-accepted, determinism verified across 3
  `PYTHONHASHSEED`s.**  Getting there fixed 11 real generator bugs, including a
  determinism bug of my own (`hash(lane)` is per-process randomised).
- **[done] Scope registry** (`data/scope.toml` + `fz/scope.py`): 5 kinds, loader
  rules (a `normalizer`/`known` without a `probe` is rejected), CLI scope-outs
  cross-checked live against the port.
- **[done] Harness self-test** (`fz/selftest.py`): PASSES.  Distinguishes
  harness-critical failures from pre-existing port divergences.
- **[done] Shrinker** (`fz/shrink.py`): ddmin over the IR, coarse-signature
  predicate, any-time budget, re-verified result.
- **[done] Invalid-input lane** (`fz/mutate.py`): 40 fault injectors (27 IR-level,
  13 text-level), each declaring the oracle message it must provoke; an injector
  that never provokes it is reported BROKEN.
- **[done] Campaign driver** (`fz/campaign.py`): profiles, dedup-before-shrink,
  finding bundles with standalone `repro.sh`, coverage ratchet, the mandatory
  footer.
- **[done] `tools/fuzz2/run.sh`** + `README.md` (including the exact swap-in steps
  for `run-tests.sh`, which are documented but NOT applied).

## Measured

| Stage | Scale | Time (8 jobs) | Result |
|---|---|---|---|
| `tests` | 21 harness unit tests, no oracle | 0.7 s | OK |
| `selftest` | 7 lanes x 3 models + registry + catalog + path axis | 3 s | PASS |
| `probes` (gen lane) | 166 probes | 2.0 s | 0 stale, **37 divergent / 15 signatures** |
| `probes` (gen+inspect+pp+sim x absolute+relative) | **2 652 comparisons** | 28 s | 0 stale, **1 273 divergent / 70 signatures** |
| `accept` | **4 000 models** | 26 s | **100.00 % oracle-accepted**, determinism OK across 3 `PYTHONHASHSEED`s |
| `campaign --profile smoke` | 180 models / 350 cases / 700 invocations | 58 s | 155 mismatches / 82 sigs / 44 families, **0 generator bugs**, 100 % distinct shapes |

Throughput: ~6 comparisons/s at 8 jobs (each = 2 subject invocations + a full-CWD
diff), i.e. a 90 s per-commit budget buys ~540 cases / ~1 080 invocations at 8 jobs.
The plan's ~18 000 estimate assumed 12 jobs and `-a` only; the gap is the extra
lanes, the whole-CWD capture and shrinking, all of which are the point.

Coverage delta vs the current gate: today's `gen_fuzz` runs **45 Promela models per
commit** emitting none of goto / inline / xr-xs / polls / timeout / `_pid` /
`enabled` / D_proctype / named mtype / preprocessor / embedded C / `++` / ternary,
and no printf conversion but `%d`.  fuzz2 reaches **145-155 of 160 catalogued
features** in a 120-180 model smoke run, and the 166-probe corpus covers every
`NONE`/`THIN` row of the plan's Sec 3 as a permanent floor.

## Findings

All are REPORTS, not fixes.  Nothing is absorbed into `data/scope.toml`; triage is a
port-owner decision.  Repro for a probe finding:
`python3 tools/fuzz2/run.py probes --only <name> --keep --jobs 1`.
Repro for a campaign finding: `sh <findings>/<sig8>/repro.sh` (standalone).

Headline (see the final report for the full list):

1. **Relative model paths** (audit blind spot 1, never before compared).  The oracle
   records the path *verbatim as given* in `pan.c`'s `S_F_MAP`, in `pan.t`'s
   `tr_2_src`, and in every `pan.m` `// STATE` comment; the port canonicalises it to
   an absolute path.  Shrinks to a 4-line model.
2. **`pan.pre` survives `-C` and `-I`** on the oracle, never on the port (fileset).
3. **`_spin_nvr.tmp`** left by the oracle after `-a` and `-d` on any `ltl` model.
4. **Silent acceptance of invalid input** (exit 0 + full `pan.*` where the oracle
   exits 1 and writes nothing): global redeclaration, local redeclaration,
   undeclared variable, `ch++`, `STDIN?v`.
5. **Exit code 0 where the oracle exits 1** with artifacts on both sides:
   `active[300]`, late array-list initialiser, duplicate label.
6. **Missing `uerror` in `pan.m`**: `xr` + `??` po-reduction check; every
   `D_proctype` transition.
7. **`printm` default arm** omitted in `pan.c` when only *named* mtype lists exist.
8. **`do..od unless`** produces a wrong `src_ln` table entry in `pan.c`.
9. **cpp passthrough**: the oracle lets `cpp`'s own stderr through verbatim
   (trigraph warnings, `unterminated #if`); the port re-wraps it.
10. **`byte a[k]` with a const-var bound**: oracle warns and succeeds (exit 0), port
    rejects (exit 1, no artifacts).
11. **`typedef` inside a proctype**: the ORACLE aborts on an assertion
    (`spinlex.c:1714: scope_level > 0`, SIGABRT) and leaves `pan.pre`; the port
    exits 1 cleanly.  An oracle bug, recorded for completeness.

## Shrinking, measured

Real campaign bundles: 13 -> 4 lines, 40 -> 4, 18 -> 9, 25 -> 5, 34 -> 9.  On the
one generator-validity reject that survived to 3 000 models, the shrinker took
**238 lines -> 18 lines in 99 attempts** and pinpointed the exact cause (a `for` at
the tail of an `if` option leaves the loop's escape target on the following
`d_step`).  Every `repro.sh` re-stages the model under the finding's own
`path_mode`, so a `relative`/`deep_relative` finding actually reproduces.

## Generator bugs found and fixed while reaching 100 % acceptance

Recorded because they are the plan's Sec 5.4 layer-2 gate doing its job: proctype
params of different types need `;` not `,`; a bitfield cannot also be an array; a
receive cannot bind the same variable twice; `hidden` is illegal on `bit`; `return`
requires an rvalue call site; chan-typed params leaked across proctypes; `do`
inside `d_step`; `d_step` inside a `for` body; a `d_step` immediately after any
construct that ends in a loop (three levels: bare, wrapped, if-option); a negative
receive argument must not be parenthesised; a channel probe may not nest inside an
ordinary expression; `else` + i/o is illegal anywhere in a proctype that asserts
`xr`/`xs`; `for (v in a)` needs a numeric element type.  Plus one determinism bug of
my own: `hash(lane)` is randomised per process by `PYTHONHASHSEED`.

## Not implemented

- L11 trail replay, L14 Stage-J and L15 metamorphic are *wired* (`lanes.stage_j`,
  the four `render` styles) but not yet scheduled by `campaign.py`.
- Plan Phase-2 verify gate 3 ("every Phase-0 probe is constructible as an IR term")
  is NOT implemented: the probes are text, not IR.  Gates 1 (>= 99.5 % oracle
  acceptance) and 2 (parity) are.
- `data/scope.toml` ships with only the three `cli.o5/o6/o7` entries; no `known`
  entries, so every divergence is reported on every run.  Triaging them is a
  port-owner decision.
- The coverage ratchet is opt-in (`--update-baseline`) and `coverage.baseline.json`
  is not checked in.
- Nothing in `run-tests.sh` is changed; the swap-in steps are documented in
  `tools/fuzz2/README.md` only.

## Unrelated machine note

PID 1093714 has been running `Src/spin -s -r -n1 -u200 wordcount.pml` at 99 % CPU
since **Thu Jul 30** (5 days).  It predates this work and is not mine, but it is
burning a core continuously.
