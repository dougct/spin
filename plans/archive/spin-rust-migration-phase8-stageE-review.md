# Stage E review + remediation plan (spin-rs Phase 8)

## STATUS (2026-06-24): C1, C2, C3, C5, C6, C7 APPLIED

The six "now" fixes are landed (corpus still 6/78, no regression; 28 lib tests
incl. 5 new pins; clippy/fmt clean):
- **C1** — `stmt_supported` gates out `Stmt::Printm` (closes the panic).
- **C6** — `varref_supported` recurses index/field; `stmt_supported` checks the
  ASGN lvalue (closes the channel-index panic).
- **C5** — `ana_var` prepends to `Val` so `dead` is forward encounter order.
- **C2** — `comment_node` PRINT appends terse comma-joined args.
- **C3** — `getweight` returns 1 for a `timeout`-bearing guard.
- **C7** — `any_undo` covers `run` in printf/assert; `undostmnt` ASGN calls
  `check_proc(rhs)`.

**Deferred:** **C4** (generic-case routing) lands with the branch/goto stage;
**C8** (`hidden&64`) low priority; **S1–S5** cleanups (prefer S2 `WalkCtx` + S3
unified `CaseBackup`) before the next stage.

## (i) Summary

Review of the 4 "Stage E" commits `5f5b99c..HEAD` (0e90907, 60e3287, adc2990,
918ca0a) — the pan.t/pan.m/pan.b transition-table walker, the executable-C
`putstmnt`/`undostmnt` renderer (`PutCtx`), `has_global`/`ProcMeta`, and the
`pangen5.c` FSM merge/dead-variable analysis (`fsm.rs`). Goal is byte-exactness
vs the frozen C oracle (`Src/pangen2.c`/`pangen3.c`/`pangen4.c`/`pangen5.c`).

Tooling: `codex exec` (read-only sandbox). Requested `-m gpt-5.5 -c
model_reasoning_effort="high"`, but the Meta AI-Gateway rejects **any**
`model_reasoning_effort` override and `-m gpt-5.5` with
`Error: Model provider 'responses' not found`. Fell back to codex's default
model = **GPT-5, default reasoning effort**. The raw codex output is in
`plans/codex-stageE-raw-review.md`. Each finding below was independently verified
against the actual Rust and the cited C oracle line ranges; the corpus_gen test
was confirmed green (6/6 floor) at review time.

**Headline:** the implemented subset for the 6 passing models
(hello, p94, p95.1, p95.2, p96.1, p96.2) is byte-exact and the hard parts I
scrutinized are correct — the `merge_mark` lifecycle, `nrhops`/`nr_bup` counting,
the scalar-vs-merged `multi_oval`/`bup.ovals[]` arithmetic, the `/* m: */ reached`
tail, the settr `j`/`mark`/`bupcase` args, `FSM_DFS`/`good_dead` for the
single-dead-var case, and the `Bup` LIFO restore all match C. **No bug fires on
the current 6 models.** But the `node_supported` gate — the sole guardrail for
byte-exactness — has several holes: it admits statement/expression shapes the
renderers get wrong or cannot render at all (one of which is a hard panic). These
are latent today only because every corpus model that would trigger them also
contains some *other* unsupported element that makes the gate bail first. They
are real bugs that will surface the moment scope widens, and one (printm) is a
crash, not a quiet divergence.

---

## (ii) Confirmed issues (ranked by severity)

### C1 — `printm` is admitted by the gate but panics the renderer (CORRECTNESS, crash)

- **Where:** `crates/spin-pangen/src/pant.rs:113` (`stmt_supported` returns
  `true` for `Stmt::Printm`), but `crates/spin-pangen/src/putstmnt.rs:319-348`
  (`PutCtx::stmt`) has **no** `Printm` arm → falls through to
  `unreachable!(...)` at line 347. `comment_node` (pant.rs:585-615) also has no
  `Printm` arm (emits nothing).
- **Why it matters:** `generate` is called over all 78 models with
  `.unwrap_or_else(|e| panic!(...))` (`tests/corpus_gen.rs:78`). If any
  leaf-linear model body contains a `printm`, the walker reaches the
  `unreachable!` and **panics the whole corpus test for every model**, not just a
  quiet diff. Today the only printm model, `Examples/test_mtype.pml`, also uses
  `atomic`/`chan`/`assert`, so the gate bails to empty first — pure luck.
- **C oracle:** `Src/pangen2.c:3205` (putstmnt PRINTM), `Src/pangen3.c:468-491`
  (comment PRINTM, with the `in_settr` `'%s'` vs `"%s"` mtype-name quirk).
- **Fix (now):** make `stmt_supported` return `false` for `Stmt::Printm` until
  the renderer + comment arm land. One line. (The `has_global`/`ana_stmt` Printm
  arms can stay — they are correct and harmless.) This restores the gate's
  invariant: *admitted ⇒ renderable*.

### C2 — `printf` settr/comment text drops the arguments (CORRECTNESS)

- **Where:** `crates/spin-pangen/src/pant.rs:587-597` (`comment_node` PRINT)
  emits only `printf('<fmt>')`. The gate admits printf **with** args
  (`stmt_supported` Print requires `args.iter().all(expr_supported)`,
  pant.rs:112).
- **Why it matters:** C's `comment` appends each argument
  (`printf('fmt',x,...)`) to **both** the pan.t settr `"txt"` field and the pan.m
  `// STATE [...]` comment. Any admitted `printf("%d", x)` diverges in two files.
  (The pan.m executable side `PutCtx::stmt` Print *does* render args correctly at
  putstmnt.rs:339-343 — only the *comment* side is wrong.)
- **C oracle:** `Src/pangen3.c:448-467` — the `for (v = now->lft; v; v = v->rgt)
  { Cat2(",", v->lft); }` loop. Note `Cat2(",", ...)` = `,` then `comwork(arg)`
  (terse form), no space.
- **Fix:** in `comment_node` PRINT, after the closing `')` of the format, drop
  the trailing `)`, then for each arg emit `,` + `crate::comment::comwork(b, arg)`,
  then `)`. Mirror the `in_settr` behavior already used elsewhere (the args are
  terse regardless). Add a golden-fragment test for `printf("%d\n", x)`.

### C3 — `getweight` ignores `timeout` (CORRECTNESS)

- **Where:** `crates/spin-pangen/src/pant.rs:678` always returns `3`.
  `Expr::Timeout` is admitted by the gate (pant.rs:120).
- **Why it matters:** the pan.m `_m = <weight>` line diverges. C `getweight`
  returns **1** for a bare `timeout` and for a `'c'` guard whose expression
  *contains* a timeout (`has_typ(lft, TIMEOUT)`), else 3. So an in-scope guard
  `(timeout)` or `(timeout && x)` would emit `_m = 3` where the oracle emits
  `_m = 1`.
- **C oracle:** `Src/pangen2.c:3501-3514` (`getweight`: `'r'`→4, `'s'`→2,
  `TIMEOUT`→1, `'c'` with `has_typ(lft,TIMEOUT)`→1, default 3) and `has_typ` at
  3516-3522. ('r'/'s' are gated out today, so only the timeout cases matter.)
- **Fix:** in `getweight(node)`: if the node is `Stmt::Expr(e)` and `e` contains
  a `Expr::Timeout` (recursive `has_typ`), return 1; also a bare
  `Stmt::Expr(Expr::Timeout)` → 1. Keep default 3. (A bare top-level `timeout`
  statement is a `'c'` guard in the AST, so the `'c'`-with-timeout branch
  subsumes it — confirm against the AST shape.)

### C4 — generic-case routing (`put_el` switch) is entirely missing (CORRECTNESS)

- **Where:** `crates/spin-pangen/src/pant.rs:162-197` (`put_el`) always calls
  `case_cache`. C's `put_el` has a leading `switch (e->n->ntyp)` that routes
  `ELSE`→case 2, `'.'`/`GOTO`/`BREAK`→case 1, and a `'c'` guard whose lhs is the
  constant `1` (`(1)` / `true` / `skip`)→case 1, each via `putskip` + a
  *generic* settr (no per-element pan.m/pan.b case), **before** `case_cache`.
- **Why it matters:** a standalone `true`/`(1)`/`skip` guard is admitted today
  (`expr_supported(Const(1))` = true). The Rust gives it a fresh `uniq` case and
  a non-generic settr `forw`/`back`; the oracle gives it generic `forw=1, back=0`
  and **no** pan.m/pan.b case. Diverges in all three files. `else`/`goto`/`break`
  are gated out today so only the `'c'`-const-1 case is reachable now, but the
  whole switch will be needed for those kinds and should land together.
- **C oracle:** `Src/pangen2.c:1881-1936` (the `put_el` head: GOTO target resolve
  at 1881-1894, the `e->merge_start||e->merge → non_generic` short-circuit at
  1897, then the `switch` 1901-1936). Note the merge short-circuit must run
  *first* (a merged step never takes the generic path).
- **Fix:** add the `non_generic`/generic split to `put_el`. For the *minimal*
  in-scope hole, special-case `'c'` with `Expr::Const(1)` (and only when not in a
  merge chain) → emit the generic `settr(Seqno, status&ATOM, a, 1, 0, ...)` form
  + the comment/glob/tpe tail, skipping `case_cache`. Defer ELSE/'.'/GOTO/BREAK to
  the branch/goto stage but structure the switch now so they slot in. Until then,
  an alternative stop-gap is to *gate out* a bare `Const(1)` guard
  (`expr_supported` already the guardrail) — but that loses coverage, so the
  routing fix is preferred.

### C5 — dead-variable list order is reversed for 2+ dead vars in a step (CORRECTNESS)

- **Where:** `crates/spin-pangen/src/fsm.rs:263-265` (`ana_var` **appends** to
  `val[usage]`) and `fsm.rs:319` (`fsm_ana` 2nd pass **prepends** to `dead` via
  `.insert(0, ...)`).
- **Why it matters:** C `ana_var` **prepends** to `Val[usage]`
  (`u->nxt = t->Val[usage]; t->Val[usage] = u`, so `Val` is reverse-encounter
  order), and `FSM_ANA` **prepends** to `dead` while iterating `Val`
  (`u->nxt = step->dead; step->dead = u`) — net result: C's `dead` ends up in
  **forward** encounter order. The Rust does append-then-prepend, yielding
  **reverse** encounter order. So the Rust `dead` list is the *reverse* of C's
  whenever a step has ≥2 dead vars. That changes (a) the `(trpt+1)->bup.ovals[i]`
  slot each dead var is assigned in `doforward` and (b) the order of the
  `/* dead N: var */` comment lines and the pan.b restores. p95.2 has exactly one
  dead var per step, so it is unaffected — but this is a genuine divergence
  waiting for a 2-dead-var step.
- **C oracle:** `Src/pangen5.c:559-561` (`ana_var` Val prepend),
  `Src/pangen5.c:407-410` (`FSM_ANA` dead prepend).
- **Fix:** the cleanest faithful match is to mirror C's two prepends. Easiest:
  in `ana_var` **prepend** (`val[usage].insert(0, u)`) instead of `push`, and in
  `fsm_ana` keep the `.insert(0, ...)` prepend — this reproduces C's
  reverse-of-reverse = forward order. Add a unit test with a step reading two
  dying locals (e.g. `(a==1 && b==2) -> c = 3` with `a`,`b` local & dead) pinning
  both the `bup.ovals[]` slots and the dead-comment order.

### C6 — `VarRef` index/field subexpressions are not gated (CORRECTNESS, latent panic)

- **Where:** `crates/spin-pangen/src/pant.rs:118-130` (`expr_supported`):
  `Expr::Var(_)` is unconditionally `true`, and `Stmt::Assign` checks only the
  RHS (pant.rs:111) — the lvalue's index/field is not checked. But the renderer
  walks the array index through `expr()` (`putstmnt.rs:282-291`), which can reach
  the channel/remote `unreachable!` arms (putstmnt.rs:243-245).
- **Why it matters:** an admitted `a[len(q)] = 1` (array index = a channel op)
  would pass the gate (RHS `Const(1)` is fine, `Var` lvalue is "supported") and
  then **panic** in `expr()` rendering the index. Same risk for a struct-field
  ref whose index is unsupported. Low likelihood among leaf-linear models, but it
  violates the *admitted ⇒ renderable* invariant.
- **C oracle:** `putname` renders index expressions (`Src/pangen2.c:3401`
  region); the divergence is purely the Rust gate, not the renderer.
- **Fix:** make `expr_supported(Expr::Var(vr))` recurse into `vr.index` and
  `vr.field` (and the ASGN lvalue), returning false if any sub-expr is
  unsupported. A handful of lines; closes the panic path.

### C7 — `any_undo`/ASGN-undo miss `run` inside PRINT/ASSERT and the ASGN RHS (CORRECTNESS)

- **Where:** `crates/spin-pangen/src/pant.rs:647-654` (`any_undo`) returns
  `false` for `Print`; and `crates/spin-pangen/src/putstmnt.rs:382-396`
  (`undostmnt` ASGN) restores the lvalue but does **not** `check_proc(rhs)`.
- **Why it matters:** C `any_undo` returns `any_oper(now, RUN)` for `PRINT` and
  `ASSERT` (so a `printf(..., run P())` needs a backward case), and C's ASGN
  undo calls `check_proc(now->rgt)` to `delproc` a `run` on the RHS
  (`x = run P()`). The Rust would emit no pan.b undo for the spawned proc → the
  backtrack leaves a phantom process. `assert` is gated out today, and
  `printf`/ASGN with an embedded `run` are unusual, so this is latent — but it is
  a faithful-undo correctness gap, not just style.
- **C oracle:** `Src/pangen4.c:208-223` (`any_undo`: `'c'`→`any_oper(lft,RUN)`,
  ASSERT/PRINT→`any_oper(now,RUN)`), `Src/pangen4.c:163-173` (ASGN undo:
  `... = trpt->bup.oval...` then `check_proc(now->rgt, m)`).
- **Fix:** (a) `any_undo` Print/Assert → return `expr_has_run` over its args;
  (b) `undostmnt` ASGN: after `bup_restore_suffix`, call `self.check_proc(b,
  rhs)`. Note the ASGN already stores the rhs in the AST, so it's available; the
  `check_proc` helper already exists (putstmnt.rs:400-424). Cheap and brings the
  undo fully in line with C.

### C8 — `has_global` omits the `hidden&64` global exclusion (FAITHFULNESS, low)

- **Where:** `crates/spin-pangen/src/globals.rs:112-118` (`has_global_var`)
  classifies a symbol global iff `context.is_none()`, with no hidden check.
- **Why it matters:** C excludes hidden globals (`n->sym->hidden&64`) — they
  return 0 from `has_global`. A `hidden` global referenced by a transition would
  get settr `g=1` in Rust vs `g=0` in C. The `Symbol` already carries
  `vis: Vis` (the `putname` non-terse branch even checks `vis != Vis::Hidden`),
  so the data is available. Very rare in the leaf-linear corpus, hence low.
- **C oracle:** `Src/pangen2.c:2306-2311` (NAME: `context || (hidden&64) ||
  _pid || _` → 0).
- **Fix:** in `has_global_var`, also return `false` when the resolved symbol is
  hidden (map `Vis::Hidden` to C's `hidden&64`, confirming the bit semantics —
  C's `hidden&64` is the "internal/predef" bit, which may not be exactly the
  `hidden` keyword; verify against `spin-sym` before wiring). The RUN→`false`
  shortcut (proc_is_safe) is correctly documented as unexercised — keep, but see
  F-notes.

---

## (iii) Simplifications / hack-removal

These are quality cleanups; none change output. The author values simplicity and
elegance, so these are worth doing while the code is small.

- **S1 — `node.clone()` / `dead.clone()` in the walk.** `doforward`
  (pant.rs:376, 379) clones the element node and its dead list only to dodge the
  `&g` borrow while also taking `&mut b.tm`. Restructure so the renderer reads
  borrowed facts: pass `&ElNode` and `&[DeadVar]` (the buffers are separate from
  `g`/`merge`, so the borrows don't actually conflict once `eid` is resolved up
  front). Removes two per-element allocations.

- **S2 — bundle the walker arguments into a `WalkCtx`.** Four functions carry
  `#[allow(clippy::too_many_arguments)]` (pant.rs:132, 161, 199, 407) threading
  `b, g, merge, marks, ctx, ... , uniq`. A `WalkCtx<'a>` holding `g`, `merge`,
  `marks`, `tn`, `uniq` (and `ctx`/`b` as needed) would drop the allows and make
  the `uniq`/`marks` mutation points auditable — currently the counter ownership
  is spread across signatures, which is exactly what made the `merge_mark`
  lifecycle hard to verify. (codex and I both flagged this independently.)

- **S3 — the per-case backup state is split across two structs.** C keeps one
  state machine (`YZ[]`, `CnT[]`, `YZmax`, `YZcnt`, `multi_oval`, `multi_needed`,
  `multi_undo`). The Rust splits it: `Bup` (yz/cnt/yzcnt) lives in the walker,
  `multi_oval`/`multi_needed`/`multi_undo` live in `PutCtx`. The split is *why*
  the restore-ordering correctness took the most effort to confirm. Consider a
  single `CaseBackup` owned by the walker and threaded into the renderer methods,
  so the invariants (multi_oval advances on bup, retreats on restore; check_needed
  fires once) are visible in one place. This is the largest cleanup and would
  also de-risk the next stages.

- **S4 — `Bup::cnt()` grow-on-demand is defensive.** C uses fixed `CnT[]` with a
  `fatal("cannot happen")` on underflow (pangen2.c:1599). The Rust silently grows
  with zeros, which would *hide* a YZcnt indexing bug rather than surface it.
  Either index a fixed-size buffer with a debug assert, or keep the Vec but add a
  `debug_assert!` that `yzcnt >= 0` and that pops never underflow (the `.expect`
  on `yz.pop()` at pant.rs:451 is the right instinct — extend it to `cnt`).

- **S5 — `expr_has_run` is duplicated** in `pant.rs:657-667` and
  `fsm.rs:622-632` (and the `check_proc` walk in putstmnt.rs is a third variant).
  Hoist one shared `expr_has_run` (e.g. into `globals.rs` or a small `ast_util`)
  and reuse. Minor.

---

## (iv) False positives / already-scoped (considered and dismissed)

codex raised these; each is **out-of-scope by the author's explicit design** (see
`plans/spin-rust-migration-phase8-stageE-notes.md`) and protected by the
`node_supported` gate, so none is a current bug. Listed so the author knows they
were checked.

- **ccache (duplicate-case sharing).** Absent by design; documented. Will be a
  byte-exact blocker only once enabled (`Src/pangen2.c:1712, 1860`). Not a bug
  now — the walker never sets `ccache`, matching the oracle's default for these
  models (the corpus is byte-exact without it).

- **has_lab / CHECK2 in `eligible`/`canfill_in`** (fsm.rs:555). Correctly noted
  as a TODO; no in-scope merge model uses labels/remote refs, and such models are
  gated out upstream. Must become a merge veto before labels/remote refs are
  admitted (`Src/pangen5.c:122`). Tracked, not a bug.

- **Det / m_loss paths** (the `if (Det)` non-determinism check at pangen2.c:1533
  and the `+delta_m` send-loss at 1825). Both apply only to `D_proctype` and
  channel `'s'` sends, neither of which is in scope. Correctly omitted.

- **`run` validation side-effects** (param count / mtype / priority / claim
  fatals at pangen2.c:2433). These are *front-end diagnostics*, not pan.t/m/b
  output — they don't affect the generated bytes for valid corpus models. Out of
  scope for a byte-exactness review of the generator. (Parser-level concern.)

- **`fsm_dfs` unknown-state → 1 vs C `fatal`** (fsm.rs:350 vs pangen5.c:66). C
  aborts on a missing FSM state; the Rust returns "no read reachable". For the
  leaf-linear FSM every state exists, so the branch is unreachable today, and on
  divergence C would *crash* (not emit different bytes), so this cannot cause a
  byte mismatch. It is a debugging-aid gap once branches/gotos build richer FSMs:
  worth a `debug_assert!`/`unreachable!` to surface malformed construction
  early, but **not** a correctness bug. (Recommend the assert as a next-stage
  safety net.)

- **Multi-edge / branch FSM, escapes, struct-field symbol identity, linear-only
  `putproc` walk, `merge_mark`-via-external-map fragility.** All next-stage
  concerns (codex's section d). Real *risks*, correctly anticipated in the module
  docs; nothing to fix in the current scope. The single-edge FSM and linear walk
  *will* need the faithful `put_seq`/multi-edge rebuild before if/do/atomic/goto
  land — see the action list.

Additionally, I independently re-verified and **cleared** the areas codex
explicitly said it found no bug in (and I agree): the `merge_mark` increment
condition (`f->merge_in == 1`, pant.rs:298-300 vs C:1820), the stub gate
(`merge_mark>0 || (merger && merge_in==0)`, pant.rs:219 vs C:1689-1690), the
`nrhops`/`nr_bup` counting incl. the special-2 `x=0` skip handled via `good_dead`
(fsm.rs:392-394 drops it from `dead`, so `nr_bup` over `dead.len()` is correct —
a clean factoring of C's inline skip at pangen2.c:1462-1465), the settr
`j`/`mark`/`bupcase` selection (pant.rs:334-351 vs C:1863-1871), the
last-step-wins `mark = fe.status & (ATOM|L_ATOM)` (pant.rs:296 vs C:1818), and
the `multi_oval` scalar/array restore arithmetic (putstmnt.rs:130-149 vs
C:1562-1568 / pangen4.c:168-171). These are correct.

---

## (v) Prioritized action list

1. **C1 (now, 1 line):** gate out `Stmt::Printm` in `stmt_supported` — closes a
   hard panic path. Highest priority: it's a crash, trivial to fix.
2. **C6 (now, few lines):** recurse `expr_supported` into `VarRef.index`/`field`
   and the ASGN lvalue — closes the other latent panic path.
3. **C5 (now, ~3 lines + test):** flip `ana_var` to prepend so the `dead` list
   matches C's forward order; pin with a 2-dead-var unit test.
4. **C2, C3 (now, small + tests):** printf comment args; `getweight` timeout. Both
   diverge for shapes the gate already admits.
5. **C7 (now, small):** `any_undo` Print/Assert and ASGN-RHS `check_proc(rhs)`.
6. **C4 (with the goto/branch stage):** add the `put_el` generic-case switch;
   stop-gap by gating out bare `(1)` guards if shipping before then.
7. **C8 (low, when convenient):** `has_global` hidden exclusion (verify the
   `Vis::Hidden` ↔ `hidden&64` semantics first).
8. **S1–S5 (cleanup, before next stage):** prefer **S2 + S3** (the `WalkCtx` and
   unified `CaseBackup`) — they directly de-risk the branch/atomic/goto work and
   make the counter invariants auditable. S1/S4/S5 are quick wins alongside.

Net: **8 confirmed issues** (7 CORRECTNESS incl. 2 latent panics, 1 low
FAITHFULNESS), all latent against the current 6-model floor, all gate-hole or
order/constant divergences with concrete one-to-few-line fixes; plus 5
simplifications. The merge/dead/backup core that was the riskiest port is sound.
