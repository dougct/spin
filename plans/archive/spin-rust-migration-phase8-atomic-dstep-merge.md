# Phase 8 Sub-Plan — atomic / d_step / merge-analysis cluster (UNIFIED)

> **Canonical plan for the "atomic / `d_step` / merge-chain" cluster.** This is the
> synthesis of two independently-authored drafts —
> `…-atomic-dstep-merge-subplan.md` (Opus 4.8) and `…-subplan-codex.md`
> (codex / gpt-5.5) — plus the lead engineer's hands-on findings (the A3 gen-time
> subtlety below was found by neither draft). Where the drafts diverged, the
> reconciliations are called out inline. Companion to the master plan
> `plans/spin-rust-migration-phase8.md` (§0, §3, STATUS; steps
> 8.E8/8.E10/8.E11/8.E12/8.E14/8.E16/8.F1/8.F2) and the channels review
> (`…-channels-review.md` + `…-review-plan.md`).
>
> **Differential gate.** Every functional step passes iff the **byte-exact
> `corpus_gen` golden diff** for its named target model
> (`tests/golden/<model>/pan.{t,m,b}`) is clean, plus a focused unit test where the
> bug is latent. `FLOOR_{PAN_T,PAN_M,PAN_B}` only ever rise, in a **separate commit**
> from generator logic. **Baseline: pan.t/m/b = 28/26/27** (green 2026-06-25).
>
> **Both drafts independently confirmed (re-verify before porting):** the goldens
> ARE present here (the ratchet is live); the d_step WIP is "entry/preamble/leaf
> exact, nested recursion ordering materially wrong" (NOT "90%"); sort's dominant
> diff is XU, not has_lab; the exact `fsm.rs` line mis-computing life's merge facts
> was *not* isolated by either draft — Batch B's first task is the debug dump.

---

## 0. Scope & STATUS (2026-06-25)

This cluster is **several distinct, model-specific divergences, not one bug.**

### Already landed (committed)
- **Atomic / `{…}` blocks** (`put_sub`, ATOMIC + NON_ATOMIC), `Tt0`/`Tt1`
  threading, `typ_seq`/`scan_seq`/`mark_seq`-via-`set_all_global` (8.E14) →
  p97.1/p97.2/ex_5/priorities.
- FSM merger leaf-linear + multi-edge build (8.F1/8.F2), `ElNode::Break`
  do-break-targets, `has_lab` merge veto.
- **Channel review fixes**: A1 multi-field recv undo (`58bd571`), A2 branch-`g`
  inside marked atomics (`839fd15`), A4 `proc_is_safe` source-order classify
  (`ef8f915`), B3 stale-comment refresh (`4ca3c6c`). **Do not re-plan these.**

### Stashed WIP (`/tmp/cluster_wip.patch` + `/tmp/cluster_dstep.rs`) — restore, don't rewrite
- `d_step` **GenCode mode** in `putstmnt.rs` (`bailout`/`set_gencode`/
  `push_nextlab`/asgn-skip-backup/`/* else */`); `put_dstep` + `DStep` dispatch;
  `mod dstep`; `crates/spin-pangen/src/dstep.rs` (`putcode`/`putCode` +
  `Sourced`/`Dested`/`Mopup`/`FirstTime` port) — **builds clean, entry/preamble/leaf
  byte-exact, nested recursion ordering wrong** (Batch D).
- **`has_lab`-on-do-break-target** in `crates/spin-flow/src/build.rs:662-666`
  (`self.g.els[brk].has_lab = true`) — verified: makes sort's `:init:` atomic
  byte-exact; sim-safe (the sim ignores `has_lab`).
- *Restoration note:* `git stash pop` will conflict on `pant.rs`/`putstmnt.rs`
  (the review fixes A1/A2/A4/B3 touched them). Resolve by keeping **both** the
  review fixes and the WIP additions (they edit different functions — recv-undo /
  put_branch-`g` / proc_unsafe / module-doc vs. GenCode hooks / put_dstep). See D.0.

### The distinct sub-issues (verified against `Src/`)
| # | Sub-issue | Target(s) | C oracle |
|---|---|---|---|
| 1 | **merge-chain through control flow** — C keeps `goto`/`.`/break targets in a chain (`/* m: 15 -> 0,18 */`); Rust marks them unreachable (`settr(0,0,0,0,0,…)`) / `/* stop at bad hop */` where C continues | **life** (init + print_board), feeds sort via #3 | `case_cache` `pangen2.c:1689-1708` (unreachable) vs `1788-1823` (continuation); `FSM_MERGER` `pangen5.c:261-362` |
| 2 | **`putCode` nested-branch recursion ordering** — option-end blocks emitted late; wrong `bno` order; spurious `goto …; /* ';' */` after `Uerror`; `LastGoto`/`DONE2` interaction | **life** (sole d_step) | `dstep.c:315-424` |
| 3 | **XU `xr`/`xs` exclusive channels** — recv/send on an exclusive chan reads `g=0` and reshapes the merger; pan.m emits `q_R_check`/`q_S_check` | **sort** (+ other xu models) | `has_global` `pangen2.c:2288-2295`; `q_R_check` `2508-2565,2751-2796`; `has_xu` |
| 4 | **`merger=0` source-annotation** — the sole `has_provided` model emits `blurb`/`tr_map`/`tr_2_src` + provided tail; no merge-skip | **pathfinder** | `blurb`/`tr_map` `pangen2.c:19-22`; `tr_2_src` `522-533,563`; merge-skip `1690`; `main.c:1188-1190` |
| 5 | **logval withprocname** — array-index *locals* in a `logval(...)` label render `cell:x` not `x` (and `:init::x`) | **life** (+ any local-indexed array assign) | logval `pangen2.c:2973` (recv) / `3178` (ASGN); `putname` withprocname arrays `3360-3475` |
| A3 | **`scan_seq` goto-out-of-atomic** — a `goto` escaping the atomic forces a global mark | latent (no corpus model) | `scan_seq` `pangen2.c:2207-2224` (`target`/`seq_has_el`) |

### What each target model needs (dependency order)
- **life.pml**: #1 (merge) **+** #5 (logval) **+** #2 (d_step ordering) — all three.
- **sort.pml**: has_lab (✅ WIP) **+** #3 (XU).
- **pathfinder.pml**: #4 (merger=0).
- **A3**: latent correctness; protects the uniform-mark assumption A2's stand-in
  relies on. **See the gen-time caveat in Batch A — it is subtler than either draft
  assumed.**

---

## 1. ⚠️ A3 gen-time subtlety (found in implementation; neither draft caught it)

Both drafts proposed A3 as "resolve the goto target; if not in the scanned
sequence (`seq_has_el`), mark global." That is correct **for C, which runs
`scan_seq` at `ana_src` time on the *unlinked* graph.** Our `scan_seq` runs at
**generation time**, *after* `spin-flow` has linked each atomic body's `last.nxt`
to the post-atomic continuation. Consequences, verified by a failing test
(`atomic_internal_break_is_local`):
- A naive `seq_has_el` (nxt-reachability) follows the gen-time link out of the
  atomic, so **every** target looks "reachable" → the rule never fires (false
  negative).
- `find_target` following a `break`'s `nxt` (`pangen2.c:2140` `find_target`) also
  escapes via the link, so a break that stays inside the atomic looks like it
  exits → false positive (would wrongly mark life's init breaks global → break
  life when d_step lands).

**Correct gen-time formulation:** test **structural set membership**, not
nxt-reachability. Collect the atomic's own elements once — each (sub)sequence's
`frst..=last` plus child sequences (bounded by `last`, not following the link) —
and resolve a goto to its **direct label target** (follow `Goto` chains, but treat
a `Break` element as a destination, do *not* follow its `nxt`). Mark global iff the
resolved target ∉ owned-set. This is **deferred out of the standalone review fix**
(committed code keeps the safe no-goto-out behavior with a doc note) and folded
into Batch B/D where life/sort actually exercise atomics-with-gotos and provide a
golden to validate against. Do **not** ship A3 on contrived unit tests alone — its
two directions (escaping goto → g=1; internal break → g=0) are both load-bearing
and only `life`/`sort` goldens can confirm them.

---

## 2. Dependency graph & parallelism (both drafts agree)

```
A3 (scan_seq goto-out, gen-time set-membership) ─┐  (validate on life/sort, not unit-only)
A2 ✅ committed ─────────────────────────────────┴─> uniform atomic I_GLOB mark

#1 merge-chain-through-CF  ─┐
#5 logval-withprocname     ─┼─> life pan.t + life pan.m ─┐
#2 d_step putCode order    ─┘   (B + #5 before D ratchet) ┴─> life pan.t/m/b

has_lab ✅ WIP ──> sort :init: atomic
#3 XU (flag → has_global → q_R_check) ──> sort left/middle/right ──> sort pan.t/m/b

#4 merger=0 (blurb/tr_map/tr_2_src + provided tail) ──> pathfinder
```

- **Parallelizable:** the merge work (B), logval (C), XU (E), and merger=0 (F) have
  no shared mutable state and can be developed independently. **Serial within
  life:** B → (C lands) → D.
- **E (XU) is a separable feature** — it is the only thing sort needs beyond
  has_lab and could be lifted into its own mini-plan (master 8.E11/8.E12).
- **F (merger=0) is fully independent** (pathfinder-only path).

---

## 3. Guardrails (don't break byte-exactness)

- **FLOORs only rise; never raise a FLOOR and change logic in one commit.**
- **`spin-flow` is sim-shared.** Any `crates/spin-flow/` edit (the has_lab fix, any
  future one) must keep `cargo test -p spin-sim` green. The has_lab bit is
  codegen-only (sim ignores it) — verified, but re-verify on each flow change.
- **Emission order is load-bearing (D3).** `put_sub`/`put_dstep`/`case_cache`
  interleave pan.t/pan.m/pan.b and advance shared counters
  (`uniq`/`multi_oval`/source-skip). Port statement-by-statement; never batch-reorder.
- **A2 stand-in:** `force-AllGlobal` is valid only while the atomic mark is
  **uniform**; A3 (set-membership) keeps it uniform. The faithful end-state is a
  real per-element `I_GLOB`/`mark_seq` pass — documented follow-up, not a silent
  divergence.
- **Per-step debug harness (recommended, not committed):** a throwaway test that
  generates one model and prints the first divergent `pan.{t,m,b}` line vs the
  golden. This is how §0's claims were produced; keeps each red→green tight. For
  the merger (B.1), add an **FSM-state dump** (master 8.F2's prescribed attack):
  print `merge`/`merge_single`/`merge_start`/`merge_in` for life's `:init:` and
  compare to the golden's `/* m: */` annotations.
- **Verification (every functional step):**
  ```sh
  cargo test -p spin-pangen
  cargo test -p spin-pangen --test corpus_gen -- --nocapture | grep "gen corpus pan"
  cargo test -p spin-sim         # only if crates/spin-flow changed
  ```

---

## 4. Step sequence (bite-sized TDD)

Commit prefix `[spin-rs] Step 8.<k>:`. Pass criterion = named model's byte-exact
corpus diff, or "latent — unit test only".

### Batch B — merge-chain through control flow (#1) — life prerequisite, HIGHEST RISK
> Both drafts rank this **very high risk** (it edits the merger 26+ goldens depend
> on; only the all-78 corpus diff proves equivalence). Do it early so the rest of
> the life path has correct merge facts.

- **B.0 — FSM-state debug dump + life merge-fact characterization (no logic change).**
  Add a `#[cfg(test)]` dump of `MergeFacts` for life's `:init:` proctype; hand-derive
  the expected `merge*` from the golden's `/* m: 15 -> 0,18 */` / `(46, 42, 46)`
  annotations. This is the **isolation step neither draft could pre-do**. *Latent.*
- **B.1 — keep goto/`.`/break targets in the merge chain.**
  - *C oracle:* `eligible` `pangen5.c:122-159` (has_lab@139, in-atomic global-skip@152),
    `canfill_in` `161-178`, `build_step` `209-258`, `FSM_MERGER` `261-362`; consumer
    `case_cache` `pangen2.c:1689-1708` / `1788-1823`.
  - *Rust:* `crates/spin-pangen/src/fsm.rs` (the FSM edge build over goto/`.`/break +
    the 1st/2nd merge scans) — the symptom is wrong `merge`/`merge_single` on
    do-break / `.(goto)` targets; the `case_cache` consumer is correctly keyed
    (verified), so the bug is in the graph/merge build, **not** `has_lab`.
  - *Target:* **life.pml pan.t** (`goto :b4`/`.(goto)`/`goto :b7` settrs) + **life
    pan.m** `case 21` (folds `x=(x+1)`, shows `(0:46:1)`). Per-step evidence via B.0's
    dump; FLOOR rises only in Batch D.
  - *Delta:* none yet (life still needs C+D) — a **no-FLOOR-change** commit that must
    not regress 28/26/27. *Risk:* **very high.**

### Batch C — logval withprocname (#5) — independent, life prerequisite
- **C.1 — render index-expr locals with the procname prefix in `logval(...)`.**
  - *C oracle:* logval sets `withprocname=terse=nocast=1` (`pangen2.c:2973`/`3178`),
    so `comment`/`comwork` renders every local in the label (incl. inside an array
    index) as `ctx:name`; arrays `putname` `3360-3475`.
  - *Rust:* `putstmnt.rs::logval_name` calls `comwork(ix)` with no withprocname mode.
    Thread a `withprocname` flag through `crate::comment` and use it for the logval
    index path (and the recv-logval path). Keep the top-level `:init::x` case.
  - *Target:* **life.pml** label diff + a unit test on `logval_name` over a
    `board[(x*5)+y]`-shaped ref with locals `x`/`y`. *Delta:* latent (life green only
    after B+D). *Risk:* medium — withprocname must NOT leak into the settr `"txt"` /
    `// STATE` comment callers (assert corpus byte-identical).

### Batch D — d_step (#2) — life ratchet
> Develop the putCode ordering in parallel against a unit harness diffing `case 26`
> of `tests/golden/life.pml/pan.m`; ratchet last, once B + C land.

- **D.0 — restore the stashed d_step WIP.** `git stash pop`; resolve the
  `pant.rs`/`putstmnt.rs` conflicts by keeping **both** the review fixes and the WIP
  (different functions). Build green; confirm life no longer bails on `DStep` and
  pan.t emits `/*->*/ trans[0][40] = settr(39,32,41,…)` g=1. *Integration commit, no
  FLOOR change.* Also fold A3 (set-membership, §1) here — d_step's `scan_seq` shares
  the function and life/sort give the validating goldens.
- **D.1 — match `putCode` nested-branch recursion + `bno` order.**
  - *C oracle:* `dstep.c:315-424` — `DONE2` skip @321, label source @333, leaf cases
    @337-397, branch option recursion @399-407, option labels @408, trailing
    `Uerror(... nr.bno …)` @409-414, terminal next-goto @416-422, `; /* ';' */`
    fall-through @390-396.
  - *Fix shape (verified vs golden pan.m 278-437):* emit each option `S_eg_K:` block
    *immediately*, then the branch's blocking-sel `Uerror` with `bno++` **before**
    `e->nxt`; `bno` increments in encounter order (golden nr.0@49, nr.1@47, nr.2@44,
    nr.3@67 — finish the innermost `i`-do before the board update); no spurious
    `goto …; /* ';' */` after a `Uerror` (fix the `LastGoto`/`DONE2` interaction).
  - *Rust:* `crates/spin-pangen/src/dstep.rs::put_code` (the `Branch` arm + the
    fall-through). *Target:* **life.pml** `case 26` diff. *Delta:* **+1/+1/+1**
    (life byte-exact on all three) **once B+C land** → FLOOR 28/26/27 → 29/27/28
    (separate commit). *Risk:* **high** (label/goto/`DONE2` bookkeeping; sole
    exemplar is life — lean on the `case 26` unit diff, with the verdict gate 8.J as
    the deeper backstop).
- **D.2 — `Mopup`/`OkBreak` latent tail.** Life's d_step ends in `if/fi` (no
  trailing break, no escaping goto), so the WIP stub matches; **verify** the `case 26`
  tail after D.1 and only port `OkBreak`/`Mopup` break-dest if a diff appears. Else
  keep the stub **with a code comment + unit test** documenting the latent path.
  *Latent.* (C oracle: `dstep.c:51-90`, `pangen2.c:1215-1219`.)

### Batch E — XU exclusive channels (#3) — sort; SEPARABLE FEATURE
- **E.1 — model the `xu` flag + typed channel facts.**
  - `Stmt::Xu { is_send, chans }` already parses. Add a per-channel `xu` flag (a
    pangen side-table keyed by channel symbol id — keeps `spin-sym` stable, master-D
    style) + a model-level `has_xu` in `ModelFacts`. **Fold review B2 here:** replace
    the fragile `with_chans` builder with a typed `ChannelFacts { mpars, u_async,
    u_sync, has_xu, … }` required at `PutCtx` construction (the natural home for the
    new xu data). *Target:* sort + a 2-line `xr ch;`/`xs ch;` unit test. *Latent.*
- **E.2 — `has_global` XU clauses (the `g`-flag fix).**
  - *C oracle:* `pangen2.c:2288-2295` — send global unless `(xu&(XS|XX))==XS`; recv
    unless `(xu&(XR|XX))==XR`. *Rust:* `globals.rs` send/recv arms (currently
    hard-coded "always 1") consult the E.1 flag; this also reshapes sort's
    `left`/`middle` merge chains (same step, since `has_global` feeds
    `eligible`/`canfill_in` — verified XU-driven, not a separate bug).
  - *Target:* sort pan.t `g`-flags. *Risk:* medium-high — the **xu==0 path must be a
    strict no-op**; assert corpus byte-identical for non-xu models.
- **E.3 — `has_xu` forward emission (`q_R_check`/`q_S_check`).**
  - *C oracle:* `pangen2.c:2508-2565`, send `2597-2607`, recv `2751-2796`, gated
    `has_xu && !terse && !TestOnly`; runtime helpers in the templates. *Rust:*
    `putstmnt.rs` recv/send forward path. *Target:* sort pan.m. *Delta:* **sort →
    byte-exact (+1/+1/+1)** once E.1-E.3 + has_lab land (separate FLOOR commit).
    *NB:* grep `Examples/*.pml` for other `xr`/`xs` models — E may unlock more.

### Batch F — `merger=0` source-annotation (#4) — pathfinder
- **F.1 — non-merged source-annotation (`blurb`/`tr_map`/`tr_2_src`).**
  - *C oracle:* `blurb` `pangen2.c:19-20` (`/* file:ln */`, `!merger` only), `tr_map`
    `21-22` (`tr_2_src(m,"file",ln)`, `!merger` only), `tr_2_src` def/define
    `522-533,563`, merge-skip disabled when `merger=0` `1690`. *Rust:* `pant.rs`
    settr tails (`put_el`/`put_seq`/`put_sub`) emit the blurb + `tr_2_src` when
    `!merge.merger`; add the pan.t T1 `#else #define tr_2_src(m,f,l)` block; ensure no
    element is merge-skipped when `merger=0` (pathfinder pan.t is the longer, fully
    expanded form). `merger` is already a `MergeFacts` field — thread it.
  - *Target:* pathfinder pan.t. *Risk:* medium — `blurb` newline/`\t\t` placement is
    byte-exact and **differs per settr context** (`pangen2.c:1956,2032,2066,1265,
    1275,1279`).
- **F.2 — `provided(...)` tail.** pathfinder's pan.t tail includes the `int
  provided(int II, …)` helper. *Rust:* pan.t tail emitter. *Target:* pathfinder.
  *Delta (F.1+F.2):* `+1 pan.t`; **verify pan.m before raising** (whole-file needs
  Stage-C/G, out of scope). *Risk:* medium-low, pathfinder-only.

### Batch G — simplicity sweep (review B1) — AFTER the walkers settle
> Deferred to last on purpose: B/D/E rework the very traversals B1 would dedup, so
> doing it earlier would churn. The user weights simplicity highly — this is the
> payoff once the shapes are final.
- **G.1 — collapse the duplicated sequence/decl walkers (review B1).** Introduce one
  AST "children-of-a-stmt-in-source-order" iterator and one flow "elements-of-a-seq +
  child-seqs" iterator; re-express `globals.rs walk_decls`, `facts.rs
  scan_seq_chans`, and `pant.rs scan_seq`/`cnt_seq`/`collect_owned`/`child_seqs` as
  thin callbacks (each keeping its genuine special case explicit). First fix the
  confirmed **`facts.rs scan_seq_chans_stmt` Unless/For asymmetry** (its own commit,
  gated by corpus). Then a **pure refactor** commit, corpus byte-identical. *Risk:*
  low-medium — pure dedup, the corpus diff is the hard equivalence check.

---

## 5. Step count, order, parallelism

**~11 functional steps** (B.0, B.1, C.1, D.0, D.1, D.2, E.1, E.2, E.3, F.1, F.2) +
G.1 + the per-model FLOOR-raise commits. **Recommended order:**
1. **B.0 → B.1** (merge-chain; very high risk; gate hard on all-78 corpus).
2. **C.1** logval (independent; needed by life).
3. **D.0 → D.1** d_step (restore WIP + A3, then putCode ordering); raise life FLOORs
   (+1/+1/+1). D.2 documented latent.
4. **E.1 → E.2 → E.3** XU (separable; sort flips); raise sort FLOORs.
5. **F.1 → F.2** merger=0 (pathfinder).
6. **G.1** simplicity sweep (after the walkers are final).

**Parallelizable:** B ∥ C ∥ E ∥ F (no shared mutable state); B → D serial within
life. E is a candidate to spin off as its own mini-plan.

**High-risk (assess before starting):** **B.1** (merger 26+ goldens depend on),
**D.1** (d_step bookkeeping, sole exemplar), **E.2** (`has_global` widely consumed;
xu==0 must be a strict no-op).

---

## 6. Definition of Done
1. `cargo test -p spin-pangen` green; `cargo test -p spin-sim` green.
2. **life.pml** byte-exact pan.t/m/b (merge + logval + d_step).
3. **sort.pml** byte-exact pan.t/m/b (has_lab + XU).
4. **pathfinder.pml** pan.t advanced to the merger=0 form (whole-file gated on
   Stage-C/G).
5. `FLOOR_PAN_T/M/B` raised to reflect (2)+(3) — at least **30/28/29** from 28/26/27,
   each raise its own commit.
6. A3 landed (gen-time set-membership, validated on life/sort, not unit-only); the
   `force-AllGlobal` stand-in comment documents the uniform-mark assumption + the
   real-`mark_seq` follow-up.
7. (G.1) the duplicated walkers collapsed onto shared iterators, corpus byte-identical.

---

## Appendix — C oracle anchor index (re-confirm spans before porting)
| Concern | C file:line |
|---|---|
| `putcode` entry / head guard / preamble | `dstep.c:204-312` |
| `putCode` recursion (branch/break/goto/`.`/leaf) | `dstep.c:315-424` |
| `Sourced`/`Dested`/`Mopup`/`FirstTime`/`CollectGuards`/`filterbad` | `dstep.c:24-202` |
| `put_sub` (atomic / d_step head edges + settr) | `pangen2.c:1187-1283` |
| `case_cache` (merge engine: unreachable / continuation) | `pangen2.c:1680-1873` |
| `put_el` (`Global_ref`, TPE inherit, `/* m: */`) | `pangen2.c:1877-1961` |
| `put_seq` (branch head/option settr + I_GLOB) | `pangen2.c:1993-2089` |
| `patch_atomic` / `mark_seq` | `pangen2.c:2091-2138` |
| `scan_seq` (goto-out clause) / `target` / `seq_has_el` | `pangen2.c:2179-2232` |
| `has_global` (XU clauses 2288-2295) | `pangen2.c:2266-2360` |
| `blurb`/`tr_map` (merger=0) ; `tr_2_src` def/define | `pangen2.c:19-22 ; 522-533,563` |
| recv `'r'` forward + `q_R_check` (has_xu) | `pangen2.c:2508-2565, 2751-2796` |
| logval `withprocname` (recv / ASGN) ; `putname` arrays | `pangen2.c:2973, 3178 ; 3360-3475` |
| `FSM_MERGER`/`eligible`/`canfill_in`/`build_step` | `pangen5.c:122-362` |
| `ana_seq` (FSM edge construction) | `pangen5.c:810-884` |
| `has_provided → merger=0` | `main.c:1188-1190` |

### Target-model facts (verified)
| Model | Needs | First-diff anchor |
|---|---|---|
| life.pml | #1 merge + #5 logval + #2 d_step | pan.m `case 26`; pan.t trans[1][11] `goto :b4` |
| sort.pml | has_lab (✅) + #3 XU | pan.t trans[2][1] `inp?biggest` g=1 vs 0 |
| pathfinder.pml | #4 merger=0 | pan.t ~line 18 `#else #define tr_2_src` |

---

## Appendix — synthesis decisions (what came from where)
| Topic | Decision | Source |
|---|---|---|
| Batch structure (A/B/C/D/E/F) + dependency graph | both drafts agreed; adopted | Opus + codex |
| Distinct sub-issue list + C anchors | merged; Opus's verification-log line refs kept | both |
| A1/A2/A4 already committed | codex (newer) — drafts that called A2 "to-do" superseded | codex |
| **A3 gen-time set-membership subtlety** | **added** — neither draft caught the ana_src-vs-gen-time linking; A3 folded into B/D with life/sort validation, not unit-only | lead engineer |
| d_step "not 90%, recursion ordering wrong" | both flagged; adopted | both |
| sort = has_lab + XU (XU dominant) | both corrected the original framing; adopted | both |
| FSM-state debug dump as B.0 isolation step | Opus (master 8.F2 attack) | Opus |
| typed `ChannelFacts` (review B2) folded into E.1 | new — fold the simplification into the step that adds xu data | lead engineer |
| walker dedup (review B1) deferred to Batch G | new — after B/D/E finalize the traversals, to avoid churn | lead engineer |
| `provided` tail as a separate F.2 | codex | codex |
| merger=0 `blurb` newline-per-context caveat | both; adopted | both |
