# Batch E (XU exclusive channels) — remediation plan

Companion to `plans/spin-rust-migration-phase8-E-review.md` (the codex/gpt-5.5 review,
cross-verified by the Opus reviewer against the C oracle: `Src/pangen2.c`,
`Src/pangen5.c`, `Src/sym.c`, `Src/main.c`, `Src/spin.h`, `Src/spin.y`).

## Verified baseline (do not regress)

`./run-tests.sh FUZZ_N=0` = ALL CHECKS PASSED (re-run during this review):
fmt clean, clippy `-D warnings` clean, 40 test binaries green, corpus
**pan.t/m/b = 31/28/29** (sort flipped). The 9 corpus xu models are exactly:
`sort` (flipped), `cambridge`, `dtp`, `leader0`, `leader_trace`, `snoopy`,
`LTL/leader`, `LTL/leader_pre`, `LTL/pftp` (8 not flipped — expected).

Every plan item below states its **byte-exactness risk** and is verified by
`./run-tests.sh` staying ALL PASS with corpus **>= 31/28/29**.

## Independently re-verified C-oracle correctness points (NO action — all correct)

These are the load-bearing claims; all confirmed byte-exact against the oracle:

1. **`xu==0` strict no-op** (`globals.rs:263-277` vs `pangen2.c:2288-2289`). With
   `xu==0`: send `(0 & (XS|XX)) != XS` = `0 != 2` = true; recv `(0 & (XR|XX)) != XR`
   = `0 != 1` = true. Both arms reduce to the old unconditional `true`. Confirmed
   strict no-op for the ~69 non-xu models.
2. **`glob_args` split** (`globals.rs:263-277` vs `pangen2.c:2235-2248`). C's shared
   `glob_args` special-cases EVAL; in the AST, send args are `Vec<Expr>` (eval is
   grammatically impossible in a send), recv args are `Vec<RecvArg>`
   (Var/Eval/Const). The Rust send-via-`has_global_expr` / recv-via-match split is a
   faithful, cleaner encoding — the EVAL branch of C's `glob_args` is dead for sends.
3. **Merger send-opener `u_sync==0`** (`fsm.rs:653` vs `pangen5.c:337`). Non-xu sends
   are global, so `canfill_in` (`fsm.rs:766-791` mirroring `pangen5.c:162-176`:
   non-atomic + `has_global` -> return 0) rejects them. The send-opener is a strict
   no-op for every non-xu send; only an `xs`-tagged send with local args (sort) can
   pass. Confirmed no non-sort model is affected.
4. **`q_R_check`/`q_S_check` byte layout** (`putstmnt.rs:566-582, 633-641` vs
   `pangen2.c:2596-2607, 2751-2759`). `#if !defined(XUSAFE) && !defined(NOREDUCE)`,
   tabbing, `q_claim[`, `]&1`/`]&2`, `, II);`, `#endif\n\t\t` all match.
5. **`Bailout` non-d_step byte identity** (`putstmnt.rs:215-224, 594, 647` vs
   `pangen2.c:2353-2362`). `gen_code=false` (corpus default) -> `bailout(b,";")`
   emits `continue;`, `bailout(b,"")` emits `continue`. The pinned tests
   `send_async_emits_qfull_and_qsend` and `recv_store_emits_qlen_and_qrecv`
   (`putstmnt.rs:1171, 1203`) assert these exact bytes and are green.
6. **recv-backup `if !gen_code` guard** (`putstmnt.rs:655-663` vs `pangen2.c:2864`).
   No-op for the corpus (send/recv never run with `gen_code=true` yet).
7. **`doforward` recv fall-through + cast distinction** (`pant.rs:768-792` vs
   `pangen2.c:1544-1576`). ASGN-`=0` skip, recv -> case 1, ovals ordering (recv store
   backup in `putstmnt` runs first, then dead loop), cast distinction (recv store via
   `read_var` = cast; dead-var via `name_ref` = no cast). All match.
8. **Sorted-send xu uerror `if sorted` vs `has_sorted && now->val==1`**
   (`putstmnt.rs:575` vs `pangen2.c:2601`). `spin.y:708` sets `->val = has_sorted = 1`
   together, so `has_sorted && val==1` <=> `val==1` <=> `sorted`. Equivalent.
9. **Symbol-identity keying** (`globals.rs:69-85, 105-114`). Global channels tagged
   in two proctypes resolve to the same `(None, name)` key and OR-accumulate —
   verified against snoopy: `grant0` is a global chan (decl line 23), `xr` in `cache0`
   (line 70) and `xs` in `busarbiter` (line 216) -> XR|XS=3. Correct.

## Accepted findings (action items)

### A1 — `ForRange::Range` dead arm in `facts.rs::scan_seq_chans` (Nit, LATENT)

- **Finding (codex Nit):** `facts.rs:158-160` has a dead `if let ForRange::Range(..)
  = range {}` empty no-op, inconsistent with the new `scan_seq_chans_stmt` For arm
  (`Stmt::For { body, .. }`) which omits it.
- **Verdict: ACCEPT (cleanup).** Confirmed dead code; the new symmetric arm does not
  reproduce it, proving it is inert.
- **Change:** delete the `if let ForRange::Range(..) = range {}` line; collapse to
  `Stmt::For { body, .. } => self.scan_seq_chans(body)` (matching the stmt-level arm).
- **C-oracle justification:** none needed — `ch_init` collection (`spin.y:495-505`)
  does not branch on `for` range kind; the C walker (`scan_seq`/struct iteration) has
  no equivalent. Pure inert-code removal.
- **Byte-exactness risk:** none. No emitted byte depends on this empty block.
- **Verification:** `./run-tests.sh` ALL PASS, corpus unchanged 31/28/29.
- **Priority:** P3 (do opportunistically; combine with A2/A3 if/when xr/xs collection
  is generalized).

### A2 — `xr`/`xs` collection only scans top-level proctype steps (Minor, LATENT)

- **Finding (codex):** `globals.rs:70-83` iterates only `p.body.0`, so an `xr`/`xs`
  tag nested in an `if`/`do`/`atomic`/`d_step`/`unless`/`for`/block/label would be
  missed (wrong `has_xu` and `chan_xu`). C's `setxus` (`spin.y:367`) fires wherever
  the `XU vref_lst` step is reduced, at any nesting depth.
- **Verdict: ACCEPT but DEFER (latent, no activator).** Verified the gap is real but
  inert: all 9 corpus xu models place their tags at the top of the proctype body,
  before any if/do (checked every `^\s*(xr|xs)` line in all 9). No golden currently
  exercises a nested tag, so fixing it now is **premature-without-golden** —
  byte-identical by construction but unverifiable beyond a contrived unit test.
- **Change (when an activator appears):** replace the top-level loop with a recursive
  walk mirroring `walk_decls`/`walk_decls_stmt` (`globals.rs:191-223`), which already
  descends if/do/atomic/d_step/block/for/label/unless. Collect `StepKind::Xu` at
  every level. Reuse that existing traversal shape to avoid a second hand-rolled
  walker.
- **C-oracle justification:** `spin.y:367` `XU vref_lst { setxus(...) }` reduces at
  any statement position; `setxus` -> `setallxu` -> `setonexu` ORs unconditionally.
- **Byte-exactness risk:** low when added (a deeper walk is a strict superset on the
  corpus, since no corpus tag is nested -> identical result). Gate with a contrived
  nested-tag unit test asserting `has_xu`/`chan_xu`; assert corpus unchanged.
- **Verification:** `./run-tests.sh` ALL PASS + new unit test; corpus >= 31/28/29.
- **Priority:** P3 (latent; bundle with the first model that nests an xr/xs tag, or
  with the general "xu support hardening" pass alongside A3).

### A3 — `xr`/`xs` on a struct symbol does not expand to channel fields (Minor, LATENT)

- **Finding (codex):** `globals.rs:75-80` records only the looked-up `(context,
  name)` of the syntactic `VarRef`; C's `setallxu` (`sym.c:333-344`) recurses on a
  `STRUCT` symbol, tagging every channel field (`xr s` where `s` is a struct of
  channels).
- **Verdict: ACCEPT but DEFER (latent, no activator).** Verified: no corpus xu model
  tags a struct — all tagged names are plain `chan` declarations. Genuinely latent.
  Also note: struct-of-channels support is broadly unported, so this is one facet of
  a larger future feature, not a Batch E gap.
- **Change (when activated):** when an `xr`/`xs` target resolves to a `STRUCT` symbol,
  recurse over its channel fields (mirroring `setallxu`'s `Slst` recursion), OR-ing
  the bit into each field's `(context, fieldname)` key.
- **C-oracle justification:** `sym.c:333-344` `setallxu` -> `if (type==STRUCT)
  setallxu(Slst, t); else if (type==CHAN) setonexu(...)`.
- **Byte-exactness risk:** none on the current corpus (no struct tag exists).
- **Verification:** `./run-tests.sh` ALL PASS; corpus unchanged. Defer the activating
  golden until struct-channel support lands.
- **Priority:** P4 (lowest; rides struct-channel support, which is far out).

## Accepted design notes (judgment, no immediate action)

### D1 — `chan_xu` in `ProcMeta` vs a typed `ChannelFacts` (KEEP in ProcMeta)

- **Codex + reviewer agree:** keeping `chan_xu`/`has_xu` in `ProcMeta` is correct for
  Batch E. `has_global` already needs `ProcMeta` (for `proc_is_safe`), so the xu data
  lives where its primary consumer is. The plan's original `ChannelFacts` idea (E.1)
  was about `Mpars/u_async/u_sync` — those are model-level channel *counts*, whereas
  `xu` is per-channel-symbol exclusivity, a different axis that `has_global` (not a
  send/recv count) consumes. Splitting xu into `ChannelFacts` would force
  `has_global` to take a second facts argument for no clarity gain.
- **Verdict: REJECT the `ChannelFacts` move for xu.** The author's deviation from the
  plan was the right call (the plan itself flagged "do NOT push XU/symbol-lookup logic
  into putstmnt beyond a small query API" — the `ProcMeta::chan_xu(...)` query API
  satisfies exactly that). No change.

### D2 — `with_chans` builder consolidation (DEFER, low value now)

- **Codex + reviewer agree:** `PutCtx::with_chans(mpars, u_async, u_sync)` carries a
  soft invariant (send/recv bytes are only correct after it is called). A required
  typed channel-facts constructor argument would make that invariant total.
- **Verdict: ACCEPT as a future cleanup, REJECT doing it in Batch E.** It is pure
  refactor churn with zero byte impact and (per the consolidated plan, which already
  marked the `with_chans`->typed refactor as deliberately NOT done) no corpus lever.
  Worth doing only when the `PutCtx::new` call sites settle and someone touches the
  constructor for another reason. Not a Batch E blocker.
- **If/when done:** fold `mpars/u_async/u_sync` into a `ChannelFacts` value passed to
  `PutCtx::new`; this is the *count* facts (the legitimate `ChannelFacts` from plan
  E.1), distinct from D1's per-symbol `xu`. Verify every `PutCtx::new` test site and
  the production walker (`pant.rs:77-78`) compile and stay byte-identical.
- **Priority:** P4 (cleanup, no lever).

## XX deferral — confirmed correct, with one precise caveat

- **Reviewer + codex agree XX deferral is acceptable for Batch E**, with a sharpened
  finding: **`pftp` specifically WILL need XX**, not hypothetically. `LTL/pftp.pml`
  has `ltl p1 { ( len(flow_to_ses[1]) > 0 -> ... ) U ... }` — the `len(...)` becomes a
  `LEN` node in the compiled never-claim, which sets `flow_to_ses->xu |= XX`
  (`main.c:1386-1396`). `leader` and `leader_pre` LTL formulas reference only
  `nr_leaders` (a variable), so they do NOT need XX. (dtp's `len(inp)` and cambridge's
  `empty(...)` are in model bodies, not never-claims, so they never set XX.)
- **Verdict: NO action for Batch E.** pftp does not flip yet anyway (needs trace +
  whole-file pan.m). XX must land as part of never-claim/LTL channel-status-poll
  porting, gated by a pftp golden. **Action belongs to the LTL-claim porting step,
  not here** — recorded so it is not forgotten: "pftp needs XX from `len()` in its LTL
  claim."

## REJECTED findings (and why)

- **`ChannelFacts` move for `chan_xu` (D1):** REJECTED. Would split xu away from its
  consumer (`has_global`/`ProcMeta`) for no clarity gain; the small query API is the
  right abstraction and the plan explicitly warned against more. Byte-neutral but
  anti-simplicity.
- **`with_chans` -> typed arg in Batch E (D2):** REJECTED for Batch E (accepted as a
  far-future cleanup). Pure churn, no corpus lever, no golden pressure; the
  consolidated plan already deliberately deferred it.
- **Generalizing xr/xs collection now (A2) / struct expansion now (A3):** REJECTED as
  *immediate* work (accepted as latent). Both are premature-without-golden: no corpus
  model activates them, so they would be byte-identical-by-construction yet
  unverifiable beyond contrived unit tests. Land them with their activating model.

## Suggested ordering

1. **A1** (delete dead `ForRange::Range` arm) — trivial, do next time `facts.rs` is
   touched.
2. **A2 + A3** — bundle into a single "xu collection hardening" commit *when* a model
   with a nested or struct-targeted xr/xs tag enters the corpus (or the broader xu
   models are pushed toward flipping).
3. **XX** — with the LTL/never-claim channel-status-poll porting step (pftp lever).
4. **D2** — opportunistic, only when `PutCtx::new` call sites are refactored anyway.

Nothing in this plan is required to hold the current 31/28/29 baseline; all items are
latent-coverage or cleanup. Batch E is correct and complete for its stated goal
(sort byte-exact, ~69 non-xu models strict no-op).
