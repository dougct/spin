# Phase 8 Stage-E Channels/Atomics — Remediation Plan

> Companion to the review `plans/spin-rust-migration-phase8-channels-review.md`
> (codex / gpt-5.5, deep review of `6120386..HEAD`). This plan triages every
> finding, records whether the orchestrator (Opus) **verified it against the C
> oracle and the Rust source**, and lays out fixes in the bite-sized TDD style of
> `plans/spin-rust-migration-phase8.md` §3: each step is **failing test → red →
> implement → green → commit**, with the **byte-exact corpus_gen diff** as the
> pass criterion and **never lowering a `FLOOR_*`**.

## Verification context (read first)

Two facts shape priorities, both established by re-checking the tree:

1. **`crates/spin-pangen/tests/golden/` is ABSENT in this checkout**, so
   `corpus_gen.rs` returns early (`"skipping: no tests/golden"`, corpus_gen.rs:56-59)
   and the `FLOOR_*` ratchet is **not actually exercised here**. The live coverage
   for these changes is the in-crate unit tests only. Every step below therefore
   names *both* a unit-test assertion (always runnable) *and* the corpus_gen
   byte-diff (the real gate, runnable wherever the goldens exist). **Do not lower a
   FLOOR; do not commit a change that drops any per-file count when goldens are
   present.**
2. The corpus **does** contain the constructs that trigger the latent bugs (e.g.
   `Examples/Book_1991/p312.pml:29 :: inp?mt,md ->` is a two-store-var recv; many
   atomic+branch models exist), so these are real future-regression risks, not
   hypotheticals — they are simply masked today by `node_supported`/`stmt_supported`
   gating and the absent goldens.

All four bug findings were independently confirmed against the oracle; line refs
below are the orchestrator's, re-derived from `Src/`.

---

## Batch A — Correctness (do first)

### A1 (Critical, Bug) — Multi-field recv undo restores backup slots in the wrong order
**Verdict: AGREE (verified).** `crates/spin-pangen/src/putstmnt.rs:645-650` reuses
`bup_restore_suffix` (putstmnt.rs:151-157) for the recv store-var restore.
`bup_restore_suffix` is a faithful port of the **ASGN** undo (`Src/pangen4.c:163-170`:
`multi_oval--; ovals[multi_oval-1]` — descending, one decrement per call). But the
**recv** undo (`Src/pangen4.c:88,127-150`) uses a *separate* ascending cursor
`jj = multi_oval - ii - 1; … jj++` and a single bulk `multi_oval -= ii` at the end
(pangen4.c:150). For `ch?x,y` in a merged case (`multi_oval = M`):
- C restores `x ← ovals[M-3]`, `y ← ovals[M-2]` (ascending), then `multi_oval = M-2`.
- Rust restores `x ← ovals[M-2]`, `y ← ovals[M-3]` (descending), then `multi_oval = M-2`.

Indices **x/y are swapped** → wrong restore in the backward move → wrong `pan.b`
bytes and a wrong `cc -O2` verdict for any model with ≥2 plain-store-var recv args
in a merged case. Latent today (single-field tests only; goldens absent; the
exposing models like `cambridge.pml` use `_`/const args that `stmt_supported`
gates out, but `p312.pml inp?mt,md` is a genuine two-store-var case once the rest
of that model is supported). Final `multi_oval` happens to coincide, so single-field
recv (the only tested path) is correct — which is why this slipped through.

**Steps:**
- **A1.1** Failing unit test in `putstmnt.rs` tests: a merged-case `ch?x,y` (call
  `bup.begin_case(2)` so `multi_oval=1`-arm engages, render forward then undo) and
  assert the **exact** restore lines: `x = trpt->bup.ovals[jj0]; y = trpt->bup.ovals[jj0+1]`
  with the C `jj = multi_oval - ii - 1` base, ascending. (Mirror the C with a hand
  -computed expected string; this is the load-bearing byte.) Red.
- **A1.2** Implement a recv-specific restore in `undostmnt`'s `Stmt::Recv` arm
  (putstmnt.rs:642-650): do **not** call `bup_restore_suffix`; compute
  `jj = multi_oval - ii - 1` once (ii = number of plain store vars), emit each
  `<var> = trpt->bup.oval` + (when `multi_oval>0`) `s[{jj}]` in **source order**,
  `jj += 1` per var, and apply the single `multi_oval -= ii` at the end (port
  pangen4.c:127-150 exactly, store-only path; const/eval/`_` remain gated). Reuse the
  existing `unrecv` loop above it unchanged (it already matches pangen4.c:88-126 for
  the store path). Green on the new test + the existing single-field test still green.
- **A1.3** corpus_gen byte-diff (where goldens exist): confirm no `pan.b`/`pan.m`
  regression and that any newly-eligible multi-store recv model now matches. Commit.

**Note for the implementer:** the recv restore also has to interoperate with the
`take_multi_undo`/`multi_undo` accounting the walker uses per case; verify the
forward `bup_target` (putstmnt.rs:533) still advances `multi_oval` by exactly `ii`
so the `M` in the test equals what the merged case produces. Keep
`bup_restore_suffix` for ASGN — it is correct there; do not "unify" the two.

---

### A2 (Major, Bug) — Branch edges inside `mark_seq`-marked atomics emit `g=0`
**Verdict: AGREE (verified).** When an ATOMIC references a global, C `mark_seq`
(`Src/pangen2.c:2121-2135`) sets `I_GLOB` on **every** inner element including
branch heads and option first-elements, and `put_seq` then prints that bit:
branch head `(e->status&I_GLOB)?1:0` (pangen2.c:2030-2031) and each option edge
`(h->this->frst->status&I_GLOB)?1:0` (pangen2.c:2061-2065). Rust approximates
`mark_seq` by forcing `ctx.all_global=true` over the inner walk (`pant.rs:338-345`,
via `set_all_global`), which correctly fixes **leaf** `put_el` `g` flags
(`ctx.has_global` honours `all_global`). But `put_branch` (pant.rs:241-279) **never
consults `ctx`** — it hard-codes the head `g` (pant.rs:253) and every option `g`
(pant.rs:274) to `0`. So an `if`/`do` nested in a global-referencing atomic emits
`g=0` where C emits `g=1` → wrong `pan.t`. Latent until such a model is supported,
but several corpus atomics contain branches.

**Steps:**
- **A2.1** Failing unit test in `pant.rs` tests: build an atomic body that
  references a global and contains an inner `if`, walk via `put_sub`, assert the
  branch head settr and each option settr carry `, 1, ` (g=1). Red.
- **A2.2** Implement: pass the forced-global state into `put_branch` and use it for
  the head/option `g` field. Cheapest faithful form: have `put_branch` read
  `ctx.has_global(&e.node)` for the head and `ctx.has_global` of each option's first
  element for the option edge — but **note** C reads `I_GLOB` from *different*
  elements for head vs option (the head element vs `h->this->frst`). For the
  current "force AllGlobal" stand-in this collapses to "emit 1 when the inner scope
  is force-global"; emit `ctx.all_global as i32` (or a passed-in `iglob` flag) for
  both head and options. Keep the top-level (non-atomic) behaviour at `0` —
  `all_global` is false there, so the same expression yields `0` and existing
  goldens are unchanged. Green; existing branch tests still pass.
- **A2.3** corpus_gen byte-diff: no `pan.t` regression; commit.

**Caveat to honor the faithful-port principle:** the long-term-correct fix is to
model `I_GLOB` as a real per-element bit set by a `mark_seq` pass (so head vs
option can differ, and so it composes with the A3 goto rule). The
`force-AllGlobal` shortcut is acceptable *only* while every inner element is marked
uniformly (the current `scan_seq` semantics). If A3 lands a partial/worst-case
mark that is **not** uniform, revisit — see A3 note. Flag this in the code comment.

---

### A3 (Major, Bug) — `scan_seq` omits C's conservative "goto out of atomic" mark
**Verdict: AGREE (verified).** C `scan_seq` (`Src/pangen2.c:2198-2231`) returns 1
not only for `has_global`/`CHECK2` and recursive child sequences, but also for a
`GOTO` (when `!(status & D_ATOM)`) whose `target(f)` is **not** internal to the
sequence (`!seq_has_el(s, g)`) — "assume worst case" (pangen2.c:2207-2224). Rust
`scan_seq` (pant.rs:349-367) checks only `ctx.has_global` + structural children,
missing the goto clause → an atomic that escapes via `goto` but touches no global
is marked local in Rust, global in C → wrong `I_GLOB`/`g` flags. Latent.

**Steps:**
- **A3.1** Failing unit test: atomic body with a `goto` whose label resolves
  outside the atomic; assert `scan_seq` returns true (and, end-to-end, that the
  `put_sub` head + inner edges emit `g=1`). Red.
- **A3.2** Implement the GOTO clause in `scan_seq`: for `ElNode::Goto { .. }` resolve
  the target element id (the flow graph already resolves goto targets — reuse the
  same resolution `put_el`/`next_el` use) and, if the target is **not** contained in
  the sequence being scanned (`seq_has_el` equivalent over `s.frst..=s.last` incl.
  child seqs), return true. d_step exclusion (`!(status & D_ATOM)`) is a no-op while
  d_step is gated out — leave a comment to add it when d_step lands. Green.
- **A3.3** corpus_gen byte-diff; commit.

**Interaction note:** A3 keeps the mark *uniform* (whole atomic → global), so the
A2 `force-AllGlobal` stand-in stays valid. Keep them as two independent fixes;
A3's test should also pass through the A2 branch path if the atomic contains a
branch.

---

### A4 (Major→downgrade to Minor, Bug) — `proc_is_safe` may use a *later* local decl when classifying an initializer
**Verdict: AGREE the divergence is real; DOWNGRADE priority (verified, but
effectively unexercisable on legal Promela).** C classifies each scalar init at
reduction time: `CONST` or `NAME` whose `sym->context` is already set → has_ini=2,
else 1 (`Src/spin.y:460-467`), and the symbol's `context` is set when the variable
is **declared** (spin.y:133, `context = $3->sym`), i.e. only names declared *before*
the current point are "local". Rust `proc_unsafe_flag` (globals.rs:96-104)
pre-populates `locals` with **all** body decl names first, then classifies — so
`int b = a` where `a` is declared *after* `b` would be has_ini=2 (safe) in Rust but
has_ini=1 (unsafe) in C. **However:** referencing a not-yet-declared local in an
initializer is not idiomatic and, for a `NAME` with no `context`, C falls to the
"possibly global" branch — this is the rare worst-case. No corpus model exercises
it; the practical risk is near-zero, but the port is currently *not* faithful.

**Decision:** Do the fix because it makes the port exact and removes a subtle
trap, but schedule it after A1-A3 and behind a cheap unit test only (no corpus
model will move).

**Steps:**
- **A4.1** Failing unit test in `globals.rs` tests: a proctype whose body is
  `int b = a; int a = 5;` (forward ref) → assert `proc_unsafe` is **true** (C:
  unsafe, because `a` has no context when `b`'s init is classified). Red (current
  code returns false).
- **A4.2** Implement: make `proc_unsafe_flag` a **single source-order walk** that
  seeds `locals` with params, then for each `VarDecl` in order: classify its init
  against the `locals` *accumulated so far*, **then** insert the decl's own name.
  This matches the parser's "context set at declaration" timing. Collapse the
  current two-pass `walk_decls` calls into one. Green; existing
  last-initializer-wins / nested-init tests still pass (they don't depend on
  forward refs).
- **A4.3** corpus_gen byte-diff (expect no change); commit.

---

## Batch B — Simplicity & elegance (the user weights this highly)

> Order these *after* Batch A so the bug fixes land against today's structure and
> are easy to review; then refactor with the corpus_gen byte-diff as a hard
> equivalence check (no byte may change). Each refactor is a **characterization-
> first** change: the existing unit tests + corpus_gen are the safety net; if a
> behaviour isn't pinned by a test, add the pinning test *before* refactoring.

### B1 (Minor, Simplification) — Collapse the duplicated sequence/decl walkers
**Verdict: AGREE (verified, and it is already a correctness liability).** The diff
adds/extends four near-parallel traversals that re-encode "walk a sequence,
recurse into child sub-sequences" against AST/flow nodes independently:
- `globals.rs walk_decls`/`walk_decls_stmt` (globals.rs:129-160 in diff) — handles
  `If/Do/Atomic/DStep/Block/For/Label/Unless`.
- `facts.rs scan_seq_chans`/`scan_seq_chans_stmt` (facts.rs:60-100 in diff) —
  handles `If/Do/Atomic/DStep/Block/For/Label/Unless` in `scan_seq_chans` but its
  `_stmt` variant **omits `Unless` and `For`** (asymmetry confirmed).
- `pant.rs scan_seq`/`cnt_seq` over flow `ElNode`s + `child_seqs` (pant.rs:349-396,
  738-749 in diff).

They disagree in exactly the places bugs hide (A3's goto rule, the facts `_stmt`
asymmetry). This is the **top simplicity win** and it directly reduces future-bug
surface.

**Steps:**
- **B1.1** Add pinning tests (if absent) for each walker's current observable
  output: `ModelFacts` channel counts on a model with channels nested in
  `unless`/`for` (this will *also* expose the `scan_seq_chans_stmt` Unless/For gap —
  decide per the oracle whether C's `ch_init` accounting reaches those bodies;
  spin.y counts every `ch_init` reduction regardless of nesting, so the fix is to
  make the AST walker total). Red where the gap bites.
- **B1.2** Introduce **one** AST helper `for_each_child_seq(stmt, |seq| …)` (or an
  iterator) that enumerates the child sequences of a statement in source order, and
  **one** flow helper for "elements of a seq incl. child seqs" (generalize the
  existing `child_seqs`, pant.rs:738). Re-express `walk_decls`, `scan_seq_chans`,
  and `scan_seq`/`cnt_seq` as thin callbacks over these, keeping each walker's
  genuine special case explicit (decls for `walk_decls`; chan-init for facts; the
  A3 goto rule + `has_global` for `scan_seq`; `valtpe` for `cnt_seq`). Green +
  corpus_gen byte-identical.
- **B1.3** Commit. (Keep this a *pure* refactor commit — no behaviour change beyond
  the B1.1 gap fix, which should be its own prior commit if it moves bytes.)

### B2 (Minor, Simplification) — Channel facts as a typed value, not a `with_chans` side channel
**Verdict: AGREE (verified, low risk).** `PutCtx::new` zero-inits `mpars/u_async/u_sync`
(putstmnt.rs:185-... in diff) and the walker must remember `.with_chans(...)`
(pant.rs:70 in diff); fragment tests can exercise impossible (all-zero) values.

**Steps:**
- **B2.1** Introduce `struct ChannelFacts { mpars, u_async, u_sync }` (group the
  three `ModelFacts` fields, or a view over them). Make `PutCtx::new` take it (or a
  dedicated `for_proc` constructor the walker uses), removing `with_chans`. Tests
  pass explicit `ChannelFacts`. Green + corpus_gen byte-identical. Commit.

Lower value than B1; bundle into the same batch but it's optional if time-boxed.

### B3 (Nit) — Stale `pant.rs` module doc-comment
**Verdict: AGREE (verified).** pant.rs:20-22 still says "Enough for 17 models.
Channel recv … atomic/d_step … still bail", but the code now admits async recv
(stmt_supported) and `SeqKind::Atomic | SeqKind::Block` (node_supported,
pant.rs:96-97 in diff). Doc-only.

**Steps:**
- **B3.1** Update the scope paragraph to the current reality: leaf+merge+branch+
  assert+async send+async recv (store form)+atomic/`{}` blocks supported; still
  gated: d_step, channel-status guard expressions, const/eval recv-match,
  random/poll recv, rendezvous, `_` sink, unless, never-claims. State the current
  FLOOR (`pan.t/m/b 28/26/27`). No test; fold into the next functional commit or a
  tidy commit. (Comment accuracy matters in this port because reviewers use scope
  notes to tell implemented-byte-exact surface from intentional bailouts.)

---

## Batch C — Test gaps (raise the floor of confidence; no FLOOR change)

All AGREE (each is a real hole given goldens are absent here). Add as unit tests
co-located with the relevant renderer; none changes a `FLOOR_*`.

- **C1** Multi-field recv `ch?x,y` in a merged case — *this is the A1.1 test*; it is
  the only thing that catches the slot-swap. (Highest value.)
- **C2** Atomic containing an inner `if`/`do` *with* a global reference — asserts
  branch-head + option `g=1` (A2.1 test).
- **C3** Atomic with a `goto` exiting the body — asserts `scan_seq` true / inner
  `g=1` (A3.1 test).
- **C4** `proc_is_safe` source-order: init referencing a *later* local decl (A4.1);
  and a multi-var single `decl` list if the AST can represent `int a=5, b=g;`
  (verify last-in-list wins, matching C's per-reduction overwrite).
- **C5** Channel send/recv breadth currently missing: multi-field send padding to
  `Mpars`, sorted send `!!` (`sorted=true` → `qsend(…, 1, …)` and the `!!` comment),
  rendezvous-only `q_len` send guard (`u_sync>0 && u_async==0`), and `Mpars > nargs`
  zero-padding. (The send renderer is in the "Confirmed correct" set, so these are
  regression guards, not bug hunts.)
- **C6** NON_ATOMIC `{}` vs ATOMIC tpe/atom-bit difference, and a nested atomic, to
  pin the `Tt0/Tt1` and `e0/e1` selection that the review confirmed correct.

---

## Confirmed-correct (carried from the review, re-checked) — do NOT touch
These were verified faithful against the oracle; leave them as-is and add only the
C5/C6 regression guards above:
- `put_el` TPE inheritance `if (Tt0!=2){Tt0,Tt1}else{Tpe}` (pant.rs put_el vs
  `Src/pangen2.c:1943`).
- `put_sub` two head edges' TPE for ATOMIC vs NON_ATOMIC (`Src/pangen2.c:1187` ff).
- send `q_full`/`q_len` selection + `Mpars` padding + trailing `nargs`
  (`Src/pangen2.c:2567` path).
- single-field store recv forward rendering: `q_len==0` guard, `XX=1`, backup-before
  -assign, `fully=1` on last field, `VAR_RANGES` skipped for CHAN, `simtmp[32]`
  echo (`Src/pangen2.c:2671` path).
- `valtpe`: send `2+getNid`, recv `2+DELTA+getNid` (`Src/pangen2.c:1098-1132`).
- `getweight`: recv 4 / send 2 / timeout-guard 1 / default 3 (`Src/pangen2.c:3501`).

---

## Rejections / pushback
- **None outright rejected.** Every finding is verified-real. The only **re-graded**
  item is **A4** (Critical/Major in spirit → effectively Minor in practice): the
  divergence is genuine but unexercisable on idiomatic Promela and absent from the
  corpus, so it must not jump the queue ahead of A1-A3 which affect supported-or-
  soon-supported corpus constructs.
- **Guardrail on A2:** resist the temptation to "fix" `put_branch` by hard-coding
  `1` or by unifying it with `put_el`'s global logic in a way that diverges from C —
  C reads `I_GLOB` from *distinct* elements for head vs option, so the faithful
  end-state is a real `mark_seq`/`I_GLOB` pass (noted as a follow-up), with the
  `force-AllGlobal` value used only as the uniform-mark stand-in.
- **Guardrail on B1:** the dedup must not change a single emitted byte; keep the
  one *behavioural* gap fix (facts `_stmt` Unless/For) in its own commit *before*
  the pure refactor, each gated by corpus_gen.

## Suggested commit order
A1 → A2 → A3 → A4 → (B1 gap-fix) → B1 refactor → B2 → B3, each its own commit with
the STATUS line + FLOOR untouched (FLOORs only ever rise, and only A1-A3 could
plausibly unlock new models once goldens are present).
