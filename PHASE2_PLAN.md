# Phase 2 (`crates/spin-ltl`) — Remediation Plan

Critically-vetted response to `PHASE2_REVIEW.md`. Every finding below was
independently re-verified against the actual Rust source and the frozen C oracle
(`Src/tl_lex.c`, `tl_main.c`, `tl_trans.c`, `tl_buchi.c`, `tl_parse.c`, `tl.h`)
and, where useful, by running `tools/oracle/spin-oracle` directly.

## Ground truth established up front (read before executing anything)

These facts were verified and they constrain every fix:

1. **Baseline is green.** `cargo test -p spin-ltl` passes: `golden.rs`
   (159/159 byte-for-byte vs oracle) and `phase2.rs` (11/11). `cargo clippy -p
   spin-ltl` is clean (both `allow`s are currently load-bearing only because they
   suppress the dead code).

2. **Golden corpus = valid formulas only.** `tests/golden_ltl/formulas.txt`
   (159 non-comment lines) contains no error/malformed cases. The capture script
   `tools/oracle/capture_ltl.sh` merges stderr (`2>&1`) and the gate compares
   against `translate(f).unwrap_or_else(|e| format!("ERROR: {e}\n"))`. **Therefore
   no oracle *error text* can ever be in the golden corpus** (the `ERROR: {e}`
   shape can't match `tl_spin: ...\n...^\n`). Error-path behavior is **unexercised
   by the gates.** This is decisive for the BUG findings' test strategy.

3. **The fuzzer (`ltl_fuzz.sh`) DOES diff stderr** (`o=$(... 2>&1)` vs
   `r=$(... 2>&1)`), but only over `genltl.py` output, whose grammar **always
   emits balanced parens** and bounded names. So unbalanced-paren and
   overlong-name divergences are never fuzzed today.

4. **No HashMap/HashSet iteration anywhere.** The only hash container is
   `Tl::sym_map` (`tl.rs:73`), used solely for `get`/`insert` (`tl.rs:205,210`),
   never iterated. All ordering in the port is `Vec` + explicit `insert(0)`
   (C linked-list prepend). **The port is structurally deterministic;** SymId
   assignment is insertion-ordered and reproducible per formula. The
   `deterministic` test in `phase2.rs:101` already guards this. Conclusion: there
   is **no Büchi-construction nondeterminism risk** in this crate as written. Any
   refactor that introduces a `HashMap`/`HashSet` over nodes/states/transitions
   would be the *first* nondeterminism hazard — flagged per-finding below.

---

# BUGS

## B1 — `isred`/`isgrn` as `u8`; missing "too many Untils" limit (`tl.rs:115, 1457, 1479, 1576`)

**Review claim:** labels stored as `u8` while counts are `i32`; Spin aborts at 63
red labels (`tl_trans.c:197`); the port "silently casts" and can "produce a
different automaton" or "wrap past 255"; should change `isred`/`isgrn` to an
integer type matching `red_cnt` and add the limit check.

**Independent verification — PARTIALLY RIGHT, with a materially wrong diagnosis.**

- `tl.h:41-42`: `unsigned char isred[64], isgrn[64];` and `unsigned char redcnt,
  grncnt;`. **The C label arrays are themselves `unsigned char`.** The Rust
  `Vec<u8>` (`tl.rs:115-116`) matches the C element type *exactly*.
- `tl_trans.c:199-200`: `p->isred[p->redcnt++] = (unsigned char) Red_cnt;` — **the
  C explicitly casts `Red_cnt` to `unsigned char` on store.** The Rust
  `self.red_cnt as u8` (`tl.rs:1457`) is byte-identical to C. The review's
  "change `isred`/`isgrn` to an integer type matching `red_cnt`" would make the
  port *diverge* from C, not converge. **Do not do that.**
- `choueka` (`tl_trans.c:347-359`) compares `p->isgrn[k] == j` where `isgrn[k]` is
  `unsigned char` (value `Red_cnt & 0xFF`) and `j` is an `int` in `count..=Max_Red`.
  Rust `g.isgrn.contains(&(j as u8))` (`tl.rs:1576-1581`) matches **as long as
  `j <= 255`**, which the redcnt cap guarantees. Equivalent.
- The **real** defect is the missing limit check. `tl_trans.c:197-198`:
  `if (p->redcnt >= 63) Fatal("too many Untils", ...)`. The check is on the
  **per-graph `redcnt`** (count of reds already pushed onto *this* graph state),
  **not** on `Red_cnt`. The review misread it as a `Red_cnt` limit. The Rust
  `mk_red` (`tl.rs:1445-1463`) has no equivalent guard, so for a formula that
  concentrates >=63 red labels on one graph state, the oracle `Fatal`s (exit 1)
  while the port keeps going and may emit a claim — or, worse, if a graph state
  ever exceeds 256 red labels the `u8` values would alias (C arrays are sized 64,
  so C would have overrun the fixed array first — UB — but in practice it `Fatal`s
  at 63).

**Reachability (measured):** I could not trigger the oracle's "too many Untils"
even with a 70-way `&&` of distinct `(pi U qi)` (1026 chars) or an 80-deep nested
`(pi U ...)` chain — both exit 0. The cap is keyed on reds *per single graph
state*, which the GPVW tableau spreads across many states; reaching 63 on one
state needs a pathological, hand-built formula. **Not reachable by the corpus or
the fuzzer's grammar.**

**Classify:** real bug (missing fatal/parity guard), **severity LOW** (edge-only,
not corpus/fuzz-reachable). The `u8` storage and `as u8` casts are **correct as-is
and must stay**.

**Fix approach (narrow, faithful):**
- In `mk_red` (`tl.rs:1445`), inside the `has_clause` branch, before
  `self.nodes_set[i].isred.push(rc)`, add: if the target graph's `isred.len() >=
  63`, surface the C `Fatal` as a translation error. Because `translate`/`trans`
  currently return success-only for the tableau, the cleanest faithful path is to
  make `mk_red` set a sticky error flag (e.g. `Tl::too_many_untils: bool`) and
  have `trans`/`translate` short-circuit to `Err("too many Untils")` after
  `liveness`. (Returning a `Result` from `mk_red` and threading it up through
  `liveness` is more invasive; the flag mirrors C's `tl_errs` global and is
  lower-risk.)
- Do **not** touch the `u8` types or the `as u8` casts.

**Test strategy (oracle-anchored, error path — not in gates):**
- This behavior is unexercised. Adding it requires a formula that makes the oracle
  print `too many Untils`. Since I could not synthesize one within reasonable
  bounds, **first confirm reachability** before writing the fix: script a search
  (outside the gate) over hand-built formulas — e.g. conjunctions/nests of `U`
  whose obligations all collapse onto a single tableau state — and run the oracle
  until it prints `tl_spin: too many Untils`. If and only if such a formula `F` is
  found:
  - TDD red: add a test in `phase2.rs` (new `#[test] fn too_many_untils_rejected`)
    asserting `translate(F).is_err()` (the oracle exits 1, so reject parity is the
    correct contract for the string API; exact message text is a Phase 9/CLI
    concern, like the existing `(p` note at `phase2.rs:118`).
  - green: implement the flag + short-circuit above.
  - Add `F` to `tests/golden_ltl/formulas.txt`? **No** — see Ground Truth #2: an
    error formula in the golden corpus would store the oracle's stderr banner,
    which the `ERROR: {e}` shape can never match. Keep this in `phase2.rs` as a
    reject-only assertion.
- **If no triggering formula can be found**, downgrade to: add only the guard
  (defensive, matches C) plus a code comment citing `tl_trans.c:197`, and a
  `phase2.rs` doc note that the path is not corpus-reachable. Do not invent a
  synthetic non-oracle test.

**Risk & validation:** `[gate-safe]` for the guard itself (it can only fire on
inputs the corpus/fuzz never produce; existing 159+11 stay green). Re-run
`cargo test -p spin-ltl` and `bash tools/oracle/ltl_fuzz.sh 400 1 2 3` to confirm
no regression. **Nondeterminism:** none — no new collections.

---

## B2 — Missing `tl_balanced()` paren-balance pre-check (`lexer.rs` / `tl.rs:833 parse`)

**Review claim:** the port never ports `tl_balanced()` (`tl_main.c`), so
`translate("(p")` emits a claim while `spin -f '(p'` rejects with `parentheses not
balanced`. Add a pre-lex balance check matching `tl_balanced()`'s quote
exceptions; pin `"(p"`/`"p)"` against the oracle.

**Independent verification — REAL and confirmed against the oracle.**

- C: `tl_main.c:50-76` `tl_balanced()` scans `uform`, counts `(`/`)` with a quote
  exception (skip a paren when `uform[i-1]` and `uform[i+1]` are both `"` or both
  `'`). It runs at `tl_main.c:163`, **before** `tl_parse()` at line 166, and on
  imbalance does `tl_errs++; tl_yyerror("parentheses not balanced")` → `Fatal` →
  exit 1.
- Oracle behavior (measured): `(p`, `p)`, `((p)`, `[]p)` all →
  `tl_spin: parentheses not balanced` + exit 1.
- Rust behavior (measured): `(p` → **emits a never claim** (because `is_predicate`
  reads `(p` to EOF and treats `p` as the atom); `((p)` → emits a claim;
  `(p && q` → emits a claim. `p)` and `[]p)` and `p U q)` → `Err("syntax error")`.
  So the port **accepts** several unbalanced inputs the oracle rejects (the
  serious direction), and rejects others with the wrong message.

**Classify:** real bug (accept-vs-reject divergence), **severity MEDIUM**. Not
corpus- or fuzz-reachable today (Ground Truth #2/#3), but the crate is the public
LTL translator and this is a genuine behavioral split. Higher value than B1/B3
because it is a *whole class* of inputs (any unbalanced formula), trivially
reproducible.

**Fix approach:**
- Add a free function `fn balanced(input: &str) -> Result<(), String>` in
  `lexer.rs` (it is a pre-lex character scan, belongs beside the lexer) that
  ports `tl_balanced` exactly, including the quote exception. Mind the C indexing:
  it reads `uform[i+1]` while `i < hasuform`, so the last char's `i+1` reads the
  NUL terminator — replicate by treating out-of-range `i+1` as a non-quote
  (the exception simply won't fire at the end). Return
  `Err("parentheses not balanced".into())` on `k != 0`.
- Call it once at the top of `Tl::parse` (`tl.rs:833`), before `lex(input)`, so it
  runs in the same pre-parse position as C. Keep `translate`'s `Result` contract.
- Leave `is_predicate`/`read_upto_closing` unchanged — `tl_balanced` is a separate
  guard in C and stays separate here.
- **Error-message parity is explicitly out of scope for this crate.** The string
  API returns `Err(msg)`; matching the oracle's `tl_spin: ...\n...^\n` banner is a
  Phase 9 (CLI) concern. Document that in the test, consistent with the existing
  `rejects_malformed` note (`phase2.rs:118-120`).

**Test strategy (oracle-anchored):**
1. Capture expected oracle behavior: `tools/oracle/spin-oracle -f '(p'` → exit 1,
   text `parentheses not balanced` (already captured above — these are stable).
2. TDD red→green in `lexer.rs` unit tests: add `balanced_rejects_unbalanced`
   asserting `balanced("(p").is_err()`, `balanced("p)").is_err()`,
   `balanced("((p)").is_err()`, and the quote exceptions
   `balanced(r#"x"("y"#)` style cases accept (build the exact byte sequence the C
   exception matches: `"` `(` `"`). Also assert balanced formulas pass
   (`balanced("(p U q)").is_ok()`, `balanced("p").is_ok()`).
3. End-to-end in `phase2.rs`: extend (or add alongside) `rejects_malformed` to
   include `"(p"`, `"((p)"`, `"(p && q"` and assert `translate(_).is_err()`.
   **Update the stale note at `phase2.rs:118-120`** which currently says `(p` is
   NOT rejected — after this fix it *is*; the note becomes "rejected via the ported
   `tl_balanced`; exact message text deferred to CLI/Phase 9."
   (Modifying `phase2.rs` is allowed during execution — the task's "do not modify
   tests" constraint applies to *this planning pass only*. The plan prescribes the
   test edits the implementer will make.)
4. Do **not** add unbalanced formulas to `formulas.txt` (Ground Truth #2).

**Risk & validation:** `[gate-risk]` only in the sense that a too-eager balance
check could reject a *valid* formula in the corpus. Mitigate by running the full
`golden.rs` (159/159 must stay) and `ltl_fuzz.sh 1000 1 2 3 4 5` after the change —
the fuzzer's balanced grammar is the strongest guard that no valid formula is now
rejected. The quote exception is the only subtle part; unit-test it explicitly.
**Nondeterminism:** none.

---

## B3 — Unbounded predicate/lookahead vs C's 2047-byte `yytext` / 512-byte word limits (`lexer.rs:193, 256`)

**Review claim:** parenthesized/braced predicates are unbounded in Rust while
Spin's `is_predicate`/`read_upto_closing` operate with the 2048-byte `yytext`
limit and "fatal on overlong names"; enforce the same maximum, error when
exceeded.

**Independent verification — REAL but the review conflates two distinct C limits;
behaviors differ.**

- `tl_lex.c:73` `is_predicate`: inner word buffer `peek_buf[512]`; on a single
  identifier-word of `sizeof(peek_buf)` (>=512) chars it calls
  `fatal("name '%s' in ltl formula too long")`. Measured: oracle on
  `("a"*600)` prints `name '...' too long` (and, in this build, exits 0 from the
  `fatal` path). The outer `is_predicate` loop also bounds `i < 2047` and on hit
  returns 1 (treat as predicate) without fataling.
- `tl_lex.c:129` `read_upto_closing`: `i < 2047` (`/* yytext is 2048 */`). On an
  over-2047 bracket body it **silently truncates** yytext to 2047 chars; the
  remaining unconsumed input is then re-lexed and typically produces a *parse*
  error. Measured: oracle on a 3998-char `(p && p && ...)` truncates and prints
  `tl_spin: expected '&', saw ' '` with the caret under the truncation point.
- The Rust port: `is_predicate` (`lexer.rs:193`) and `read_upto_closing`
  (`lexer.rs:256`) have **no length bounds** — it accepts and translates both
  pathological inputs whole, diverging from the oracle in both directions
  (truncation vs full-read; fatal-name vs accept).

**Classify:** real bug (boundary accept/truncate divergence), **severity VERY
LOW** (>512-char identifiers and >2047-char bracket bodies are not produced by the
corpus or `genltl.py`). Lowest value of the three BUGS.

**Fix approach (only if pursued — see "Not worth doing" caveat below):**
- The two limits are **not** a single "max" as the review implies; faithful parity
  requires reproducing *both distinct behaviors*:
  - In `read_upto_closing` (`lexer.rs:256`): stop pushing at 2047 chars (consume no
    further into the body), leaving the rest in the stream so the parser hits the
    same downstream error — i.e. mirror the C truncate, not a clean reject.
  - In `is_predicate` (`lexer.rs:193`): bound the inner word scan at 512 and the
    outer scan at `i < 2047`; on a >=512 word, surface an error
    (`Err("name ... in ltl formula too long")`).
- Because `is_predicate`/`read_upto_closing` are currently infallible (`-> bool`,
  `-> String`), enforcing the word limit means returning a `Result` up through
  `next_tok`/`lex` — a non-trivial signature change for an effectively unreachable
  edge.

**Test strategy:** error/boundary path, not in gates. If implemented, add
`lexer.rs` unit tests anchored to the measured oracle outputs above
(`("a"*600)` → err; a >2047 bracket body → the byte-exact truncated predicate that
the C produces, captured from the oracle). These are brittle (depend on exact
truncation offset); capture them mechanically from `spin-oracle`, never by hand.

**Risk & validation:** `[gate-risk]` — the truncation behavior is fiddly and a
wrong offset could change a long-but-valid predicate. Run full `golden.rs` +
`ltl_fuzz.sh`. **Recommendation: defer/skip** (see Execution Order). The faithful
fix is disproportionately invasive (infallible→fallible lexer signatures) for a
path no realistic input reaches.

---

# SIMPLICITY

## S1 — `#![allow(dead_code)]` hides genuinely dead fields (`lib.rs:1`, `tl.rs:124,125,86,90`)

**Review claim:** the blanket allow hides dead state; `Transition::merged`/`marked`
and `Tl::base`/`total` are write-only; remove them and the blanket allow.

**Independent verification — CORRECT (verified write-only) with one nuance.**

- `Transition::merged` (`tl.rs:124`): init `1658`, set true `1825`, **never read.**
- `Transition::marked` (`tl.rs:125`): init `1659`, **never set, never read.**
- `Tl::base` (`tl.rs:86`): `+= 1` at `1378`, **never read.**
- `Tl::total` (`tl.rs:90`): `+= 1` at `2102`, **never read.**
- Nuance the review glosses: in C, `marked` *is* functional (`tl_buchi.c:351..438`)
  — it's the `bmark` set/clear in `all_trans_match`/`all_bucky`. The Rust port
  correctly reimplemented that as a **local `bmark` Vec** (`tl.rs:1736, 1836`), so
  the *field* is dead while the *behavior* is preserved. `merged`/`base`/`total`
  are dead even in C outside `tl_verbose` debug output, which the port doesn't
  implement. So all four are safely removable.
- Verified that removing the blanket allow surfaces **only** these four: the
  public enum constants `ALWAYS`(257)/`EVENTUALLY`(260) are unused but `pub`, so
  `dead_code` does not fire on them. No other private item is dead.

**Classify:** simplification, **severity LOW**, **high value / lowest risk**
(pure deletion of write-only state, cannot change emitted bytes).

**Fix approach:**
1. Remove fields `merged`, `marked` from `Transition` (`tl.rs:120-126`) and their
   initializers at `1658-1659`; remove the `self.never[bi].trans[ti].merged = true;`
   assignment at `1825`.
2. Remove `base`, `total` from `Tl` (`tl.rs:86,90`), their `0` inits (`159,163`),
   and the `self.base += 1;` (`1378`) / `self.total += 1;` (`2102`) statements.
3. Remove `#![allow(dead_code)]` from `lib.rs:1`. Re-run clippy/build; if the two
   `pub` enum constants warn (they should not — they're public), add a *targeted*
   `#[allow(dead_code)]` with a one-line comment ("C `tl.h` enum parity; unused in
   the port") rather than restoring the blanket allow.

**Test strategy:** no new test needed — this is dead-state removal. The full gate
is the regression guard.

**Risk & validation:** `[gate-safe]`. Re-run `cargo test -p spin-ltl` (159+11) and
`cargo clippy -p spin-ltl` (must stay clean). **Nondeterminism:** none.

## S2 — Split `tl.rs` (~2500 lines) into sibling modules (`tl.rs` module layout)

**Review claim:** split arena/cache, rewrite, parser, tableau, Büchi into sibling
modules along the C-file boundaries; keep shared `Tl` and helper names.

**Independent verification — accurate description.** The file is 2508 lines with
clear `// -----` section banners already mapping to `tl_cache.c` / `tl_rewrt.c` /
`tl_parse.c` / `tl_trans.c` / `tl_buchi.c`. All sections share one `impl Tl`, so a
split means multiple `impl Tl { ... }` blocks across modules (Rust allows this for
a type defined in the crate). Private helpers used across sections would need to
stay reachable — currently they are `fn` on `Tl` (private to the module). Splitting
across modules makes them `pub(crate)` or keeps `Tl`'s definition + all impls in
sibling files re-exported from `tl.rs`.

**Classify:** readability/maintainability, **severity LOW**, value MEDIUM but cost
non-trivial.

**Fix approach:** keep `struct Tl`, `struct Graph`, `struct State`, `Transition`,
the consts, and the free fns in `tl.rs` (or a new `tl/mod.rs`); move each
`impl Tl { ... }` section into `tl/cache.rs`, `tl/rewrite.rs`, `tl/parse.rs`,
`tl/tableau.rs`, `tl/buchi.rs`. Visibility: the cross-section helpers (`nn`,
`rewrite`, `do_dump`, `dupnode`, `flatten`, `anywhere`, `right_linked`, accessors)
become `pub(crate)`/`pub(super)`. Move the `#[cfg(test)] mod tests` with the
sections they exercise (or keep one tests module). **Do not reorder any code**
within a section — only relocate, to keep diffs reviewable and behavior identical.

**Test strategy:** none new; full gate is the guard.

**Risk & validation:** `[gate-safe]` (it is pure code movement + visibility).
Risk is *mechanical* (visibility errors → compile failures, not behavior changes).
Re-run `cargo test -p spin-ltl` + `cargo clippy`. **Nondeterminism:** none.
**Recommendation:** optional polish; lower priority than S1/readability fixes. Only
do it if there is appetite for churn — it touches the whole file and complicates
`git blame`/future oracle-diff archaeology in the short term.

## S3 — De-duplicate the GPVW arms in `expand_g` (`tl.rs:1221`)

**Review claim:** the `V_OPER`/`U_OPER`/`OR` arms repeat "clone rest lists, prepend
obligations, flatten, push/ng"; extract `prepend_all`/`flatten_into_new`/
`spawn_successor`; obligation order is observable so re-run the LTL gates.

**Independent verification — accurate; the three arms (`tl.rs:1267,1290,1312`) do
share a shape, and order IS observable** (the obligation `Vec`s feed `flatten` →
`do_dump` → `oldstring`/`nxtstring`, which drive state identity in `not_new`).
However the three arms are **not** uniform: V/U build a `next` list with
`getnode(now)` and differ in which child goes to the new node vs `g`; OR shares
`g.next` with no new `next`. The C code itself shares them only via the `goto
common` between `U_OPER` and `OR` (`tl_trans.c:823,844`), **not** V_OPER. Over-
abstracting risks obscuring exactly the per-arm asymmetry that determines output.

**Classify:** readability, **severity LOW**, value LOW, risk MEDIUM (this is the
hottest correctness path in the crate).

**Fix approach (conservative):** extract only the *truly identical* fragment — the
`let rest_new = g.new.clone(); let rest_next = g.next.clone(); let inc =
g.incoming.clone(); let old = g.old.clone();` preamble, and a single
`spawn(&inc, isnew, &old, next)` thin wrapper over `self.ng(None, ...)`. Do **not**
introduce a `prepend_all` that hides the head element order — keep the explicit
`vec![p]; v.extend(rest)` so the prepend order stays visually verifiable against C.

**Test strategy:** behavior-preserving; the gate covers it. Because order is
observable, the gate (`golden.rs` 159/159) + `ltl_fuzz.sh` ARE the test — they
exercise every GPVW arm across the corpus and random formulas.

**Risk & validation:** `[gate-risk]`. After any change here, run `cargo test -p
spin-ltl` **and** `ltl_fuzz.sh 1000 1 2 3 4 5` (raise count/seeds — this path is
the most likely to silently reorder obligations). **Nondeterminism:** none
introduced if you keep `Vec` ordering; do **not** replace any obligation `Vec`
with a set.
**Recommendation:** marginal value vs real regression risk on the core algorithm.
Do it last, or skip.

## S4 — Unify `all_trans_match` / `all_bucky` (`tl.rs:1732, 1835`)

**Review claim:** both duplicate a two-way transition multiset walk with different
predicates; factor into one helper parameterized by the match predicate; preserve
first-match for duplicate transitions.

**Independent verification — the surface duplication is real, BUT there is a deep
semantic asymmetry the review missed, which makes a naive unification *unsafe*.**

- C `all_trans_match` (`tl_buchi.c:341-373`): pass 1 over `a->trans`, marks
  matching `b` transitions (`t->marked=1`); pass 2 over `b->trans` skipping
  `s->marked`; cleanup clears **`b`'s** marks (`372`).
- C `all_bucky` (`tl_buchi.c:382-439`): same structure, **but its pass-2 sets
  `t->marked=1` on `a`'s transitions** (`421,427`) while the cleanup again clears
  only **`b`'s** marks (`437-438`). So C `all_bucky` can **leak marks onto `a`'s
  transitions across calls.** Whether that ever changes output depends on whether
  the same `State` later re-enters as `b` with a stale mark.
- The Rust port sidesteps this with a **fresh local `bmark` Vec per call** and sets
  marks only in pass 1 (`all_trans_match` `tl.rs:1736-1761`; `all_bucky`
  `tl.rs:1836-1878`, which sets no pass-2 marks at all). This is *cleaner* than C
  and currently byte-exact on the corpus/fuzz — meaning **either C's leak never
  fires, or it never affects emitted bytes.** I could not prove it never fires, so:
  **a unified helper must preserve the exact current Rust semantics** (fresh local
  bmark, pass-1-only marking), not "faithfully" reintroduce C's pass-2 `a`-marking
  or any persistent `marked` field.

**Classify:** readability, **severity LOW**, value LOW, risk MEDIUM-HIGH (subtle
multiset-matching + the latent mark-leak asymmetry).

**Fix approach:** if unified, parameterize a single
`fn two_way_match(&self, a, b, pred: impl Fn(&Self,&Transition,&Transition)->bool)`
that does: pass 1 over non-redundant `a.trans`, first-match into non-redundant
`b.trans`, mark `bmark[j]`; pass 2 over non-redundant unmarked `b.trans`,
existence check into non-redundant `a.trans`. `all_trans_match` passes
`|s,t| s.accepting-guard && sametrans` (keep the `a.accepting != b.accepting`
early-out outside the helper, since `all_bucky` has none — `tl.rs:1733` vs
`all_bucky` has no such guard). `all_bucky` passes the `isequal(cond) && (mutual ||
same_exit)` predicate, with `mutual` computed relative to the (a,b) orientation —
note pass 1 and pass 2 use **opposite** orientations of `mutual` (`tl.rs:1844` vs
`1867`), so the predicate must receive the orientation, or keep two small closures.

**Test strategy:** behavior-preserving; covered by gate + fuzz. No bespoke test can
beat the corpus here.

**Risk & validation:** `[gate-risk]`. Run `cargo test -p spin-ltl` and a *heavy*
`ltl_fuzz.sh 2000 1 2 3 4 5 6` — merge/bucky paths are deep and only stress-fuzzing
covers the multiset edge cases. **Nondeterminism:** keep `Vec`/`bmark`; introduce
no hashed set of transitions.
**Recommendation:** **skip unless the file split (S2) is also done.** The
abstraction saves ~30 lines but adds a parameterized-orientation helper that is
*harder* to verify against C than the two explicit functions. Net readability is
debatable; the regression surface is the optimizer that produced the 159/159
match. Low priority.

---

# READABILITY

## R1 — `#[repr(i16)] enum` for node tags instead of raw `i16` (`tl.rs:21`)

**Review claim:** raw `i16` (needed for `MARKED=-1`) costs broad `match` arms; a
`#[repr(i16)]` enum + `from_i16`/`is_temporal` layer would harden it; gate
carefully.

**Independent verification — accurate description; the cost is real and wide.** The
consts at `tl.rs:21-35` are the C `tl.h:53-70` enum (257..270) plus the transient
`MARKED=-1` written in-place by `Canonical`/`marknode` (`tl.rs:571,665`,
`set_ntyp(prev, ntyp(k1))` mutates a node's tag). The `-1` mark is assigned to a
*node that is also a real type at other times*, so an enum would need a `Marked`
variant and pervasive `from_i16`/`as i16` conversions at every `ntyp`/`set_ntyp`
boundary (dozens of sites).

**Classify:** readability, **severity LOW**, value LOW, risk MEDIUM (wide,
mechanical, touches the in-place `MARKED` mutation that is core to `Canonical`).

**Fix approach:** if done, `#[repr(i16)] enum NodeKind { Always=257, ... Cexpr=270,
Marked=-1 }` with `fn ntyp(&self) -> NodeKind` returning the enum and
`set_ntyp(NodeKind)`. The arena stores `i16` (or `NodeKind`); `dupnode`/`getnode`
copy raw. Risk: any non-exhaustive `match` becomes a compile error (good), but the
transient `Marked` value must remain expressible.

**Test strategy:** behavior-preserving; gate is the guard.

**Risk & validation:** `[gate-risk]`. **Recommendation: skip.** This is the
highest-churn, lowest-value item: it touches every node-type predicate in a
file whose entire value proposition is byte-exact C parity, and the C *uses* the
raw int trick deliberately. Hardening with an enum diverges stylistically from the
"faithful line-by-line port" mandate stated in the module doc (`tl.rs:1-12`) for
no behavioral gain. Not worth the regression surface.

## R2 — `dump_cond` `first` boolean is confusing (`tl.rs:1999`)

**Review claim:** returning `first` ("nothing emitted yet") makes the `OR` case
hard to audit; rename to `emitted_any` / wrap in an enum; split the `OR` branch;
output-neutral if strings stay byte-identical.

**Independent verification — accurate, and it is a faithful port of C
`dump_cond` (`tl_trans.c:271-336`) whose `frst` flag has the same meaning.** Note
the polarity: `first == true` means "nothing emitted yet" (so `!first` guards the
` && ` separators). Renaming to `emitted_any` would **invert** the polarity (the C
flag is `first`, not `emitted_any`) — the implementer must invert all uses
consistently or, less error-prone, rename to `at_start`/`is_first` and keep
polarity.

**Classify:** readability, **severity LOW**, value LOW-MEDIUM, risk LOW-MEDIUM
(this function emits the actual guard bytes).

**Fix approach:** prefer a **pure rename** `first -> at_start` (polarity-preserving)
plus extracting the `OR` arm (`tl.rs:2022-2045`) into `fn dump_cond_or(&mut self,
q, r) -> bool`. Keep every `emit(...)` string byte-identical. Do **not** change to
`emitted_any` (polarity flip is an avoidable footgun in a byte-exact emitter).

**Test strategy:** the exact-output pins in `phase2.rs`
(`always_exact_output:9`, `eventually_exact_output:23`) and `golden.rs` 159/159
directly verify guard bytes. If extracting `dump_cond_or`, those already exercise
`OR` guards (e.g. `<>[]p && []<>q` in `all_operators_well_formed:62`). No new test
needed; optionally add one `phase2.rs` exact-pin for a formula whose guard is an
`OR` with an `only_nxt` branch (e.g. capture `spin-oracle -f 'X p || X q'` and pin
it) to lock the `1))` / `0` edge in `tl.rs:2031,2039`.

**Risk & validation:** `[gate-safe]` for a rename; `[gate-risk]` if the `OR`
extraction subtly changes emission. Re-run full gate + `ltl_fuzz.sh`.
**Nondeterminism:** none.

## R3 — Type alias + comment for `Graph::other` (`tl.rs:105`)

**Review claim:** add `type Obligations = Vec<NodeId>` and a field comment that
`other` is the non-normalized copy of `old` used for acceptance labeling.

**Independent verification — accurate.** `Graph::other` (`tl.rs:113`) is set at
`not_new` (`tl.rs:1346`: `g.other = g.old.clone();` *before* `old` is folded), and
read by `mk_red`/`mk_grn`/`has_clause` (`tl.rs:1455,1476,1501`) — exactly C's
`g->Other = g->Old; ... g->Old = flatten(...)` (`tl_trans.c:626-628`) and
`has_clause` over `p->Other` (`tl_trans.c:157`). The comment would be correct.

**Classify:** readability/docs, **severity NIT**, value LOW, **risk none.**

**Fix approach:** add `pub(crate) type Obligations = Vec<NodeId>;` and use it for
`new/old/other/next` (`tl.rs:111-114`); add a one-line comment on `other` citing
`tl_trans.c:627`.

**Test strategy:** none (doc/alias only).

**Risk & validation:** `[gate-safe]`. Build + gate.

## R4 — Stale "Ported from the working Box translator" comment (`tl.rs:1169`)

**Independent verification — confirmed stale.** Comment at `tl.rs:1169-1172`
references `translate.rs` / "Box translator", which is prior-phase context. The
code mirrors `tl_trans.c`/`tl_buchi.c`/`tl_main.c`.

**Classify:** readability/docs, **severity NIT**, value LOW, **risk none.**

**Fix approach:** replace with: "Mirrors `tl_trans.c` (tableau), `tl_buchi.c`
(emission/optimization), `tl_main.c` (driver). Obligation `Vec`s use `insert(0)` to
emulate C linked-list prepends; that order is observable in the never-claim, so do
not reorder."

**Test strategy / Risk:** none / `[gate-safe]`.

---

# NITS

## N1 — Remove the `smoke::it_builds` test (`lib.rs:13`)

**Verified:** `lib.rs:12-16` is an empty `#[test] fn it_builds() {}` — asserts only
that the crate compiles, which `cargo build` already proves. **Classify:** nit,
`[gate-safe]`. **Fix:** delete the `mod smoke` block. **Test:** n/a. Tie to S1
(removing the blanket allow), as the review notes.

## N2 — `level(i32)` could be `usize` (`tl.rs:864`)

**Verified — the review's premise is WRONG.** `level` is a faithful port of C
`tl_level(int nr)` whose base case is `if (nr < 0) return tl_factor();`
(`tl_parse.c:365`). The recursion is `level(1) → level(0) → level(-1) → factor`;
`nr` **must reach `-1`.** Switching to `usize` would underflow at `level(0)-1`. The
guard `if nr < 0 { return self.factor() }` (`tl.rs:865`) correctly precedes
`PREC[nr as usize]` (`tl.rs:870`), so there is no real index-safety problem.
**Classify:** nit, value NEGATIVE. **Recommendation: do NOT do this** — it would
either break the base case or force an artificial restructuring that diverges from
the C control flow for no benefit. At most, add a comment that `nr` intentionally
goes to `-1` (mirrors `tl_parse.c:365`).

## N3 — `lookup` clones the key twice (`tl.rs:204`)

**Verified:** `tl.rs:209-210` does `self.syms.push(s.to_string())` then
`self.sym_map.insert(s.to_string(), id)` — two allocations of the same string.
**Classify:** nit (micro-perf), `[gate-safe]`, value LOW. Per Ground Truth #4,
`sym_map` is never iterated, so **no output impact.** **Fix:** clone once —
`let owned = s.to_string(); self.syms.push(owned.clone()); self.sym_map.insert(owned, id);`
(an `entry` API is awkward here because the id depends on `syms.len()` computed
before the push; the clone-once form is simplest). **Test:** n/a; gate guards it.

## N4 — `follow` calls `ungetchar()` on EOF (`lexer.rs:180`)

**Verified — real but unobservable.** `getchar` (`lexer.rs:72-78`) only advances
`pos` on `Some(_)`; on EOF it returns `None` without advancing. `follow`
(`lexer.rs:180-188`) calls `ungetchar()` in the `_ =>` arm even when the read hit
EOF, backing `pos` up over the operator char. C `tl_follow` (`tl_lex.c:44-57`)
*always* `tl_UnGetchar()`s too, and `tl_UnGetchar` is guarded (`cnt>0`), so this is
actually **faithful to C.** All current `follow` callers immediately return `Err`,
so the rewound `pos` is never read. **Classify:** nit, `[gate-safe]`, value LOW
(footgun-removal only). **Fix (optional):** make `getchar` report whether it
advanced (e.g. return the char and only `ungetchar` on `Some`), or have `follow`
only unget when `getchar` returned `Some`. **Recommendation:** leave as-is or do a
1-line guard; it matches C and is inert. Lowest priority.

---

# Issues the review MISSED (found during verification)

1. **`all_bucky` mark-leak asymmetry (C vs Rust).** Detailed under **S4**: C
   `all_bucky` leaks `marked=1` onto `a`'s transitions across calls; the Rust port
   uses a fresh local `bmark` and is cleaner. This is currently byte-exact but
   unproven-equivalent in the limit. **Any unification (S4) must preserve the Rust
   semantics, not C's.** Flag, do not "fix toward C."

2. **`choueka` `j as u8` vs C `int` promotion.** Under **B1**: C compares
   `unsigned char == int` (the char promotes to int); Rust compares `u8 == (j as
   u8)`. Equivalent only while `j <= 255`, which the (missing) redcnt cap
   guarantees. If B1's guard is added, this is fully safe; if not, it's a latent
   (unreachable) aliasing edge. Worth a one-line comment at `tl.rs:1576`.

3. **The `ltl` example's error format can never match the oracle.**
   `examples/ltl.rs` prints `ERROR: {e}` while the oracle prints the
   `tl_spin: ...\n...^\n` banner. The fuzzer only avoids this because `genltl.py`
   never produces error inputs. If B2/B3 add reject paths and anyone extends the
   fuzzer/corpus to malformed inputs, the example (and any CLI) needs the C error
   banner — a Phase 9 concern, but worth recording so a later phase doesn't assume
   error parity already exists.

4. **Golden gate cannot test error parity by construction** (Ground Truth #2).
   Not a code bug, but a *test-architecture* gap: B1/B2/B3 reject behaviors can
   only be pinned in `phase2.rs` as `is_err()` assertions, never in `golden_ltl`.
   Any plan that says "add the formula to the corpus" is wrong.

---

# Recommended EXECUTION ORDER (dependency-aware; lowest-risk-highest-value first)

1. **S1 + N1** — delete dead fields (`merged`, `marked`, `base`, `total`), their
   writes, the `smoke` test, and the blanket `#![allow(dead_code)]`; add a targeted
   allow only if the `pub` enum consts warn. `[gate-safe]`, pure deletion, unblocks
   honest dead-code detection for everything after. **Validate:** `cargo test -p
   spin-ltl` (159+11), `cargo clippy` clean.

2. **R3 + R4 + N3 + (optional N4, N2-comment)** — doc/alias/micro cleanups
   (`Obligations` alias + `other` comment; refresh the stale `tl.rs:1169` comment;
   clone-once in `lookup`; optional `follow` guard; comment on `level`'s `-1`
   base). All `[gate-safe]`, no behavior change. **Validate:** build + gate.

3. **B2 — port `tl_balanced`.** Highest-value bug: a whole class of unbalanced
   inputs the port wrongly accepts. Self-contained (one new fn + one call in
   `parse`), with explicit unit + e2e reject tests and an updated `phase2.rs` note.
   **Validate:** full gate (159 must stay), `ltl_fuzz.sh 1000 1 2 3 4 5` (proves no
   valid formula now rejected), and manual oracle checks on `(p`/`p)`/`((p)`.

4. **R2 — `dump_cond` rename (`first -> at_start`, polarity-preserving) + extract
   `dump_cond_or`.** `[gate-risk]` (guard emitter). Optionally add one OR-guard
   exact pin. **Validate:** full gate + fuzz.

5. **B1 — "too many Untils" guard** *only after confirming oracle reachability*
   (script a search for a triggering formula). If reachable, TDD a `phase2.rs`
   `is_err()` test + the sticky-flag guard, keep `u8`/casts unchanged. If not
   reachable, add the defensive guard + comment only. `[gate-safe]`. **Validate:**
   gate + fuzz.

6. **(Optional, only with appetite for churn) S2 file split**, then **S4 unify
   matchers** (S4 reads better once split; preserve Rust bmark semantics), then
   **S3 expand_g helpers** (conservative). Each `[gate-risk]` on the optimizer/core
   tableau — run heavy `ltl_fuzz.sh 2000 ...` after each.

**Deliberately NOT worth doing:**
- **B3** (predicate length limits) — faithful parity needs both the silent-truncate
  (2047) and fatal-name (512) behaviors and converts the infallible lexer to
  `Result`-returning, all for inputs no corpus/fuzz reaches. Add a TODO comment
  citing `tl_lex.c:76,86,129` instead, unless a concrete need arises.
- **R1** (`#[repr(i16)]` NodeKind enum) — highest churn, lowest value, fights the
  deliberate C "raw int + transient `-1`" design and the crate's faithful-port
  mandate. Skip.
- **N2** (`level` to `usize`) — the premise is wrong; `nr` must reach `-1`. Skip
  (comment only).
- **S4 / S3** as standalone refactors without S2 — abstraction cost > readability
  gain on the most correctness-sensitive code; only bundle them with the split.

# Global validation checklist (run after every change)
- `cargo test -p spin-ltl` — `golden.rs` must stay **159/159**, `phase2.rs`
  **11/11** (+ any new reject tests).
- `cargo clippy -p spin-ltl` — clean.
- `bash tools/oracle/ltl_fuzz.sh 1000 1 2 3 4 5` — `match == total` (raise to 2000
  and more seeds for any change touching `expand_g`/merge/bucky/`dump_cond`).
- For B2/B1/B3 reject paths: direct `tools/oracle/spin-oracle -f '<F>'` spot-checks
  for exit code / accept-vs-reject parity (error *text* parity is Phase 9/CLI).
- **Nondeterminism guard:** do not introduce any `HashMap`/`HashSet` keyed on
  nodes/states/transitions/obligations; keep every ordered structure a `Vec` with
  the existing `insert(0)` prepend semantics. The `deterministic` test
  (`phase2.rs:101`) plus repeated `golden.rs` runs are the regression guard.
