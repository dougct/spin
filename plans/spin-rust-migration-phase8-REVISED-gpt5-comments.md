# Critical Plan Review: Phase 8 Revised Plan

Verdict: sound-with-fixes.

Finding count: Critical 0, Major 5, Minor 5.

I verified the core landed-state claims against git, corpus, and code. The revised plan is directionally sound, and the #1 corrected-record account is substantially right. The main issues are not in the DONE claims; they are in the revised next-step scoping and dependency graph, especially XU corpus reach and A3 validation.

Commands/evidence used:
- `git log --oneline 01431fe..HEAD`: matches the 11 commits listed in the plan.
- `cargo test -p spin-pangen --test corpus_gen -- --nocapture`: pan.c/h/t/m/b/p/gen = `0/0/30/27/28/78/77` over 78 models.
- `./run-tests.sh`: all checks passed; current fuzzer headline was `2494/2494 match, 6 skipped`.
- Source reads in `pant.rs`, `dstep.rs`, `putstmnt.rs`, `comment.rs`, `fsm.rs`, `globals.rs`, `facts.rs`, and `spin-flow/src/build.rs`.

## 1. ORDER

### Finding 1.1 - Major - E -> F should be priority, not a dependency

Claim/section: `Revised next-steps` says the dependency-ordered order is `Batch E (XU) -> Batch F (merger=0) -> Batch G -> T3` (`plans/spin-rust-migration-phase8-REVISED.md:204-210`).

Evidence: Batch F is pathfinder/provided-only: `rg "provided\s*\(" Examples -g '*.pml'` finds only `Examples/pathfinder.pml`; `Examples/rtos1.pml` is comment-only. The F work is gated on `facts.merger == false` / `MergeFacts.merger` (`facts.rs:21-25`, `facts.rs:120-121`, `fsm.rs:83-87`), while E work is XU channel state in `globals.rs` send/recv (`globals.rs:201-205`) and `putstmnt.rs` channel forward emission. The cluster sub-plan itself said E and F are separable.

Recommended change: Reword the order as priority order, not dependency order: "E is the recommended next lever; F is independent and may run in parallel or before E." Keep E first if the goal is broadest corpus reach, but do not serialize pathfinder on sort.

### Finding 1.2 - Major - G.1 does not genuinely have to wait for E

Claim/section: `Batch G -- simplicity sweep -- AFTER E settles the traversals` says E reshapes the very merge-chain traversals G.1 would dedup (`plans/...REVISED.md:329-343`).

Evidence: E will change merge facts by making XU-aware `has_global` feed FSM eligibility; it does not change the three consumer traversal algorithms. The duplicated traversal sites already share the same `next_el(g, eid, stopat)` rule: `case_cache` fold loop (`pant.rs:663-694`), `lastfirst` (`pant.rs:795-803`), and `nrhops` (`pant.rs:881-904`). Refactoring those into one iterator is byte-neutral against the current corpus and remains byte-neutral after XU if done correctly.

Recommended change: Mark G.1 as independent pure refactor that can happen before, after, or parallel with E. The safe gate is corpus byte-identity, not E completion. Keep only G.2/T1.3 as naturally later because it needs multi-d_step activation or explicit latent tests.

### Finding 1.3 - Minor - Bundling G.1 and G.2 increases risk without sharing much surface

Claim/section: G.2 says bno and multi-d_step label scope should be bundled with G.1 because they have the "same scope-lift surface" (`plans/...REVISED.md:344-351`).

Evidence: G.1 is a merge-chain walker refactor in `pant.rs` around `next_el`, `nrhops`, and `lastfirst`. G.2 is d_step state ownership: `Dstep::new` currently resets `bno` to zero (`dstep.rs:37-49`), and `Mopup` retains/clears `tojump` state per `Dstep` (`dstep.rs:312-319`). The only shared file is possibly `pant.rs::Walk` construction (`pant.rs:371-410`), but the behavioral surfaces are different.

Recommended change: Split G.1 and G.2 into separate commits and gates. Do G.1 as pure byte-identical refactor. Do G.2 as latent d_step bookkeeping with a focused model/unit test.

## 2. DONE CLAIMS

### Finding 2.1 - Minor - The exact fuzzer count is overstated as stable

Claim/section: STATUS says `./run-tests.sh` passed with LTL fuzz `2495/2495`, 5 skipped (`plans/...REVISED.md:42-44`).

Evidence: Re-running `./run-tests.sh` passed, but the current output was `2494/2494 match, 6 skipped`. That does not invalidate the all-green claim, but it means the exact fuzz count is not a stable plan fact.

Recommended change: Replace the exact fuzzer count with "LTL fuzzer passed; skipped count may vary by timeout/blowup" unless the harness is made deterministic.

### Verified correct - no finding - #1 corrected-record account

Claim/section: #1 was two consumer bugs, not an `fsm.rs` merge-facts bug (`plans/...REVISED.md:71-100`).

Evidence: `fsm.rs` has `life_init_control_flow_merge_facts_match_golden` documenting the merge facts as byte-correct (`fsm.rs:920-970`). `pant.rs::case_cache` now emits the real transition for nominally-unreachable `Nop|Goto` instead of the stub (`pant.rs:597-610`), matching the C `pangen2.c:1700-1705` path. `pant.rs::next_el` now follows goto targets through `huntele` toward `stopat` (`pant.rs:857-877`), and the three consumers call it (`pant.rs:665`, `795`, `892`). The corpus confirms pan.t/m/b floors at 30/27/28.

Recommended change: Keep this correction. It is accurate and should remain prominent because it prevents future edits from reopening `fsm.rs` unnecessarily.

### Verified correct - no finding - #5 and Batch D DONE claims

Claim/section: session-2 remediation items are applied and Batch D made life byte-exact (`plans/...REVISED.md:102-134`).

Evidence: `putstmnt.rs::logval_name` uses `comment::put_varref` with `WithProcname` (`putstmnt.rs:793-802`), `WithProcname::put` checks `predef_kind` first (`putstmnt.rs:822-839`), and `put_field` suppresses procname prefix while simplifying fields (`putstmnt.rs:860-869`). `comment.rs::put_varref_pos` threads field position (`comment.rs:146-164`). `dstep.rs` contains `putcode`/`put_code`, with `collect_guards` and full `Mopup` still intentionally latent (`dstep.rs:80-156`, `156-309`, `312-326`). Corpus confirms life contributed the raised floors.

Recommended change: Keep the DONE status, but keep the latent d_step caveats attached.

## 3. SCOPE

### Finding 3.1 - Major - XU corpus reach is undercounted

Claim/section: Batch E says XU corpus reach is `sort, leader_trace, leader0, cambridge, snoopy, dtp` (6 models), using `grep ... Examples/*.pml` (`plans/...REVISED.md:250-257`, also DoD at `454-456` and target facts at `501`).

Evidence: The corpus manifest includes nested `Examples/LTL/*.pml` models. Scanning the actual manifest for `^\s*(xr|xs)\b` yields 9 corpus models:
- `Examples/cambridge.pml`
- `Examples/dtp.pml`
- `Examples/leader0.pml`
- `Examples/leader_trace.pml`
- `Examples/LTL/leader.pml`
- `Examples/LTL/leader_pre.pml`
- `Examples/LTL/pftp.pml`
- `Examples/snoopy.pml`
- `Examples/sort.pml`

Goldens exist for `leader.pml`, `leader_pre.pml`, and `pftp.pml`. The plan's `Examples/*.pml` grep misses subdirectories.

Recommended change: Update Batch E and DoD to list all 9 manifest XU models, or explicitly state that the first E gate is top-level Examples only and add a second gate for nested LTL XU models. The `xu==0 no-op` guard should mean "all 69 non-XU manifest models," not "all non-XU among the six top-level examples."

### Finding 3.2 - Major - A3 validation on sort/life is overstated

Claim/section: A3 says both directions, "escaping goto -> g=1; internal break -> g=0", can only be confirmed by life/sort goldens, and Batch E says sort has "atomics-with-gotos" (`plans/...REVISED.md:136-150`, `298-300`, `459-460`).

Evidence: `rg "\bgoto\b|break" Examples/sort.pml Examples/life.pml` finds breaks but no source-level `goto` in either model. Sort's atomic contains a `do ... break ... od` inside `init` (`Examples/sort.pml:64-74`), so it can validate the internal-break/non-escaping side after XU. It cannot validate an escaping goto-out-of-atomic. Life likewise has breaks but no source `goto`.

Recommended change: Split A3 into:
- A3a: structural set-membership no-op for internal breaks, validated on life/sort goldens.
- A3b: escaping goto-out-of-atomic, validated by a new corpus model or kept as latent with a focused unit test.

Also remove "sort's atomics-with-gotos" unless a generated-goto meaning is intended and explicitly defined. As written, it is false.

### Finding 3.3 - Major - `facts.rs scan_seq_chans` asymmetry is mis-scoped under G

Claim/section: The dependency graph puts `facts.rs scan_seq_chans Unless/For asymmetry fix` under Batch G (`plans/...REVISED.md:234-238`, `341-343`).

Evidence: This is not a merge-chain simplicity issue. It is channel-fact collection, directly adjacent to E.1's proposed typed `ChannelFacts`. `scan_seq_chans` handles `Unless` and `For` at sequence level (`facts.rs:154-160`), but `scan_seq_chans_stmt` omits `Unless` and `For` (`facts.rs:172-179`). E.1 is already changing channel facts (`mpars`, `u_async`, `u_sync`, `has_xu`) and `PutCtx` construction (`putstmnt.rs:248-253` currently has `with_chans`).

Recommended change: Move this fix into E.1 or immediately before E.1, as part of making channel facts typed and trustworthy. Gate it as byte-identical if no corpus model activates it.

### Verified correct - no finding - merger=0 model count

Claim/section: Batch F says pathfinder is the only genuine `provided` model and rtos1 is comment-only (`plans/...REVISED.md:302-307`).

Evidence: `rg "provided\s*\(" Examples -g '*.pml'` finds only `Examples/pathfinder.pml:37`. `Examples/rtos1.pml` contains the word in a comment only. `facts.rs` computes `has_provided` from AST proctype provided clauses, not comments (`facts.rs:80-81`), and `merger = !has_provided` (`facts.rs:120-121`).

Recommended change: Keep this claim.

## 4. BATCH DEPENDENCY GRAPH

### Finding 4.1 - Major - The graph conflates activation dependencies with validation dependencies

Claim/section: The graph says A3 is "validated on sort" and E "unlocks" the XU paths (`plans/...REVISED.md:221-228`).

Evidence: E is required before sort's current dominant diffs are meaningful, because `globals.rs` hard-codes send/recv global to true for `xu == 0` assumptions (`globals.rs:201-205`). That is an activation dependency for sort's XU diffs. It is not a full validation dependency for A3's escaping-goto behavior, because sort lacks source gotos. Similarly, G.1's pure merge-walker dedup has a validation dependency on corpus byte-identity, not an activation dependency on E.

Recommended change: Draw the graph with three edge types or annotate them inline:
- "must precede for behavior" (E.1 -> E.2 -> E.3)
- "must precede for this model to become a useful golden" (E -> sort/A3a)
- "can run independently, corpus proves no-op" (F, G.1, channel-facts asymmetry if latent)

### Finding 4.2 - Minor - T3 "never on contrived unit tests alone" conflicts with the plan's own latent-bug policy

Claim/section: T3 says all latent items should be done "with the activating golden, never on contrived unit tests alone" (`plans/...REVISED.md:358-361`).

Evidence: The plan's top-level pass criterion explicitly says every functional step gets "a focused unit test where the bug is latent" (`plans/...REVISED.md:20-22`). Several accepted D-review items have no current corpus activator: IF/DO-headed d_step (`dstep.rs:110-118`, `collect_guards` stub at `323-326`), multi-d_step `bno` (`dstep.rs:37-49`), `Mopup`/OkBreak (`dstep.rs:312-319`). For A3 escaping goto, there is no life/sort golden activator at all.

Recommended change: Replace "never on contrived unit tests alone" with "do not raise floors or claim corpus validation from unit tests alone." Unit tests are still appropriate to pin latent behavior until a real corpus model is added.

## 5. SIMPLICITY / ELEGANCE

### Finding 5.1 - Minor - The typed `ChannelFacts` direction is right, but keep it a plain facts object

Claim/section: E.1 proposes a typed `ChannelFacts { mpars, u_async, u_sync, has_xu, ... }` required at `PutCtx` construction (`plans/...REVISED.md:259-265`).

Evidence: Current `PutCtx` has scalar channel fields plus a `with_chans` builder (`putstmnt.rs:200-253`), and `pant.rs` threads facts through `with_chans` (`pant.rs:75-79`). E.1 also wants per-channel XU flags keyed by symbol id. That is the right scope, but it can easily become over-abstracted if it starts owning symbol lookup or AST traversal.

Recommended change: Keep `ChannelFacts` as an immutable, precomputed pangen facts value. Do not push XU lookup logic into `putstmnt` beyond a small query API. That preserves C-oracle traceability and keeps `spin-sym` stable as planned.

### Finding 5.2 - Minor - F.1 should explicitly preserve context-specific `blurb` placement

Claim/section: F.1 notes `blurb` newline/tab placement differs by settr context (`plans/...REVISED.md:309-321`).

Evidence: `pant.rs` has several settr paths: ordinary `put_el` tail, `case_cache`, `put_seq`/`put_sub`/d_step wrapper paths. The plan correctly calls this medium risk, but the implementation instruction "emit blurb + tr_2_src when !merge.merger" is too broad if read as one helper that appends the same bytes everywhere.

Recommended change: Add an explicit F.1 guardrail: first port the `#else #define tr_2_src` pan.t prelude, then add context-specific settr-tail helpers only where the C sites emit them. Do not centralize placement until all pathfinder pan.t diffs are understood.

### Verified correct - no finding - keep C-shaped names

Claim/section: G.3 says not to rename `putcode`/`put_code` away from C names (`plans/...REVISED.md:352-356`).

Evidence: `dstep.rs` deliberately mirrors C's `putcode`/`putCode` split (`dstep.rs:1-12`, `80-156`, `156-309`). This is valuable for oracle traceability.

Recommended change: Keep the C-shaped names. Named constants for output markers are optional and low value.

## 6. GUARDRAILS

### Finding 6.1 - Major - The recommended corpus `grep` command is a false-negative pipeline

Claim/section: Guardrails recommend `cargo test -p spin-pangen --test corpus_gen -- --nocapture | grep "gen corpus"` (`plans/...REVISED.md:438-444`).

Evidence: `corpus_gen.rs` prints its headline lines with `eprintln!` (`corpus_gen.rs:93-96`), so the lines go to stderr. Running the exact command displayed the lines on the terminal but the pipeline exited 1 because `grep` received no stdout.

Recommended change: Change the command to:

```sh
cargo test -p spin-pangen --test corpus_gen -- --nocapture 2>&1 | grep "gen corpus"
```

or remove `grep` and rely on the test output. This matters if future scripts use the plan command literally.

### Finding 6.2 - Minor - The XU no-op guard needs an explicit manifest-based model set

Claim/section: Guardrails say `xu==0` must be strict no-op for every non-XU model (`plans/...REVISED.md:430-432`).

Evidence: Good guardrail, but because the plan undercounts XU models, "non-XU" can be miscomputed. The correct XU set from `tests/corpus/MANIFEST.txt` is 9 models, not 6.

Recommended change: Add a small manifest-based helper command to compute XU and non-XU sets. Do not use `Examples/*.pml`.

### Finding 6.3 - Minor - Guardrails should require per-artifact diffs before floor raises

Claim/section: The plan says floors rise separately and per-model gates should be used (`plans/...REVISED.md:415-416`, `449-462`).

Evidence: The ratchet only asserts aggregate floors (`corpus_gen.rs:12-20`, `103-112`). A change can raise the same count while swapping which models match unless the developer checks named model diffs.

Recommended change: For each floor raise, require the commit message or plan checklist to name the exact model/artifact that flipped, and require a local first-diff check for that model before raising. The revised plan mostly does this narratively; make it an explicit guardrail.

## Top 3 Things To Fix

1. Correct Batch E XU corpus reach from 6 to 9 manifest models, including `Examples/LTL/leader.pml`, `Examples/LTL/leader_pre.pml`, and `Examples/LTL/pftp.pml`.
2. Split A3 validation: life/sort can validate internal-break/non-escape behavior, but not escaping goto-out-of-atomic. Add a corpus activator or keep that side latent with unit tests.
3. Rework the dependency graph: E is the top priority, but F and G.1 are independent; move `facts.rs scan_seq_chans` channel-fact cleanup into E.1 instead of Batch G.
