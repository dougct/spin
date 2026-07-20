# Phase 8 settr Tpe/EPT (8.E16) review — adversarial correctness + faithfulness

Reviewer pass over the last two commits on `spin-rs-migration`:

- `cbfc155` [spin-rs] Phase 8 (Stage E): full Tpe/EPT settr type pair (8.E16) — the logic.
- `ede69de` [spin-rs] Phase 8: raise pan.t ratchet floor 50->52 (Tpe/EPT) — floor only.

Method: read C's `addTpe`/`cnt_seq`/`typ_seq`/`hidden`/`getNid`/`valTpe`/`Tpe`
(`Src/pangen2.c:1033-1162`) and the `put_sub` propagation (`1186-1283`), then drove
the frozen C oracle (`Src/spin -a`) on hand-built adversarial models and byte-compared
the `settr(...)` tpe0/tpe1 args against `spin_pangen::generate` (via a throwaway test
harness, since deleted). Independent second opinion from gpt-5.5 via `codex` —
REACHABLE, verdict recorded below. `Src/` verified clean; working tree carries only the
pre-existing (non-mine) `plans/spin-rust-migration-phase8.md` edit; no stray `pan.*`,
`.pml`, or throwaway files.

The settr signature is `settr(t_id, a, b, c, d, "src", g, tpe0, tpe1)` — the last two
args are the `(EPT[0], EPT[1])` pair this step produces.

---

## Area 1 — `valTpe` fall-through offsets + `timeout`/`@` — VERDICT: FAITHFUL

Every branch of C's `valTpe` (the fall-thru cases) was oracle-checked and matches the
Rust `val_tpe`/`tpe`:

| node | C value | oracle settr | Rust |
|---|---|---|---|
| `full(a)` | `2+3D+Nid` | `full(a)` → `1503` (Nid=1) | 1503 ✓ |
| `empty(a)` | `2+2D+Nid` | `empty(a)` → `1003` | 1003 ✓ |
| `nempty(a)` | `2+1D+Nid` | `nempty(a)` → `503` | 503 ✓ |
| `nfull(a)` | `2+Nid` | `nfull(a)` → `3` | 3 ✓ |
| `timeout` | `6*D` | `(timeout)` → `3000` | 3000 ✓ |
| send `a!1` | `2+Nid` | `a!1` → `3` | 3 ✓ |
| recv `b?_` | `2+D+Nid` | `b?_` → `504` (Nid=2) | 504 ✓ |
| `@` (end) | `7*D` | `-end-` → `3500` | 3500 ✓ |

The Rust splits the fall-through into an explicit `base` table (`Full=2+3D`,
`Empty=2+2D`, `Nempty=2+D`, `Nfull=2`) `+ chan_nid`. That is the exact arithmetic C's
cascading `res += DELTA` produces at each entry point — a clean, correct un-rolling of
the `switch` fall-through, not a corpus fit. `timeout` is the ONLY corpus-reachable
non-2 guard value (see Area 5), and it drove the 50→52 floor win (ex_6, p347) —
confirmed both models emit `(timeout)` → `settr(..., 1, 3000, 0)`, byte-exact.

## Area 2 — `Tpe`'s `'c'` gate vs the `else Nn[0]=n` path — VERDICT: FAITHFUL

C wraps a bare expression STATEMENT as `nn(ZN,'c',expr,ZN)` (spin.y:712), so `Tpe`
hits the `n->ntyp=='c'` branch and runs `hidden(n->lft)` on the inner expression.
Every OTHER statement node (`'s'` send, `'r'` recv, `ASSERT`, `@`) takes the
`else Nn[0]=n; EPT[0]=valTpe(n)` path — `hidden` never runs on it.

The Rust `tpe()` maps this exactly:
- `Stmt::Expr(e)` = C's `'c'` node → `hidden(e, …)`.
- `Stmt::Send`/`Stmt::Recv` → the send/recv `valTpe` arms directly (the `else` path).
- `ElNode::Stop` = `@` → `7*D` (the `else` path).
- everything else (`assert`, `else`, `printf`, `np_`, poll guard, …) → `_ => (2,0)`.

Adversarial oracle checks of the `else` path (all PASS): `assert((x>0))` → `2`;
`else` → `2`; poll guard `(a?[1])` → `2`. All three match C: an assert node hits
`else`→`valTpe` default (2); `else` is a generic-case transition (2); the poll is
inside a `'c'` but `hidden` does not gather it (2).

Faithfulness of the routing (codex finding 4): the only way a `timeout`/`probe`
reaches `tpe()` is INSIDE a `Stmt::Expr` guard — the parser lowers every bare
expression guard (`timeout`, `skip`, comparisons, probes) to `Stmt::Expr(Box<Expr>)`
(`spin-parser/src/stmt.rs:251/422/456`), i.e. C's `'c'` wrap. A bare `timeout` guard
was oracle+Rust confirmed to give `(3000,0)` in BOTH, proving it is NOT reaching the
`_ => (2,0)` arm. So there is no node type where C's `else`→`valTpe` diverges from the
Rust `_ => (2,0)` (send/recv/@ are the only non-2 `else`-path leaves, all explicitly
handled).

## Area 3 — `hidden`'s operator set + ternary — VERDICT: FAITHFUL

C's `hidden` gathers `FULL/EMPTY/NFULL/NEMPTY/TIMEOUT`, recurses `lft` for the unary
set `{'!', UMIN, '~', ASSERT, 'c'}`, and recurses `lft`+`rgt` for the 19-entry binary
set (incl. the ternary `'?'`, stored `'?'(cond, OR(then,else))`).

Rust `hidden`: `Probe|Timeout → push`; `Un(_,x) → recurse` (Rust `UnOp` =
`{~, UMIN, !}` = C's unary-op subset exactly); `Bin(_,l,r) → recurse l,r` (Rust
`BinOp`'s 18 variants map 1:1 into C's binary list); `Cond(c,t,f) → recurse c,t,f`.

- **Ternary**: C's `'?'(cond, OR(then,else))` recurses cond then `OR`, and `OR`
  recurses then+else — gathering probes from all three. Rust `Cond` recurses all three
  directly — behaviorally identical. Oracle-confirmed: `(x -> timeout : timeout)` →
  `(3000, 3000)` (two timeouts gathered, order preserved), matched byte-for-byte by
  Rust. This is the one *reachable* exercise of the `Cond` path (timeout is the only
  probe-class expression the grammar allows inside a ternary — channel-status probes
  are syntax errors there and in `!`/comparison position, so those `hidden` sub-cases
  are grammar-unreachable for probes).
- **`ASSERT`/`'c'` in `hidden`** (codex finding 1): these are DEFENSIVE/dead cases in
  C — an `assert` is a statement, never an expression subterm, so it can never appear
  inside a `'c'` guard's tree (oracle: `(assert(x) && x)` is a syntax error). Rust's
  omission of an `ASSERT` arm in `hidden` is therefore faithful: the case can never
  fire on the `Tpe` path. (`'c'` likewise never nests inside another `'c'`'s expr.)
- **`len`/`enabled`/`pc_value`/`get_priority`** deliberately NOT recursed: C's switch
  omits `LEN` and the builtins, so a probe nested in them is not gathered. Rust's
  `_ => {}` covers `Expr::Len/Enabled/PcValue/GetPriority` identically. Oracle:
  `(len(a)>0)` → `2` (local), matched by the direct unit test.

## Area 4 — `hidden`/`typ_seq` `>2 → 5*DELTA non-mixing` + `Nn`/`TPE` two-slot fill — VERDICT: FAITHFUL

Both the guard-level (`Tpe`: `hidden()>2 → EPT=(5*D,0)`) and the atomic-level
(`typ_seq`: `T_sum>2 → TPE=(5*D,0)`) non-mixing rules are ported and oracle-checked.

- **Guard-level pair + non-mixing** (unit test, direct `ctx.tpe()`): two probes →
  `(EPT[0], EPT[1])` in source order; three probes → `(2500, 0)`. Correct.
- **Atomic-level** (oracle, reachable via send/recv, since probes bail — Area 5):
  - `atomic { a!1; b!2 }` → `typ_seq` pair `(3, 4)` — head edge2 + all inner leaves
    carry `3, 4`. Rust byte-identical.
  - `atomic { a!1; b!2; c!3 }` → 3 distinct → `(2500, 0)` non-mixing. Rust identical.
  - `atomic { timeout; a!1 }` → `(3000, 3)` (source order). Rust identical.
  - non-atomic `{ a!1; b!2 }` → head inherits top-level `(2, 0)`; each leaf uses its
    own `Tpe` (`a!1`→3, `b!2`→4). Rust identical (`put_sub` NON_ATOMIC passes
    `Tt0/Tt1`; ATOMIC passes `TPE`). This confirms the `put_el` `if tt0!=2 {(tt0,tt1)}
    else {Tpe}` inheritance and the `put_sub` ATOMIC-vs-NON_ATOMIC split.

**The two-slot `TPE[(T_sum++)%2]` + OOB dedup vs Rust `Vec`** (codex finding 2): the
Rust `seen: Vec` (unbounded, `contains` dedup, `len()>2` collapse) is observably
identical to C for every case: 0 distinct → `(2,0)`; 1 → `(v1,0)`; 2 → `(v1,v2)`;
≥3 → `(5*D,0)`. C's modulo-2 overwrite and the `for i<T_sum` loop reading past the
2-slot array (undefined for `i≥2`) are pure implementation artifacts: once a 3rd
distinct value arrives, `typ_seq` overwrites the output to `(5*D,0)` regardless, so the
overwrite/OOB history can never change the observable `(TPE[0],TPE[1])` or the `>2`
decision. The `Vec` is a cleaner AND faithful reproduction — this is elegance, not a
hack. gpt-5.5 agrees the observable result matches (only quibbles that the *mechanism*
differs, which is immaterial since the artifacts are unobservable).

## Area 5 — Reachability of the new machinery — VERDICT: FAITHFUL (scoped-ahead), documented HONESTLY

The single most important finding of this review: on the REAL generation path today,
the new `hidden`/`val_tpe`/non-mixing PROBE machinery is **unreachable**. The walker's
gate `expr_supported` (`pant.rs:238`) returns `false` for `Expr::Probe(..)` and
`Expr::Len(_)`, so ANY channel-status-probe or `len` guard makes the whole walk BAIL
(empty pan.t). Confirmed: `full/empty/nfull/nempty/len` single- and multi-probe models
all emit an EMPTY pan.t from `spin_pangen::generate`, while the oracle emits full pan.t.

What IS reachable and drives the corpus win:
- `timeout` guards (6*D) — the actual 50→52 win (ex_6, p347.pftp.ses5).
- send/recv `valTpe` (2+Nid / 2+D+Nid) — reachable in every channel model.
- the ternary-with-`timeout` `Cond` path.
- the atomic/`typ_seq` pair + non-mixing via send/recv (Area 4).

This is a legitimate faithful-port-ahead-of-reachability, not dead-by-accident: the
corpus DOES contain probe models (cambridge, hajek, diskhead, pftp, train) that
currently bail on the `Probe`/`Len` gate; when the probe RENDERER lands and
`expr_supported` admits `Probe`, this exact code will finally be exercised — I verified
against the oracle that pftp's `(((s_state==0)&&nfull(s2f)))` → `10` (single probe deep
in a nested `&&`) and its atomic block's `(506, 7)` pair are precisely what this
`hidden`/`typ_seq` code computes. So the mechanism is faithful in advance. The commit
message is honest about this ("The pair's probe/non-mixing paths are now faithful too,
but have no NEW corpus win yet"); the corpus floor (52) rests only on the reachable
`timeout` value.

No bug, no hack — but a reviewer should note that the probe paths are covered ONLY by
the direct unit test (`tpe_guard_probes_and_non_mixing`), not by any end-to-end corpus
byte-comparison, until the `Probe` gate opens.

---

## Summary verdicts

| Area | Verdict | Note |
|---|---|---|
| 1. valTpe offsets + timeout/@ | FAITHFUL | all 8 node values oracle-exact; timeout drives the corpus win |
| 2. `'c'` gate vs `else Nn[0]=n` | FAITHFUL | send/recv/@ = only non-2 `else`-path leaves, all handled; else/assert/poll → 2 (oracle-confirmed) |
| 3. hidden op-set + ternary | FAITHFUL | op sets map 1:1; ternary via Cond exact; ASSERT/'c' in hidden are C dead-code, correctly omitted |
| 4. non-mixing 5*D + two-slot fill | FAITHFUL | guard + atomic non-mixing oracle-exact; Vec = observably identical to C's modulo-2/OOB artifacts |
| 5. reachability | FAITHFUL (scoped-ahead) | probe machinery UNREACHABLE today (walker bails on Probe/Len); only unit-test-covered until the Probe renderer lands |

## No real bugs, hacks, or corpus-only matches found.

The offset arithmetic is a correct un-rolling of C's fall-through (not a per-corpus
lookup); the `Vec` is a faithful and cleaner stand-in for C's two-slot bookkeeping; the
op sets and the `'c'`-gate routing match C exactly; the PANT_DIAG debug scaffold removal
is a clean deletion. The probe paths are unreachable-ahead, not wrong.

## Simplicity / elegance

- `val_tpe`'s explicit `base` table is clearer than C's cascading `res += DELTA` and is
  provably equivalent — a genuine improvement.
- `hidden` collecting `&Expr` into a `Vec` and `tpe`/`typ_seq` sharing the `>2` collapse
  is clean and reads directly against the C.
- One minor readability nit (NOT a correctness issue): `tpe()`'s `Stmt::Expr` arm and
  `typ_seq` both re-implement the "`>2 → (5*D,0)` else `(first, second)`" collapse
  inline; a tiny shared helper (`fn collapse(vals) -> (i32,i32)`) would remove the
  duplication and make the two `5*DELTA` sites (C's `Tpe:1152` and `typ_seq:1068`)
  visibly the same rule.

## gpt-5.5 second opinion: REACHABLE (codex, `-m gpt-5.5`).

Codex verdict: "not fully faithful," raising: (1) `hidden` omits `ASSERT`/`'c'`
recursion, (2) `Vec` ≠ C's two-slot mechanism, (4) `_ => (2,0)` could diverge for bare
timeout/probe/@ nodes. **All three were investigated against the oracle and found NOT
to be real divergences:** (1) the ASSERT/'c' `hidden` cases are grammar-unreachable
(assert cannot nest in a guard expr — syntax error), so omitting them is faithful;
(2) codex itself concedes the observable result matches, and the two-slot artifacts are
provably unobservable; (4) the parser lowers every bare guard (incl. `timeout`/probes)
to `Stmt::Expr`, so no bare timeout/probe/@ ever reaches the `_` arm (oracle: bare
`timeout` → 3000 in both). Codex confirmed the valTpe offsets (Q3) are correct. So
codex corroborated the offset arithmetic and DISPUTED faithfulness on grounds that this
review verified to be non-issues via the oracle.

## Recommended follow-ups (no fix applied — review only)

1. (elegance) Factor the "`vals.len()>2 → (5*D,0)` else `(vals[0]|2, vals[1]|0)`"
   collapse into one shared helper used by both `tpe()`'s `Stmt::Expr` arm and
   `typ_seq` — makes the two C `5*DELTA` sites visibly one rule and removes duplication.
2. (coverage, when the Probe renderer lands) The moment `expr_supported` admits
   `Expr::Probe`, add an end-to-end corpus byte-check (cambridge/hajek/diskhead/pftp/
   train) so the probe/non-mixing paths get oracle coverage, not just the direct unit
   test — the pftp atomic `(506, 7)` pair is a ready oracle fixture.
3. (doc, optional) A one-line note in `val_tpe`/`hidden` that the probe paths are
   walker-unreachable today (gated in `expr_supported`) would flag to the next reader
   that these arms are exercised only by the unit test until the Probe stage.
