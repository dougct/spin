# Phase 8 — Session-2 Review Remediation Plan

> Companion to `plans/spin-rust-migration-phase8-session2-review.md` (codex/gpt-5.5
> review) and the cluster plan `plans/spin-rust-migration-phase8-atomic-dstep-merge.md`
> (steps B.0 / B.1 / C.1). Covers the three UNCOMMITTED changes:
> `src/{pant.rs,fsm.rs,comment.rs,putstmnt.rs}`.
>
> **State at review (verified):** `cargo test -p spin-pangen` green; corpus
> `pan.t/m/b = 29/26/27`; floors still **28/26/27** (not raised — separate-commit
> discipline observed); clippy + fmt clean. The session-2 changes are byte-correct
> on the current corpus.
>
> **Reviewer verdict (Opus-4.8, independent of codex):** the three changes are
> faithful to the C oracle and byte-exact on every exercised path. Codex surfaced
> four findings; **two are accepted as low-risk hardening, one is accepted as a real
> *latent* bug this change newly introduced, and one (its top "Medium") is correct in
> the abstract but PRE-EXISTING + unexercised, so its proposed remediation is
> rejected as premature.** Every codex "Checked Correct" claim was re-verified and
> holds.

---

## 0. Independent re-verification of the change (what was confirmed)

Re-checked line-by-line against `Src/pangen2.c`; all of the following are FAITHFUL —
do not "fix" them:

- **B.1 `.`/GOTO special case** (`pant.rs:534-537`) vs `pangen2.c:1689-1705` +
  `haveit` 1869-1871. Emits a real `settr(e->Seqno, e->status&ATOM, a, 1, 0, "`,
  returns `false` (→ `put_el` tail appends comment + `/* m: */` + `reached`), exactly
  as C's `casenr=1; j=a; goto haveit` returning `casenr=1` (>0). The truly-unreachable
  stub returns `true` (→ early `return`), matching C's `return -1`. **Witness:**
  `tests/golden/sat.pml/pan.t:48` is byte-identical to the test's asserted
  `settr(11,0,13,1,0,".(goto)", 0, 2, 0); /* m: 13 -> 0,14 */` — note seqno 12 (trans
  index, `e.seqno`) vs Seqno 11 (settr arg, `e.global`), which proves `e.global` ==
  C `e->Seqno` here.
- **BREAK exclusion** is correct AND complete: C tests only `ntyp != '.' && != GOTO`
  (1692-3); Rust matches only `Nop | Goto` (534). A merge-chain BREAK reaches
  `case_cache` (via `generic_casenr` → `None` because `Break` returns `Some(1)` only
  when not a merge step) and lands on the `settr(0,…)` stub, as in C.
- **`merge_mark` interaction:** the special branch does not touch `marks`; the only
  increment is in the fold loop (`pant.rs:619-620`) gated on `merge_in == 1`, matching
  `pangen2.c:1820`. Processing order makes a folded `.`/GOTO carry `merge_mark > 0` by
  the time its own `case_cache` runs.
- **Generic routing equivalence:** `pant.rs:466-473` (skip generic when
  `merge_start||merge`) == C `goto non_generic` (1896-8); non-merged `.`/GOTO/BREAK
  still use generic case 1.
- **`Plain` path byte-identity:** `comwork` → `comwork_styled(&Plain)`; `Plain::put`
  emits the bare name exactly as the old `put_varref` base did; every recursive arm
  (`wrap`, `rarg`, field recursion, index) threads the same `style`. Empirically: all
  existing comwork callers (settr `"txt"`, `// STATE` comments, ltl echo) unchanged —
  corpus pan.t/m/b held at 29/26/27 and lib tests green.
- **PREDEF (`_pid`) verbatim:** `spin_sym` never registers PREDEFs
  (`spin-sym/src/lib.rs:460-499` only adds globals/params/locals/proctypes/typedefs),
  so `lookup("_pid")` → `None` → verbatim, matching C's `s->type != PREDEF` skip.
  (See item 1 — make this explicit, not incidental.)
- **B.0 characterization test:** hand-derived `(seqno, merge_start, merge)` tuples
  are the right shape (it tests `MergeFacts::analyze`, not pan.t formatting); the
  `collect` helper's `seen`/`last` traversal is sound.

---

## 1. ACCEPTED — Low: explicit PREDEF check instead of symbol-table-miss (codex Low #3)

**Change.** In `WithProcname::put` (`putstmnt.rs:786-801`) and `logval_name`
(`putstmnt.rs:728-759`), branch on `predef_kind(name).is_some()` *before* the
`syms.lookup` call: if it is a PREDEF, emit the name verbatim (no prefix, no
simplify); otherwise keep the existing lookup-driven local/global logic. The helper
already exists at `putstmnt.rs:825-832`.

**C-oracle justification.** `pangen2.c:3386-3388` gates the entire simplify+procname
block on `s->type != PREDEF`. The current Rust relies on the *coincidence* that
PREDEFs are absent from the table; an explicit `predef_kind` check encodes C's actual
predicate.

**Byte-exactness risk.** None for the current corpus. The six PREDEF names
(`_p`,`_pid`,`_priority`,`_last`,`_nr_pr`,`_`) are not in the symbol table, so today
they already hit the verbatim branch; routing them through `predef_kind` first yields
identical bytes. No non-PREDEF name is in `predef_kind`, so all real locals/globals
are untouched. **Strict no-op now; protective if PREDEF registration is ever added
(e.g. to mirror `main.c:1154-1159`).**

**Verify.**
- New unit test: `logval_name` over a `_pid`-indexed array (e.g. `a[_pid]`) →
  `a[_pid]` (verbatim `_pid`, no `pid`, no `ctx:`). Pin the contract.
- `cargo test -p spin-pangen`
- `cargo test -p spin-pangen --test corpus_gen -- --nocapture` → must stay
  **29/26/27** (this is the regression gate; a wrong predef branch dropped pan.m to
  24 in the first C.1 attempt — this test prevents recurrence).

---

## 2. ACCEPTED — Medium (rescoped to Low/latent): WithProcname must not procname-prefix struct *fields* (codex Medium #2)

**Problem (real, NEW, latent).** `put_varref` applies the *same* `NameStyle` to the
base name AND every `.field` (`comment.rs:138-148`). With `style = WithProcname`, a
field name inside a styled index is looked up as if it were a proctype-local: if a
field name collides with a local, Rust would emit `s.cell:f` where C emits `s.f`; an
unresolved field is emitted verbatim where C still terse-`simplify_name`s a non-PREDEF
field. C suppresses the procname prefix on fields because `putname` recurses with
`pre="."` and the prefix branch requires `strcmp(pre, ".")` (`pangen2.c:3388-3391`),
and renders the field via `putname(fd, ".", n->rgt->lft, …)` (3453-3455). **This is a
divergence the session-2 change newly introduced** (the old index path used `Plain`,
which never looks up names, so fields were always verbatim).

**Why only Low/latent, not Medium-active.** `WithProcname` is applied ONLY to
`vr.index` (the array-index expr). To trigger, a logval array index must contain a
*struct-field* reference (e.g. `board[s.f]`), AND (for the wrong-prefix flavor) the
field name must collide with a proctype local. No corpus model exercises a struct
field inside a logval array index — so this is latent, not an active byte-divergence.

**Change.** Do not reuse one bare-name styler for base + field. The minimal, faithful
fix: give `WithProcname` a notion of "this is a field position → never prefix, but
still terse-simplify non-PREDEF". Two viable shapes (pick the simpler at impl time):
  - (a) Add an `is_field: Cell<bool>`-free variant: split `put_varref` so the field
    recursion uses a *field styler* (procname-suppressed) — i.e. thread a second
    style, or a `put_field` method on `NameStyle` defaulting to `simplify_name` for
    the styled case and verbatim for `Plain`.
  - (b) Simpler given current scope: since the *only* withprocname caller is the
    logval index and C's field rule there is "simplify, no prefix", have
    `WithProcname` track depth — prefix only at the top-level bare name, simplify
    (non-PREDEF) on deeper field names. The `Plain` styler keeps verbatim everywhere
    (its current behavior — and the old field behavior — must not change).

  **Constraint:** whatever shape, the `Plain` path must remain byte-identical (fields
  verbatim), and the fix must not perturb the *base*-name prefix that life relies on.

**C-oracle justification.** `pangen2.c:3388-3391` (prefix only when `pre != "."`),
3453-3455 (field via `putname(".", …)`), 3394-3396 (terse simplify for non-PREDEF).

**Byte-exactness risk.** None for the current corpus (unexercised). Medium *iff* a
future model puts a struct field in a logval index. Gate on the corpus + a targeted
unit test (`board[s.f]` with `f` both colliding and non-colliding with a local).

**Verify.**
- Unit test: `logval_name` over `a[s.f]`-shaped index → field rendered `simplify(f)`
  with NO `ctx:` prefix, base/index locals still prefixed.
- corpus_gen → stays 29/26/27.

> **Sequencing note:** do this fix BEFORE the dedup in §3 — §3's dedup is only safe
> once `WithProcname` is field-correct (otherwise the dedup would propagate the field
> bug into `logval_name`'s base path too, though base names are never fields so the
> net effect is nil; still, fix the abstraction first).

---

## 3. ACCEPTED — Low: dedup `logval_name` base-var with `WithProcname::put` (codex Low #4)

**Change.** In `logval_name` (`putstmnt.rs:728-759`), replace the inline base-name
rendering (the `Some(sym)` context-prefix + `simplify_name`, and the `None` verbatim)
with a single call to the same styler used for the index:
```rust
let style = WithProcname { syms: self.syms, ctx: self.ctx };
style.put(b, &vr.name);   // base name: identical bytes to today
// ... then vr.index via comwork_styled(.., &style) as now ...
// ... then vr.field via the field-correct path (see §2) ...
```
This removes the duplicated local/global/PREDEF decision (one source of truth), so the
§1 PREDEF hardening is applied in exactly one place.

**C-oracle justification.** Both renderings implement the same `putname` bare-name
rule (`pangen2.c:3386-3399`); they were copied. Deduping does not change semantics.

**Byte-exactness risk.** None — `WithProcname::put`'s `Some`/`None` branches are
already byte-identical to `logval_name`'s base-var branches (verified: same
context-prefix + `simplify_name` on hit, same verbatim on miss). Apply AFTER §1 and
§2 so the single shared styler is both PREDEF-explicit and field-correct.

**Verify.**
- The existing `logval_index_locals_get_procname_prefix` test plus new tests from §1
  (`_pid`) and §2 (`s.f`) must all pass with one shared code path.
- corpus_gen → 29/26/27.

---

## 4. ACCEPTED — Nit: fix the `WithProcname` doc comment (codex Design Note)

**Change.** `putstmnt.rs:778-780` says a global "or unresolved name" renders as "plain
`simplified`". The `None` branch emits the name **verbatim** (no simplify). Reword to:
"a local renders `ctx:simplified`, a global renders `simplified`, a PREDEF/unresolved
name renders **verbatim**." Trivial; bundle with §1.

**Risk.** None (comment only). **Verify:** clippy/fmt clean.

---

## 5. REJECTED — codex Medium #1: "add a `logval_expr` renderer mirroring pangen2 terse `putstmnt`"

**The observation is CORRECT, the remediation is REJECTED (for now).**

Codex is factually right that C renders the logval label via terse `putstmnt`
(`pangen2.c:2973-2976`, `3179-3182`), and that terse `putstmnt` differs from
`comment::comwork` on several nodes — verified against the C source:
- Unary: `putstmnt` emits a **leading space** `" !("/" -("/" ~("` (`pangen2.c:2399-2401`)
  vs `comwork`'s `"!("/"-("/"~("` (`comment.rs:48-52`).
- Ternary: `putstmnt` emits C syntax `( (c) ? (t) : (f) )` (`pangen2.c:3129-3137`) vs
  `comwork`'s ProMeLa `( (c) -> (t) : (f) )` (`comment.rs:98-105`).
- `timeout`/`enabled`/`pc_value`/`np_`: executable-C forms in `putstmnt` vs
  source/comment forms in `comwork`.

**Why rejected as a session-2 remediation:**
1. **Pre-existing, not introduced here.** The logval index used `comment::comwork`
   *before* this change too (the diff only swaps `Plain`→`WithProcname` on that one
   call). The change did not introduce or widen this divergence.
2. **Latent / unexercised.** No corpus model has a unary/ternary/`timeout`/`enabled`
   op inside a *logval array index* (life's index is `(x*5)+y`, pure arithmetic). So
   there is zero active byte-divergence on the 78-model corpus today.
3. **The proposed fix is the wrong shape AND premature.** Bolting a second
   `logval_expr` renderer onto `logval_name` duplicates the executable renderer for
   one call site. The *faithful* end-state is to render the **entire** logval label
   through the existing terse `putstmnt` path (as C does — `putstmnt(fd, lft, m)` with
   `withprocname=terse=nocast=1`), not via `comwork` at all. That is a materially
   larger refactor (route the whole label, base+index+field, through `putstmnt`
   terse) and belongs to a dedicated later step, gated by a model that actually
   exercises a non-arithmetic logval index — not to this byte-exactness-neutral
   session.

**Disposition:** record as a **documented known-divergence** (add one sentence to
`logval_name`'s doc comment noting the label index is rendered via `comwork`, which is
byte-exact for the arithmetic indices the corpus exercises but is not C's terse
`putstmnt` for unary/ternary/special nodes — faithful end-state is to route the whole
label through terse `putstmnt`). Optionally add a `#[ignore]`/commented unit test
capturing the expected C bytes for a unary-indexed logval so the gap is pinned. **No
source-logic change, no FLOOR impact.**

---

## 6. Design decision (confirmed, no change): keep the `NameStyle` trait

Both the reviewer and codex agree: keep the trait, do **not** collapse it to a
`bool`/enum flag. Rationale: `comment.rs` must stay decoupled from `spin_sym` (the
symbol-table lookup that decides local-vs-global lives in `putstmnt.rs`'s
`WithProcname`, not in the generic renderer). A bool would push symbol-aware branching
into `comment.rs` or scatter conditionals through every recursive arm. The trait keeps
the recursive renderer uniform and the one real divergence (logval needing terse
`putstmnt` semantics, §5) is orthogonal to the trait. **No action.**

---

## 7. Execution order & gates

1. **§2** (WithProcname field-correctness) — fix the abstraction first.
2. **§1** (explicit PREDEF check) + **§4** (doc nit) — one commit.
3. **§3** (dedup base-var onto the now-correct shared styler).
4. **§5** — doc-only known-divergence note (optional pinned test).

Each step is byte-exactness-neutral. **Gate every step on:**
```sh
cargo test -p spin-pangen
cargo test -p spin-pangen --test corpus_gen -- --nocapture | grep "gen corpus pan"
# must remain: pan.t/m/b = 29/26/27 (floors stay 28/26/27 — no FLOOR change here)
```
None of these remediations raise a FLOOR or change generated bytes on the corpus;
they are correctness-hardening + simplicity, consistent with the cluster plan's
guardrails (§3: FLOORs only rise, in their own commit; emission order untouched).

## 8. Out of scope (unchanged by this plan)
- The pre-existing `logval_name` limitation that nested fields / a field's own index
  are not recursively rendered (no corpus model exercises it). Note only; defer.
- The faithful "whole logval label via terse `putstmnt`" refactor (§5 end-state) —
  separate future step, needs a non-arithmetic-index witness model.
