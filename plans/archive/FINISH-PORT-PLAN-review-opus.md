VERDICT: NEEDS_REVISION

_Reviewer: Opus-4.8 (max reasoning), read-only subagent, 2026-07-13. Review of
`plans/FINISH-PORT-PLAN.md`. (The agent stalled once on the infra stream-watchdog and
was resumed to emit this final review.)_

## Summary Assessment
The plan is well-structured, disciplined (NO-HACKS charter, corpus-guard-first, separate ratchet commits), and its milestone/finding coverage is complete and correctly mapped to the 5 live futexes MISMATCH rows. However, its highest-leverage, highest-risk item (M1, finding 010δ/013c) rests on a root-cause narrative that is **contradicted by the C oracle source**: the plan asserts C "treats the d_step as one atomic transition whose inner element has no chainable edge into the outer join," but `pangen5.c:846/850` prove C explicitly wires that edge and recurses into the d_step body. Both of M1's candidate fix directions are premised on this false model and, as written, would be unfaithful to C — a corpus-fit hack risk on the single most blast-radius-prone change. This must be corrected before M1 proceeds.

## Critical Issues

**C1 — M1 root cause contradicts the C source; both candidate fixes are premised on a false model of C's FSM (`plans/FINISH-PORT-PLAN.md:220-254`).**

The plan (and the finding it inherits, `HARNESS-FINDINGS.md:756-759`) states:
- "The port's FSM exposes a d_step's inner elements as chainable states with an edge into the outer convergence join" and
- "C treats the whole d_step as **one atomic transition** whose inner element has **no chainable edge** into the outer join, so C never `build_step`s into it."

This is false. `Src/pangen5.c:840-850` (`ana_seq`, the C FSM builder) for a `D_STEP` element does:
```c
} else if (... e->n->ntyp == D_STEP ...) {
    t = e->n->sl->this;        // d_step body sequence
    g = huntstart(t->frst);
    t->last->nxt = e->nxt;     // :846  inner-last -> the d_step's OWN successor (the outer join)
    To = g->seqno;
    FSM_EDGE(From, To, e);
    ana_seq(t);                // :850  RECURSE into the body -> inner elements ARE FSM states
}
```
So in C the d_step inner elements *are* FSM states, and the inner-last *does* get its `nxt` wired to the d_step's successor (the join). C does **not** treat the d_step as one opaque node. Consequently:

- Candidate 1 ("mirror how C's `t->last->nxt` for a d_step is not walked by the merger") is factually wrong — C sets `t->last->nxt` (:846) and walks it (`ana_seq(t)` :850; `FSM_MERGER` iterates every state).
- Candidate 2 ("mark d_step-inner elements so `eligible`/`build_step` refuses to recurse through them") is unfaithful — C's `eligible` (`pangen5.c:152-158`) does **not** special-case d_step-inner elements; an atomic inner element skips the `has_global` veto (`!(el->status&(2|4))` is false inside an atomic) and is therefore *eligible*. Marking them ineligible would diverge from C's own `eligible`.

The real mechanism keeping the join a `merge_single` in C almost certainly lives in `huntele` (`Src/pangen1.c:1229-1275`) — specifically its `.`/`GOTO` collapsing (`:1248-1253`) interacting with the atomicity-boundary guard `if ((o & ATOM) && !(g->status & ATOM)) return e;` (`:1266`) when the edge is derived from the inner-last (which carries `o & ATOM`) toward the non-atomic DO head. That is a `huntele`/edge-target faithfulness question, not an "expose the edge / mark ineligible" question. Because the plan's Steps 1-2 (instrument, then hypothesize) are sound, this is fixable — but the "Root cause" section and the two candidate mechanisms pre-bias the implementer toward a wrong, hack-prone fix. **Revise the M1 root-cause narrative to match `pangen5.c:846/850`, and replace the two candidates with the actual `huntele`/edge-derivation hypothesis to be confirmed by the instrumented decision-stream diff.**

Note the plan's *other* M1 C-side claims are correct and verified (see below); it is specifically the "why the port diverges" half that is wrong.

## Suggestions

- **S1 — M1 exit should require the multi-seed sim sweep, not just seed-1 78/78 (`FINISH-PORT-PLAN.md:275`).** I confirmed the pangen merger/FSM (`ana_seq`/`build_step`/`FSM_MERGER`) lives in `crates/spin-pangen/src/fsm.rs`, which is *not* the graph the sim walks (the sim uses `spin-flow`'s `FlowGraph`), so a fix confined to `fsm.rs` is sim-safe. But candidate-1-style wording ("when building the d_step sub-sequence") could tempt an edit in `crates/spin-flow/src/build.rs` (the d_step wrapper wiring at `build.rs:747`, `build_wrapper`), which *is* shared with the sim. Make M1 explicit: keep the fix in `spin-pangen` if possible; if any `spin-flow` change is needed, require `SIM_SEEDS=1,2,3,4,5,17,99` 546/546 in the exit, not just `sim 78/78`.

- **S2 — Strengthen M1 exit with a mechanism (not just bytes) proof.** Given C1, add to M1's exit an explicit requirement that the *re-derived* instrumented C decision stream matches the port's `DBG_MERGE` stream on the repro (the plan's Step 1 produces this diff but the Exit only checks output bytes + verdict). Byte-equality on drepper_mutex3/3b + a handful of probes could be reached by a `huntele` tweak that is right for the wrong reason; the decision-stream match is what proves faithfulness.

- **S3 — Doc staleness (non-blocking).** `HARNESS-FINDINGS.md:12-13` still states the albl baseline as "18 MATCH, 8 MISMATCH, 1 RUST-BAIL" while every bug A-F below it is marked FIXED and `tests/thirdparty/albl/manifest.tsv` confirms 27 MATCH / 0 MISMATCH. The plan's "0 MISMATCH" claim is accurate against the manifest; only the findings-doc header is stale. Fold this into M8.2.

## Verified Claims

- **M1 C-side merge_single/generic-case facts are CORRECT.** `eligible()` vetoes `DO` at `pangen5.c:142` (and `D_STEP` at :144). `FSM_MERGER`'s 1st scan sets `merge_single` when the target's first edge is not eligible (`pangen5.c:284-289`). `put_el`'s generic gate checks **only** `merge`/`merge_start` (`pangen2.c:1897`: `if (e->merge_start || e->merge) goto non_generic;`), so a `merge_single`-only element falls to the GOTO/`.` generic case (`:1907-1914`) emitting `settr(...,casenr=1,0,...)`. `merge_mark` is referenced at `pangen2.c:1689-1690` and `:1820`. All as the plan states.

- **Futexes MISMATCH→milestone mapping is CORRECT.** `manifest.tsv` shows exactly 5 MISMATCH: drepper_mutex3/3b (→M1), gustedt_mutex1/2 (→M2), drepper_mutex2 (→M3). Matches the plan's table and DoC item 3 ("0 MISMATCH after M1+M2+M3"). Baseline counts (5 MATCH / 5 MISMATCH / 6 ORACLE-REJECT futexes; 27/0/8 albl; 32/5/14 combined) are internally consistent and match the manifests.

- **Completeness: no open finding is missing.** Cross-checked HARNESS-FINDINGS open items and REMAINING-WORK §3: 010δ→M1, 011-sub→M2, 005#2-res→M3, §3.15-rem/§3.16/§3.13/§3.10→M5, FOUND_DIVERGENCES2 enabled/pc_value→M6.1, §3.17/§3.11→M6.2. Nothing the plan calls closed is actually open per the manifests.

- **M2 refs verified.** `dstep.c:36-49` (`Dested`/`LastGoto`), `:204-293` (`putcode`), `:216-219` (NON_ATOMIC + justguards), `:276` (`/* default %d */`), `:285` (NON_ATOMIC reached-block) all match the plan's citations; the "goto-to-immediate-successor suppression" framing is consistent with the `Dested`/`Mopup`/`LastGoto` machinery.

- **Milestone sequencing is sound.** M1 (spin-pangen fsm.rs/pant.rs/dstep.rs) ∥ M3 (spin-flow build.rs) — no file collision, correct. M2 (dstep.rs/pant.rs) genuinely collides with M1 on both files; the plan correctly flags "serialize edits." Out-of-scope exclusions (separate compilation, `-m`/`-r`/`-o*`, `-t` guided trail, `-DSAFETY`/`-DBFS`/`-DBITSTATE`) are all gated behind absent CLI flags and are defensibly unreachable from default `spin -a`.

- **Factual accuracy of line refs is high.** Spot-checked `pangen5.c:142`, `pangen2.c:1897`, `pangen2.c:1689-1690`/`1820`, `dstep.c:40-48`/`276`, `pangen1.c:1229` (`huntele`) — all correct. The only inaccuracy is interpretive (C1), not citational.

(Note: reviewer stopped mid-verification of `huntele`'s exact atomicity-boundary behavior; C1 stands on the confirmed `pangen5.c:846/850` evidence regardless of that remaining detail.)
