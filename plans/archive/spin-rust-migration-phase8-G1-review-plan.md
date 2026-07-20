# Batch G.1 Review — Remediation Plan

Subject: commit `588849f` — "collapse 3 merge-walkers onto one `MergeChain` iterator"
(file `crates/spin-pangen/src/pant.rs`). Review source: codex/gpt-5.5 review at
`plans/spin-rust-migration-phase8-G1-review.md`, independently cross-verified by the
Opus-4.8 orchestrator against the C oracle `Src/pangen2.c`.

**Overall verdict: the refactor is PROVABLY faithful — not a hack, no byte divergence
introduced by G.1.** The new `MergeChain` iterator preserves the processed-step set for
all three original consumers (`case_cache` merge loop, `nrhops`, `lastfirst`), including
the `seqno==stopat && merge==0&&merge_single==0` edge case. Both codex findings are
PRE-EXISTING, LATENT (bad-hop path, not exercised by the corpus). There is nothing that
must change for G.1 to be correct.

---

## Verified baseline (do not regress)

These properties were proven against the C oracle and MUST hold after any future edit:

1. **Stop-check order** — `MergeChain::next` (pant.rs:1000-1012) checks `seqno==stopat`
   FIRST, then bad-hop (`merge==0 && merge_single==0`). This matches all three C
   originals on the BOTH edge case (a step that is simultaneously `stopat` and a
   bad-hop is treated as a stopat-stop, never a bad hop):
   - C `case_cache` (pangen2.c:1806): outer `if (f && f->seqno != ntarget)` gates the
     bad-hop test → stopat wins.
   - C `nrhops` (pangen2.c:1503): bad-hop test carries an explicit `f->seqno != stopat`
     guard → stopat wins.
   - C `lastfirst` (pangen2.c:1631): `seqno == stopat` is the first `||` disjunct →
     short-circuits before the bad-hop clause → stopat wins.
2. **`nrhops` counting** (pant.rs:1028-1031 vs pangen2.c:1489-1511) — counts the START
   element exactly once (`nr_bup(eid)` before the loop) plus every good merged step
   yielded by the chain; does NOT count `stopat`, the bad-hop element, or a null hop.
   C's `do { cnt += nr_bup(f); advance; ... } while(...)` enumerates the identical set.
3. **`lastfirst` order** (pant.rs:877-880 vs pangen2.c:1634-1645) — `collect()` then
   `.iter().rev()` emits `dobackward` in the SAME tail-first order as the C recursion's
   unwind. For chain `[A,B,C]` both emit `dobackward(C), dobackward(B), dobackward(A)`.
4. **Bad-hop comment byte position** (pant.rs:757-761 vs pangen2.c:1807-1810/1824-1827) —
   the bad hop is always the terminal (non-yielded) candidate, so emitting
   `/* stop at bad hop {seqno}, {ntarget} */\n\t\t` AFTER the `for` loop and BEFORE
   `_m = ...` lands at the byte-identical position to C's in-loop `goto out`.
5. **Eager-collection safety** (pant.rs:967-974) — `MergeChain` reads only the immutable
   `&'a FlowGraph` and `&'a MergeFacts`; no loop body (`doforward`, `dobackward`,
   `self.marks`, `bup`) mutates `g`/`merge`, so eager Rust iteration ≡ interleaved C
   recursion. Do not make the walk depend on any mutable `&mut self` state.
6. **`bad_hop` field semantics** (pant.rs:996-1012) — set ONLY on the genuine bad-hop
   return; never on a `stopat`-stop, never on chain exhaustion (`next_el` → `None`).
7. **Corpus floor** — pan.t/m/b stay **32/28/29**, all 78 golden models byte-identical.
   This is a REFACTOR; the floor does NOT rise. (Independently confirmed: no golden
   `pan.m` contains "bad hop", so the bad-hop path is genuinely unexercised.)

Verify step for ALL of the above: `./run-tests.sh` must report ALL CHECKS PASSED with
the corpus at 32/28/29 (fmt + clippy `-D warnings` + workspace tests + fuzz).

---

## ACCEPTED — apply now

None. No faithful, byte-neutral fix is required for G.1. The refactor is correct as
committed.

---

## DEFERRED — not a hack / currently-correct

These are the two findings codex raised. Both are PRE-EXISTING and LATENT (the
bad-hop / merge-loop diagnostic paths are not reached by any corpus model), so neither
is a G.1 regression and neither affects byte identity at 32/28/29. They belong to the
broader "full bad-hop / lab_transfer fidelity" effort, not this batch.

1. **`lab_transfer(e, f)` is not ported** (C: pangen2.c:1817, inside the `case_cache`
   merge loop; Rust loop body: pant.rs:739-755).
   - C oracle: `lab_transfer` renames `from`'s labels onto `to` so jumps don't target
     the merged-away copies (relabels symbols via `set_lab`/`modifier`).
   - Byte-exactness risk: LATENT. It mutates symbol-table label bindings, which could
     affect later label resolution / emitted goto targets — but only for chains where a
     merged step carries a label. No corpus model exercises this (corpus is
     byte-identical at 32/28/29). Pre-existing: the pre-G.1 loop body also lacked it
     (see removed lines 32-66 of the diff — no `lab_transfer`). G.1 only swapped the
     walker, not the body.
   - Verify step (when eventually addressed): add a model with a labeled merged step;
     `./run-tests.sh`; corpus must stay 32/28/29 and the new model's pan.t must match C.

2. **`nrhops`'s `// bad hop ...` diagnostic is not emitted** (C: pangen2.c:1503-1509,
   writes to `fd_tm`; Rust `nrhops`: pant.rs:1021-1033).
   - C oracle: on a bad hop, C `nrhops` writes a `\n\t\t// bad hop %s:%d -- at %d, <...>`
     comment to `fd_tm` (pan.m) before breaking.
   - Byte-exactness risk: LATENT. Rust `nrhops` is pure (returns a count, writes
     nothing). If a bad hop ever occurred, C would emit extra pan.m text the Rust would
     not → an ACTIVE divergence in that hypothetical. But the comment "cannot happen for
     a well-formed chain" holds for the corpus (confirmed: no golden `pan.m` contains
     "bad hop"). Pre-existing: the pre-G.1 Rust `nrhops` also emitted nothing (diff
     removed lines 175-193 — a Rust-only comment, no `fd_tm` write).
   - Note: this is awkward to port faithfully because Rust `nrhops` has no `fd_tm` sink
     by design; a faithful port would need to either thread a buffer in or move the
     diagnostic into the (already-emitting) `case_cache` path. Out of scope for a
     pure-refactor batch.
   - Verify step (when eventually addressed): construct a malformed-chain model that
     forces a bad hop in `nrhops`; compare pan.m to C; corpus must stay 32/28/29.

---

## Out of scope

- **`next_el` / `huntele` fidelity** — untouched by G.1 (pre-existing helpers). Not
  re-reviewed here.
- **A stop-reason enum or `(Vec<ElId>, Option<i32>)` return shape** — codex considered
  these and judged the current `for f in chain.by_ref()` + post-loop `chain.bad_hop`
  idiom cleaner (an enum adds ceremony; a tuple forces allocation on `nrhops`/`case_cache`
  which currently iterate lazily). Agreed: no change. The only cosmetic option noted
  (replace `done: bool` with `cur: Option<ElId>`) is not worth the churn and is NOT
  recommended for a byte-exact port where minimal surface area aids auditing.
- **Any change to the corpus floor** — this is a refactor; 32/28/29 must not move.
