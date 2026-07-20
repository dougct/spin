# Second adversarial review: Phase 8 plan

## Verdict

**needs rework** -- one corpus-blocking scope error remains (`notrace`/`EVENT_TRACE` is in corpus), plus a step-ordering issue around the merge pass.

## Re-verification of the applied fixes

- **D7 / Major-1: confirmed-correct.** `Src/pangen2.c:414-415` emits `#define MERGED	1` under only `if (merger)`. `grep -Rsl -- '#define MERGED\t1' tests/golden/*/pan.h | wc -l` returns `77`; `grep -RL -- '#define MERGED\t1' tests/golden/*/pan.h` returns only `tests/golden/pathfinder.pml/pan.h`. `tests/golden/ex_1a.pml/pan.m` jumps `STATE 1` to `STATE 5`; `tests/golden/ex_4.pml/pan.m` jumps `STATE 22` to `STATE 26`.
- **D7 merge-pass framing: confirmed-correct, with a sequencing caveat below.** `ana_src` builds the FSM and calls `FSM_MERGER` before generation (`Src/pangen5.c:713-737`); `FSM_MERGER` annotates existing element fields (`merge_in`, `merge_single`, `merge_start`) at `Src/pangen5.c:261-352`; `case_cache`/`put_el` consume those fields at `Src/pangen2.c:1689-1695`, `1731-1736`, `1788-1822`. That supports the revised "always-on, no-op-capable pass" model.
- **D7b / Major-2: confirmed-correct.** `Src/main.c:1189-1190` forces `merger = 0` when `has_provided && merger`. `grep -n "provided" Examples/*.pml` shows a real clause only in `Examples/pathfinder.pml:37`; `Examples/rtos1.pml:5` is comment text only. `pathfinder.pml` is also the only golden without `MERGED`.
- **Major-3 `putcode`: confirmed-correct.** `putcode` starts at `Src/dstep.c:205`; the closing brace is `Src/dstep.c:312`.
- **Corrected anchors: confirmed-correct.** `sched` is `Src/sched.c:622`; `putproc` is `Src/pangen2.c:967`; send/recv/poll are `Src/pangen2.c:2567`, `2671`, `3039`; `put_ptype` is `Src/pangen1.c:990`; `State` really spans outside the narrow `genheader` source range and the plan now anchors `hello/pan.h:340-377`; `sizeof(long)*8` is `Src/pangen1.c:1279`.

## New findings

### Critical

**CRITICAL-1 -- `eventmap`/`EVENT_TRACE` is incorrectly deferred even though the corpus contains a `notrace` model.**

Evidence: the plan says `eventmap`/`EVENT_TRACE` is deferred/out-of-corpus at `plans/spin-rust-migration-phase8.md:178-180`, `542-544`, and `580-581`. But `Examples/leader_trace.pml:15` starts a `notrace { ... }` block, `Src/spin.y:244-255` sets `eventmap` and creates an `E_TRACE`/`N_TRACE` ready process for `trace`/`notrace`, and `tests/golden/leader_trace.pml/pan.h:128-130` contains:

```c
#define EVENT_TRACE	0
#define endevent	_endstate0
#define NEGATED_TRACE	1
```

`grep -Rsl -- '#define EVENT_TRACE' tests/golden/*/pan.h` returns exactly `tests/golden/leader_trace.pml/pan.h`, so this is one corpus model, not future scope. The C generator also has live event-trace branches at `Src/pangen2.c:449-455`, `1004`, `1021-1026`, `2568-2572`, `2672-2675`, and `3291-3297`.

Concrete fix: remove eventmap/trace from D8/deferred scope. Add an explicit Phase 8 step for `trace`/`notrace` process kind support, `eventmapnr`, `EVENT_TRACE`/`NEGATED_TRACE`, event process `putproc` special cases, and send/recv/@ event-map branches. Add `leader_trace.pml` as the dedicated ratchet model.

### Major

**MAJOR-1 -- The step DAG still lists `ana_src`/merging after the transition walker, even though the walker consumes merge annotations.**

Evidence: Stage E runs through `8.E16` before Stage F starts at `plans/spin-rust-migration-phase8.md:395-404`, while the same plan says the pass must land "in or before Stage E" at `plans/spin-rust-migration-phase8.md:405-412`. The C dependency is real: `FSM_MERGER` writes `merge_in`, `merge_single`, and `merge_start` (`Src/pangen5.c:270`, `289`, `345-348`), and `case_cache`/`put_el` use those fields to suppress unreachable merge-chain states and emit merged bodies (`Src/pangen2.c:1689-1695`, `1734-1736`, `1788-1822`).

Concrete fix: split Stage F into an early `8.E0a`/`8.F0` "minimal ana_src + merge annotation side-table" before `8.E1`, then keep later `8.F1/F2` as refinements. The recommended order at `plans/spin-rust-migration-phase8.md:569-572` already implies this; make the numbered DAG match it.

### Minor

**MINOR-1 -- The multi-claim `gen.txt` ordering nuance remains under-specified.**

Evidence: the plan says LTL lines are declaration-order and only says to "mind ` ` vs `, `" separators for `multi_claims` (`plans/spin-rust-migration-phase8.md:271-276`, `323-327`). In `tests/golden/leader.pml/gen.txt:1-5`, the `ltl` lines are `p0,p1,p2,p3`, but the multi-claim list is `p3, p2, p1, p0`. The C explains both the reverse ready-list walk/default and the leading separator: `Src/sched.c:606-617` prints the first claim with a leading space and later claims with `, `, and defaults to the last printed `q`.

Concrete fix: state explicitly that `ltl` lines are declaration order, while the `multi_claims` claim list is ready-list order as C stores it (reverse for these generated claims), with a leading space before the first name.

**MINOR-2 -- The ignored spin-cli differential test would remain the weak old `gen` mode unless updated.**

Evidence: the plan adds `gen-all` to `diff_run.sh`/`diff_all.sh`, but `crates/spin-cli/tests/differential.rs:42-45` still runs `run_diff_all("gen")`. Existing `tools/oracle/diff_run.sh:28` proves `gen` compares only `pan.c` and discards stdout/stderr.

Concrete fix: update the ignored CLI differential to `gen-all` or add a separate ignored `differential_gen_all` test, so the shell gate used by developers checks all six pan files plus `gen.txt`.

### Nit

**NIT-1 -- Definition of Done uses a stale aggregate corpus-line spelling.**

Evidence: the planned corpus gate prints per-file lines such as `gen corpus pan.X: K/78 match` (`plans/spin-rust-migration-phase8.md:446-447`, `468`), and the `run-tests.sh` regex expects `gen corpus (pan\.[a-z]|gen\.txt): ...` (`plans/spin-rust-migration-phase8.md:485`). The DoD says `gen corpus: 78/78 match` at `plans/spin-rust-migration-phase8.md:590-591`.

Concrete fix: change the DoD to require all seven per-file lines at `78/78`, or define and print a real aggregate line.

## Fresh citation/template audit

- Re-audited template declarations with `rg -n "const char \\*[A-Za-z0-9_]+\\[\\]" Src/pangen{1..7}.h`; the table remains accurate. The extra `bfs_sname`/`bfs_lname` hits in `pangen7.h` are literal strings inside `pan_par`, not top-level template arrays.
- Fresh checked `gencodetable`: `Src/pangen2.c:635` calls `gencodetable(fd_tc)`, and its producer is `Src/spinlex.c:237`; the plan's `8.G1` citation is correct.
- Fresh checked `genaddproc`/`genother`/`genaddqueue` regions: `Src/pangen1.c:253-336`, `337-427`, and `1365-1604` match the plan's Stage G table.
- Fresh checked `genconditionals`: `Done_case` starts at `Src/pangen2.c:842`, `Docase` at `872`, `genconditionals` at `897`, so the plan's `842-964` producer range is acceptable.
- Fresh checked `c_wrapper` and `c_chandump`: `Src/pangen1.c:779` and `620` are correct anchors.

## Soundness and executability

- `corpus_gen.rs` ratchet is implementable against `crates/spin-sim/tests/corpus_sim.rs`: the manifest/preprocess/parse/canonical-path structure is directly reusable, with bytes instead of strings.
- `diff_run.sh gen-all` is implementable, but it is a refactor rather than a one-line mode addition because the current `gen` case has a single `ref`/`tmp/out` pair and discards stdout (`tools/oracle/diff_run.sh:28`). The plan now correctly calls out stdout/stderr capture and temp cleanup.
- `run-tests.sh` insertion is implementable: the "headline corpus gates" block exists at `run-tests.sh:53-59`, and the revised regex includes `gen.txt`.
- `spin-flow` side-table feasibility looks sound: `FlowGraph.els` and `ElId` are public (`crates/spin-flow/src/model.rs:13`, `162-169`), while `Element` has no `dead`/`use`/merge fields (`model.rs:87-103`), so a `spin-pangen` side-table keyed by `ElId` is the least invasive route.

## Leftover-inconsistency scan

Command: `rg -n "without F|without Stage F|no merge|no merging|trivial|gate merging|flag-gate|flag gate|simple models|provided|MERGED|gen corpus|pan\\.X|gen\\.txt|regex|grep" plans/spin-rust-migration-phase8.md`.

Results: the stale "no merging"/flag-gated framing from the prior report is gone. Remaining inconsistencies are the ones above: event trace is simultaneously present in the real corpus and marked deferred, Stage F is numbered after Stage E while text says it must land before/in E, and the DoD aggregate corpus line does not match the per-file gate output.

## What is now solid

- The D7/D7b/putcode corrections are real, not just wording.
- The template inventory still checks out.
- The always-on merge-pass model matches how `ana_src`, `FSM_MERGER`, and `case_cache` interact.
- The byte gates and verdict gate are structurally compatible with the existing harnesses after the noted `gen-all` refactor.
- The `spin-flow` side-table approach is feasible and preferable to mutating simulator-facing element state.
