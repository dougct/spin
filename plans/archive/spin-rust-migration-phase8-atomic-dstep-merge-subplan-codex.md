# Phase 8 Sub-Plan — atomic / d_step / merge-analysis cluster

Focused TDD sub-plan for the `spin-pangen` **atomic / `d_step` / merge-analysis**
cluster. This plan is intentionally narrow: it does not cover the full channel,
never-claim, pan.h, or pan.c tail work except where those features block the
named target models.

Primary references: `plans/spin-rust-migration-phase8.md` sections 0, 3, STATUS,
and steps 8.E8/8.E10/8.E11/8.E12/8.E14/8.E16/8.F1/8.F2; the Stage-E
channels/atomics review and remediation plan; C oracle files `Src/dstep.c`,
`Src/pangen2.c`, and `Src/pangen5.c`.

Every functional step below follows the Phase 8 cadence:

**failing test -> red -> implement -> green -> commit**.

The pass criterion is the byte-exact `corpus_gen` golden diff for the named
target model, plus a focused unit test where the bug is latent. Never lower any
`FLOOR_*`; raise floors only in a separate commit after the generator logic is
green.

---

## 0. Scope / STATUS

Baseline checked in this repo on 2026-06-25:

- `crates/spin-pangen/tests/corpus_gen.rs` floors are `pan.t/m/b = 28/26/27`,
  `pan.p = 78`, `gen.txt = 77`.
- Committed atomic support is real: `put_sub` handles ATOMIC + NON_ATOMIC,
  `Tt0`/`Tt1` threading, simplified `typ_seq`/`scan_seq`, and
  `mark_seq` via `PutCtx::set_all_global`.
- FSM merger is committed for leaf-linear and multi-edge branch models.
- Review **A1** multi-field recv undo is already committed at `58bd571`.
- Review **A2** branch head/option `g` inside marked atomics is already
  committed at `839fd15`; do not re-plan it as unfinished. Keep its unit tests
  and the "uniform AllGlobal mark" assumption as guardrails.
- Review **A3** `scan_seq` goto-out-of-atomic remains unfinished in committed
  code.
- WIP in `/tmp/cluster_wip.patch` + `/tmp/cluster_dstep.rs` adds `d_step`
  GenCode mode, `put_dstep`, `mod dstep`, and the `spin-flow` do-break target
  `has_lab` fix. Treat those as in-progress, not finished.

This cluster is several distinct divergences, not one bug:

1. **life.pml / `d_step`**: the WIP `putcode` entry and simple leaves are close,
   but nested `putCode` branch recursion ordering diverges from C. The hard
   diff is in `tests/golden/life.pml/pan.m` around the `D_STEP39` case:
   option labels are emitted late, `bno` increments in the wrong structural
   order, and option-end fall-through `goto ... /* ';' */` appears where C has
   a plain option-end label/Uerror shape.
2. **life.pml / init + print_board merge chains**: C keeps some control-flow
   targets in merge chains, e.g. `goto :b4` has
   `/* m: 15 -> 0,18 */`, and the print-board chain folds
   `x = (x+1)(46, 42, 46)`. The WIP still emits `settr(0,0,0,0,0,...)` for
   some targets and `/* stop at bad hop 41, 46 */` where C continues.
3. **life.pml / `logval` comments**: array-index labels inside `logval(...)`
   must render local names with the C `withprocname` mode (`cell:x`,
   `cell:y`, `:init::x`). Current Rust handles the top-level lvalue context
   better than index expressions.
4. **sort.pml / init atomic has_lab**: the WIP `spin-flow` break-target
   `has_lab` fix makes sort's `:init:` atomic merge facts match C. This is a
   prerequisite, but not the main remaining sort diff.
5. **sort.pml / XU channels**: sort uses `xr`/`xs`; exclusive channel facts are
   not modelled. C's `has_global` treats `xr` recv and `xs` send as local for
   POR (`(xu&(XR|XX))==XR`, `(xu&(XS|XX))==XS`), and pan.m emits
   `q_R_check`/`q_S_check` guards. This is separable and could be its own
   mini-plan.
6. **pathfinder.pml / `merger=0`**: the sole `has_provided` model suppresses
   merging. The committed facts detect this, but pan.t still needs the
   non-merged source-annotation path (`#else #define tr_2_src`, `blurb`,
   `tr_map`, provided tail).
7. **A3 latent correctness**: `scan_seq` must mark an atomic global when a
   `goto` exits the atomic body. This is not just a life/sort/pathfinder diff;
   it protects the correctness of the simplified `AllGlobal` stand-in.

Verification I performed before writing:

- Re-read C anchors: `dstep.c:205-424`, `pangen2.c:1187-1283`,
  `1680-1873`, `1994-2089`, `2120-2231`, `2267-2360`, `2508-2565`,
  `2671-3010`, `3360-3475`; `pangen5.c:122-178`, `261-362`, `810-884`.
- Applied the WIP in `/tmp` only, generated life/sort/pathfinder, and diffed
  against goldens. I normalized the takeaway mentally for temp-path noise.
- Confirmed sort's WIP `:init:` atomic pan.t shape matches the golden once the
  break-target `has_lab` fix is applied; the prominent remaining sort diffs are
  XU-driven.

---

## 1. Dependency Order

```text
A3 scan_seq goto-out
  -> protects marked atomic g/I_GLOB behavior (A2 already landed)

life merge facts through goto/./break
  -> life init/print_board pan.t + pan.m shape
  -> prerequisite for life whole-file ratchet

logval withprocname in index expressions
  -> independent, but required for life pan.m byte-exactness

d_step putCode ordering
  -> depends on life merge + logval for whole-file life pass

sort has_lab fix
  -> already WIP prerequisite for sort init atomic

sort XU channel facts + q_R/q_S emission
  -> sort pan.t/m/b

pathfinder merger=0 source annotations/provided tail
  -> pathfinder pan.t/m, independent
```

Parallelizable batches: A3, logval, XU, and pathfinder can be developed in
parallel. The life ratchet is serial: merge-chain facts + logval must land
before the final `d_step` floor raise.

---

## 2. Step Sequence

### Batch A — Atomic I_GLOB Correctness

#### A.1 — `scan_seq` marks goto-out-of-atomic

- **Sub-issue:** review A3.
- **C oracle:** `Src/pangen2.c:2198-2231`, especially the `GOTO` clause at
  `2207-2224`, `target(f)`, and `seq_has_el(s, g)`.
- **Rust change:** `crates/spin-pangen/src/pant.rs`, `Walk::scan_seq`.
  Add the C rule: for `ElNode::Goto { target: Some(t), .. }`, resolve the
  effective target with the same `huntele`/target semantics used by `put_el`;
  if it is not contained in the sequence being scanned, return true. Preserve
  the C d_step exclusion (`!(f->status & D_ATOM)`) when `DStep` is wired.
- **Failing test:** synthetic unit test: an `atomic` body with no global refs
  but a `goto` to a label outside the body. Assert `scan_seq` returns true and
  `put_sub` emits `g=1` on the atomic head/inner branch edges.
- **Smallest target model:** latent, unit-test only.
- **Expected corpus delta:** latent, no floor change.
- **Risks:** target containment must include child branch sequences like
  `seq_has_el`, or the fix can over/under-mark atomics. Do not emit C's debug
  `/* mark-down ... */` comment unless a golden actually requires it.

### Batch B — Life Atomic-Merge Chain Facts

#### B.1 — Keep goto/`.`/break targets in merge chains when C does

- **Sub-issue:** life init atomic and print_board merge-chain divergence.
- **C oracle:** `Src/pangen5.c:122-178` (`eligible`, `canfill_in`),
  `209-362` (`build_step`, `FSM_MERGER`), `810-884` (`ana_seq`);
  consumer in `Src/pangen2.c:1689-1708` and `1788-1823` (`case_cache`).
- **Rust change:** `crates/spin-pangen/src/fsm.rs` (`MergeFacts`,
  `fsm_merger`, `build_step`, FSM edge construction) and, only if needed,
  `crates/spin-pangen/src/pant.rs` merge-chain consumer. The failing symptom is
  bad `merge`/`merge_single`/`merge_start`/`merge_in`, not formatting.
- **Failing test:** add a targeted merge-facts test for the `life` `:init:`
  proctype that asserts the expected facts implied by golden annotations:
  `goto :b4` emits a real settr with `/* m: 15 -> 0,18 */`; print_board
  `printf("|\\n")` continues through `x = (x+1)` instead of stopping at
  `bad hop 41, 46`.
- **Smallest target model:** `life.pml`; no smaller corpus model exposed this
  exact control-flow chain in my spot check.
- **Expected corpus delta:** likely no immediate floor change because life still
  needs `d_step` and logval. It should remove the specific life pan.t and init
  pan.m diffs without regressing current `28/26/27`.
- **Risks:** very high. This touches the merger used by all currently passing
  pan.m/pan.b models. Gate on full `cargo test -p spin-pangen`, then inspect
  first diffs for all current passing models if any floor count moves down.

#### B.2 — Land the WIP `has_lab` break-target fix with sim safety

- **Sub-issue:** sort init atomic over-merge prevention.
- **C oracle:** `Src/pangen5.c:139` (`has_lab(el, 0)` veto in `eligible`).
- **Rust change:** WIP patch in `crates/spin-flow/src/build.rs`: generated
  do-break target `ElNode::Break` must carry `has_lab = true` because it owns
  the generated `:bN` label.
- **Failing test:** merge-facts unit test from sort's init atomic, asserting C's
  merge facts around `proc == N -> break` and the generated break target.
- **Smallest target model:** `sort.pml`.
- **Expected corpus delta:** no floor change by itself; sort still needs XU.
- **Risks:** `spin-flow` is shared with the simulator. Run `cargo test -p
  spin-sim` in addition to pangen tests. The intended change is codegen-only,
  but verify.

### Batch C — `logval` Withprocname

#### C.1 — Render index-expression locals with procname in `logval(...)`

- **Sub-issue:** life logval labels use `x`/`y` where C uses `cell:x`/`cell:y`
  and `:init::x`.
- **C oracle:** ASGN logval path `Src/pangen2.c:3178-3182`; recv logval path
  `2972-2977`; `putname` with `withprocname` at `3388-3409`, arrays at
  `3425-3450`.
- **Rust change:** `crates/spin-pangen/src/putstmnt.rs::logval_name` and
  `crates/spin-pangen/src/comment.rs`. Thread an explicit "with proc name"
  rendering mode through the comment/index expression renderer used by logval
  labels, without changing normal settr/comment text.
- **Failing test:** unit test for a local array-index expression shaped like
  `board[(which*MAX*MAX)+(x*MAX)+y]` in proc `cell`, expecting
  `board[((((which*5)*5)+(cell:x*5))+cell:y)]`. Include a scalar local
  `:init::x` case.
- **Smallest target model:** `life.pml`.
- **Expected corpus delta:** no immediate floor change; required for life
  pan.m after B/D.
- **Risks:** medium. `comment()` text in pan.t and `// STATE` must not gain
  proc prefixes. Only the `logval` label path should use this mode.

### Batch D — `d_step` / life

#### D.1 — Wire the WIP `d_step` entry and keep the already-correct pieces

- **Sub-issue:** WIP integration, not final byte-exactness.
- **C oracle:** `Src/pangen2.c:1207-1252` (`put_sub` D_STEP branch) and
  `Src/dstep.c:205-312` (`putcode` entry/preamble).
- **Rust change:** apply the WIP `mod dstep`, `SeqKind::DStep` dispatch,
  `put_dstep`, GenCode hooks in `putstmnt.rs`, and `/tmp/cluster_dstep.rs`.
  Keep the WIP pieces that already match: `'c'` guard preamble,
  `reached[...]`, `TstOnly`, `sv_save`, GenCode assignment backup suppression,
  simple `goto`, and pan.b `sv_restor()`.
- **Failing test:** `life.pml` no longer bails on `DStep`; pan.t contains
  `/*->*/ trans[0][40] = settr(39,32,41,...)` with `g=1`.
- **Smallest target model:** `life.pml` (only d_step corpus model).
- **Expected corpus delta:** none yet; WIP is known to keep life non-exact.
- **Risks:** medium. Keep this as an integration commit; do not raise floors.

#### D.2 — Match `putCode` nested branch recursion and option ordering

- **Sub-issue:** life `D_STEP39` body byte divergence.
- **C oracle:** `Src/dstep.c:315-424` exactly:
  `DONE2` skip at `321-324`, label source at `333-335`, leaf cases
  `337-397`, branch option recursion `399-407`, option labels `408`, trailing
  Uerror `409-414`, terminal next goto `416-422`.
- **Rust change:** `crates/spin-pangen/src/dstep.rs::put_code`.
  Reproduce C's linear `for (e = f; e; e = e->nxt)` walk. For branch nodes,
  emit each option's `S_NNN_K:` label at the same point C does, then emit the
  branch's blocking-selection Uerror before continuing to `e->nxt`. Fix the
  `LastGoto`/DONE2 interaction so an option-end `goto` is emitted only where C
  emits it; do not add spurious `/* ';' */` fall-through after Uerror.
- **Failing test:** focused golden-fragment diff for `life.pml` pan.m case 26
  from `case 26: // STATE 40 ... [D_STEP39]` through the `_m = ...; goto P999`
  tail.
- **Smallest target model:** `life.pml`.
- **Expected corpus delta:** after B.1 + C.1, life should add
  `+1 pan.t`, `+1 pan.m`, `+1 pan.b` (`28/26/27 -> 29/27/28`), with the floor
  raise in a separate commit.
- **Risks:** high. Label order, `bno`, `NextLab`, and `LastGoto` are all
  byte-visible. The only corpus d_step model is life, so keep the fragment test.

#### D.3 — Document or port `Mopup` / `OkBreak` latent paths

- **Sub-issue:** WIP `Mopup` is stubbed; life may not exercise the hard cases.
- **C oracle:** `Src/dstep.c:51-90` (`Mopup`), `Src/pangen2.c:1215-1219`
  (`OkBreak` when d_step's last element is `BREAK`).
- **Rust change:** if D.2 still shows tail diffs, port the needed piece. If life
  is byte-exact without it, add a unit test/comment documenting that escaping
  gotos and trailing-break d_steps are latent and not corpus-exercised.
- **Smallest target model:** latent; life for verification.
- **Expected corpus delta:** none beyond D.2.
- **Risks:** low for current corpus, but dangerous to leave undocumented.

### Batch E — XU Channels / sort

This is a separable feature. It could be split into a dedicated mini-plan for
master steps 8.E11/8.E12, but sort depends on it.

#### E.1 — Model `xr`/`xs` facts

- **Sub-issue:** sort exclusive channel declarations are parsed but not used.
- **C oracle:** `Src/spin.y:367,422-423` (`XU`), `Src/spin.h` `XR`/`XS`/`XX`,
  `Src/pangen2.c:55` `has_xu`.
- **Rust change:** `crates/spin-pangen/src/facts.rs`, `globals.rs`, and either
  `spin-sym` symbols or a pangen side-table keyed by channel symbol. Walk
  `Stmt::Xu { is_send, chans }`; set per-channel flags and model-level
  `has_xu`.
- **Failing test:** tiny model with `chan q=[1] of { byte }; proctype P(chan c)
  { xr c; xs q }`; assert flags and `has_xu`.
- **Smallest target model:** `sort.pml`.
- **Expected corpus delta:** none by itself.
- **Risks:** low. Prefer a pangen side-table if changing `spin-sym` would widen
  blast radius.

#### E.2 — Apply XU to `has_global` and merge eligibility

- **Sub-issue:** sort pan.t `g` flags are 1 where C has 0, and merge chains
  differ as a consequence.
- **C oracle:** `Src/pangen2.c:2288-2295`: send is global unless
  `(xu&(XS|XX)) == XS`; recv is global unless `(xu&(XR|XX)) == XR`.
- **Rust change:** `crates/spin-pangen/src/globals.rs` send/recv
  `has_global` logic, and callers in `crates/spin-pangen/src/fsm.rs` via the
  same metadata. The no-XU path must preserve today's behavior.
- **Failing test:** sort pan.t fragment: `inp?biggest`, `inp?myval`,
  `inp?nextval`, `out!seed`, `out!nextval`, `out!myval` should have `g=0` and
  C's merge annotations.
- **Smallest target model:** `sort.pml`.
- **Expected corpus delta:** contributes to sort; may unlock additional XU
  corpus models. Record exact delta from `corpus_gen`, do not guess beyond
  "sort should improve".
- **Risks:** medium-high. `has_global` feeds both settr `g` and FSM merger.
  Non-XU corpus models must be byte-identical.

#### E.3 — Emit XU forward checks (`q_R_check` / `q_S_check`)

- **Sub-issue:** sort pan.m is missing `#if !defined(XUSAFE) &&
  !defined(NOREDUCE)` blocks around recv/send.
- **C oracle:** channel status ops `Src/pangen2.c:2508-2565`; send XU block
  `2597-2607`; recv XU block `2751-2796`; generated runtime helpers in
  `Src/pangen3.h` around `q_R_check`/`q_S_check`.
- **Rust change:** `crates/spin-pangen/src/putstmnt.rs` send/recv renderers and
  pan.h/pan.c feature/template wiring if `has_xu` is not already emitted in the
  current prefix.
- **Failing test:** sort pan.m fragment for `right`/`middle` recv and `left`/
  `middle` send, including whitespace and blank lines.
- **Smallest target model:** `sort.pml`.
- **Expected corpus delta:** once E.1-E.3 and B.2 land, sort should add at
  least `+1 pan.t`, `+1 pan.m`, `+1 pan.b`. More XU models may move; use the
  printed corpus counts as the final number.
- **Risks:** medium. The XU block is gated by `!TestOnly`/`!terse`; avoid
  leaking it into test-only guard collection or comment rendering.

### Batch F — `merger=0` / pathfinder

#### F.1 — Emit non-merged source annotations and `tr_2_src` path

- **Sub-issue:** pathfinder's `has_provided` forces `merger=0`; pan.t needs the
  non-merged instrumentation shape.
- **C oracle:** `Src/main.c:1188-1190`; `Src/pangen2.c:19-22` (`blurb`,
  `tr_map`), `522-533` and `563` (`tr_2_src` function vs define),
  `1689-1691` (`merger && e->merge_in==0` skip disabled when merger is off).
- **Rust change:** `crates/spin-pangen/src/pant.rs` settr tail formatting:
  add `blurb` after settrs and `tr_2_src(casenr, file, line)` after
  non-generic cases when `!merge.merger`. Ensure the `#else #define
  tr_2_src(m,f,l)` branch appears in pan.t. Ensure no element is suppressed by
  the merge-unreachable path when `merger=false`.
- **Failing test:** pathfinder pan.t golden-prefix/whole-file diff through the
  two proctypes, checking the `#else` block, `/* file:line */` comments, and
  `tr_2_src(...)` lines.
- **Smallest target model:** `pathfinder.pml` (sole `provided` corpus model).
- **Expected corpus delta:** likely `+1 pan.t`; pan.m may still have unrelated
  global-name/provided-tail diffs, so verify before raising pan.m. Whole pan.h/c
  are outside this sub-plan.
- **Risks:** medium. Newline placement around `blurb` is byte-exact and differs
  between `put_el`, `put_seq`, and `put_sub`.

#### F.2 — Emit the `provided(...)` tail where needed

- **Sub-issue:** pathfinder pan.t golden includes the `provided` helper at the
  tail.
- **C oracle:** `Src/pangen2.c` provided-tail emission in the pan.t tail path
  and `has_provided` generated checks.
- **Rust change:** pan.t tail emitter in `crates/spin-pangen/src/pant.rs` or
  adjacent module. Generate the switch over proctypes with provided clauses.
- **Failing test:** pathfinder pan.t tail fragment:
  `int provided(int II, unsigned char ot, int tt, Trans *t)`.
- **Smallest target model:** `pathfinder.pml`.
- **Expected corpus delta:** combine with F.1; if F.1 alone does not flip
  pathfinder pan.t, F.2 should.
- **Risks:** medium-low, but it is pathfinder-only; keep it separate from
  general merge formatting.

---

## 3. Verification Commands

Run for every pangen logic step:

```sh
cargo test -p spin-pangen
cargo test -p spin-pangen --test corpus_gen -- --nocapture
```

For any `crates/spin-flow/` change, including B.2:

```sh
cargo test -p spin-flow
cargo test -p spin-sim
```

Useful focused checks while iterating:

```sh
cargo test -p spin-pangen --test corpus_gen -- --nocapture 2>&1 \
  | grep -E "gen corpus (pan\.[tmb]|gen\.txt):"
```

Do not modify `tests/golden/` for this cluster. Do not normalize paths in
committed generator output; the oracle goldens intentionally embed the canonical
repo path.

---

## 4. Expected Floor Movement

Current baseline: `pan.t/m/b = 28/26/27`.

- A.1: latent only; no floor change.
- B.1 + C.1 + D.1-D.2: life should become byte-exact on pan.t/m/b.
  Expected movement after a separate floor commit: `+1/+1/+1`.
- B.2 + E.1-E.3: sort should become byte-exact on pan.t/m/b, and other XU
  models may also move. Expected minimum movement once verified:
  `+1/+1/+1`; record actual counts from `corpus_gen`.
- F.1-F.2: pathfinder should move pan.t, and possibly pan.m if no unrelated
  pathfinder pan.m diffs remain. Expected movement: `+1 pan.t`; pan.m is
  "verify before raising".

If the observed delta differs, trust the golden diff over this estimate and
update the STATUS notes with the real cause.

---

## 5. High-Risk Steps

- **B.1** is highest risk: it changes merge analysis relied on by current
  passing models.
- **D.2** is high risk: `d_step` label ordering depends on `DONE2`, `LastGoto`,
  `NextLab`, and `bno` state exactly matching C.
- **E.2** is medium-high risk: XU changes `has_global`, which affects both
  transition `g` flags and merge eligibility.
- **F.1** is medium risk: source annotation placement is byte-exact and only
  exposed by the `merger=0` path.

---

## 6. Claims I Could Not Fully Verify

- I verified the WIP `has_lab` fix makes sort's init atomic match the golden,
  but I did not prove it is the only possible has_lab-related issue in other
  models. The visible remaining sort diff is XU-driven.
- I verified life's merge-chain symptoms and C consumer anchors, but I did not
  isolate the exact Rust `fsm.rs` line that miscomputes the relevant merge facts.
  B.1's first task is to add that debug/unit evidence.
- I verified the WIP d_step entry/preamble and leaf GenCode pieces are close,
  but I would not describe the hard nested recursion as "90% solved"; the
  byte-visible branch ordering still needs a faithful re-port of `putCode`.

---

## Appendix — C Anchor Index

| Concern | C anchor |
|---|---|
| d_step wrapper in `put_sub` | `Src/pangen2.c:1207-1252` |
| `putcode` entry/preamble | `Src/dstep.c:205-312` |
| `putCode` recursion | `Src/dstep.c:315-424` |
| `Sourced`/`Dested`/`Mopup`/`FirstTime` | `Src/dstep.c:24-93` |
| `CollectGuards`/`filterbad` | `Src/dstep.c:97-202` |
| atomic `put_sub` head edges | `Src/pangen2.c:1187-1283` |
| `case_cache` unreachable + merge continuation | `Src/pangen2.c:1680-1873` |
| `put_el` settr tail and merge annotation | `Src/pangen2.c:1877-1961` |
| branch head/options in `put_seq` | `Src/pangen2.c:1994-2089` |
| `patch_atomic`/`mark_seq` | `Src/pangen2.c:2092-2138` |
| `scan_seq` goto-out rule | `Src/pangen2.c:2198-2231` |
| `has_global` XU clauses | `Src/pangen2.c:2267-2360` |
| channel status/XU checks | `Src/pangen2.c:2508-2565` |
| send/recv XU forward checks | `Src/pangen2.c:2597-2607`, `2751-2796` |
| `putname` withprocname arrays | `Src/pangen2.c:3360-3475` |
| `eligible`/`canfill_in` | `Src/pangen5.c:122-178` |
| `FSM_MERGER`/`build_step` | `Src/pangen5.c:209-362` |
| `ana_seq` FSM edge construction | `Src/pangen5.c:810-884` |
| `has_provided -> merger=0` | `Src/main.c:1188-1190` |
