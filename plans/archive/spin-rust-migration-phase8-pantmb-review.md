# Phase 8 pan.t/m/b review — adversarial correctness + faithfulness

Reviewer pass over the last three commits on `spin-rs-migration`:

- `dd6b28c` pan.m/pan.b: claim heads its block with `/* CLAIM name */` (was `/* PROC name */`)
- `481444b` pan.m: spin_assert source-text uses putstmnt-terse (` !(` unary)
- `708783a` facts: count has_priority (run/proctype priority, get/_priority)

Method: drove the frozen C oracle (`Src/spin -a`) on adversarial hand-built models
and byte-compared against `spin_pangen::generate` (via a throwaway test harness,
since deleted). Independent second opinion obtained from gpt-5.5 via `codex` —
REACHABLE, corroborated all three findings below.

`Src/` verified clean and oracle rebuilt before finishing. Working tree clean.

---

## Commit dd6b28c — CLAIM/PROC header — VERDICT: FAITHFUL (with a documented latent gap)

C (pangen2.c:1009-1015) heads a proctype's pan.m and pan.b blocks with
`/* CLAIM name */` iff `p->b == N_CLAIM || E_TRACE || N_TRACE`, else `/* PROC name */`.
Rust keys on `ProcKind::Never`.

Adversarial oracle checks (all PASS):
- never claim -> `/* CLAIM never_0 */` in BOTH pan.m and pan.b. pan.b byte-identical to C.
- normal `active proctype P` -> `/* PROC P */` (both files).
- `init` -> `/* PROC :init: */`; full pan.m AND pan.b byte-identical to C.

**Latent gap (not a regression, pre-existing):** keying on `ProcKind::Never` is
INCOMPLETE relative to C's three-type test. C also heads `E_TRACE`/`N_TRACE`
(trace/notrace blocks) with `/* CLAIM ... */`. Proof: `trace { c!1 }` -> C emits
`/* CLAIM :trace: */` in pan.m/pan.b; Rust emits only `/* PROC P */` because
`spin-flow/src/build.rs` DROPS `Unit::Trace` at the `_ => {}` arm (line 79) — a
trace block never becomes a `ProcEntry`, so it never reaches `putproc`. So the
keying is LOCALLY faithful (correct for everything Rust actually emits: only Never
and Proctype/Init reach putproc) but the CLAIM keying will need extending to
E_TRACE/N_TRACE when trace/notrace support lands. leader_trace.pml (in the 78-model
manifest) already diverges wholesale for this reason — below the corpus floor, so
it does not gate.

Note a related pre-existing inconsistency surfaced while reviewing: `facts.rs`
(line 108-111) DOES count `Unit::Trace` as a process (`nr_rdy += 1`) and scans its
body, while `build.rs` drops it. So `nr_rdy`/NR_PR would disagree with the proc
list for a trace model. Not introduced by these commits; flagged for the trace work.

Simplicity: the `is_claim`/`kind` two-line change is clean and well-commented.

---

## Commit 481444b — spin_assert source-text (putstmnt-terse) — VERDICT: NOT FULLY FAITHFUL

C renders the `spin_assert(<exec>, "<src>", II, tt, t)` source-text (2nd arg) with
`putstmnt` in terse mode (pangen2.c:3282-3284, `terse=nocast=1`). The commit added
a `PutstmntTerse` `NameStyle` whose `unary()` returns the space-prefixed form
(` !(`/` -(`/` ~(`) and a `comwork_assert_src` = `comwork_styled(e, &PutstmntTerse)`,
switching the assert path to it. Its stated premise: "the two renderers are
otherwise identical for terse output".

### The split it DID fix is real and correct (PASS)

Model with `!` in a guard (settr `"txt"`, comwork) AND an assert (source-text,
putstmnt-terse):
```
:: !(a && b) -> assert(!(a || b))
```
- pan.t settr comment: `"(!((a&&b)))"` / `"assert(!((a||b)))"` — `!(` no space. Rust == C.
- pan.m assert source-text: `" !((a||b))"` — ` !(` spaced. Rust == C.

The two renderers diverge EXACTLY as C does; pan.t did NOT regress. Also verified
byte-identical to C: unary `-(y)`, `~(y)`, `!(arr[1])` (array-indexed), `-(s.f)`
(struct field), nested `!( !(a))`, mixed `( !(a)&&(b|| !(c)))`, plain int const
`(x==5)`. Excellent coverage on the boolean/arithmetic/comparison/varref subset.

### But the premise is FALSE — comwork and putstmnt differ in MORE than unary spacing

`comwork_assert_src` is built on `comwork_styled` (the comwork tree), which differs
from the real `putstmnt` in several expression forms an assert can contain. Two are
reachable in Rust today and DIVERGE from the oracle:

1. **mtype constant** — `assert(x == green)` (green = mtype 2):
   - C source-text: `"(x==2)"`  (putstmnt prints `%d`, the integer)
   - Rust source-text: `"(x==green)"`  (comwork's `Expr::Mtype` prints the NAME)
   - CONFIRMED against oracle. Root cause: pangen2.c:2398 `fprintf("%d", now->val)`
     vs pangen3.c:293-298 `sr_mesg` (mtype name). comment.rs:85 emits the name.

2. **`enabled()`** — `assert(enabled(0))`:
   - C source-text: `"enabled(II, 0)"`  (putstmnt, pangen2.c:2474 `enabled(II, `)
   - Rust source-text: `"enabled(0)"`   (comwork, pangen3.c:396 `enabled(`)
   - CONFIRMED against oracle. (The executable arg is fine — it uses the real
     `self.expr()` = `enabled(II, 0)`; only the source-text STRING is wrong.)

Further comwork/putstmnt divergences that exist but are currently gated out (Rust
`node_supported` bails on channel-bearing asserts, so unreached today): `len()`
-> comwork `len(...)` vs putstmnt `q_len(...)`; `full/empty/nfull/nempty` similar;
`pc_value` -> comwork `pc_value(...)` vs putstmnt `((P0 *) Pptr(...+BASE))->_p`.

### Assessment

Corpus-fit: no corpus assert contains an mtype-constant literal or `enabled()`, so
the corpus gate (pan.m 32/78) is unaffected. But this is a MATCH-ON-TODAY'S-CORPUS,
not a faithful port of the mechanism. The faithful fix is to render the source-text
arg with the ACTUAL putstmnt-terse renderer (the same expr printer used for the
executable body, minus the state-vector qualifiers) rather than "comwork + spaced
unary". The unary-spacing patch is a partial approximation of putstmnt that happens
to be exact only on the mtype-free / channel-free / enabled-free subset.

Simplicity/elegance: the `NameStyle::unary` trait-method placement is clean and
well-plumbed; the TDD test is good. But it encodes the wrong mental model
(comwork+unary == putstmnt-terse), which will mislead the next change. If a full
putstmnt-terse renderer is out of scope now, at minimum the `node_supported` gate
for asserts should also bail on mtype-constant operands and `enabled()` so the
approximation cannot silently emit wrong bytes when those models become walkable.

gpt-5.5 concurs: "Wrong. They are not identical except unary spacing... CONST/mtype
as integer vs mtype name, ENABLED as enabled(II,x) vs enabled(x), LEN q_len vs len,
and PC_VAL handling also differs."

---

## Commit 708783a — has_priority count — VERDICT: MOSTLY FAITHFUL; two real gaps (one a hack)

C bumps `has_priority` at: `Opt_priority: PRIORITY CONST` (spin.y:876, on run AND
proctype/init headers), `get_priority` (GET_P, spin.y:842), `set_priority` (SET_P,
spin.y:680), and every LEXER read of the `_priority` token (spinlex.c:1848). Rust
counts run-with-priority + get_priority + `_priority` rvalue Var + proctype/init
header priority; documents that set_priority is skipped (rtos1 bails).

Adversarial oracle checks that PASS (Rust == C `#define HAS_PRIORITY`):
- `run A() priority 1/2/3` + `get_priority(_pid)` + `_priority` -> both = 5.
- bare `run A()` (no priority) -> both omit HAS_PRIORITY.
- `active proctype A() priority 2` -> both = 1. `init priority 3` -> both = 1.
- passive `proctype A() priority 2` -> both = 1.
- `get_priority(...)` alone -> both = 1. `_priority` (rvalue) alone -> both = 1.

### Gap 1 (HACK): `priority != 0` is not a faithful proxy for "priority clause present"

C's `has_priority++` fires on the grammar rule `PRIORITY CONST` regardless of the
constant's value; `priority 0` on a run is EXPLICITLY allowed (pangen2.c:2468
comment `/* 0 itself is allowed */`). The Rust parser collapses "no clause" and
"`priority 0`" to the same `priority: 0` (opt_priority returns 0 for both), so
`priority != 0` cannot tell them apart.

CONFIRMED against oracle:
- `run A() priority 0`      -> C `HAS_PRIORITY 1`, Rust NONE.
- `proctype A() priority 0` -> C `HAS_PRIORITY 1`, Rust NONE (isolated: the sole
  pan.h diff is the HAS_PRIORITY line, which THEN drops the `if (TstOnly) return
  (II+1==now._nr_pr)` end-state guard from pan.m — the exact machinery this commit
  targets).

(Note: `active proctype A() priority 0` and `init priority 0` are REJECTED by C at
`runnable` range-check "valid range: 1..255", so those two produce no output and are
not a divergence — but the run and passive-proctype cases above are valid and
diverge.)

Corpus-fit: priorities.pml uses `priority 1..4`, so `!= 0` happens to work.
Faithful fix: record clause PRESENCE (e.g. `Option<i64>` in the AST) rather than
proxying on value.

### Gap 2: lvalue `_priority` is undercounted

C counts `_priority` in the LEXER, so it fires on EVERY textual occurrence,
including the LHS of an assignment. Rust counts only `Expr::Var(v) if v.name ==
"_priority"` via the expr visitor, and `walk.rs::vref_visit` visits a VarRef's index
and field but NOT the bare VarRef itself — so an assignment target like `_priority`
is never presented as `Expr::Var`.

CONFIRMED against oracle:
- `_priority = 3` (write-only) -> C `HAS_PRIORITY 1`, Rust NONE (isolated: 2
  TstOnly-guard diffs in pan.m).
- rtos1.pml (in manifest): C `HAS_PRIORITY 11`, Rust `9`. Gap of 2 = 1 (set_priority,
  documented) + 1 (`_priority = 9` LHS on line 18, this gap). rtos1 diverges anyway
  (set_priority not rendered), so it does not gate — but the mechanism is wrong.

### set_priority skip — ACCEPTABLE (documented)

Verified: a `set_priority(...)`-only model has C `HAS_PRIORITY 1`, Rust NONE, and the
model diverges elsewhere anyway (set_priority is not rendered). Its only corpus user
(rtos1) already diverges. The commit documents this as "counted once that renderer
lands." Acceptable as a scoped deferral, not a hack — provided no supported model
uses set_priority WITHOUT also diverging (currently true).

Simplicity/elegance: the count location is sensible — header priorities in the unit
loop, run/get/`_priority` in the scan_body expr visitor — mirroring C's grammar-vs-
lexer split. The `Expr::Var(v) if v.name == "_priority"` line is clean but structurally
incapable of catching lvalues given `vref_visit`'s current shape.

gpt-5.5 concurs on both gaps: "priority 0 ... undercounts vs C" and "Counting only
rvalue Expr::Var(_priority) undercounts LHS occurrences vs C."

---

## Summary verdicts

| Commit | Verdict | Note |
|---|---|---|
| dd6b28c CLAIM/PROC | FAITHFUL | latent gap: E_TRACE/N_TRACE not keyed (trace dropped upstream anyway) |
| 481444b assert terse | NOT FULLY FAITHFUL | premise false; mtype-const + enabled() source-text diverge (corpus-fit) |
| 708783a has_priority | MOSTLY FAITHFUL | HACK: `priority != 0` misses `priority 0`; gap: lvalue `_priority` uncounted |

## run-tests.sh (full suite)
- ALL CHECKS PASSED
- fmt clean; clippy clean; 42 test binaries green
- pan.t/m/b = **36/32/37**; pan.p **78/78**; gen.txt 77/78
- pan.c C1-C6 78/78; pan.c **C1-C7 38**/78 (FLOOR_C7=38)
- sim **78/78**; LTL fuzz **2498/2498** match (2 skipped timeout/blowup)

## gpt-5.5 second opinion: REACHABLE (codex), corroborated all three findings.

## Recommended follow-ups (no fix applied — review only)
1. (481444b) Render the spin_assert source-text via a real putstmnt-terse renderer
   (mtype -> int, enabled -> `enabled(II,`, len -> `q_len`, pc_value -> Pptr form),
   OR gate asserts with mtype-const/enabled/channel operands until then.
2. (708783a) Track priority-clause PRESENCE (Option) so `priority 0` counts.
3. (708783a) Count `_priority` on assignment LHS (visit the bare VarRef, or count in
   a lexer-parity pass) to match spinlex.c token-level counting.
4. (dd6b28c) When trace/notrace lands: build `ProcEntry` for `Unit::Trace`, extend
   CLAIM keying to E_TRACE/N_TRACE, and reconcile facts.rs vs build.rs on nr_rdy.
