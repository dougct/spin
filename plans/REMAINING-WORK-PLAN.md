# Remaining Work Plan: Complete the C to Rust `spin -a` Port

This plan is for finishing the faithful verifier-generator port in
`crates/spin-pangen`. It assumes the standing rules from the handoff:
correctness, simplicity, elegance, no hacks, never modify `Src/`, and port C's
real mechanism rather than today's corpus output.

Current verified status from `cargo test -p spin-pangen --test corpus_gen -- --nocapture`:

```text
gen corpus pan.c: 76/78 match
gen corpus pan.h: 76/78 match
gen corpus pan.t: 76/78 match
gen corpus pan.m: 76/78 match
gen corpus pan.b: 76/78 match
gen corpus pan.p: 78/78 match
gen corpus gen.txt: 77/78 match
gen corpus: 78 models
```

Concrete oracle probes run for this plan:

```text
ltl_gen:  pan.c/h/t/m/b differ, pan.p and gen.txt match.
          Rust pan.t/m/b are empty because the current struct-array gate bails.
          Oracle has _nstates1=57 (:init:), _nstates0=107 (view), NTRANS=117.

patterns: pan.c/h/t/m/b and gen.txt differ, pan.p matches.
          The only gen.txt diff is ltl pc10:
          C:    [] ((! (Q)) || (! (((S) && (((!(R)&337)) U ((R) || (P)))) || ...)))
          Rust: <blank formula after `ltl pc10:`>
          C includes pc10 as claim tn 35 and uses aggregate claim-select case 52.
          Rust skips pc10's claim body, shifting later claim/proctype numbering and NTRANS.
```

## Definition of Complete

The port is complete for this phase only when all of the following hold:

1. `pan.{c,h,t,m,b,p}` and `gen.txt` are byte-for-byte identical to the frozen C oracle for all 78 corpus models.
2. `./run-tests.sh` is green with the floors raised to `78/78` for every pangen artifact.
3. The Stage J verifier gate compiles both oracle-generated and Rust-generated verifiers with `cc -O2`, runs them, and matches verdict plus state/transition counts for all 78 corpus models in the default verifier mode.
4. Every documented deferral or latent gap has been classified and either closed with a synthetic oracle test or explicitly scoped out because it is unreachable from default `spin -a` or from the currently implemented CLI/API surface.
5. No changes are made to `Src/`; ratchet-floor changes are separate from logic changes.

## Execution Order

### 1. Close `ltl_gen.pml`

`Examples/LTL/ltl_gen.pml` is the last corpus model that cleanly exercises a valid C mechanism missing from Rust: a global array of typedef structs.

#### C mechanism to port

Global initialization is emitted through `iniglobals`:

- `Src/pangen1.c:418-424`: `iniglobals(int calling_pid)` calls `doglobal("", INIV)`, then `doglobal("logval(\"", LOGV)` under `VAR_RANGES`.
- `Src/pangen1.c:828-859`: `doglobal` walks `all_names` by `Types[]`, counts each global, skips mtype constants, and calls `do_var`.
- `Src/pangen1.c:904-908`: `do_var(INIV|LOGV)` dispatches `STRUCT` symbols to `walk_struct`.
- `Src/structs.c:303-319`: `ini_struct` creates `Sval[i]` for every struct array element with `cpnn`.
- `Src/structs.c:435-453`: `walk_struct` loops `ix = 0..nel`, inserts `name[ix].`, recurses nested structs, and calls `do_var` for scalar leaves.
- `Src/structs.c:413-431`: `walk2_struct` does the same per-element loop for struct channel fields in `q_cond`.
- `Src/structs.c:456-480`: `c_struct` dumps each struct element/field for the runtime state dump.
- `Src/pangen1.c:912-963`: scalar arrays use either explicit per-element initializers or the `l_in` loop; struct arrays do not use this scalar array loop, they use `walk_struct`'s element loop.

For `ltl_gen`, the oracle emits in `pan.c`:

```c
now.nodes[0].op = 0;
now.nodes[0].f = 0;
...
now.nodes[30].act = 0;
#ifdef VAR_RANGES
logval("nodes[0].op", now.nodes[0].op);
...
```

The current Rust gate is in `crates/spin-pangen/src/pant.rs:89-97` and
`has_struct_array` at `crates/spin-pangen/src/pant.rs:1411-1423`; it returns
`None` for any struct array and leaves `pan.t/m/b` empty. That was correct as a
defensive gate, but it is now the blocker.

#### Rust modules to touch

- `crates/spin-pangen/src/pant.rs`
  - Remove or narrow the `has_struct_array` bail only after the emitters below are faithful.
  - Keep defensive bails for unrelated unported struct-channel cases.
- `crates/spin-pangen/src/pang.rs`
  - Extend `walk_struct_iniv`, `walk_struct_logv`, `walk2_struct`, and `c_struct` to carry an element count and insert `[ix]` exactly like `Src/structs.c:444-446` and `Src/structs.c:468-472`.
  - Update `field_symbol` use so scalar array fields inside struct elements still use the existing scalar array logic, while struct array variables iterate at the enclosing struct level.
  - Revisit `struct_field_chan_nids`; `ini_struct` assigns fresh Nids per struct variable instance and per array element (`Src/structs.c:338-343`). Even if `ltl_gen` has no chan fields, the mechanism must not make the existing chan-field gate unsound.
- `crates/spin-sym/src/structs.rs` and `crates/spin-sym/src/lib.rs`
  - Verify that `Symbol.nel`, `Symbol.is_array`, and `Field.nel/is_array` preserve enough information for struct array variables and nested struct array fields.
- `crates/spin-pangen/src/panh.rs`
  - Check state-vector layout and `P` struct generation for struct arrays. The existing pan.h truncation for `ltl_gen` is a symptom of the walk bail; after lift, pan.h must include the full `struct Node`, `State.nodes[31]`, and tail.
- `crates/spin-pangen/tests`
  - Add synthetic oracle tests before using `ltl_gen`: one global struct array, one local struct array, one nested struct array, and one struct array with scalar array fields. Add a chan-field struct-array test only if the mechanism is supported; otherwise assert it still bails cleanly.

#### Flow divergence to investigate after the gate lifts

Earlier notes measured a transition-count mismatch around `86` vs `115`; current Rust bails, so the next real measurement must happen after struct-array emission is implemented. The hot area is `Descend(X)` in `ltl_gen`: `printf`, `n = _nr_pr`, `run view(nodes[this].X,next)`, `(n == _nr_pr) ->`, and another `printf`.

C mechanisms to compare:

- `Src/pangen2.c:2447-2464`: `run` rendering and priority/default active count rules.
- `Src/pangen2.c:2253`: `has_global(run X)` uses the target proctype's safety/local-init status.
- `Src/pangen5.c:713+`: `ana_src` and FSM merger run before table emission and shape merge chains.
- `Src/pangen2.c:1783-1827`: merge-chain `case_cache` forward-body emission.

Use debug dumps rather than guessing. Compare Rust flow and C pan tables by proctype:

1. Lift struct-array support.
2. Run `cargo run -q -p spin-pangen --example dump -- Examples/LTL/ltl_gen.pml /tmp/r`.
3. Generate oracle in scratch and diff `pan.h` first, then `pan.t`.
4. Confirm Rust `_nstates1=57`, `_nstates0=107`, `_T5=115`, `_T2=116`, `NTRANS=117`.
5. If counts still diverge, instrument Rust `spin_flow`/`MergeFacts` and compare `view` state order around source lines 57-58, where the oracle has many `run view(...)`, `(n==_nr_pr)`, and `printf(") ")` transitions.

#### Risks

- Struct arrays touch both `pan.c` engine emission and transition-table availability; a partial lift can create uncompilable C.
- Nested struct arrays and chan fields share the same C `ini_struct` clone machinery. Do not solve `ltl_gen` by only special-casing `nodes`.
- The run/merge divergence may be independent of struct arrays and could expose an existing merger or `run` global-classification bug.

#### Exit criterion

- `ltl_gen` matches byte-for-byte for `pan.c`, `pan.h`, `pan.t`, `pan.m`, `pan.b`, `pan.p`, and `gen.txt`.
- Synthetic struct-array oracle tests match or remain explicitly gated with documented C-fatal/unimplemented status.
- `cargo test -p spin-pangen --test corpus_gen -- --nocapture` reports at least `77/78` for `pan.c/h/t/m/b` and no regressions.
- `./run-tests.sh` is green.

### 2. Close `patterns.pml`

`Examples/LTL/patterns.pml` has 50 inline LTL claims. Forty-nine are ordinary large LTL translations; `pc10` is malformed but accepted by C through its real parser path. The current Rust behavior deliberately skips `pc10`, which cannot remain if byte-exact 78/78 is the target.

#### C mechanism to port or faithfully classify

Inline LTL in C is not captured as raw text and parsed only by `tl_main`. It is first parsed by the Spin grammar:

- `Src/spin.y:201-207`: `ltl` sets `ltl_mode`, parses `ltl_body` as `full_expr`, and calls `ltl_list`.
- `Src/spin.y:879-890`: `full_expr` can be a normal Promela expression or `ltl_expr`; `->` is lowered to `!L || R`.
- `Src/spin.y:1081-1116`: `ltl_to_string` renders the parsed tree through `recursive()` and prints `ltl <name>: <formula>`.
- `Src/main.c:1203-1224`: `ltl_list` wraps the rendered formula as `!(fm)` and calls `tl_main -c name -f`.
- `Src/tl_main.c:100-150`: claim-mode setup for `tl_main`.
- `Src/tl_parse.c:393-409`: `tl_parse` checks for leftover input, records syntax errors, and translates to a never claim.
- `Src/pangen3.c:310-312`: `comwork` renders bitwise `&`, `^`, `|` inside expression leaves.

For `pc10`, C's parser/render path produces a garbage-but-real leaf containing `(!(R)&337)`, where `337` is the leaked token value for the temporal `X` token in this context. That output is then fed through `tl_main`, producing a `never pc10` claim with `_nstates35 44` and preserving all 50 claims. Rust currently uses `spin_parser::parse_ltl` (`crates/spin-parser/src/lib.rs:65-70`) and rejects this formula; `crates/spin-pangen/src/claims.rs:75-88` skips unrenderable formulas, while `crates/spin-pangen/src/gentxt.rs:39-45` leaves the echo blank.

#### Required decision

Do not hardcode `pc10`, `337`, or `patterns.pml`. The faithful options are:

1. Preferred: port C's inline-LTL parse/render mechanism for `ltl {}` bodies closely enough that `full_expr`/`ltl_expr` interactions reproduce the malformed expression leaf naturally.
2. Acceptable if proven equivalent: add a C-compatible LTL-body parser mode that uses the same token classes and precedence as `spin.y` for mixed Promela/LTL expressions, including token-number leaves for this malformed construction. This must be generalized and covered by synthetic oracle tests.
3. Not acceptable for completion: continue skipping malformed formulas while counting `NCLAIMS 50`; that leaves proctype numbering, state counts, `gen.txt`, `pan.*`, and Stage J behavior divergent.

#### Rust modules to touch

- `crates/spin-parser/src/unit.rs`
  - `ltl_unit` currently raw-captures the body. That can remain as storage, but generation needs a C-compatible render/claim path.
- `crates/spin-parser/src/expr.rs` and `crates/spin-parser/src/lib.rs`
  - Add or adjust `parse_ltl` compatibility mode. Be careful: normal LTL fuzz is already 2498/2498, so changes must not regress well-formed formulas.
- `crates/spin-pangen/src/gentxt.rs`
  - Render `pc10` via the compatibility path so the echo matches C exactly.
- `crates/spin-pangen/src/claims.rs`
  - Stop silently skipping a corpus LTL formula after compatibility parsing succeeds. Preserve the single concatenated `_spin_nvr.tmp` behavior (`claims.rs:57-63`) so cumulative line numbers remain correct.
- `crates/spin-ltl/src/tl.rs`
  - If `translate_claim` cannot consume the C-compatible `!(fm)` string for `pc10`, port the missing `tl_main` tolerance there rather than faking a claim.
- `crates/spin-pangen/src/pang.rs` and `panh.rs`
  - Re-check multi-claim aggregate behavior after `pc10` is present: `Src/pangen1.c:1075-1114` claim-select case, `Pclaim`, `spin_c_typ`, `src_claim`.

#### Risks

- Parser changes can regress the LTL fuzzer or well-formed formula echoes. Add compatibility mode rather than weakening strict public parsing unless the C mechanism requires it globally.
- `patterns` is huge; line-number and proctype-number shifts can hide the first real difference. Diff `gen.txt`, then `_nstates*`, then `spin_c_typ`, then `pan.t`.
- The existing code comment says "do not reproduce the bug"; that policy conflicts with the stated byte-exact corpus goal. Update comments when the mechanism is ported so future readers do not reintroduce the skip.

#### Exit criterion

- `patterns` matches byte-for-byte for all seven artifacts.
- `gen.txt` line 35 matches the oracle `pc10` echo, and all 50 claims have generated bodies.
- Oracle/Rust `pan.h` agree on `_nstates35 44`, aggregate `Pclaim`, `_NP_`, and `NTRANS`.
- LTL golden tests and LTL fuzz remain green.
- `cargo test -p spin-pangen --test corpus_gen -- --nocapture` reports `78/78` for all seven pangen artifacts.
- `./run-tests.sh` is green.

### 3. Stage J: Verifier Verdict-Equivalence Gate

Byte-exact generated files are a proxy. The end goal is that generated verifiers compile and produce the same verification result.

#### C mechanism/output to match

The compiled `pan` output is produced by the transcribed runtime templates in `Src/pangen1.h` and related generated code. A sampled `hello.pml` verifier output includes:

```text
State-vector 12 byte, depth reached 2, errors: 0
        3 states, stored
        0 states, matched
        3 transitions (= stored+matched)
        0 atomic steps
...
unreached in init
        (0 of 2 states)
pan: elapsed time 0 seconds
```

Normalize only non-semantic volatile lines such as elapsed time and memory usage. Compare:

- selected claim/verdict block (`never claim`, assertion violations, acceptance cycles, invalid end states)
- `State-vector`, depth reached, errors
- stored states
- matched states
- transitions
- atomic steps
- unreached-state summary blocks
- nonzero error trail/verdict text when present

#### Implementation plan

- Add `tools/oracle/diff_gen_compile.sh`.
  - Inputs: model path and optional compile mode.
  - Generate C oracle in one scratch dir: `Src/spin -a <abs-model>`.
  - Generate Rust in another scratch dir via `cargo run -q -p spin-pangen --example dump -- <abs-model> <dir>` or a new lightweight test helper.
  - Compile both with `cc -O2 -o pan pan.c`.
  - Run both with a timeout and `</dev/null`.
  - Normalize output through a small script/function that drops elapsed time and memory usage and preserves the semantic summary.
  - Diff normalized summaries.
- Add `crates/spin-pangen/tests/compile_verifier.rs`.
  - Mark `#[ignore]` initially because it compiles 156 C programs for the full corpus.
  - Process the same `tests/corpus/MANIFEST.txt`.
  - Assert all 78 models are processed.
  - Print a headline such as `verifier corpus default: 78/78 match`.
- Wire an optional shell entry into `run-tests.sh`.
  - Keep default `./run-tests.sh` fast at first.
  - Add `VERIFY_PAN=1 ./run-tests.sh` to run the ignored Stage J gate.
  - Once stable and acceptable in CI time, promote it to default or a separate CI lane.

#### Rust/tools modules to touch

- `tools/oracle/diff_gen_compile.sh`
- `tools/oracle/diff_run.sh` and `diff_all.sh` only if sharing normalization helpers is cleaner.
- `crates/spin-pangen/tests/compile_verifier.rs`
- Possibly a new pangen example/helper that writes generated files without cargo rebuild overhead.

#### Risks

- Some verifiers may be expensive or intentionally find errors. The gate must compare verdict and counts, not assume success.
- Memory-usage lines vary by platform and compiler; do not include them in semantic comparison.
- `patterns` may compile slowly because the generated verifier is large. Use per-model timeouts and surface slow models clearly.
- The default mode comes first. `-DSAFETY`, `-DBFS`, and `-DBITSTATE` are valuable follow-ups, but do not block default Stage J.

#### Exit criterion

- `cargo test -p spin-pangen --test compile_verifier -- --ignored --nocapture` reports `78/78`.
- `VERIFY_PAN=1 ./run-tests.sh` passes.
- The gate catches an intentional perturbation of one generated `pan.m`/`pan.b`/transition count in a local negative test or documented manual check.

## Stage K: Deferrals and Latent Gaps

After the corpus reaches 78/78 and Stage J passes, do a focused Stage K sweep. The rule is: if a default `spin -a` input can reach it, either port it faithfully with a synthetic oracle test or keep a clean unsupported error/gate with an explicit reason. Do not leave silent skips that produce plausible but wrong bytes.

### Must close for a faithful default-language port

- Struct arrays.
  - Status: live blocker for `ltl_gen`.
  - C refs: `Src/structs.c:435-453`, `Src/structs.c:456-480`, `Src/structs.c:413-431`.
  - Rust refs: `crates/spin-pangen/src/pant.rs:89-97`, `pang.rs` struct walkers.
- Malformed inline-LTL compatibility.
  - Status: live blocker for `patterns`.
  - C refs: `Src/spin.y:201-207`, `Src/spin.y:879-890`, `Src/spin.y:1081-1116`, `Src/main.c:1203-1224`.
- Random receive statement `??`.
  - Status: live no-corpus gap. Poll expressions and poll statements exist; random recv statement still bails.
  - C refs: `Src/spin.y:690,702,850`, `Src/pangen2.c:1446-1450`, `Src/pangen2.c:2814-2841`, `Src/pangen1.c:1443-1465`.
  - Rust refs: `crates/spin-pangen/src/pant.rs:338-344`, `crates/spin-pangen/src/putstmnt.rs` recv paths.
- Remote variable inside `ltl {}`.
  - Status: no-corpus gap. Parser deliberately avoids context-free `P:v` remote-var parsing in LTL.
  - C refs: `Src/spin.y:868-871`, `Src/main.c:1443-1454`, `Src/pangen3.c:496-506`.
  - Rust refs: `crates/spin-parser/src/expr.rs:286-300`, `crates/spin-pangen/src/facts.rs`, `comment.rs`, `putstmnt.rs`.
- `unless`.
  - Status: parsed and represented in flow, but pangen walker still bails.
  - C refs: `Src/pangen2.c:1165-1183` (`put_escp`), `Src/pangen2.c:1964-2037` nested-unless handling, `Src/flow.c` unless sequencing.
  - Rust refs: `crates/spin-flow/src/build.rs:864-892`, `crates/spin-pangen/src/pant.rs:554-559`.
- Embedded C: `c_code`, `c_expr`, `c_state`.
  - Status: parser rejects or stubs no-corpus paths; full Spin language support needs it.
  - C refs: `Src/spinlex.c:941-1001`, `Src/spinlex.c:1188-1215`, `Src/pangen3.c:512-514`.
  - Rust refs: `crates/spin-parser/src/stmt.rs`, `crates/spin-pangen/src/panc.rs`, `pang.rs` c dump stubs.
- Struct-field channels as channels, including queue initializers.
  - Status: struct message expansion is done, but `foo.c!x` and typedef `chan c=[N]...` fields are gated/latent.
  - C refs: `Src/structs.c:303-319`, `Src/structs.c:338-343`, `Src/structs.c:413-431`, `Src/pangen1.c:971-985`.
  - Rust refs: `crates/spin-pangen/src/pant.rs:1391-1403`, `crates/spin-pangen/src/pang.rs:1432-1438`.
- `run` with struct-typed arguments.
  - Status: gated no-corpus gap.
  - C refs: `Src/spin.y` `Expand_Ok` run-arg expansion path, documented in code comments as around `spin.y:830`.
  - Rust refs: `crates/spin-pangen/src/pant.rs:1399-1400`, `seq_has_struct_chan_arg`.
- Proctype-to-proctype remote references and local-var dump side effects.
  - Status: documented no-corpus deferral after p123 review.
  - C refs: `Src/main.c:1419-1431`, `Src/flow.c:726-760`, `Src/pangen1.c` `c_splurge`.
  - Rust refs: `crates/spin-flow/src/build.rs`, `crates/spin-pangen/src/pang.rs`.
- Remote refs in `for`/`select` bounds.
  - Status: no-corpus deferral after p123 review; C parses bounds before body lowering.
  - C refs: `Src/spin.y:602-608`, `Src/flow.c:966-1090`.
  - Rust refs: `crates/spin-flow/src/build.rs`, `crates/spin-pangen/src/remote.rs`.
- Unknown label behavior.
  - Status: documented as returning `0` in Rust where C fatals.
  - C refs: `Src/flow.c:726-760` and label lookup callers.
  - Rust refs: `crates/spin-pangen/src/globals.rs`, `spin-flow` label resolution.

### Likely out of scope for this phase unless the CLI/API adds flags

- `separate` / `-S1` / `-S2` separate compilation.
  - C refs are widespread (`Src/main.c:1001`, many `separate` branches). The current pangen API has no flag surface.
- Runtime/generation options not used by default corpus generation, such as `-m` message loss and `-r` rendezvous optimization.
  - C refs: `Src/main.c:930`, `Src/main.c:737`, `Src/pangen2.c:2612`, `Src/pangen2.c:2622`.
  - Treat as out of scope for default `spin -a`; revisit with CLI parity.
- Verifier compile variants `-DSAFETY`, `-DBFS`, `-DBITSTATE`.
  - Add after default Stage J; do not block the default verdict gate.
- Guided-trail replay and `pan_s.*` / `pan_t.*` separate-compilation artifacts.
  - Out of current pangen corpus scope; revisit after verifier execution/trail support.

## Harness Strengthening

### A. Stage J compile-and-run verdict gate

- Catches: pan.m/pan.b undo bugs, bad state-vector layout, transition-table bugs that still byte-match superficially, C compilation errors, runtime verifier semantic drift.
- Effort: medium.
- Wiring: add `tools/oracle/diff_gen_compile.sh`; add ignored `crates/spin-pangen/tests/compile_verifier.rs`; run with `VERIFY_PAN=1 ./run-tests.sh`; later promote to default CI.

### B. Differential Promela generator fuzzer for `spin -a`

- Catches: valid but non-corpus combinations of declarations, control flow, channels, structs, LTL, priorities, and claims that produce wrong `pan.*`.
- Effort: medium to large.
- Wiring: extend `tools/oracle/genmodel.py` or create `genmodel_gen.py` with feature knobs. For each generated model:
  - run `Src/spin -a` in a temp dir;
  - run Rust pangen dump;
  - diff all seven artifacts;
  - on mismatch, save model and diffs under `/tmp/spinrs-gen-fuzz`.
  Add `tools/oracle/gen_fuzz.sh`, then `GEN_FUZZ_N=50 ./run-tests.sh` with default `0` or small smoke count.
- Important: start with the supported feature set, then add adversarial modes for each Stage K gap after it is closed.

### C. Metamorphic tests

- Catches: ordering and name-resolution regressions that a fixed corpus may not expose.
- Effort: small to medium.
- Ideas:
  - Rename variables/proctypes while preserving source order expectations; generated bytes should change only in predictable names/comments.
  - Reorder independent global declarations and compare against the C oracle for both versions.
  - Add whitespace/comments/preprocessor macros around LTL formulas and ensure C-compatible echoes and claims.
  - Duplicate a claim set with renamed claim names and check multi-claim ready-order behavior.
- Wiring: add focused Rust integration tests that generate tiny temporary models, invoke both oracle and pangen, and compare selected files or full outputs.

### D. Adversarial corpus additions targeting deferrals

- Catches: regressions in features the 78-model corpus barely or never covers.
- Effort: medium.
- Add models only after each feature has a faithful implementation and oracle golden:
  - global/local/nested struct arrays;
  - random `??` receive statement;
  - remote var in LTL;
  - `unless`;
  - struct-field channel send/recv and initialized chan fields;
  - proctype-to-proctype remote ref;
  - remote refs in `for`/`select` bounds;
  - embedded C, if the parser/generator supports it.
- Wiring: append to `tests/corpus/MANIFEST.txt`, capture goldens from frozen oracle, and raise floors in a separate commit.

### E. Multi-seed simulator differential gate

- Catches: scheduler/RNG paths not covered by `spin -n1 -u200`, especially after flow changes shared by simulator and pangen.
- Effort: small.
- Wiring: generalize `crates/spin-sim/tests/corpus_sim.rs` or add `tools/oracle/sim_multi_seed.sh` to run seeds such as `1,2,3,4,5,17,99` with `-u200`. Keep default `run-tests.sh` at seed 1; add `SIM_SEEDS=1,2,3,4,5 ./run-tests.sh` for a heavier lane.

### F. Oracle-version drift guard

- Catches: accidentally using a different Spin binary or regenerated goldens from a different oracle.
- Effort: small.
- Wiring:
  - Keep `tools/oracle/test_oracle_exists.sh`.
  - Add a pangen test or shell preflight that asserts `Src/spin -V` and `tools/oracle/spin-oracle -V` are `Spin Version 6.5.2 -- 18 September 2025`.
  - Store and check a hash of `Src/spin` or of key source files (`Src/pangen*.c`, `Src/structs.c`, `Src/spin.y`, `Src/tl_*.c`) if reproducible in this repo.
  - Run this preflight in `run-tests.sh` before corpus gates.

### G. Strengthen `diff_run.sh` gen mode

- Catches: CLI regressions currently hidden because `gen` only compares `pan.c`.
- Effort: small.
- Wiring:
  - Add `gen-all` mode that captures stdout/stderr as `gen.txt` and diffs `pan.c`, `pan.h`, `pan.t`, `pan.m`, `pan.b`, `pan.p`, and `gen.txt`.
  - Update `crates/spin-cli/tests/differential.rs` to call `run_diff_all("gen-all")` once `spin-cli -a` is wired.
  - Keep `gen-file:<name>` or `SPIN_GEN_FILE=pan.t` for focused debugging.

## Recommended Milestone Checklist

1. Implement and review struct-array support.
2. Close `ltl_gen`; run `./run-tests.sh`; raise floors in a separate signed-off commit.
3. Implement and review C-compatible inline-LTL malformed formula handling.
4. Close `patterns`; run `./run-tests.sh`; raise all pangen floors to `78/78` in a separate signed-off commit.
5. Add Stage J default compile/run verdict gate; run ignored gate over all 78.
6. Stage K sweep: close or explicitly classify every live no-corpus gap with synthetic oracle probes.
7. Add harness hardening in small independent commits, starting with `gen-all`, oracle drift guard, and the ignored verdict gate.
