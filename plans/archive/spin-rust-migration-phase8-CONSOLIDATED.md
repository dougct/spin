# Phase 8 — Verifier Generator (`spin-pangen`) — CONSOLIDATED MASTER PLAN

> **Consolidation log (session 3).** This is the Opus-4.8 revised plan with the
> codex/gpt-5.5 critique (`…-REVISED-gpt5-comments.md`) folded in — the canonical
> Phase-8 plan. Accepted & applied: XU corpus reach corrected **6 → 9 models** (the
> manifest includes `Examples/LTL/` — independently re-verified: 9) [Major 3.1]; **A3
> split A3a (internal-break, validatable on sort/life) / A3b (escaping-goto, latent — no
> activator)** and the false "sort atomics-with-gotos" phrasing removed [Major 3.2]; the
> next-steps recast as **priority, not a dependency chain** — **F and G.1 are independent
> of E**, with edge types (`=>`/`~>`/`∥`) distinguished [Major 1.1/1.2/4.1]; **`facts.rs
> scan_seq_chans` asymmetry moved from Batch G into E.1** (channel-fact work) [Major 3.3];
> the corpus-headline `grep` now uses **`2>&1`** (eprintln→stderr) [Major 6.1]; G.1/G.2
> split into separate commits [Minor 1.3]; `ChannelFacts` kept a plain immutable value
> [Minor 5.1]; F.1 "prelude first, context-specific helpers" guardrail [Minor 5.2]; the
> FLOOR-raise "name the flipped model + first-diff" guardrail [Minor 6.3]; T3 unit-test
> policy clarified [Minor 4.2]; the exact LTL fuzz count de-enshrined [Minor 2.1].
> Confirmed (no change needed): the #1 corrected-record, the #5/Batch-D DONE claims, the
> `extent`/`next_el` sim-safety, the merger=0 single-model count, and keeping C-shaped
> `putcode`/`put_code` names. Provenance: `…-REVISED-gpt5-comments.md` (full critique).
>
> **This is the revised, authoritative Phase-8 plan as of 2026-06-25 (session 3).**
> It supersedes the STATUS sections of `plans/spin-rust-migration-phase8.md` (the
> prior master) and `plans/spin-rust-migration-phase8-atomic-dstep-merge.md` (the
> cluster sub-plan), folding in **what landed this session**, **what was
> mis-diagnosed**, and the **LATENT/deferred items** from the two review-remediation
> plans (`…-session2-review-plan.md`, `…-D-review-plan.md`). It does **not** discard
> the originals — the section-by-section output map, template inventory, C-oracle
> anchor index, and Stage G/H/I/J skeletons there remain valid and are referenced,
> not recopied.
>
> **Differential target (unchanged).** `spin -a model.pml` emits six files —
> `pan.c`, `pan.h`, `pan.m`, `pan.t`, `pan.b`, `pan.p` — plus `gen.txt` (captured
> stdout/stderr), each **byte-for-byte identical** to `tests/golden/<model>/{…}` over
> all 78 corpus models. **Stronger gate (master Step 8.7 / Stage J):** the emitted
> `pan.c` must `cc -O2`-compile and produce the same verdict + state/transition
> counts as the oracle.
>
> **Pass criterion for every functional step:** the byte-exact `corpus_gen` golden
> diff for the target model is clean, plus a focused unit test where the bug is
> latent. `FLOOR_{PAN_T,PAN_M,PAN_B,…}` only ever rise, in a **separate commit** from
> generator logic.

---

## STATUS (2026-06-25, session 3) — verified against git + corpus

**Corpus gate (re-run live this session — `cargo test -p spin-pangen --test
corpus_gen`):**

| File | Match | Δ this session | Notes |
|---|---|---|---|
| `pan.p` | **78/78** ✅ | — | invariant BFS_PAR template (8.1b) |
| `gen.txt` | **77/78** ✅ | — | 78th (patterns.pml) is an oracle quirk: a malformed `!R& X(...)` formula leaks a token id; correctly **not** reproduced |
| `pan.t` | **30/78** | +2 (28→30) | + **sat.pml** (#1 case_cache fix) + **life.pml** (Batch D) |
| `pan.m` | **27/78** | +1 (26→27) | + **life.pml** (Batch D) |
| `pan.b` | **28/78** | +1 (27→28) | + **life.pml** (Batch D) |
| `pan.h` | 0/78 whole-file | — | **H1-H4 prefix 68/78** (`panh_section` gate); H5+ not emitted |
| `pan.c` | 0/78 whole-file | — | **C1-C6 prefix 78/78** (`panc_section` gate); C7+ not emitted |

`FLOOR_PAN_T/M/B = 30/27/28`, `FLOOR_PAN_P = 78`, `FLOOR_GEN_TXT = 77`,
`FLOOR_PAN_C/H = 0` (whole-file). `./run-tests.sh` = **ALL CHECKS PASSED** (incl. the
LTL oracle-differential fuzzer; the exact match/skip count varies by timeout/blowup
across runs — ~2494-2495/2495 — so it is not a stable plan fact, only "fuzzer green").

**Commits this session (`01431fe..HEAD`, verified):**

| Commit | Step | Effect |
|---|---|---|
| `09c72d5` | 8.B (#1) | `case_cache` `.`(Nop)/GOTO real transition (un-stub) |
| `004ed23` | 8.B | raise `FLOOR_PAN_T` 28→29 (sat byte-exact) |
| `5cb085c` | 8.C (#5) | logval `withprocname` for index-expr locals |
| `fcc406f` | review | session-2 codex review + remediation plan |
| `9e437df` | 8.D0 | restore d_step infra (life pan.t byte-exact) |
| `1f363eb` | 8.D0 | raise `FLOOR_PAN_T` 29→30 (life pan.t) |
| `4a0e06c` | 8.D1 (#1) | merge-fold walks through control flow (life pan.m/pan.b) |
| `b3f7e4f` | 8.D1 | raise `FLOOR_PAN_B` 27→28 (life pan.b) |
| `a00a027` | 8.D1 (#2) | d_step putCode ordering (life pan.m byte-exact) |
| `742a47c` | 8.D1 | raise `FLOOR_PAN_M` 26→27 (life pan.m) |
| `e404da4` | review | Batch D codex review + remediation plan |

**The 10→? fully-matching models** now include `life.pml` on all three of
pan.t/m/b — the **first d_step + merge-chain-through-control-flow + logval model** to
go byte-exact. `sat.pml` is byte-exact on pan.t (its pan.m/pan.b still diverge —
whole-file needs Stage C/G).

---

## What landed this session — done steps & the corrected record

### Sub-issue #1 (merge-chain through control flow) — RESOLVED, **not where the prior plan predicted**

> **CORRECT THE RECORD.** The cluster sub-plan framed Batch B.1 as "edit the
> `fsm.rs` merger; **very high risk**; the exact line mis-computing life's merge facts
> was isolated by neither draft." **That framing was wrong.** The merge *facts* in
> `fsm.rs` were already byte-correct — proved by the
> `life_init_control_flow_merge_facts_match_golden` characterization test (B.0's dump
> hand-derived from the golden's `/* m: */` annotations matched the Rust
> `MergeFacts::analyze` output verbatim). **The bug was in two consumers, not the
> merger:**
>
> 1. **`case_cache` stubbed nominally-unreachable `.`(Nop)/GOTO states**
>    (`pant.rs`) as `settr(0,0,0,0,0,…)` instead of C's real transition. C's
>    `pangen2.c:1700-1705` special-cases the "mhs/pakula example" — `casenr=1; j=a;
>    goto haveit` — emitting the real `settr(e->Seqno, status&ATOM, a, 1, 0, "` and
>    returning `casenr > 0` (so `put_el`'s tail appends the comment + `/* m: */` +
>    `reached`). **Fix → sat.pml byte-exact pan.t** (commit `09c72d5`).
> 2. **The merge-fold chain walk followed a goto's RAW `nxt` target instead of
>    `huntele`ing toward `stopat`.** The three chain walkers (`case_cache`'s fold
>    loop, `nrhops`, `lastfirst`) now share `next_el(g, eid, stopat)`
>    (`pant.rs:863`), which returns `nxt` unless it is a goto, in which case it
>    `huntele`s toward `stopat` — matching C's shared `more:` walk
>    (`pangen2.c:1492-1500, 1622-1629, 1796-1801`). **Fix → life pan.b byte-exact +
>    the `print_board` folds in pan.m** (commit `4a0e06c`).

**Evidence:** sat.pml/pan.t:48 == the asserted `settr(11,0,13,1,0,".(goto)", 0, 2,
0); /* m: 13 -> 0,14 */`; life pan.b byte-exact; life pan.m through `case 21` (the
`x=(x+1)` fold, `(0:46:1)`). The risk was real but resolved cleanly without touching
`fsm.rs`'s merge analysis. **`has_lab` was a red herring for #1** — the
`case_cache` consumer was correctly keyed all along.

### Sub-issue #5 (logval withprocname) — DONE (Batch C / step 8.C, `5cb085c`)

- `NameStyle` trait in `comment.rs` + `WithProcname` styler in `putstmnt.rs`; array
  **index locals** in a `logval(...)` label render `ctx:x` (e.g. `:init::x`), PREDEFs
  (`_pid`) verbatim, **struct fields not prefixed**. Mirrors C's `withprocname`
  (`pangen2.c:2973`/`3178`/`3386-3399`).
- **All session-2 review fixes applied** (per `…-session2-review-plan.md`): §1
  explicit `predef_kind` check before symbol lookup; §2 field-position correctness
  (`NameStyle::put_field` so fields are `simplify`d, never prefixed — verified at
  `comment.rs:155` `put_varref_pos(field_pos)`); §3 dedup of `logval_name` base-var
  onto the shared styler; §4 doc-comment fix. §5 (whole-label terse `putstmnt`) was
  **REJECTED-as-premature** and recorded as a documented known-divergence (latent;
  no corpus model has a unary/ternary/special op inside a logval array index).
- **Latent activation:** life.pml is the witness, but it only goes green once #1 + #2
  also land — which they now have.

### Batch D (d_step) — DONE: life.pml byte-exact on ALL of pan.t/m/b (`9e437df`…`742a47c`)

- **D.0** restored the d_step infrastructure: `put_dstep` + `DStep` dispatch
  (`pant.rs`), `dstep.rs` (`putcode`/`put_code` port of C's `putcode`/`putCode`,
  with `Sourced`/`Dested`/`Mopup`/`FirstTime` label bookkeeping), GenCode-mode hooks
  in `putstmnt.rs`, and `has_lab`-on-do-break-targets in `spin-flow/src/build.rs`
  (codegen-only — sim ignores `has_lab`; verified `cargo test -p spin-sim` green).
  → life pan.t byte-exact (the single `/*->*/` D_ATOM settr).
- **D.1** fixed two things to get life pan.m/pan.b byte-exact:
  1. The merge-fold (= #1 consumer fix above).
  2. The putCode ordering, via **two sub-fixes**: (a) `spin-flow` now freezes each
     branch option's `extent` to its **true body-end** before the if/do join becomes
     its `last` (C's `h->this->extent`, `build.rs`); (b) the exit-label condition
     matches C `dstep.c:299-300` (`FirstTime(nxt) && (!DONE2(nxt) || !D_ATOM(nxt))`,
     `dstep.rs:137`). `bno` increments in encounter order matching the golden.
- **D.2** satisfied: life's d_step ends in `if/fi` → no trailing break, no escaping
  goto → `Mopup` is a no-op on life's bytes; the stub matches (verified).

### A3 (scan_seq goto-out-of-atomic) — DEFERRED, and split A3a/A3b (gpt-5.5 Major 3.2)

The correct gen-time formulation is **structural set-membership**: our `scan_seq` runs
**after** `spin-flow` links the atomic body's `last.nxt` to the post-atomic
continuation, so naive nxt-reachability gives both false negatives and false positives
(cluster §1). Own-set = each (sub)sequence's `frst..=last` + child seqs bounded by
`last`; resolve a goto to its **direct label target** (treating a `Break` as a
destination, not following its `nxt`); mark global iff target ∉ own-set.

**Two directions, with DIFFERENT validatability** (corrected per the critique — the
prior claim that life/sort confirm *both* was overstated; `rg '\bgoto\b' Examples/sort.pml
Examples/life.pml` finds **no source-level goto** in either — both have only `break`s):
- **A3a — internal break stays local (g=0):** validatable on **sort/life** goldens
  (sort's `:init:` atomic has `do … break … od`). Land it with sort's XU step (Batch E).
- **A3b — escaping goto-out-of-atomic forces global (g=1):** **no corpus activator
  exists.** Keep latent with a focused unit test that pins the *shape* (do **not** raise
  any FLOOR or claim corpus validation from it); land for real only when a model with a
  goto escaping an atomic is added.

The committed code keeps the safe no-goto-out behavior with a doc note; the A2
`force-AllGlobal` stand-in is valid only while the atomic mark is uniform, which A3
preserves. (NB: drop the prior "sort's atomics-with-gotos" phrasing — it is false; sort
has atomics-with-*breaks*.)

---

## Overall Phase-8 STATUS roll-up (master-plan scope)

**Stage-level (✅ done · 🟡 partial · ⬜ not started):**

| Stage | Step(s) | Status |
|---|---|---|
| 0 wiring | 8.0 | ✅ |
| A emit (ntimes, pan.p, transcription guard) | 8.1a/b/c | ✅ |
| B gen.txt (empty path) | 8.2 | ✅ (echoes ride 8.I0) |
| C pan.h preamble + flags (H1-H4, prefix 68/78) | 8.3/8.3b | ✅ |
| C pan.h H5-H6 (per-proctype state inventory) | 8.4 | ⬜ |
| C pan.h H7-H9 (P-structs, state-vector, Head*) | 8.5 | ⬜ |
| D pan.c head (C1-C6, prefix 78/78) | 8.6 | ✅ |
| D pan.c C7 (Air/procname/Btypes) | 8.7 | ⬜ (gated after C9) |
| D pan.c C9 (src/reached) | 8.8 | ⬜ (walker-coupled; resequenced after E) |
| F merge annotation (always-on side-table) | 8.F0 | ✅ |
| E walker scaffold | 8.E0 | ✅ |
| E CONST/NAME/unary/binary/ASGN+undo | 8.E1-8.E3 | ✅ |
| E `'c'`/ELSE | 8.E4 | ✅ |
| E ASSERT | 8.E5 | ✅ |
| E PRINT (PRINTM gated) | 8.E6 | 🟡 |
| E `.`/BREAK/GOTO/`@` | 8.E7 | ✅ |
| E if/do options (`put_seq`/`put_branch`/`DONE`/`has_lab`/`put_sub`) | 8.E8 | ✅ |
| E RUN→addproc (SET_P/priority ⬜) | 8.E9 | 🟡 |
| E send async (sorted `!!`/rendezvous `u_sync` ⬜) | 8.E10 | 🟡 |
| E recv async store-form (`??`/poll/`_`/eval/XU ⬜) | 8.E11 | 🟡 |
| E LEN/FULL/EMPTY/… (incl. `q_R/S_check`) | 8.E12 | ⬜ |
| E remote/PC_VAL/ENABLED/TIMEOUT | 8.E13 | 🟡 (renderers exist, untested) |
| **E atomic/d_step** | 8.E14 | ✅ (atomic ✅; **d_step ✅ this session**) |
| E comment/comwork sweep | 8.E15 | 🟡 |
| E settr tpe0/tpe1 + I_GLOB | 8.E16 | 🟡 |
| E trace/notrace event-map (leader_trace) | 8.E17 | ⬜ |
| F data-flow (`dead`/`use`) | 8.F1 | ✅ |
| F full merger (`FSM_MERGER`) | 8.F2 | ✅ leaf-linear + multi-edge + **merge-chain-through-CF** |
| G pan.c runtime engine | 8.G1-8.G13 | ⬜ ALL |
| H pan.h tail | 8.H1 | ⬜ |
| I multi-claim/LTL gen.txt | 8.I0 | ✅ (77/78) |
| I spin-cli `spin -a` | 8.I1 | ⬜ |
| I corpus_gen gate | 8.I2 | ✅ |
| J verdict gate | 8.J1 | ⬜ |

**Per-file byte-exact roll-up:** pan.p 78/78 and gen.txt 77/78 are **closed**. pan.t
30/78, pan.m 27/78, pan.b 28/78 are the **active transition-table front** (Stage E/F
work). pan.h and pan.c whole-file remain at **0/78** (prefix-only) because their
tails (H5-H12, C7-C20) need the per-proctype struct/state-vector/runtime-engine
sections (Stages C-tail, G, H) — those are **larger but lower-risk** (template-heavy,
structural), and are explicitly **out of the cluster's batch front**.

---

## Revised next-steps — dependency-ordered

> **Recommended PRIORITY (not a strict dependency chain — gpt-5.5 Major 1.1/1.2/4.1):**
> **Batch E (XU) is the top lever** (broadest corpus reach: 9 xu models incl. sort).
> **Batch F (merger=0/pathfinder) and Batch G.1 (pure merge-walker dedup) are
> INDEPENDENT of E** — F is gated only on `merger==false`, G.1 is a byte-identical
> refactor; both may run before, after, or parallel with E. Only **E.1→E.2→E.3** is a
> true internal ordering, and **E must precede sort/A3a becoming useful goldens.** A3a
> rides Batch E/sort; A3b stays latent (no activator). The Stage C-tail / G / H / J
> master-plan work is the bulk remainder, parallelizable and lower-risk.

### Dependency graph (edge types distinguished — gpt-5.5 Major 4.1)

Edges: `=>` must-precede-for-behavior · `~>` must-precede-for-this-model-to-be-a-useful-golden
· `∥` independent (corpus byte-identity is the only gate).

```
[DONE this session]
  #1 merge-chain-through-CF ─┐
  #5 logval withprocname    ─┼─> life pan.t/m/b ✅ (Batch B/C/D)
  #2 d_step putCode order   ─┘
  has_lab (do-break-target) ─> life d_step ✅

[NEXT — top priority]
  Batch E (XU):  E.1 xu flag + typed ChannelFacts (+ facts.rs scan_seq_chans
                     Unless/For asymmetry — channel-fact cleanup belongs HERE, not G)
                   => E.2 has_global XU clause (g-flag; reshapes sort merge chains)
                     => E.3 has_xu forward emission (q_R_check/q_S_check)
                       ~> sort pan.t/m/b byte-exact
                       ~> leader0/cambridge/snoopy/dtp/leader_trace + LTL/{leader,
                          leader_pre,pftp}  (9 xu models; gate & raise FLOORs per-model)
                   includes: D-review T1.1 (recv/send GenCode bailout + skip-backup, #5) @E.3
                   ~> A3a (internal-break g=0) validated on sort/life

[INDEPENDENT of E — run anytime, corpus proves no-op]
  Batch F (merger=0) ∥ E:  F.1 #else #define tr_2_src prelude, THEN context-specific
                              settr-tail blurb/tr_map helpers
                            => F.2 provided(...) tail
                              ~> pathfinder pan.t (advanced merger=0 form)
                   includes: D-review T3.4 tr_map piece (same code path)

  Batch G.1 ∥ E:  one merge_chain(stopat) iterator (dedup case_cache/nrhops/lastfirst).
                  PURE refactor, corpus byte-identical — gate is byte-identity, NOT E
                  completion. (Only churns if E is mid-flight in the same functions.)

[LATER — needs an activating model]
  Batch G.2 (separate commits from G.1; bundle only by Walk-scope):
                  bno cross-d_step scope (T1.3) + multi-d_step DONE2/label scope (T2.2)
                  — LATENT, needs a 2+-d_step model to flip.

  T3 hardening (lowest priority — rejection-correctness, not generation):
                  T1.2 IF/DO-headed d_step + full putcode head switch
                  T3.1 filterbad legality · T3.2 nested-block recursion
                  T3.3 OkBreak/Mopup break-dest · T3.4 (put_escp/m_loss tail)

[BULK REMAINDER — master-plan Stages, parallel/independent]
  Stage C-tail (8.4/8.5: pan.h H5-H9) · Stage G (8.G1-G13: pan.c engine)
  Stage H (8.H1: pan.h tail) · 8.E17 (event-trace) · 8.I1 (spin-cli) · 8.J1 (verdict gate)
```

### Batch E — XU exclusive channels (#3) — the next big lever (9 xu models incl. sort)

> **The dominant remaining diff for sort.** `xr`/`xs` exclusive channels reshape
> `has_global` → the merger, and `has_xu` adds `q_R_check`/`q_S_check` forward
> emission. `has_lab`-on-do-break already landed (life's d_step needed it; sort's
> `:init:` atomic uses it too). **Corpus reach (corrected — gpt-5.5 Major 3.1):** the
> manifest pulls from `Examples/` AND `Examples/LTL/`, so the prior `Examples/*.pml`
> grep undercounted. Scanning `tests/corpus/MANIFEST.txt` for `^\s*(xr|xs)\b` gives
> **9 models**: `sort`, `cambridge`, `dtp`, `leader0`, `leader_trace`, `snoopy`,
> `LTL/leader`, `LTL/leader_pre`, `LTL/pftp` (goldens exist for the last three). E may
> flip several; **gate per-model and raise FLOORs only for the ones that actually
> flip.** The `xu==0` strict-no-op guard therefore covers the **~69 non-xu manifest
> models**, not "non-xu among 6". Compute the sets from the MANIFEST, never `Examples/*.pml`.

- **E.1 — model the `xu` flag + typed channel facts (+ channel-fact cleanup).**
  - `Stmt::Xu { is_send, chans }` already parses. Add a per-channel `xu` flag
    (pangen side-table keyed by channel symbol id — keeps `spin-sym` stable,
    master-D style) + a model-level `has_xu` in `ModelFacts`. **Fold review B2 here:**
    replace the fragile `with_chans` builder with a typed `ChannelFacts { mpars,
    u_async, u_sync, has_xu, … }` required at `PutCtx` construction. **Keep
    `ChannelFacts` a plain, immutable precomputed *facts value*** (gpt-5.5 Minor 5.1):
    do NOT push XU/symbol-lookup logic into `putstmnt` beyond a small query API —
    that preserves C-oracle traceability and keeps `spin-sym` stable.
  - **Also fix the `facts.rs scan_seq_chans` Unless/For asymmetry HERE** (gpt-5.5
    Major 3.3 — it is channel-fact collection, not a Batch-G simplicity item):
    `scan_seq_chans` handles `Unless`/`For` at the sequence level (`facts.rs:154-160`)
    but `scan_seq_chans_stmt` omits them (`facts.rs:172-179`). Own commit, gated
    byte-identical if no corpus model activates it.
  - *C oracle:* `xu` bits `XS`/`XR`/`XX` (`spin.h`); `has_xu` model flag.
  - *Target:* sort + a 2-line `xr ch;`/`xs ch;` unit test. *Latent.*

- **E.2 — `has_global` XU clauses (the `g`-flag fix).**
  - *C oracle:* `pangen2.c:2288-2295` — send global unless `(xu&(XS|XX))==XS`; recv
    unless `(xu&(XR|XX))==XR`. *Rust:* `globals.rs` send/recv arms (currently
    hard-coded "always 1" — verified at `globals.rs:201-202` comment "With no
    `xr`/`xs` exclusivity (xu == 0) this is always 1") consult the E.1 flag. **This
    also reshapes sort's `left`/`middle` merge chains** — same step, since
    `has_global` feeds `eligible`/`canfill_in` in `fsm.rs` (XU-driven, not a separate
    bug; the #1 fix proved the `case_cache` consumer is correctly keyed, so XU
    flowing through `has_global` is the only remaining input).
  - *Target:* sort pan.t `g`-flags. *Risk:* medium-high — the **xu==0 path must be a
    strict no-op**; assert corpus byte-identical for all non-xu models before raising
    any FLOOR.

- **E.3 — `has_xu` forward emission (`q_R_check`/`q_S_check`).**
  - *C oracle:* `pangen2.c:2508-2565` (LEN/FULL/EMPTY + q_R/S_check), send
    `2597-2607`, recv `2751-2796`, gated `has_xu && !terse && !TestOnly`; runtime
    helpers in the templates. *Rust:* `putstmnt.rs` recv/send forward path.
  - **Fold D-review T1.1 here** (review #5): route the send/recv block-check through
    `bailout` (C `Bailout(fd, ";")` `pangen2.c:2616`; recv `2787-2788`) and **guard
    the recv-target backup with `if !gen_code`** (C `if (!GenCode)` `pangen2.c:2864`)
    — mirror the existing ASGN guard at `putstmnt.rs:541`. **Load-bearing check:** the
    non-GenCode `bailout(b, ";")` must reproduce the current `"))\n\t\t\tcontinue;"`
    byte-for-byte (assert the existing `send_async_emits_qfull_and_qsend` /
    `recv_store_emits_qlen_and_qrecv` unit tests stay byte-identical — every send/recv
    in the whole corpus flows through these functions).
  - *Target:* sort pan.m. *Delta:* **sort → byte-exact (+1/+1/+1)** once E.1-E.3 +
    has_lab land (separate FLOOR commit). Re-run the xu-model list; raise FLOORs only
    for the ones that actually flip.

- **A3 rides here.** Validate the gen-time set-membership `scan_seq` goto-out rule on
  sort (and life) goldens, not contrived unit tests. Bundle into the step where
  sort's atomics-with-gotos go byte-exact.

### Batch F — `merger=0` source-annotation (#4) — pathfinder

> The **only** `merger=0` model: `has_provided` forces `merger=0` (D7b,
> `main.c:1188-1190`). Corpus `provided` models: **pathfinder** (genuine) +
> **rtos1** (comment only — not a real `provided`). Pathfinder is therefore the sole
> `pan.h` without `#define MERGED` and the only fully-expanded (non-merged) pan.t.

- **F.1 — non-merged source-annotation (`blurb`/`tr_map`/`tr_2_src`).**
  - *C oracle:* `blurb` `pangen2.c:19-20` (`/* file:ln */`, `!merger` only), `tr_map`
    `21-22` (`tr_2_src(m,"file",ln)`, `!merger` only), `tr_2_src` def/define
    `522-533,563`, merge-skip disabled when `merger=0` `1690`. *Rust:* `pant.rs`
    settr tails (`put_el`/`put_seq`/`put_sub`) emit blurb + `tr_2_src` when
    `!merge.merger` (already a `MergeFacts` field — thread it); add the pan.t T1
    `#else #define tr_2_src(m,f,l)` block; ensure no element is merge-skipped when
    `merger=0`.
  - **Fold D-review T3.4 here** (review #9): the `tr_map(uniq-1, e)`
    (`pangen2.c:1241`) settr tail is the **same `tr_map`/`blurb` work** — don't
    duplicate.
  - *Risk:* medium — `blurb` newline/`\t\t` placement is byte-exact and **differs per
    settr context** (`pangen2.c:1956,2032,2066,1265,1275,1279`). **Guardrail (gpt-5.5
    Minor 5.2):** port the `#else #define tr_2_src` pan.t prelude FIRST, then add
    context-specific settr-tail helpers only at the C sites that emit them — do **not**
    centralize placement into one helper until all pathfinder pan.t diffs are understood.

- **F.2 — `provided(...)` tail.** pathfinder's pan.t tail includes the
  `int provided(int II, …)` helper. *Rust:* pan.t tail emitter.
  - *Delta (F.1+F.2):* **+1 pan.t** for pathfinder; **verify pan.m before raising**
    (whole-file pan.m needs Stage C/G, out of this front). *Risk:* medium-low,
    pathfinder-only.

### Batch G — simplicity sweep (G.1 INDEPENDENT of E; G.2 needs an activator)

> **Corrected (gpt-5.5 Major 1.2 / Minor 1.3):** G.1 is a PURE byte-identical refactor
> whose gate is corpus byte-identity, **not** E completion — E changes merge *facts*
> (XU-aware `has_global`), not the three consumer *traversal algorithms*, so G.1 can run
> before/after/parallel with E. Keep G.1 and G.2 as **separate commits** (different
> surfaces: G.1 is the `pant.rs` merge-walkers; G.2 is `dstep.rs` state ownership). The
> `facts.rs scan_seq_chans` asymmetry **moved to E.1** (channel-fact work, not here).

- **G.1 — collapse the three merge-chain walkers onto one iterator** (D-review T2.1,
  review #11). The `stopat` threading just added to `next_el` makes the dedup natural:
  `case_cache`'s fold loop (`pant.rs:663-694`), `lastfirst` (`pant.rs:795-803`),
  and `nrhops` (`pant.rs:889-904`) all share `next_el(g, eid, stopat)` but each
  re-implements the stop-at / bad-hop loop. Introduce one `merge_chain(g, merge,
  start, stopat)` iterator (forward) + a reverse-collect helper for `lastfirst`.
  Put the `huntele`/`stopat`/bad-hop rule in exactly one place. **Pure refactor,
  corpus byte-identical — own commit, gate is byte-identity.**
- **G.2 — bno + multi-d_step label scope** (D-review T1.3 + T2.2, reviews #8, #7).
  Lift `bno` from per-`Dstep` to `Walk` scope (mirror how `uniq` is a `Walk` field) —
  C's `bno` is a function-`static` in `putCode`, continuing across **all** d_steps in
  the file; Rust currently resets it per `put_dstep`. Persist the exit-label set (the
  `Special==2` survivors of `Mopup`) at `Walk` scope across `put_dstep` calls so a
  later d_step's exit-label check sees the earlier emission. **LATENT** (life has one
  d_step → first `bno`=0 either way); needs a 2+-d_step model to flip. **Separate
  commit from G.1** (gpt-5.5 Minor 1.3 — different surface: `dstep.rs`/`Walk` state, not
  the merge-walkers); pin with a focused latent unit/golden test when an activator lands.
- **G.3 — naming/marker readability** (D-review T2.3, review #10) — *optional, low
  value.* Named consts for the `/* 1 */`/`/* 2 */`/`/* 3 */` exit-label markers (which
  are **byte-exact required output**, not internal comments) + a Rust↔C method
  cross-ref doc table. **Do NOT rename `putcode`/`put_code`** away from the C names —
  oracle-traceability is a stated migration value. No output change.

### T3 hardening — lowest priority (rejection-correctness, not generation)

All LATENT (no corpus model exercises any). **Policy (gpt-5.5 Minor 4.2):** a focused
unit test IS appropriate to pin latent behavior now; what you must **not** do is *raise
a FLOOR or claim corpus validation from a unit test alone* — the real corpus golden (a
new activating model) is required before declaring the item done/validated:

- **T1.2** — IF/DO-headed d_step + the full `putcode` head switch (D-review reviews
  #1/#2). `collect_guards` is a `false` stub (`dstep.rs:323`); the head `match` only
  handles `'c'`/`IF`. Port `CollectGuards` (`dstep.c:146-202`) + complete the head
  switch (`dstep.c:212-277`). **Needs a NEW corpus model with an if/do-headed
  d_step** (none today). Also wire `set_nextlab0` (correctly dead for life — its
  guards are all Level≥1; see D-review REJECTED note) here.
- **T3.1** — `filterbad` legality checks (D-review review #4): C rejects illegal
  d_step contents (run in assert/print, remote refs, `@` termination, nested
  `d_step`/`atomic`) with a fatal; Rust silently renders. Diagnostics gap, not a
  byte gap — corpus is all-valid input.
- **T3.2** — nested NON_ATOMIC/block recursion inside a d_step (D-review review #3):
  split the `Seq` arm — `Block` → recurse `put_code`; `Atomic|DStep` → route to T3.1
  fatal.
- **T3.3** — `OkBreak`/`Mopup` break-dest + escaping-goto diagnostics (D-review
  review #6): port the full `Mopup` (`dstep.c:51-90`) + `OkBreak` (`pangen2.c:
  1215-1219`). LATENT (life's d_step ends in `if/fi`, no break/escape).
- **T3.4 (remainder)** — `put_escp` (d_step wrapper unless-escape; no corpus d_step
  has `unless`) and `+delta_m` (message-loss send-headed d_step; no `-m` corpus run).
  (The `tr_map` piece of T3.4 rides Batch F.)

### Bulk remainder — master-plan Stages (parallel, lower-risk, independent of the front)

These are **not** part of the cluster batch front but are required for whole-file
parity. They are template/structure-heavy (Med risk at most), parallelizable with a
single owner for shared counters (`uniq`/`Unique`/`Pid_nr`/`multi_oval`/source-skip):

- **8.4 / 8.5 (pan.h H5-H9):** per-proctype `_nstatesN`/min/max/`_endstateN`,
  `T_ID`/`_T5`/`_T2`; P-structs (`put_ptype` `blog`-sized bitfields), state-vector,
  `Head0`/`Header`/`Header0`/`Head1`. Unlocks **pan.h whole-file** (currently 0/78).
- **8.8 (pan.c C9) + 8.7 (C7):** `dumpsrc`/`dumpskip` → `src_lnN`/`src_fileN`/
  `reachedN`; resequenced **after** the walker (the `reachedN[]` arrays are
  `putskip`-coupled — 65/78 goldens carry a non-zero entry, so the array is not
  defaultable; C7 follows C9 in file order so it is likewise gated). Unlocks
  **pan.c whole-file** progress beyond the C1-C6 prefix.
- **Stage G (8.G1-8.G13):** the pan.c runtime-engine bulk — `gencodetable`,
  `active_procs`, `Dfa`/`Xpt`, `genaddproc`, `genother` (incl. `iniglobals`),
  `gensvmap`, `genaddqueue`, `genunio`, `genconditionals`, `c_wrapper`, `c_chandump`,
  `t_id_lkup`. Mostly template arrays + structural tables.
- **Stage H (8.H1):** pan.h tail (H10-H12: queue structs, move macros, `NTRANS`,
  `Head1`, end guard).
- **8.E17 (event-trace):** `leader_trace.pml`'s `notrace` block — `EVENT_TRACE`/
  `endevent`/`NEGATED_TRACE` defines + the event-process claim path. In-corpus
  (review2 CRITICAL-1), not deferred. **Note overlap with Batch E:** leader_trace
  also uses `xr`/`xs`, so its XU path lands with Batch E but its trace path is 8.E17.
- **8.I1 (spin-cli `spin -a`)** + **8.J1 (verdict gate):** wire the CLI and the
  `cc -O2`-compile-and-compare backstop. 8.J1 is the deepest safety net for the
  pan.b undo correctness that byte-matching alone can hide.

---

## Guardrails (unchanged — re-stated for the front)

- **FLOORs only rise, in their own commit; never raise a FLOOR and change generator
  logic in the same commit.** (`FLOOR_PAN_T/M/B = 30/27/28` today.) **The ratchet only
  asserts the aggregate count — so a change could swap *which* model matches while
  holding the count (gpt-5.5 Minor 6.3).** Therefore: for every FLOOR raise, **name the
  exact model + artifact that flipped** in the commit message, and run a first-diff check
  on that named model before raising.
- **`spin-flow` is sim-shared.** Any `crates/spin-flow/` edit (the `has_lab` fix,
  the `extent`-freeze, any future one) must keep `cargo test -p spin-sim` green. The
  `has_lab` bit and the d_step `extent` are **codegen-only** (sim ignores both —
  verified: `extent` is read only in `build.rs` build-time + `dstep.rs`, **zero**
  refs in `spin-sim`). Re-verify on each flow change.
- **Emission order is load-bearing (D3).** `put_sub`/`put_dstep`/`case_cache`
  interleave pan.t/pan.m/pan.b and advance shared counters
  (`uniq`/`multi_oval`/source-skip). Port statement-by-statement; **never
  batch-reorder.**
- **A2 stand-in:** `force-AllGlobal` is valid only while the atomic mark is
  **uniform**; A3 (set-membership) keeps it uniform. The faithful end-state is a real
  per-element `I_GLOB`/`mark_seq` pass — documented follow-up, not a silent
  divergence.
- **xu==0 strict no-op (E.2/E.3):** `has_global` is widely consumed; the XU clauses
  must be a strict no-op for every non-xu model. Assert corpus byte-identical for all
  non-xu models before raising any FLOOR.
- **Per-step debug harness (recommended, not committed):** a throwaway test that
  generates one model and prints the first divergent `pan.{t,m,b}` line vs the golden
  (the technique that isolated #1's two consumer bugs and B.0's merge-fact dump). For
  XU, dump `has_global` per send/recv element for sort and compare to the golden's
  settr `g` flags.
- **Verification (every functional step):**
  ```sh
  cargo test -p spin-pangen
  # the headline goes to STDERR (eprintln!), so 2>&1 is REQUIRED before grep
  # (gpt-5.5 Major 6.1 — without it the pipe exits 1 / shows nothing):
  cargo test -p spin-pangen --test corpus_gen -- --nocapture 2>&1 | grep "gen corpus"
  cargo test -p spin-sim          # only if crates/spin-flow changed
  ./run-tests.sh                  # per milestone (fmt + clippy -D warnings + workspace tests + LTL fuzz)
  ```
  **Byte-exact corpus gate is the pass criterion.** Compute xu / non-xu model sets from
  `tests/corpus/MANIFEST.txt` (it includes `Examples/LTL/`), **never** `Examples/*.pml`.

---

## Definition of Done (front + master roll-up)

**Cluster front (this plan's near-term):**
1. `cargo test -p spin-pangen` + `cargo test -p spin-sim` green.
2. **life.pml** byte-exact pan.t/m/b ✅ (DONE this session: merge + logval + d_step).
3. **sort.pml** byte-exact pan.t/m/b (has_lab ✅ + XU, Batch E); re-check the other **8**
   xu models (cambridge, dtp, leader0, leader_trace, snoopy, LTL/leader, LTL/leader_pre,
   LTL/pftp) and raise FLOORs per-model for any that flip.
4. **pathfinder.pml** pan.t advanced to the merger=0 form (whole-file pan.m/.b gated
   on Stage C/G).
5. `FLOOR_PAN_T/M/B` raised to reflect (3)+(4), each raise its own commit (naming the
   flipped model+artifact).
6. **A3a** landed (gen-time set-membership internal-break, validated on life/sort
   goldens); **A3b** (escaping-goto) pinned latent by unit test only (no activator).
7. (G.1) the three merge-walkers collapsed onto one `merge_chain(stopat)` iterator,
   corpus byte-identical; (G.2) bno + multi-d_step label scope lifted to `Walk`.

**Master roll-up (full Phase 8):**
8. `corpus_gen.rs` prints all seven per-file lines at **78/78**.
9. `bash tools/oracle/diff_all.sh target/release/spin gen-all` → `ALL MATCH`.
10. `./run-tests.sh` includes and passes the pangen corpus headline.
11. Generated verifiers `cc -O2`-compile and match oracle verdicts + state/transition
    counts for the full corpus in default mode (8.J1); flag-matrix
    (`-DSAFETY`/`-DBFS`/`-DBITSTATE`) as follow-up (master Step 10.2).

---

## C-oracle anchor index (re-confirm spans before porting)

| Concern | C file:line | Rust home |
|---|---|---|
| `case_cache` (merge engine: unreachable / continuation) — **#1** | `pangen2.c:1680-1873` (1700-1705 mhs/pakula) | `pant.rs::case_cache` (589) |
| merge-chain `more:` walk (huntele toward stopat) — **#1** | `pangen2.c:1492-1500,1622-1629,1796-1801` | `pant.rs::next_el` (863) |
| `putcode` entry / head guard / preamble | `dstep.c:204-312` | `dstep.rs::putcode` |
| `putCode` recursion (branch/break/goto/`.`/leaf) — **#2** | `dstep.c:315-424` (299-300 exit-label) | `dstep.rs::put_code` (156) |
| `Sourced`/`Dested`/`Mopup`/`FirstTime`/`CollectGuards`/`filterbad` | `dstep.c:24-202` | `dstep.rs` |
| `put_sub` (atomic / d_step head edges + settr) | `pangen2.c:1187-1283` | `pant.rs::put_sub` |
| `has_global` (XU clauses) — **#3/E.2** | `pangen2.c:2266-2360` (2288-2295) | `globals.rs::has_global_stmt` (186) |
| recv/send forward + `q_R_check` (has_xu) — **#3/E.3** | `pangen2.c:2508-2565,2597-2607,2751-2796` | `putstmnt.rs` send/recv |
| send/recv `Bailout` + GenCode skip-backup — **T1.1** | `pangen2.c:2616,2787-2788,2864` | `putstmnt.rs` (541 ASGN guard) |
| `blurb`/`tr_map` (merger=0); `tr_2_src` def/define — **#4/F** | `pangen2.c:19-22; 522-533,563; 1241` | `pant.rs` settr tails |
| `has_provided → merger=0` — **#4/F** | `main.c:1188-1190` | `MergeFacts.merger` |
| logval `withprocname` (recv/ASGN); `putname` arrays — **#5 ✅** | `pangen2.c:2973,3178,3386-3399` | `putstmnt.rs::logval_name` (793), `comment.rs::WithProcname` |
| `scan_seq` (goto-out clause)/`target`/`seq_has_el` — **A3** | `pangen2.c:2179-2232` | `pant.rs::scan_seq` |
| `FSM_MERGER`/`eligible`/`canfill_in`/`build_step` | `pangen5.c:122-362` | `fsm.rs` (facts byte-correct — verified) |
| `OkBreak`/`Mopup` — **T3.3** | `pangen2.c:1215-1219; dstep.c:51-90` | `dstep.rs::mopup` (309) |

### Target-model facts (verified)

| Model | Needs | First-diff anchor | Golden sizes (t/m/b) |
|---|---|---|---|
| life.pml | ✅ #1 merge + #5 logval + #2 d_step | DONE | 829/457/141 |
| sort.pml | has_lab ✅ + #3 XU (Batch E) | pan.t trans[2][1] `inp?biggest` g=1 vs 0 | 821/425/183 |
| pathfinder.pml | #4 merger=0 (Batch F) | pan.t ~line 18 `#else #define tr_2_src` | 820/155/87 |
| cambridge/dtp/leader0/leader_trace/snoopy + LTL/{leader,leader_pre,pftp} | #3 XU (Batch E may flip; 8 more xu models beyond sort — 9 total from MANIFEST) + (leader_trace: 8.E17 trace) | per-model | — |
