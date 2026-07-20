# Phase 8 Sub-Plan — atomic / d_step / merge-analysis cluster

> A focused, bite-sized TDD sub-plan for the "atomic / `d_step` / merge-chain"
> cluster of the `spin-pangen` byte-exact migration. Companion to the master
> plan `plans/spin-rust-migration-phase8.md` (§0, §3, STATUS, steps
> 8.E8/8.E10/8.E11/8.E14/8.E16/8.F1/8.F2) and the channels review
> `plans/spin-rust-migration-phase8-channels-review.md` + `-review-plan.md`
> (findings **A2**/**A3** live in this cluster).
>
> **Differential gate.** The pass criterion for every functional step is the
> **byte-exact `corpus_gen` golden diff** for the named target model
> (`tests/golden/<model>/pan.{t,m,b}`), plus a focused unit test where the bug
> is latent. Per-file `FLOOR_{PAN_T,PAN_M,PAN_B}` constants
> (`crates/spin-pangen/tests/corpus_gen.rs`) only ever rise, never regress.
> Current baseline: **pan.t/m/b = 28/26/27** (verified green
> 2026-06-25: `cargo test -p spin-pangen` all pass, corpus ratchet green).

---

## 0. Scope & STATUS (verified 2026-06-25)

This cluster is **several distinct, model-specific divergences, NOT one bug.**
Every claim below was re-checked against the C oracle in `Src/` and against an
actual byte-diff of the stashed WIP (`/tmp/cluster_wip.patch` +
`/tmp/cluster_dstep.rs`, applied in a throwaway worktree at HEAD `d191b99`,
generated, diffed vs `tests/golden/`). Findings that I could **not** verify, or
where the task's framing was imprecise, are flagged inline.

### Done (committed base, HEAD)
- `put_sub` atomic / `{…}` (ATOMIC + NON_ATOMIC), `Tt0`/`Tt1` threading,
  `typ_seq`/`scan_seq`/`mark_seq`-via-`set_all_global` (8.E14). → p97.1/p97.2/
  ex_5/priorities. (`crates/spin-pangen/src/pant.rs`)
- FSM merger leaf-linear + multi-edge build (8.F1/8.F2), `has_lab` merge veto
  (`crates/spin-pangen/src/fsm.rs`), `ElNode::Break` do-break-targets.
- `xr`/`xs` are **parsed** into `Stmt::Xu { is_send, chans }`
  (`crates/spin-ast/src/stmt.rs:120`, `crates/spin-parser/src/stmt.rs:93`) but
  the symbol-level `xu` flag is **not modelled** — `StepKind::Xu` is a no-op in
  flow/facts/globals (verified: `crates/spin-flow/src/build.rs:133,203,474`,
  `crates/spin-pangen/src/globals.rs:138,198-199`, `facts.rs:165`).

### Done in WIP (stashed — do NOT re-plan)
- **`d_step` GenCode mode** in `putstmnt.rs`: `bailout`/`set_gencode`/
  `push_nextlab`/asgn-skip-backup/`/* else */` (`/tmp/cluster_wip.patch`).
- **`put_dstep` + `DStep` dispatch** in `pant.rs`; `mod dstep`.
- **`crates/spin-pangen/src/dstep.rs`** — the `putcode`/`putCode` +
  `Sourced`/`Dested`/`Mopup`/`FirstTime`/`CollectGuards` port
  (`/tmp/cluster_dstep.rs`). Builds clean; emits a **structurally close but NOT
  byte-exact** d_step body (see Batch D).
- **`has_lab`-on-do-break-target** fix in `crates/spin-flow/src/build.rs:662-666`
  (`self.g.els[brk].has_lab = true`).

> **Caveat on the WIP's "~90% byte-exact" framing.** The d_step body is *close*
> (preamble/`'c'` head guard/leaf statements/simple `goto`s/`_m;goto P999` tail
> all match) but the **nested `if`-in-`do` option/loop-back ordering, the `bno`
> counter order, spurious `goto …; /* ';' */` after `Uerror`, and the logval
> withprocname all diverge** — see Batch D for the exact diff. Treat it as "the
> entry/preamble is exact; the recursion ordering needs real work."

### The distinct sub-issues (verified)
1. **(merge) merge-chain-through-control-flow** — `goto`/`.`/`break` targets that
   C keeps in a merge chain (`/* m: 15 -> 0,18 */`) the Rust marks unreachable
   (`settr(0,0,0,0,0,…)`). Affects **life** (both `init` print_board and the
   pan.t goto-targets) and **sort** (via XU, see #3). C oracle:
   `case_cache` `pangen2.c:1689-1708` (the `merge_in==0 || merge_mark>0`
   unreachable form) vs `1788-1823` (the merge-continuation `/* merge: */` /
   `/* stop at bad hop */`); these read `merge`/`merge_single`/`merge_start`/
   `merge_in` from `FSM_MERGER` (`pangen5.c:261-362`).
2. **(d_step) `putCode` nested-branch recursion ordering** — option-end blocks
   emitted at the wrong position; wrong `bno`; spurious fall-through gotos;
   logval names. **life** only. C oracle: `dstep.c:315-424` (`putCode`).
3. **(XU channels) `xr`/`xs` exclusive access** — recv/send on an exclusive
   channel must read `g=0` and feed the merger. **sort** (and other xu models).
   C oracle: `has_global` `pangen2.c:2288-2295` + `q_R_check` forward path
   (`pangen2.c:2509-2561,2751-2796`) + `has_xu` `#define`. *Separable feature —
   could be its own mini-plan.*
4. **(merger=0) `has_provided`** — **pathfinder** only: emits the non-merged
   source-annotation path in pan.t. C oracle: `blurb`/`tr_map` macros
   `pangen2.c:19-22` (emit `/* file:line */` + `tr_2_src(…)` only when
   `!merger`); `tr_2_src` definition vs `#define` at `pangen2.c:522-533`;
   `merger && e->merge_in==0` skip at `pangen2.c:1690`.
5. **(review A2)** branch head/option `g` inside marked atomics must read I_GLOB,
   not hard-code 0 (`pant.rs put_branch`). C oracle: `pangen2.c:2030-2031,
   2061-2065` vs `mark_seq` `2121-2138`.
6. **(review A3)** `scan_seq` must mark global on a `goto` that exits the atomic.
   C oracle: `pangen2.c:2207-2224` (verified — even emits a `/* mark-down … */`
   comment into pan.t when it fires).

### What's left (target models, in dependency order)
- **life.pml** (sole d_step model) needs **all of**: #1 (merge), #2 (d_step
  ordering), and the **logval withprocname** sub-fix.
- **sort.pml** needs: the has_lab fix (✅ in WIP — verified) **plus** #3 (XU).
- **pathfinder.pml** (sole `merger=0`) needs #4.
- **A2/A3** are correctness fixes that are latent on the current floor but real
  on these and other atomic models; they gate the **uniformity** assumption the
  current `force-AllGlobal` stand-in relies on.

---

## 1. Verification log (what I diffed; anchor for every claim)

Method: applied WIP in a worktree, generated `life`/`sort`/`pathfinder`,
diffed (path-normalized) against `tests/golden/`.

- **life pan.m, d_step `case 26`** (golden line 278-437): the WIP's `putCode`
  diverges — option-end blocks (`S_010_1`/`S_010_2`) emitted **late**; `bno`
  order is `0,1,2,3…` over the wrong do-loops (golden: nr.0@49, nr.1@47,
  nr.2@44, nr.3@67; WIP: …@49,@47,@67 — skips @44); spurious
  `goto S_011_0; /* ';' */` after each `Uerror`; `logval("…(x*5))+y)")` instead
  of golden `logval("…(cell:x*5))+cell:y)")`. (See Batch D for the full diff.)
- **life pan.m `case 21`** (PROC `:init:`, print_board): WIP emits
  `(0:46:0 - 1)` + `/* stop at bad hop 41, 46 */` + a **separate** `case 22`;
  golden emits `(0:46:1 - 1)` + `/* merge: x = (x+1)(46, 42, 46) */` and folds
  `x=(x+1)` **into the same case**. → sub-issue #1 + the I_GLOB on the comment.
- **life pan.t** trans[1][11] `goto :b4`: WIP `settr(0,0,0,0,0,…)`; golden
  `settr(55,2,15,1,0,"goto :b4", 0, 2, 0); /* m: 15 -> 0,18 */`. Same for
  trans[1][34] `.(goto)`, trans[1][38] `goto :b7`. → sub-issue #1.
- **life pan.t** d_step settr (golden line 114):
  `settr(39,32,41,26,26,"D_STEP39", 1, 2, 0)` — atom=`32`=D_ATOM, **g=1**
  (d_step refs globals → scan_seq true → mark_seq), tpe=`2,0`. WIP's `put_dstep`
  computes `iglob = scan_seq(body)` → 1 here (correct for life).
- **sort pan.t** first diff at `inp?biggest` (right, trans[2][1]): WIP **g=1**,
  golden **g=0**. Same for `inp?myval`/`inp?nextval` (xr recv) and
  `out!seed`/`out!nextval`/`out!myval` (xs send). The whole `left`/`middle`
  merge chain differs because XU flips `has_global`. → sub-issue #3.
- **sort pan.t** trans[3] (`:init:` atomic, `do … :: …break od`): **byte-exact
  match** in the WIP → the **has_lab fix works** for the init-atomic over-merge.
- **pathfinder**: WIP correctly emits `#define HAS_PROVIDED 1` and **suppresses
  `#define MERGED`** (D7b prefix done). pan.t diverges at line ~18: missing
  `#else\n#define tr_2_src(m,f,l)\n` block + missing per-settr
  `/* file:line */` (`blurb`) and `tr_2_src(n, "file", ln)` (`tr_map`) lines,
  and every element gets its own settr (no merge-skip). → sub-issue #4.

> **Could NOT fully verify / imprecision flagged:**
> - The task says *"sort uses has_lab for the atomic guard/goto/break
>   over-merge."* sort has **no atomic except in `:init:`**; the has_lab fix
>   verifiably makes that init atomic byte-exact, but the **dominant** sort
>   divergence is XU in `left`/`middle`/`right` — the has_lab fix is a real
>   prerequisite only for the init block, not the bulk of sort's diff.
> - The task says *"d_step is ~90% byte-exact."* The **entry/preamble** is
>   exact; the **nested recursion ordering** is materially wrong (Batch D), so
>   "90%" overstates how close the hard part is.
> - The review-plan (`-review-plan.md`) states the golden dir is **absent**.
>   That was true in that earlier checkout; **goldens are present now**
>   (`tests/golden/`, root-relative; `corpus_gen.rs:49,55` resolve them), and
>   the `FLOOR_*` ratchet IS live. Plan accordingly (corpus diff is the gate).

---

## 2. Dependency graph (read before sequencing)

```
A2 (branch-head/option g)  ─┐
A3 (scan_seq goto-out)     ─┴─> uniformity of the atomic I_GLOB mark
                                 (prereq for trusting force-AllGlobal under merge)

#1 merge-chain-thru-CF  ───────> life pan.t + life init pan.m   ─┐
logval-withprocname     ───────> (independent; needed by life)   ├─> life pan.t
#2 d_step putCode order ───────> life d_step case in pan.m       ─┘   +pan.m+pan.b

has_lab (✅ WIP) ──> sort init atomic
#3 XU (xu flag + has_global + q_R_check + has_xu) ──> sort left/middle/right ─> sort

#4 merger=0 source-annotation (blurb/tr_map/tr_2_src) ──> pathfinder
```

- **Batch A (A2/A3)** is independent and should land first — small, latent,
  removes a correctness trap and makes the I_GLOB mark trustworthy under the
  later merge work.
- **Batch B (#1 merge-chain-through-control-flow)** is the **central
  prerequisite** for both life pan.t and life init pan.m. It must precede the
  life d_step ratchet (Batch D) because life cannot match pan.t/pan.m until the
  goto-target merge facts are right.
- **logval-withprocname (Batch C)** is independent of merge; it can land in
  parallel with Batch A/B, but it is **required** for the life ratchet (it
  appears in both the init array-logvals and the d_step body).
- **Batch D (d_step #2)** depends on Batch B + Batch C (life won't go green
  without them) but the *putCode-ordering logic itself* is independent of A/B/C
  and can be **developed in parallel** against a unit-test harness, then
  ratcheted last once B+C land.
- **Batch E (XU #3)** is a **separable feature** — fully independent of A/B/C/D.
  Could be its own mini-plan. It is the only thing sort needs beyond has_lab.
- **Batch F (merger=0 #4)** is fully independent of everything else
  (pathfinder-only code path).

**Parallelizable:** Batch A ∥ Batch C ∥ Batch E ∥ Batch F. Serial within life:
B → D, with C landing before the life ratchet.

---

## 3. Guardrails — don't break byte-exactness

- **Never lower a `FLOOR_*`; never raise a FLOOR and change generator logic in
  the same commit.** FLOORs only rise.
- **`spin-flow` changes are sim-shared.** The `has_lab`-on-break-target fix and
  any future `spin-flow` edit must keep the simulator gate green — run
  `cargo test -p spin-sim` (corpus_sim) after any `crates/spin-flow/` change.
  (The WIP comment correctly notes this bit is codegen-only and the sim ignores
  it; verify, don't assume.)
- **Emission order is load-bearing (D3).** `put_sub`/`put_dstep`/`case_cache`
  interleave pan.t/pan.m/pan.b and advance shared counters (`uniq`/`multi_oval`/
  source-skip lists). Port statement-by-statement; never batch-reorder.
- **A2 stand-in:** the `force-AllGlobal` shortcut is valid **only while the
  atomic mark is uniform**. A3 keeps it uniform (whole atomic → global); keep
  A2/A3 as two independent fixes and leave the code comment the review-plan
  prescribes. The faithful end-state is a real per-element `I_GLOB`/`mark_seq`
  pass — note as a follow-up, do not silently diverge.
- **Verification commands (run for every functional step):**
  ```sh
  cargo test -p spin-pangen                     # unit + corpus_gen ratchet
  cargo test -p spin-pangen --test corpus_gen -- --nocapture \
    | grep "gen corpus pan"                      # per-file counts
  cargo test -p spin-sim                         # only if spin-flow changed
  ```
- **Per-step debugging harness (recommended, not committed):** a throwaway
  test that generates one model and prints the first divergent
  `pan.{t,m,b}` line vs the golden (path-normalized). I used exactly this to
  produce §1; it makes each red→green tight.

---

## 4. Step sequence (bite-sized TDD)

Each step: **(a)** failing test → **(b)** red → **(c)** implement → **(d)**
green → **(e)** commit. Commit prefix `[spin-rs] Step 8.<k>:`. The **pass
criterion** is the named model's byte-exact corpus_gen diff (or "latent — unit
test only").

### Batch A — atomic I_GLOB correctness (review A2/A3) — independent, do first

- **A.1 — `scan_seq` goto-out-of-atomic (review A3).**
  - *Sub-issue:* #6. *C oracle:* `pangen2.c:2207-2224` (GOTO clause; resolves
    `target(f)` and returns 1 if `!seq_has_el(s, g)`; excludes `D_ATOM`).
  - *Rust:* `crates/spin-pangen/src/pant.rs` `scan_seq` (the recursive
    has-global scan). Resolve the goto target via the same flow resolution
    `put_el`/`huntele` use; if the target element is not contained in the
    sequence being scanned, return true. Add the `D_ATOM` exclusion as a no-op
    comment now (used once d_step's `scan_seq` is wired — A.1 and the d_step
    `iglob` share this function).
  - *Smallest model:* **latent — unit test only** (no corpus atomic currently
    escapes via goto without already touching a global). Build a synthetic
    atomic with a `goto` to a label outside the body; assert `scan_seq` true and
    that `put_sub` emits g=1 on the head + inner edges. C even emits a
    `/* mark-down line … */` comment — assert it is NOT emitted (we omit the
    debug comment; confirm against goldens that no corpus model expects it).
  - *Delta:* latent (no count change). *Risk:* low; the resolution must match
    `huntele` semantics exactly or it under/over-marks.

- **A.2 — branch head/option `g` under a marked atomic (review A2).**
  - *Sub-issue:* #5. *C oracle:* branch head `(e->status&I_GLOB)?1:0`
    `pangen2.c:2030-2031`; each option edge
    `(h->this->frst->status&I_GLOB)?1:0` `pangen2.c:2061-2065`; `mark_seq`
    `pangen2.c:2121-2138`.
  - *Rust:* `crates/spin-pangen/src/pant.rs` `put_branch` (head `g` and option
    `g` are hard-coded to 0). Have `put_branch` consult the forced-global state
    (`ctx.all_global`) for both fields; outside an atomic `all_global` is false →
    yields 0 → existing goldens unchanged. Code comment: this collapses C's
    distinct head-vs-option I_GLOB reads into the uniform-mark stand-in, valid
    only while A3 keeps the mark uniform.
  - *Smallest model:* **latent — unit test only** today; the unblocked target is
    any atomic-with-inner-`if`-referencing-a-global. Unit test: atomic body refs
    a global + inner `if`; assert head + each option settr carry `, 1,`.
  - *Delta:* latent. *Risk:* medium — must not perturb the many non-atomic
    branch goldens (assert corpus_gen byte-identical).

> A.1/A.2 are sequenced A3-before-A2 per the review-plan's interaction note
> (A3 keeps the mark uniform so A2's stand-in stays valid).

### Batch B — merge-chain through control flow (#1) — life prerequisite

- **B.1 — goto/`.`/break targets stay in the merge chain.**
  - *Sub-issue:* #1. This is the **highest-value, highest-risk** step in the
    life path. *C oracle:* `FSM_MERGER` `pangen5.c:261-362` writes
    `merge`/`merge_single`/`merge_start`/`merge_in`; `build_step`
    `pangen5.c:209-258`; `eligible` `pangen5.c:122-159` (note `has_lab` at 139,
    the in-atomic global-skip at 152-156); `canfill_in` `pangen5.c:161-178`.
    The *consumer* is `case_cache` `pangen2.c:1689-1708` (unreachable form) and
    `1788-1823` (`/* merge: */` continuation vs `/* stop at bad hop */`).
  - *Rust:* `crates/spin-pangen/src/fsm.rs` (`MergeFacts`, `eligible`,
    `canfill_in`, `build_step`, the 1st/2nd scans at `fsm.rs:606-682`) — the FSM
    graph build over goto/`.`/break edges produces wrong `merge`/`merge_single`
    on the do-break / `.(goto)` targets. The symptom in `case_cache`
    (`crates/spin-pangen/src/pant.rs`/wherever the merge-continuation lives) is
    `/* stop at bad hop */` where C continues, and `settr(0,…)` where C emits a
    real settr with `/* m: a -> start,merge */`.
  - *Smallest model:* the merge logic is hard to isolate to a tiny model; the
    practical exemplar is **life.pml pan.t** (the `goto :b4`/`.(goto)`/`goto :b7`
    settrs) — diff `tests/golden/life.pml/pan.t`. Also add an **FSM-state debug
    dump** unit test (per master plan 8.F2's "attack via internal FSM-state
    dump") that prints `merge*`/`merge_in` for life's `init` proctype and
    compares to a hand-derived expected from the golden's `/* m: */` annotations.
  - *Verify intermediate:* after B.1, life **pan.t** init/print_board settrs
    should match (the `/* m: 15 -> 0,18 */` lines appear), and life init
    **pan.m** `case 21` should fold `x=(x+1)` and show `(0:46:1)`.
  - *Delta:* on its own B.1 likely does **not** flip life to green (d_step case
    still wrong) — so this is a **"no FLOOR change" commit** that nonetheless
    must not regress any of the 28/26/27. Treat the life pan.t/pan.m-init match
    as the per-step evidence via the debug harness; the FLOOR rises in Batch D.
  - *Risk:* **very high** — touches the merger that 26+ goldens depend on. The
    corpus_gen byte-diff over all 78 is the hard equivalence check; any single
    regression blocks the commit.

> **Skeptic's note:** I verified the *symptom* (wrong settr / wrong
> case-fold for life's control-flow targets) and that the *consumer* logic
> (`case_cache`) is correctly keyed on `merge*`. I did **not** isolate the exact
> `FSM_MERGER`/graph-build line in `fsm.rs` that mis-computes these — that
> requires the debug dump in B.1's test. Do not assume it is `has_lab`: the
> has_lab fix is already in the WIP and the init **atomic** match in sort proves
> has_lab is right; life's failing targets are in **non-atomic** do-loops, so
> the cause is in how the FSM graph treats goto/`.`/break edges feeding
> `build_step`/the 2nd scan, not the has_lab veto.

### Batch C — logval withprocname for nested index locals — independent

- **C.1 — logval label renders index-expr locals with the procname prefix.**
  - *Sub-issue:* the logval part of #1's life findings. *C oracle:* `logval`
    emission sets `withprocname = terse = nocast = 1` globally
    (`pangen2.c:2973` recv, `pangen2.c:3178` ASGN), so `comment`/`comwork`
    renders **every** local in the label — including those inside an array index
    — as `ctx:name`.
  - *Rust:* `crates/spin-pangen/src/putstmnt.rs` `logval_name`
    (`putstmnt.rs:755-776`) calls `crate::comment::comwork(b, ix)` for the index
    **without** a withprocname mode, so index locals lose the prefix. Thread a
    `withprocname` flag through `comment`/`comwork`
    (`crates/spin-pangen/src/comment.rs`) and use it for the logval index path
    (and the recv logval path at `putstmnt.rs:617`). Must also handle the
    top-level scalar `:init::x` case (already partly handled — keep it).
  - *Smallest model:* **life.pml** (`logval("board[…(cell:x*5))+cell:y)]")` and
    `logval(":init::x", …)`) — but the label appears in many corpus models with
    array-indexed locals; pick the smallest such model that's otherwise already
    supported for a focused diff, else use a unit test on `logval_name` over a
    `board[(x*5)+y]`-shaped ref with a local `x`/`y`.
  - *Delta:* latent on its own (life won't go green until B+D); **unit test +
    the life label diff** is the evidence. *Risk:* medium — `withprocname` must
    not bleed into the non-logval `comment`/`comwork` callers (the settr `"txt"`
    field and `// STATE` comment use plain names — verify byte-identical corpus).

### Batch D — d_step `putCode` recursion ordering (#2) — life ratchet

> Depends on Batch B + C for the *ratchet* (life won't match pan.m/.t/.b
> without them) but the putCode ordering can be developed in parallel against a
> unit harness diffing just `case 26` of `tests/golden/life.pml/pan.m`.

- **D.1 — option-end blocks emitted in C's position; correct `bno` order.**
  - *Sub-issue:* #2. *C oracle:* `putCode` `dstep.c:315-424`. The exact
    structure to reproduce (verified against golden pan.m 278-437):
    - For a branch (`e->sub`), C emits each option `S_eg_K:` block immediately,
      then (`dstep.c:409-414`) the `Uerror("blocking sel in d_step (nr.%d …)")`
      with `bno++` **at the end of that branch**, *before* moving to `e->nxt`.
      The WIP emits these **late**, after the loop body continuation.
    - `bno` increments per branch in **encounter order** (golden: nr.0@49 inner
      `if`, nr.1@47 inner `do`, nr.2@44 outer `do`, nr.3@67 …). The WIP's order
      diverges because it recurses the do-loops in the wrong order — C finishes
      the innermost `i`-do before the board update; the WIP does it last.
    - After a `Uerror` line, C does **not** emit a fall-through `goto`; the WIP
      emits a spurious `goto S_011_0; /* ';' */`. The cause is the `LastGoto`/
      `DONE2` interaction at `dstep.c:390-396` (the `; /* ';' */` fall-through is
      gated on `e->nxt->status & DONE2 && !LastGoto` — after a `Uerror` block
      `LastGoto` must reflect C's value).
  - *Rust:* `crates/spin-pangen/src/dstep.rs` `put_code` (the `Branch` arm at
    `dstep.rs:196-223` and the fall-through at `dstep.rs:281-300`). Re-derive the
    `for e = f; e; e = e->nxt` walk + `DONE2` set + per-option `NextLab`
    push/pop + the trailing-Uerror placement to match `dstep.c:321-423` exactly,
    including the `e == last` terminal goto (`dstep.c:416-422`) and the
    `e->nxt && DONE2 && !LastGoto` `/* ';' */` emit (`dstep.c:390-396`).
  - *Smallest model:* **life.pml** (`d_step` is its sole feature gate; it is the
    only d_step model). Diff `case 26` of `tests/golden/life.pml/pan.m`.
  - *Delta:* **+1 pan.m, +1 pan.t, +1 pan.b** (life flips to byte-exact on all
    three) **once B + C also land** → `FLOOR_PAN_T/M/B 28/26/27 → 29/27/28`.
    Raise FLOORs in a **separate commit** from the logic.
  - *Risk:* high — this is intricate label/`goto`/`DONE2` bookkeeping; the only
    corpus check is life itself, so lean on the `case 26` unit diff for a tight
    loop, then the verdict gate (8.J) later as the deeper backstop.

- **D.2 — d_step `OkBreak` / last-element-break + `Mopup` tail.**
  - *Sub-issue:* #2 (the WIP's `Mopup` is a stub that assumes no escaping goto /
    no deferred break-dest). *C oracle:* `dstep.c:51-90` (`Mopup`),
    `pangen2.c:1215-1219` (`OkBreak = target(huntele(s->last->nxt,…))->Seqno`
    when the d_step's last element is a `BREAK`). For life this is a no-op on the
    byte output (its d_step ends in `if/fi`, not a trailing break), so the WIP
    stub *happens* to match — **verify** the life `case 26` tail matches after
    D.1 and only port `OkBreak`/the `Mopup` break-dest label if a diff appears.
  - *Smallest model:* none in corpus needs it (verified: life's d_step body has
    no escaping goto and no last-element break). **Latent — keep the stub but add
    a code comment + unit test** documenting the unimplemented path so a future
    d_step model surfaces it at its diff, not silently.
  - *Delta:* none. *Risk:* low (no corpus exposure) but a real latent gap —
    flag it.

### Batch E — XU exclusive channels (#3) — sort; SEPARABLE FEATURE

> **This is a self-contained feature and could be lifted into its own mini-plan
> (it is master-plan step 8.E11's "XU" sub-item + 8.E12).** It is the only thing
> sort needs beyond the has_lab fix. Fully independent of A/B/C/D.

- **E.1 — model the `xu` flag on channel symbols.**
  - *Sub-issue:* #3. *C oracle:* `xr`/`xs` set `sym->xu |= XR`/`XS`
    (`Src/spin.y`; `has_xu` set globally); `XR`/`XS`/`XX` bit values in
    `Src/spin.h`.
  - *Rust:* `Stmt::Xu { is_send, chans }` already parses
    (`crates/spin-ast/src/stmt.rs:120`). Add a per-channel `xu` flag to
    `spin-sym` (preferred: on the channel `Symbol`) **or** a side-table in
    `spin-pangen` keyed by channel symbol id (master-plan D-style; keeps
    `spin-sym` stable). Populate it by walking each proctype's `Xu` steps. Set a
    model-level `has_xu` fact in `ModelFacts`.
  - *Smallest model:* **sort.pml** (`xs out`, `xr inp`). Also unit-test the flag
    population on a 2-line `xr ch;`/`xs ch;` proctype.
  - *Delta:* none yet (flag only). *Risk:* low.

- **E.2 — `has_global` XU clauses (the `g`-flag fix).**
  - *Sub-issue:* #3. *C oracle:* `pangen2.c:2288-2295` — send
    `glob_args || (xu&(XS|XX))!=XS`; recv `glob_args || (xu&(XR|XX))!=XR`;
    poll `'R'`, NEMPTY/NFULL/FULL/EMPTY/LEN analogues.
  - *Rust:* `crates/spin-pangen/src/globals.rs` (the `has_global` SEND/recv
    clauses at `globals.rs:198-199` — currently hard-coded "always 1"). Thread
    the `xu` flag from E.1 in. This is what flips sort's `inp?…`/`out!…` settr
    `g` from 1 → 0.
  - *Smallest model:* **sort.pml** (diff pan.t `g`-flags). Because `has_global`
    also feeds `eligible`/`canfill_in`, this **also reshapes** sort's
    `left`/`middle` merge chains — so the sort pan.t merge structure should
    converge in the **same** step (verified: the merge divergences in
    `left`/`middle` are XU-driven, not a separate bug).
  - *Delta:* contributes toward sort; sort also needs E.3 (forward `q_R_check`)
    to flip pan.m. *Risk:* medium — `has_global` is used in many places; assert
    corpus_gen byte-identical for non-xu models (xu==0 → clause yields the old
    "always 1", so they must not move).

- **E.3 — `has_xu` forward emission: `q_R_check` recv glob.**
  - *Sub-issue:* #3. *C oracle:* `pangen2.c:2509-2561` (status-op `q_R_check`)
    and `pangen2.c:2751-2796` (recv `'r'` forward `{ q_R_check(…, II); … }`),
    gated on `has_xu && !terse && !TestOnly`. Plus the pan.h `#define` /
    `q_R_check`/`q_S_check` body in the genaddqueue/genother templates
    (master-plan C-stage; may be template-only).
  - *Rust:* `crates/spin-pangen/src/putstmnt.rs` recv forward path (the
    `case 'r'` renderer). Emit the `q_R_check` wrap when `has_xu`.
  - *Smallest model:* **sort.pml** pan.m (the recv bodies in `middle`/`right`).
  - *Delta:* **sort → byte-exact on pan.t/m/b** once E.1+E.2+E.3 land (+ the
    has_lab fix already in WIP). Expect **+1 pan.t, +1 pan.m, +1 pan.b**. Raise
    FLOORs in a separate commit. *Risk:* medium (forward path + template wiring).
  - *NB:* other corpus models also use `xr`/`xs` — E unlocks more than sort.
    Grep `grep -l "xr \|xs " Examples/*.pml` and check which become eligible.

### Batch F — `merger=0` source-annotation (#4) — pathfinder

- **F.1 — non-merged source-annotation in pan.t (`blurb`/`tr_map`/`tr_2_src`).**
  - *Sub-issue:* #4. *C oracle:* `blurb(fd,e)` macro `pangen2.c:19-20` (emits
    `\n\t\t/* file:ln */\n` only when `!merger`); `tr_map(m,e)` macro
    `pangen2.c:21-22` (emits `\t\ttr_2_src(m, "file", ln);\n` only when
    `!merger`); the `tr_2_src` C function vs `#define tr_2_src(m,f,l)` selection
    at `pangen2.c:522-533` and `563`; `merger && e->merge_in==0` skip-guard at
    `pangen2.c:1690` (false when merger=0 → no element is skipped). pathfinder
    has `merger=0` because `has_provided` (`main.c:1188-1190`, D7b).
  - *Rust:* `crates/spin-pangen/src/pant.rs` (`put_el`/`put_seq`/`put_sub` —
    add the `if !merger { /* file:ln */ }` blurb after each settr, and the
    `tr_2_src(...)` after a `casenr>2` settr); the pan.t T1 region (the
    `#ifdef PEG` / `#else #define tr_2_src` block — currently the WIP omits the
    `#else` arm). `merger` is already a `MergeFacts` field (`fsm.rs:87`); thread
    it. Ensure the `merge_in==0` skip is disabled when `merger=0` (every element
    gets a real settr/case — verified pathfinder pan.t is the *longer*,
    fully-expanded form: 820 vs WIP 777 lines).
  - *Smallest model:* **pathfinder.pml** (the sole `merger=0` model — its own
    code path; diff pan.t/pan.m).
  - *Delta:* contributes to pathfinder; pathfinder also needs Stage-C pan.h
    H5+ and Stage-G pan.c for **whole-file** match, so pan.t/pan.m may or may
    not flip alone. Verify how far it gets; if pan.t/.m flip, **+1/+1**. *Risk:*
    medium — the blurb/tr_map placement must be byte-exact (leading `\n`,
    `\t\t`, field order); the PEG `#else` block is fiddly.
  - *NB:* the `blurb` newline placement interacts with the existing settr
    line-end — re-read `pangen2.c:1956,2032,2066,1265,1275,1279` for exactly
    where `blurb` vs `\n` is emitted in each settr context.

---

## 5. Step count, ordering, parallelism

**Total: 8 functional steps** across 6 batches (A.1, A.2, B.1, C.1, D.1, D.2,
E.1, E.2, E.3, F.1 = **10 steps** counting the XU sub-steps and D.2; **8** if
D.2 stays a documented latent stub and the three XU sub-steps are counted as one
feature). Plus the FLOOR-raise commits (separate, one per model that flips).

**Recommended order:**
1. **A.1, A.2** (independent, latent, low-risk; remove the I_GLOB trap first).
2. **C.1** logval withprocname (independent; needed by life).
3. **B.1** merge-chain-through-control-flow (very high risk; the life pan.t/.m
   prerequisite — gate hard on all-78 corpus_gen).
4. **D.1** d_step putCode ordering; then raise life FLOORs (`+1/+1/+1`).
   (D.2 documented as a latent stub.)
5. **E.1 → E.2 → E.3** XU (separable; sort flips; raise sort FLOORs).
6. **F.1** merger=0 pathfinder.

**Parallelizable batches:** A ∥ C ∥ E ∥ F (no shared mutable state). B → D is
serial within life. E is a candidate to spin off as its own mini-plan.

**High-risk steps (assess before starting):**
- **B.1** — highest risk: edits the FSM merger that 26+ goldens depend on; only
  the all-78 corpus byte-diff proves equivalence.
- **D.1** — high risk: intricate d_step label/goto/`DONE2` bookkeeping with a
  single corpus exemplar (life).
- **E.2** — medium-high: `has_global` is widely consumed; the xu==0 path must be
  a strict no-op on non-xu models.

---

## 6. Definition of Done (this sub-plan)

1. `cargo test -p spin-pangen` green; `cargo test -p spin-sim` green (spin-flow
   unchanged-or-safe).
2. **life.pml** byte-exact on pan.t/pan.m/pan.b (d_step + init merge + logval).
3. **sort.pml** byte-exact on pan.t/pan.m/pan.b (has_lab + XU).
4. **pathfinder.pml** pan.t/pan.m advanced to the merger=0 form (whole-file
   gated on the separate Stage-C/G work).
5. `FLOOR_PAN_T/M/B` raised to reflect (2)+(3) — at least `30/28/29` from the
   current `28/26/27` — each raise in its own commit, no logic change.
6. A2/A3 landed (latent unit tests green); the `force-AllGlobal` stand-in
   comment documents the uniform-mark assumption + the real-`mark_seq` follow-up.

---

## Appendix — C oracle anchor index (re-confirm spans before porting)

| Concern | C file:line |
|---|---|
| `putcode` entry / head guard / preamble | `dstep.c:204-312` |
| `putCode` recursion (branch/break/goto/`.`/leaf) | `dstep.c:315-424` |
| `Sourced`/`Dested`/`Mopup`/`FirstTime`/`CollectGuards`/`filterbad` | `dstep.c:24-202` |
| `put_sub` (atomic / d_step head edges + settr) | `pangen2.c:1187-1283` |
| `case_cache` (merge engine: unreachable form / continuation) | `pangen2.c:1680-1873` |
| `put_el` (`Global_ref`, TPE inherit, `/* m: */`) | `pangen2.c:1877-1961` |
| `put_seq` (branch head/option settr + I_GLOB) | `pangen2.c:1993-2089` |
| `patch_atomic` / `mark_seq` | `pangen2.c:2091-2138` |
| `scan_seq` (incl. goto-out clause) | `pangen2.c:2198-2232` |
| `has_global` (XU clauses 2288-2295) | `pangen2.c:2266-2360` |
| `blurb`/`tr_map` macros (merger=0) | `pangen2.c:19-22` |
| `tr_2_src` def vs `#define` (merger=0) | `pangen2.c:522-533, 563` |
| recv `'r'` forward + `q_R_check` (has_xu) | `pangen2.c:2509-2561, 2751-2796` |
| `FSM_MERGER` / `eligible` / `canfill_in` / `build_step` | `pangen5.c:122-362` |
| `FSM_ANA` (dead/use) | `pangen5.c:364-416` |
| `ana_seq` | `pangen5.c:810-884` |
| `has_provided → merger=0` | `main.c:1188-1190` |
| logval `withprocname` (recv / ASGN) | `pangen2.c:2973, 3178` |

### Target-model corpus facts (verified)
| Model | Needs | Diverging files | First-diff anchor |
|---|---|---|---|
| life.pml | #1 merge + #2 d_step + logval | pan.t/m/b | pan.m `case 26`; pan.t trans[1][11] `goto :b4` |
| sort.pml | has_lab (✅) + #3 XU | pan.t/m/b | pan.t trans[2][1] `inp?biggest` g=1 vs 0 |
| pathfinder.pml | #4 merger=0 | pan.t/m (+ later h/c) | pan.t ~line 18 `#else #define tr_2_src` |
