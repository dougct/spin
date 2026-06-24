# Phase 4 (parser + AST) — Remediation Plan

Scope: `crates/spin-ast` (`expr.rs`, `stmt.rs`, `decl.rs`, `ltl.rs`, `unit.rs`,
`lib.rs`) and `crates/spin-parser` (`expr.rs`, `stmt.rs`, `unit.rs`, `decl.rs`,
`inline.rs`, `lib.rs`, `tests.rs`).
Oracle of record: `Src/spin.y` (grammar + `%left/%right/%nonassoc` table at
79-97), `Src/spinlex.c` (the lexer hack, inline expansion, `return_statement`),
`Src/sym.c::setptype` (233-310), `Src/structs.c::setutype`,
`Src/pangen4.c::proper_enabler` (327-365).
Gates: `cargo test -p spin-parser --test corpus_parse`,
`cargo test -p spin-pp --test corpus_pp`, `cargo test -p spin-sim --test
corpus_sim` (78/78). **All three verified GREEN at the start of this work.**

Correctness here means byte-for-byte through the downstream gates. The parser AST
feeds three sinks that matter:
1. `corpus_parse` — only requires the model to parse (coverage ratchet ≥ 78).
2. `corpus_pp` — pretty-printer (token level, not AST level on the `-pp` path).
3. `corpus_sim` — `spin_sim::simulate`, which **does** render the AST. In
   particular `crates/spin-sim/src/ltl.rs:27` calls `spin_parser::parse_ltl`
   (→ `ltl_bp`/`ltl_factor`) and renders the tree, so **LTL operator precedence
   is byte-observable through the sim gate.**

All differentials below were verified against the prebuilt C oracle at
`./Src/spin` (running it is read-only) and/or the frozen goldens under
`tests/golden/*/sim.txt`.

---

## Scope-level facts established (read before touching anything)

These were verified directly and constrain every fix. **Do not re-derive; do not
"fix" things this section marks correct.**

- **The corpus never exercises bare unary-then-binary LTL adjacency.** Every
  `U`/`V`/`W` in every corpus `ltl` body has fully parenthesized operands
  (`grep -oE "(\[\]|<>|X) *NAME *(U|V|W)"` over `Examples/**` is empty). All 81
  golden `ltl:` echo lines confirm this. Therefore the LTL-precedence fix (B2) is
  **gate-safe** even though the underlying precedence is genuinely wrong.
- **`active [N]` in the corpus is always `#define`d** (`train.pml` `#define N 4`,
  `petersonN.pml` `#define N 5`; `ex_6.pml` likewise). After cpp, the bound is a
  literal, so `fold_const` succeeds. There is **no** corpus case of
  `active [declared_const]`. B5 (pass 1) is real but not corpus-covered.
- **The corpus contains no embedded C** (`c_code`/`c_decl`/`c_state`/`c_track`/
  `c_expr`), no `return` statement, no `printm(expr)` (only `printm(varref)` /
  `printm(mtype)`), no `provided(invalid)` (the one `provided` —
  `pathfinder.pml:37 provided (h_state == idle)` — is a valid enabler), no
  `ch?tag(x),y` typed-recv-then-comma, and no proctype param initializers. These
  bound the value of B3p2, B4p2/B6, B7p2, NIT3p1, B11p2, NIT4p1, B4p1.
- **`train.pml:61` has a real non-destructive receive poll `list?<who>`** (with
  both `<` and `>`). So B3 (recv poll `>`) is gate-safe to tighten — the corpus
  always closes the bracket.
- **pass-2 BUG #1 (inline field-suffix loss, "R5") is ALREADY FIXED.** The
  current `subst_varref` (`inline.rs:297-317`) uses `deepest_ref` and re-attaches
  the original suffix at the deepest node; the code the review quotes
  (`vr.field = arg.field.clone().or(orig_field)`) no longer exists. Commit
  `f558228 "fix R5 (inline field suffix)"` and test
  `crates/spin-sim/tests/sim_review_bugs.rs::inline_arg_with_field_appends_subfield`
  cover it. This finding is **STALE — do nothing.**
- **`subst_recv_arg`/`subst_expr` already collapse a bare-param receive bind to a
  const match** when the actual is an mtype (`inline.rs:233-238`). Mentioned so
  the B-decl-subst fix (B2p2) does not regress it.
- **`!!` lexes as one token in C** (O_SND / sorted-send), so `!!x` is a C syntax
  error, not double-negation — a parser asymmetry the review missed (see
  "Things the review missed").

---

## FIRST PASS — BUGS

### B1 (pass 1) — remote refs: missing `PNAME:pfld` form; `name@label` not gated on proctype  `[gate-safe]`
Review: BUGS #1 (`parser/expr.rs:242`, `ast/expr.rs:99`). **Verdict: REAL** (the
missing `:` form) **and partially overlapping with B10 (pass 2)** (the proctype
gating). Classification: **bug** (grammar divergence), severity **medium**
(latent; not corpus-covered).

**Evidence.** `spin.y:866-871` has four PNAME-only remote forms:
`PNAME '[' expr ']' '@' NAME`, `PNAME '[' expr ']' ':' pfld`, `PNAME '@' NAME`,
`PNAME ':' pfld`. The Rust `name_or_recv_poll` (`expr.rs:244-255`) only models
`@` (no `:`), and gates on nothing — it builds `RemoteLabel` from any `cmpnd`.
Oracle behavior (verified):
- `x@y` with `x` a plain `int` → C **syntax error "saw '@'"** (NAME is not a
  PNAME); Rust **accepts** it as `RemoteLabel`.
- `worker:x` with `worker` a plain `int` → C error (no PNAME match); Rust errors
  too (no `:` handling) but for the wrong reason.

**Fix approach.** In `parser/expr.rs::name_or_recv_poll`:
- Only enter the remote-ref branch (`@` or new `:`) when `chan.name` is a declared
  proctype (`self.is_kind(&chan.name, NameKind::Proctype)`) **and** `chan.field`
  is `None` (see B10). Otherwise fall through (a stray `@`/`:` then surfaces as a
  normal parse error, matching C's "syntax error").
- Add `Expr::RemoteVar { proc, index, field }` to `ast/expr.rs` and parse the
  `PNAME ':' pfld` / `PNAME '[' expr ']' ':' pfld` forms.
- `pfld` (`spin.y:541-549`) is `NAME` or `NAME '[' expr ']'` — reuse a restricted
  `cmpnd`-without-`.field` here, or parse name + optional index.
This requires plumbing `RemoteVar` through `spin-pp`, `spin-sim`, `spin-flow`
renderers (each has an `Expr` match). **Note:** this widens the AST and touches
many crates; given there is **no corpus coverage**, prefer doing only the cheap,
high-value half first (gate `@` on proctype + reject compound LHS, i.e. B10), and
defer the full `RemoteVar` AST form unless a corpus model needs it.

**Tests.** In `tests.rs`: `parse_expr("P@L")` must succeed only after `P` is
declared a proctype (use `parse_program` with a proctype + the ref in a body, or
extend the test harness to seed the symbol table). Add a negative oracle-anchored
test: a model `int x; init { x@y }` must **fail** to parse (mirrors C). For the
`:` form, `proctype P(){...} ltl/init { ... P:v ... }` → `RemoteVar`.

**Risk & validation.** `[gate-safe]` (no corpus dependence). Re-run all three
gates; the parse-coverage ratchet must not drop. The AST widening is the only
risk — keep renderers exhaustive (no `_ =>` that would silently drop the variant).

---

### B2 (pass 1) — LTL `[]`/`<>` (and `X`) bind looser than `U`/`V`/`W`; should be `%prec NEG` (tightest)  `[gate-safe]`
Review: BUGS #2 (`parser/expr.rs:85`). **Verdict: REAL — confirmed against the C
oracle.** Classification: **bug** (precedence), severity **high** (byte-observable
via the sim LTL echo; only luck/parenthesization keeps the gate green).

**Evidence.** `spin.y:892-894` reduces `NEXT expr`, `ALWAYS expr`,
`EVENTUALLY expr` all with `%prec NEG`. `NEG` is on the second-to-last (tightest)
`%right` row (`spin.y:96`), far tighter than `UNTIL WEAK_UNTIL RELEASE`
(`spin.y:85`) and tighter than `OR`/`AND`/`IMPLIES`. So C treats `[]`/`<>`/`X` as
*factor-tight* unary operators. Oracle (verified with `./Src/spin -a`):

| input | C oracle echo |
|---|---|
| `[] p U q` | `([] (p)) U (q)` |
| `<> p V q` | `(<> (p)) V (q)` |
| `X p U q` | `(X (p)) U (q)` |
| `[] p || q` | `([] (p)) || (q)` |
| `[] p -> q` | `(! ([] (p))) || (q)` |
| `<> <> p U q` | `(<> (<> (p))) U (q)` |
| `! p U q` | `(! (p)) U (q)` |

The Rust parser's `ltl_factor` (`expr.rs:85-86`) parses `Always`/`Eventually`
operands at `ltl_bp(4)`. Tracing `[] p U q`: `ltl_bp(4)` parses leaf `p`, then
peeks `U` whose `lbp = 5` (`expr.rs:39`); `5 < 4` is false, so it **consumes**
`U` → `[] (p U q)`, rendered `[] ((p) U (q))`. **Mismatch** with C's
`([] (p)) U (q)`. `Next` uses `ltl_bp(6)` (`expr.rs:87`) which, by accident, is
already factor-tight (no binary has `lbp ≥ 6`); `Not` uses `ltl_factor()` and is
correct.

**Fix approach.** In `parser/expr.rs::ltl_factor`, make `Always` and
`Eventually` parse their operand at factor level exactly like `Not` and `Next`:
replace `un(self, LtlUn::Always, 4)` / `un(self, LtlUn::Eventually, 4)` with a
call that bumps the operator then parses `self.ltl_factor()` (or `ltl_bp(7)` —
any floor strictly above the `Until` `lbp` of 5; use a single named const, e.g.
`LTL_UNARY_BP = 7`, and route `Next` through it too for clarity). A parenthesized
operand still routes through the `Char('(')` arm (`ltl_bp(0)`), so explicitly
parenthesized corpus formulas are unaffected.

Also update the misleading comments (`expr.rs:26-29` and READABILITY #2 pass 1):
the ladder claim "`[]`/`<>` looser than `U`/`W`/`V`" is wrong — document the
effective unary precedence (`[]`/`<>`/`X`/`!` are `%prec NEG`, tightest).

**Tests (TDD red→green).** Add to `tests.rs` (or a new ltl test block) using
`parse_ltl` + structural assertions on `Ltl`:
- `[] p U q` → `Bin(Until, Un(Always, p), q)` (currently `Un(Always, Bin(Until,…))`).
- `<> p V q` → `Bin(Release, Un(Eventually, p), q)`.
- `X p U q` → `Bin(Until, Un(Next, p), q)` (guards the accidental-correct path).
- `[] p || q` → `Bin(Or, Un(Always, p), q)`.
- `<> <> p U q` → `Bin(Until, Un(Eventually, Un(Eventually, p)), q)`.
- A parenthesized control: `[] (p U q)` → `Un(Always, Bin(Until, p, q))` (must
  stay grouped — proves the fix does not over-tighten).
Oracle-anchored: these expected strings come directly from the table above.

**Risk & validation.** `[gate-safe]` — corpus has no bare adjacency (verified).
Re-run **all three** gates; the sim gate is the one that would catch a regression
(LTL echo). Pay attention to the hardcoded `pc10` special case in
`spin-sim/src/ltl.rs:29-32` — it is keyed off a *different* quirk (`&337`,
unspaced `X(`), not `[]`/`U` precedence, so this fix should not perturb it; still,
re-run `corpus_sim` to be sure.

---

### B3 (pass 1) — non-destructive receive does not require closing `>`  `[gate-safe]`
Review: BUGS #3 (`parser/stmt.rs:417`). **Verdict: REAL — confirmed.**
Classification: **bug**, severity **medium**.

**Evidence.** `spin.y:693-700` is `varref RCV LT rargs GT` (and the `R_RCV`
variant) — `GT` is mandatory. `recv_stmt` (`stmt.rs:412-419`) sets
`poll = peek == Lt`, bumps `<`, parses `rargs`, then **conditionally** bumps `>`
only `if poll && peek == Gt`. Oracle: `ch ? < x` (no `>`) → C **syntax error
"saw '}'"**; Rust accepts it.

**Fix approach.** Replace the conditional bump with a hard requirement:
when `poll` is true, after `recv_args()` do `self.expect(Tok::Gt)` (add a small
`expect_tok` helper, or reuse the pattern from `if_do`). Emit the same
shape of error message the rest of the parser uses.

**Tests.** Positive (already corpus-covered by `train.pml`, but add a unit):
`parse_stmt("ch ? < x >")` → `Stmt::Recv { poll: true, .. }`. Negative
oracle-anchored: `parse_stmt("ch ? < x")` must **error** (mirrors C).

**Risk & validation.** `[gate-safe]` — `train.pml:61 list?<who>` closes the
bracket, so tightening cannot break it. Re-run all three gates.

---

### B4 (pass 1) — inline call with return target (`varref = INAME(args)`); `return` accepted outside inline  `[partial / low-value]`
Review: BUGS #4 (`parser/stmt.rs:357`, `inline.rs:118`). **Verdict: REAL grammar
gap, but C's "return outside inline" behavior is a CRASH, not a clean error.**
Classification: **bug** (missing form) + **simplification** (over-permissive
`return`), severity **low** (no corpus coverage).

**Evidence.**
- `spin.y:745-751` has `varref ASGN INAME l_par args r_par Stmnt`: an inline call
  *with a return target*. `spinlex.c:297-309` (`return_statement`) wires
  `return expr` inside that inline body to `target = expr` and **`fatal`s** when
  there is no return target. The Rust parser classifies `x = f(...)` as an
  ordinary assignment whose RHS is parsed as an expression; once `f` is an inline,
  `arg_list` is fine but there is no inline-return wiring, and `return expr` is
  accepted anywhere (`stmt.rs:206-209` → `Stmt::Return`).
- Oracle: `init { return 1 }` → C **SIGSEGV (exit 139, no message)** because
  `return_statement` derefs `Inline_stub[Inlining]->rval` at `Inlining == 0`.
  Reproducing a segfault byte-for-byte is meaningless.
- The corpus has **no** `return` statement and **no** `varref = INAME(...)` call.

**Fix approach (only if a corpus model ever needs it).** Add
`Stmt::InlineCallAssign { target: VarRef, name, args }` to the AST; in
`varref_led_stmt`, when the RHS after `=` is `INAME(`, build that node; in
`inline.rs`, expand `return expr` inside it to `target = expr`. For the
over-permissive `return`: track an `in_inline_with_rval` flag and reject (clean
error) `return` outside it — **but do not try to reproduce the segfault.**

**Tests.** `parse_stmt("x = f(1)")` with `f` an inline → `InlineCallAssign`;
expansion of `inline f(){ return 5 }` called as `x = f()` → `x = 5`.

**Risk & validation.** `[gate-safe]` but **recommend NOT doing now** (no oracle
coverage; the clean-error-vs-crash mismatch means we can never be byte-exact for
the bad case anyway). Document the gap instead.

---

### B5 (pass 1) — `active [NAME]` with a declared-constant initializer instantiates 1 instead of N  `[gate-safe, not corpus-covered]`
Review: BUGS #5 (`parser/unit.rs:139`, `spin-flow/src/build.rs:38`). **Verdict:
REAL — confirmed.** Classification: **bug**, severity **low** (no corpus case).

**Evidence.** `spin.y:177-189` (`inst`) resolves `ACTIVE '[' NAME ']'` via
`$3->sym->ini->val` (requires a CONST initializer) **at parse time**, and
`ACTIVE '[' const_expr ']'` via `$3->val`. Rust stores `active: Some(Box<Expr>)`
(`proctype_unit`, `unit.rs:139-151`) and `spin-flow` does `const_or(e, 1)`
(`build.rs:38-42`), which returns 1 when `fold_const` fails. Oracle: `byte N = 2;
active [N] proctype P(){skip}` creates **2** processes (verified:
`creates proc 0 (P)`, `creates proc 1 (P)`); the Rust path would create 1.
Corpus uses only `#define`d bounds (verified), so cpp folds them to literals.

**Fix approach.** Two options, in order of preference:
1. Resolve `active [NAME]` during parsing using the parser's declaration table —
   but the parser currently only records `NameKind`, not constant *values*, so
   this needs a value table (see SIMPLICITY #4 pass 1 / NameTable). Or
2. In `spin-flow`, make `const_or` consult the program's global decls to resolve a
   `Var(name)` whose initializer is a constant (mirror `inst`'s requirement that
   the initializer be a CONST, else fatal).
Option 2 is smaller and keeps the parser dumb.

**Tests.** Oracle-anchored sim test: `byte N = 2; active [N] proctype P(){skip}`
→ "2 processes created" (compare to `./Src/spin -p ...`). Place in a sim-level
test since instance count is a flow/sim concern, not pure parse.

**Risk & validation.** `[gate-safe]`. Re-run `corpus_sim` (the gate that counts
processes). **Low value — no corpus model needs it.**

---

### B6 (pass 1) — array bounds and channel lengths accept arbitrary runtime expressions, not `const_expr`  `[gate-safe]`
Review: BUGS #6 (`parser/decl.rs:80`, `decl.rs:121`). **Verdict: REAL —
confirmed.** Classification: **bug** (grammar over-acceptance), severity
**medium** (latent).

**Evidence.** `spin.y:519` (`NAME '[' const_expr ']'`) and `spin.y:495`
(`ch_init : '[' const_expr ']' OF ...`) both require `const_expr` (782-800: only
`CONST`, unary `-`, parens, `+ - * / %`, with div/mod-by-zero fatals). C also has
the special case `NAME '[' NAME ']'` (520-535) — an *initialized scalar* used as a
bound, with a stderr warning. Rust parses both sites with `self.expr(0)`
(`vardcl` `decl.rs:91`, `ch_init` `decl.rs:123`). Oracle:
- `byte a[i + 1]` → C **syntax error "saw '+'"**; Rust accepts.
- `chan q = [len(x)] of { byte }` → C **syntax error "saw 'function-name: len'"**;
  Rust accepts.

**Fix approach.** Add a dedicated `const_expr()` parser to `parser/decl.rs` that
accepts only `CONST`, parenthesized `const_expr`, unary `-`, and the five
arithmetic ops, folding as it goes (C folds at parse time and stores `->val`),
with fatal-style errors on div/mod by zero. Use it for `vardcl`'s `[ ]` and
`ch_init`'s `[ ]`. For the `NAME '[' NAME ']'` special case: only needed if a
corpus model uses an initialized-scalar bound; defer otherwise (note it).
Because cpp has already substituted `#define`s, real corpus bounds are
`CONST`/`CONST op CONST`, which the restricted grammar accepts.

**Tests.** Negative oracle-anchored: `parse_decl` / `parse_program` of
`byte a[i+1]` and `chan q = [len(x)] of { byte }` must **error**. Positive:
`byte a[2*3]`, `chan q = [4] of { byte }` still parse, with folded length.

**Risk & validation.** `[gate-safe]` — corpus bounds are all constant-folded.
Re-run all three gates (parse-coverage ratchet must not drop). Watch the AST: if
`VarDecl.array`/`ChanInit.len` change from `Box<Expr>` to a folded `i64`,
`spin-flow`/`spin-sim`/`spin-pp` consumers must follow; **prefer keeping
`Box<Expr>` but restricting the parser** to minimize blast radius.

---

### B7 (pass 1) — visible (`hidden`/`show`/`local`) `mtype` value declaration is rejected  `[gate-safe, not corpus-covered]`
Review: BUGS #7 (`parser/unit.rs:56`). **Verdict: REAL — confirmed.**
Classification: **bug**, severity **low** (no corpus case; C only warns).

**Evidence.** `spin.y:401-410`: `vis TYPE asgn '{' nlst '}'` accepts a visibility
prefix on an `mtype` value decl and emits the **non-fatal** "cannot %s mtype
(ignored)" warning. The Rust top-level dispatch (`unit.rs:56-59`) tests
`Tok::Type(_) if is_mtype_value_decl()` first, but `is_mtype_value_decl`
(`unit.rs:214-227`) only matches a bare leading `mtype`; with `hidden`/`show`/
`local` in front, the `Tok::Hidden | Tok::Show | Tok::IsLocal` arm fires and calls
`one_decl`, which then expects a var_list after `mtype` and fails.

**Fix approach.** Make the mtype-value detection look past an optional leading
visibility token (peek vis, then `is_mtype_value_decl` on the next), and have
`mtype_decl` consume/record the visibility (it can be dropped or stored on
`Mtype` if warnings are ever modeled). Since C's warning is non-fatal and not in
the gated output, simply accepting it (matching C's "ignored" semantics) is
sufficient for parity.

**Tests.** `parse_unit("hidden mtype = { a, b }")` → `Unit::Mtype`. Oracle: C
accepts (warning only).

**Risk & validation.** `[gate-safe]`, **low value** (no corpus model). Re-run
parse gate.

---

### B8 (pass 1) — `fold_const` uses unchecked `i32` arithmetic (debug-panic / wrap mismatch)  `[gate-safe]`
Review: BUGS #8 (`ast/expr.rs:137`). **Verdict: REAL (latent) — confirmed by
inspection.** Classification: **bug** (overflow policy), severity **low**.

**Evidence.** `fold_const` (`ast/expr.rs:137-159`) does `a + b`, `a * b`, `a << b`
on `i32` with no wrapping, after `*n as i32` casts. In a debug build an overflow
**panics**; release silently wraps with Rust's semantics. C's `const_expr`
(`spin.y:782-800`) does plain C `int` arithmetic (two's-complement wrap) and only
fatals on div/mod by zero. There is also a subtle mismatch: C folds into `->val`
(a C `int`), and `active`/array sizes are stored there; Rust folds late.

**Fix approach.** Pick one explicit policy and apply it consistently. For C
parity use `wrapping_add`/`wrapping_sub`/`wrapping_mul`/`wrapping_shl`/
`wrapping_shr` (and keep the `b != 0` guards). If instead the project prefers
hard errors, return `None`/`Err` on overflow — but that diverges from C, so
**wrapping is the parity-correct choice.** Also confirm the `i64 -> i32` cast
matches C's width assumptions (C `int` is 32-bit on the oracle platform).

**Tests.** Unit on `fold_const`: a constant expression near `i32::MAX` (e.g.
`2147483647 + 1`) must wrap rather than panic; `1 << 40` defined behavior;
`5 / 0` and `5 % 0` handled per chosen policy. These are AST-level tests (add to
`spin-ast` if it has a test module, else assert via `spin-flow`/parser tests that
build such an expr).

**Risk & validation.** `[gate-safe]` — no corpus expression overflows. Re-run all
gates. The main hazard is a *test* (or a future corpus add) that hits debug
overflow; the wrapping fix removes that landmine.

---

## FIRST PASS — SIMPLICITY

### S1 (pass 1) — `subst_stmt` handles `Stmt::For` in two places  `[gate-safe]`
Review: SIMPLICITY #1 (`inline.rs:156`). **Verdict: REAL.** Classification:
**readability/simplification**, severity **trivial**.

**Evidence.** `inline.rs:198` substitutes the `For` **body** inside the main
match; then `inline.rs:212-225` (a trailing `if let` chain) separately substitutes
the **range**. `For` is the only statement whose substitution is split.

**Fix approach.** Give `Stmt::For { var, range, body }` a single match arm that
substitutes `var`, both `ForRange` shapes, and `body` together; delete the
post-match `if let`. Pure refactor.

**Tests.** Existing inline tests must stay green; add a focused test:
`inline f(v, lo, hi){ for (v : lo .. hi) { skip } }` called as `f(i, 0, n)`
expands with all three substituted. (Pairs with NIT #1 pass 2 coverage gap.)

**Risk & validation.** `[gate-safe]`. Re-run parser unit tests + all gates.

---

### S2 (pass 1) — open-coded comma lists in several forms  `[gate-safe]`
Review: SIMPLICITY #2 (`expr.rs:270,232`; `decl.rs:59,138`; `unit.rs:250`).
**Verdict: REAL (style only).** Classification: **readability**, severity
**trivial**.

**Evidence.** `arg_list` (`expr.rs:270`), `vref_lst` (`expr.rs:232`), `var_list`
(`decl.rs:59`), `typ_list` (`decl.rs:138`), `nlst` (`unit.rs:250`) each hand-roll
the comma loop with slightly different empty/trailing-comma rules.

**Fix approach.** Add small private helpers: `comma_list_nonempty(parse_one)`,
`comma_list_until(close, parse_one)`, and keep the grammar exceptions explicit at
each call site (the `nlst` optional-comma rule and `arg_list` empty case must stay
distinct — see NIT #1 pass 1). Optional; only do it if it does not obscure the
intentional differences.

**Tests.** No behavior change — existing tests cover it. Add none unless behavior
shifts.

**Risk & validation.** `[gate-safe]`. **Low priority** — defer unless touching
these functions for another fix.

---

### S3 (pass 1) — `parse_program` expands inlines but `parse_unit` does not  `[gate-safe]`
Review: SIMPLICITY #3 (`unit.rs:13` vs `:24`). **Verdict: REAL.** Classification:
**readability/API**, severity **low**.

**Evidence.** `parse_program` (`unit.rs:13-21`) calls `expand_inlines`;
`parse_unit` (`unit.rs:24-29`) returns the raw `Unit` with `InlineCall`s
unexpanded. The asymmetry is surprising for tests/consumers.

**Fix approach.** Document the contract explicitly in the doc comments (raw vs
post-parse AST), and/or add a `finalize(prog)` that all public entry points route
through. Do **not** make `parse_unit` expand inlines silently — a single unit has
no inline-definition context, so expansion is correctly a program-level step;
just name/document it clearly.

**Tests.** None required; a doc-level change.

**Risk & validation.** `[gate-safe]`. Marked `[gate-risk]` by the review, but it
is documentation only as proposed — no behavior change.

---

### S4 (pass 1) — embedded mini symbol table should be a `NameTable`  `[gate-safe]`
Review: SIMPLICITY #4 (`lib.rs:101`). **Verdict: REAL (style); also an enabler for
B5.** Classification: **readability**, severity **low**.

**Evidence.** `declare`/`is_kind` (`lib.rs:101-109`) are a bare `HashMap<String,
NameKind>` queried inline across `unit.rs`/`stmt.rs`/`expr.rs`/`decl.rs`.

**Fix approach.** Wrap in a `NameTable` with intention-revealing methods
(`declare_mtype`, `is_typedef`, `is_proctype`, `is_inline`). If B5 is pursued via
parser-side resolution, extend it to record constant *values*
(`declare_const_value(name, i64)`) so `active [NAME]` can resolve.

**Tests.** No behavior change.

**Risk & validation.** `[gate-safe]`. Do this **only if** also doing B5 the
parser-side way; otherwise low value.

---

## FIRST PASS — READABILITY

### R1 (pass 1) — stale "later batch"/"deferred" module comments  `[gate-safe]`
Review: READABILITY #1. **Verdict: REAL.** Classification: **nit**, severity
**trivial**.

**Evidence.** Headers in `parser/{expr,stmt,unit,decl}.rs` and `ast/{stmt,unit,
decl}.rs` describe ltl/inline/trace/ASI/typedef/mtype/control-flow as "a later
batch"/"deferred" though they are implemented (e.g. `parser/expr.rs:3-4`,
`parser/stmt.rs:2-3`, `ast/stmt.rs:6-7`, `ast/unit.rs:5-7`, `ast/decl.rs:4-7`).

**Fix approach.** Refresh each header to state current scope + the genuinely
remaining gaps (remote-var `:` form, embedded C, const_expr restriction, inline
return target). Comments only.

**Tests.** None.

**Risk & validation.** `[gate-safe]`. Do this last, after the real fixes land, so
the "remaining gaps" wording is accurate.

---

### R2 (pass 1) — LTL precedence comment contradicts grammar  `[gate-safe]`
Review: READABILITY #2 (`expr.rs:26`). **Verdict: REAL — folded into B2.**
Classification: **nit**. Fix as part of B2 (rewrite the ladder comment to the
effective `%prec NEG` unary precedence). No separate work.

---

### R3 (pass 1) — `Stmt::Label(String, u32, Option<Box<Stmt>>)` positional tuple  `[gate-safe]`
Review: READABILITY #3 (`ast/stmt.rs:50`). **Verdict: REAL.** Classification:
**readability**, severity **low**.

**Evidence.** `ast/stmt.rs:53` `Label(String, u32, Option<Box<Stmt>>)`; the middle
`u32` (the labelled statement's own line) is non-obvious and commented at 50-52.
Constructed at `parser/stmt.rs:151` and matched in `inline.rs:97,203` and
`spin-flow/build.rs:526`.

**Fix approach.** Convert to a struct variant `Label { name, body_line, body }`.
Mechanical rename across the ~4 construction/match sites.

**Tests.** Existing tests pass after the rename; no new behavior.

**Risk & validation.** `[gate-safe]`. Re-run all gates (compile-time change with
broad touch points — the only risk is a missed match arm, which the compiler
catches).

---

### R4 (pass 1) — `at_in` accepts `Name("in")` because the parser never sets `lexer.in_for`  `[gate-risk]`
Review: READABILITY #4 (`stmt.rs:320`). **Verdict: REAL workaround, but the
"proper" fix is fragile.** Classification: **simplification**, severity **low**.

**Evidence.** `at_in` (`stmt.rs:322-324`) accepts both `Tok::In` and
`Tok::Name("in")`. The lexer only emits `Tok::In` when `in_for` is set
(`spin-lexer/src/lib.rs:567-568`); the parser never sets it. The hazard: the
parser pulls tokens lazily into a lookahead `buf` (`lib.rs:113-150`), so by the
time `for_stmt` runs, the `for ( var in` tokens may already be buffered as
`Name("in")` — flipping `lx.in_for` mid-parse would not retroactively re-lex them.

**Fix approach.** Either (a) leave the dual-accept workaround and replace the
comment's "until the lexer feedback loop" wording with a precise note that the
lookahead buffer makes the flag impractical here; or (b) set `lx.in_for` *before*
the lookahead can reach `in` — i.e. set it right after consuming `for (` and the
loop var, and ensure the buffer is drained to that point first. (b) is genuinely
risky given buffering.

**Tests.** `for (i in a) { skip }` must keep parsing (corpus: `for_example.pml`,
`for_select_example.pml`). If (b) is attempted, add a test that a variable named
`in` *outside* a for-header still lexes as a name.

**Risk & validation.** `[gate-risk]`. **Recommend (a)** (comment fix) — low value,
the workaround is harmless and the corpus is green. Re-run all gates if (b) is
attempted.

---

## FIRST PASS — NITS

### N1 (pass 1) — `nlst` accepts an empty `mtype = { }`  `[gate-safe]`
Review: NITS #1 (`unit.rs:250`). **Verdict: REAL — confirmed.** Classification:
**bug** (grammar over-acceptance), severity **low**.

**Evidence.** `spin.y:1014-1020` (`nlst`) requires at least one `NAME` (the base
production is `nlst : NAME`). Rust `nlst` (`unit.rs:251-259`) loops
`while peek is Name`, returning `[]` for `mtype = {}`. Oracle: `mtype = { }` → C
**syntax error "saw '}'"**.

**Fix approach.** Parse the first `NAME` before the loop (error if absent), then
the optional-comma tail. Keep the optional-comma behavior (`spin.y:1019`).

**Tests.** Negative oracle-anchored: `parse_unit("mtype = { }")` must **error**.
Positive: `mtype = { a }`, `mtype = { a, b }`, `mtype = { a b }` (commas optional)
still parse.

**Risk & validation.** `[gate-safe]`. Re-run parse gate.

---

### N2 (pass 1) — `basetype` accepts undeclared names as user types  `[gate-safe]`
Review: NITS #2 (`decl.rs:148`). **Verdict: REAL but intentional pending the type
checker; overlaps B5 pass 2.** Classification: **nit**, severity **low**.

**Evidence.** `basetype` (`decl.rs:149-162`) returns `TypeSpec::User(s)` for any
`Name`, unlike `one_decl` which gates on `NameKind::Typedef` (`decl.rs:49`).
`spin.y:946` requires `UNAME` (a declared typedef).

**Fix approach.** Either require `is_kind(s, Typedef)` (rejecting unknown names),
or add a comment that strict typing is deferred to a type-checker phase. Given no
corpus model uses an undeclared message type, the comment is sufficient; folding
into B5 pass 2's `basetype` rework (unsigned rejection) is the natural home.

**Tests.** Covered by B5 pass 2's `basetype` tests.

**Risk & validation.** `[gate-safe]`. Defer / fold into B5p2.

---

### N3 (pass 1) — `printm` accepts arbitrary expressions  `[gate-safe]`
Review: NITS #3 (`stmt.rs:160`). **Verdict: REAL — confirmed.** Classification:
**bug** (over-acceptance), severity **low**.

**Evidence.** `spin.y:683-684` allows only `PRINTM l_par varref r_par` and
`PRINTM l_par CONST r_par`. Rust (`stmt.rs:160-166`) parses `printm(expr)`.
Oracle: `printm(1+2)` → C **syntax error "saw '+'"**. Corpus only uses
`printm(varref)`/`printm(mtype)` (`test_mtype.pml`), which parse identically
either way.

**Fix approach.** Restrict `printm` to a `varref` or a `CONST` (mtype names lex to
CONST in C, so accept `Expr::Mtype`/`Expr::Const`/`Expr::Var` only). Mirror the C
two-alternative shape.

**Tests.** Negative oracle-anchored: `parse_stmt("printm(1+2)")` must **error**.
Positive: `printm(x)`, `printm(red)` (mtype), `printm(3)` still parse.

**Risk & validation.** `[gate-safe]` — corpus `printm` args are all valid. Re-run
all gates.

---

### N4 (pass 1) — proctype param lists accept initializers (`has_ini`)  `[gate-safe]`
Review: NITS #4 (`unit.rs:160`, `decl.rs:69`). **Verdict: REAL — confirmed.**
Classification: **bug** (over-acceptance), severity **low**.

**Evidence.** `spin.y:138-140`: after `l_par decl r_par`, `if (has_ini)
fatal("initializer in parameter list")`. Rust `proctype_unit` uses `decl_lst`
(`unit.rs:160-164`) → `ivar` (`decl.rs:70-77`) which accepts `= init`. Oracle:
`proctype P(int x = 5){skip}` → C **"Error: initializer in parameter list"**.

**Fix approach.** Add a parameter-list mode to `decl_lst`/`ivar` (a bool that
forbids the `ASGN` initializer), or validate after `decl_lst` returns
(reject any `VarDecl.init.is_some()` in proctype params). Apply only to the
proctype/`run` formal-parameter context (typedef field decls *do* allow
initializers? — verify: `ivar` in a typedef body sets `has_ini` too, but `proc`
is the only site that fatals; so scope the check to proctype params).

**Tests.** Negative oracle-anchored: `parse_unit("proctype P(int x = 5){skip}")`
must **error**. Positive: `proctype P(int x){skip}` parses.

**Risk & validation.** `[gate-safe]` — no corpus proctype has param initializers.
Re-run all gates.

---

### N5 (pass 1) — cyclic / too-deep inline expansion silently keeps the call  `[gate-safe]`
Review: NITS #5 (`inline.rs:125`). **Verdict: REAL — confirmed.** Classification:
**bug** (error handling), severity **low**.

**Evidence.** `spinlex.c:1081-1110` (`pickup_inline`): `++Inlining >= MAXINL`
fatals "inlines nested too deeply"; a repeated `Inline_stub` fatals "cyclic inline
attempt". Rust `expand_inline_call` (`inline.rs:125-127`) returns `None` at
`depth >= 200`, and `expand_seq` then **keeps the `InlineCall` as a no-op**
(`inline.rs:55-60`), silently. Corpus has no recursive/deep inline.

**Fix approach.** Make `expand_inlines`/`expand_inline_call` return `Result`;
surface a fatal-style error (`cyclic inline` / `nested too deeply`) instead of
leaving an unexpanded call. Track the active inline-name stack to detect cycles
(more faithful than the depth cap), matching C's `Inline_stub` check. Thread the
`Result` up to `parse_program`.

**Tests.** `inline a(){ b() } inline b(){ a() } init { a() }` must **error**
(cyclic). A 300-deep chain must error (too deep).

**Risk & validation.** `[gate-safe]` — corpus inlines are finite/non-cyclic.
Re-run all gates. Threading `Result` touches `parse_program`'s signature usage in
the gate harnesses — keep the public `parse_program -> Result` unchanged
(expansion errors become parse errors).

---

## SECOND PASS — BUGS

### B1 (pass 2) — inline substitution loses trailing fields for compound actuals  `[STALE — already fixed]`
Review: pass-2 BUGS #1 (`inline.rs:295`). **Verdict: STALE / WRONG against current
code.** Classification: n/a.

**Evidence.** The review quotes `vr.field = arg.field.clone().or(orig_field)`,
which does **not** exist. Current `subst_varref` (`inline.rs:297-317`) takes the
original index/field, splices the argument, walks to `deepest_ref`, and re-attaches
`orig_field` at the deepest node — exactly the `a.b` + body `x.y` → `a.b.y`
behavior the review *asks for*. Commit `f558228 "fix R5 (inline field suffix)"`
and the green test
`crates/spin-sim/tests/sim_review_bugs.rs::inline_arg_with_field_appends_subfield`
(`f(a.b)` body `x.y` → `a.b.y`, verified against the oracle) confirm it.

**Action: none.** (Optionally adopt the `append_field_chain`/`with_suffix` helper
from SIMPLICITY #2 pass 2 for clarity — see S2p2.)

---

### B2 (pass 2) — inline parameter substitution skips declarations  `[gate-safe, not corpus-covered]`
Review: pass-2 BUGS #2 (`inline.rs:142`). **Verdict: REAL — confirmed by
inspection.** Classification: **bug**, severity **low** (no corpus case).

**Evidence.** `subst_seq` (`inline.rs:151`) has `StepKind::Decl(_) => {}` — it does
**not** substitute into declarations. C expands inline *text* before parsing, so a
parameter inside a decl name/initializer/array-bound/channel-init **is**
substituted: `inline f(v){ byte x = v }` called `f(3)` initializes with `3`. The
Rust path leaves the formal `v` unbound in the decl initializer.

**Fix approach.** In `subst_seq`'s `Decl` arm, walk each `VarDecl`: substitute the
`init` expression(s) (scalar `Init::Scalar`, channel `Init::Chan { len, .. }`),
and the `array` bound. (Substituting the *declared name* itself — when a parameter
appears as the decl name — is a deeper textual case; reject it or note it as
unsupported, since it is exotic and uncovered.) Reuse `subst_expr` for
init/bound expressions.

**Tests.** `inline f(v){ byte x = v }` called `f(3)` → expanded decl initializes
`x = 3` (assert on the spliced `Block`'s `Decl` step). Pair with NIT #1 pass 2.

**Risk & validation.** `[gate-safe]` — no corpus inline declares with a parameter.
Re-run all gates. **Low value.**

---

### B3 (pass 2) — embedded C forms (`c_code`/`c_decl`/`c_state`/`c_track`/`c_expr`) unmodeled  `[gate-safe, not corpus-covered]`
Review: pass-2 BUGS #3 (`unit.rs:67`, `stmt.rs:220`, `expr.rs:179`). **Verdict:
REAL gap — confirmed.** Classification: **bug** (missing feature), severity
**low** (no corpus case).

**Evidence.** `spin.y` has top-level `c_fcts`/`cstate` (287-310), statement
`ccode` (312-332, used in `Stmnt` at 686), and expression `cexpr` (334-350, used
in `expr` at 852). Rust rejects top-level embedded C (`unit.rs:67-69`) and falls
through to "expected an expression" at statement/expression positions. Oracle:
`init { c_code { int z; } }` → C **accepts** (exit 0, generates pan.c). Corpus has
**zero** embedded C.

**Fix approach.** Add AST nodes preserving the raw body/string
(`Unit::CCode(String)`, `Stmt::CCode(String)`, `Expr::CExpr(String)`, plus
`c_decl`/`c_state`/`c_track`), route `unit`/`stmt`/`expr` through them, and use the
lexer's brace/string scanning to capture the raw text. **Sizeable** (new AST +
lexer capture + downstream renderers).

**Tests.** `parse_unit("c_code { x++; }")` → `Unit::CCode("x++;")`;
`parse_stmt("c_code { ... }")`, `parse_expr("c_expr { ... }")`.

**Risk & validation.** `[gate-safe]` but **recommend deferring** — large surface,
no oracle coverage, and faithful rendering needs the C-emitter phase anyway.
Document as a known gap.

---

### B4 (pass 2) — `setptype` width/subtype validation missing  `[gate-safe]`
Review: pass-2 BUGS #4 (`decl.rs:38`, `decl.rs:80`). **Verdict: REAL — confirmed.**
Classification: **bug** (missing validation), severity **medium** (latent;
affects masking downstream).

**Evidence.** `sym.c:268-279` (`setptype`): for `UNSIGNED`, `nbits` must be
`0 <= nbits < 32` (else **fatal** "invalid width-field"); bare `unsigned`
(`nbits==0`) defaults to 16 with a **non-fatal** "unsigned without width-field";
any non-unsigned with `nbits>0` gets a **non-fatal** "only an unsigned can have
width-field". `spin.y:244` (`setptype`) **fatals** "missing semi-colon" when a
subtype (`osubt`/`mtype_name`) is attached to a non-`MTYPE` type. Rust
(`decl.rs:38-48`) accepts a subtype on any `TYPE` and a width on any `TYPE`, and
leaves bare `unsigned` as `width: None`. Oracle (verified):
- `byte:foo x` → C error "missing semi-colon after 'foo'?".
- `unsigned u` (no width) → C "unsigned without width-field".
- `int x : 40` → C "only an unsigned can have width-field".

**Fix approach.** Add `validate_decl_shape(&Decl)` (or inline checks) right after
`var_list` in `one_decl`: (1) reject a subtype on a non-`MTYPE` builtin; (2) for
each `VarDecl.width`, require the base type to be `UNSIGNED` (else the C non-fatal
— since warnings aren't in the gated output, the parity-safe move is to **accept
and ignore** the width like C does *after* warning, OR reject; choose per how
warnings are modeled — none currently, so match C's *fatal* cases and silently
accept its *non-fatal* cases); (3) default bare `unsigned` width to 16; (4) reject
`unsigned` width `<=0` or `>=32`. Keep this beside the grammar (SIMPLICITY #1 pass
2 wants the same).

**Tests.** Negative oracle-anchored: `byte:foo x`, `int x : 40` (if modeled as
fatal). Positive: `unsigned u : 5`, and `unsigned u` → width 16.

**Risk & validation.** `[gate-safe]` — verify no corpus decl trips the *fatal*
branches (corpus uses `unsigned` rarely; check before tightening). Re-run all
gates. **Caution:** if any corpus model has a bare `unsigned` or a benign
width-on-non-unsigned that C only *warns* about, do **not** turn it into a parse
error — match C's fatal/non-fatal split exactly.

---

### B5 (pass 2) — channel message type list accepts `unsigned`  `[gate-safe]`
Review: pass-2 BUGS #5 (`decl.rs:149`). **Verdict: REAL — confirmed.**
Classification: **bug** (over-acceptance), severity **low**.

**Evidence.** `spin.y:931-939` (`basetype`): `TYPE` with `val == UNSIGNED` →
**fatal** "unsigned cannot be used as mesg type"; also a subtype (`oname`) is only
legal when `val == MTYPE` (else fatal "unexpected type"). Rust `basetype`
(`decl.rs:149-162`) accepts `unsigned` and a subtype on any type. Oracle:
`chan q = [1] of { unsigned }` → C "unsigned cannot be used as mesg type".

**Fix approach.** In `basetype`, error when `code == UNSIGNED`; also error on a
subtype unless `code == MTYPE` (folds N2 pass 1). Mirror the two fatal messages.

**Tests.** Negative oracle-anchored: `chan q = [1] of { unsigned }` must
**error**; `chan q = [1] of { byte : x }` (non-mtype subtype) must error.
Positive: `chan q = [1] of { mtype : foo }` parses; `chan q = [1] of { byte }`
parses.

**Risk & validation.** `[gate-safe]` — corpus channels use `byte`/`int`/`mtype`/
`chan`/typedef. Re-run all gates.

---

### B6 (pass 2) — `run` accepted outside a proctype/init/never context  `[gate-risk]`
Review: pass-2 BUGS #6 (`expr.rs:202`). **Verdict: REAL but subtle.**
Classification: **bug** (context not tracked), severity **low**.

**Evidence.** `spin.y:828-836` (the `RUN` expr) fatals when `run` is used outside
a process context (`context == ZS`). Also `ivar`'s scalar init (`spin.y:471-473`)
fatals "cannot use 'run' in var init". Rust accepts `run P()` in any expression
position, so `byte x = run P()` enters the AST. **However**, the parser does not
currently track `in proctype/init/never`, and the standalone `parse_expr` helper
is intentionally context-free for tests.

**Fix approach.** Add a parser context flag (set while parsing a proctype/init/
never body, cleared at top level / in global initializers) and reject `run` when
unset. Keep `parse_expr`'s permissiveness for tests behind a separate mode, or
just rely on the global-init check. **Verify against the corpus first** —
`run` is common (`run P()` inside bodies); ensure the context flag is set for all
legitimate sites (proctype body, init body, `run` arguments).

**Tests.** Negative oracle-anchored: `byte x = run P()` (global init) must
**error**. Positive: `init { run P() }` parses.

**Risk & validation.** `[gate-risk]` — `run` appears throughout corpus bodies; a
mis-scoped context flag would break the parse gate. Re-run **all** gates and
inspect parse-coverage carefully.

---

### B7 (pass 2) — `provided (...)` accepts non-`proper_enabler` clauses  `[NOT a parser concern]`
Review: pass-2 BUGS #7 (`unit.rs:305`). **Verdict: REAL divergence, but it is a
late semantic check, not a parser one.** Classification: **bug** (validation),
severity **low**; **out of Phase-4 scope as a fix.**

**Evidence.** `proper_enabler` lives in `pangen4.c:327-365` and is invoked during
**code generation** (`spin.y:914-919` calls it, but the whitelist walk is a
semantic pass), emitting a **non-fatal** "invalid PROVIDED clause" and clearing
the enabler. The Rust `opt_enabler` (`unit.rs:305-315`) correctly *parses* the
`full_expr`; rejecting non-enablers is a downstream analysis. Corpus's only
`provided` (`pathfinder.pml:37 provided (h_state == idle)`) is valid.

**Fix approach.** If parity for invalid enablers is ever needed, port
`proper_enabler`'s whitelist (NEMPTY/FULL/NFULL/EMPTY/LEN/poll/NAME-global/`_pid`/
`_priority`/CONST/TIMEOUT/ENABLED/PC_VAL/GET_P + safe unary/binary composition) in
the **flow/codegen** crate, not the parser. The parser should keep the raw
expression.

**Action: none in Phase 4.** Note as a downstream item.

**Risk & validation.** `[gate-safe]` (no change). 

---

### B8 (pass 2) — empty `if`/`do` option sequences are accepted  `[gate-safe]`
Review: pass-2 BUGS #8 (`stmt.rs:258`). **Verdict: REAL — confirmed.**
Classification: **bug** (over-acceptance), severity **medium**.

**Evidence.** `spin.y:362-364` (`sequence`) requires at least one `step`; an
`option` (`spin.y:766-768`) is `SEP sequence OS`. So every `::` arm must contain a
step. Rust `sequence_inner` (`stmt.rs:61-83`) returns an empty `Sequence` when it
immediately sees `}`/`::`/`fi`/`od`/Eof, so `options` (`stmt.rs:258-268`) accepts
`if :: fi` and `do :: :: break od`. Oracle (verified): `if :: fi` → C **syntax
error "saw 'keyword: fi'"**; `do :: :: break od` → C "syntax error 'token: ::'".

**Fix approach.** Add a `sequence_nonempty` (or have `options` reject any parsed
option whose `Sequence` is empty) used at the `if`/`do` option sites. Be careful:
`sequence` is also used for `body`, `atomic`, `d_step`, `trace`, where an empty
sequence may be legal (`{ }`) — verify C's behavior for `init { }` (empty body)
before globally forbidding empties; restrict the non-empty rule to **options**.

**Tests.** Negative oracle-anchored: `parse_stmt("if :: fi")` and
`parse_stmt("do :: :: break od")` must **error**. Positive: `if :: skip fi` parses.

**Risk & validation.** `[gate-safe]` — corpus options all have steps. Re-run all
gates; watch for any legitimately-empty block body (`{ }`) that must still parse.

---

### B9 (pass 2) — `Stmt::For` lacks closing-brace line/file  `[gate-safe; latent parity only]`
Review: pass-2 BUGS #9 (`ast/stmt.rs:75`, `parser/stmt.rs:291`). **Verdict: REAL
asymmetry, but NOT a current bug — the gate is green for multi-line corpus
`for` loops.** Classification: **simplification/robustness**, severity **low**.

**Evidence.** `Atomic`/`DStep`/`Block`/`If`/`Do` all carry `(.., end_line,
end_file)` (`ast/stmt.rs:61-69`); `Stmt::For` (`:75-79`) does not. `for_post`
(`parser/stmt.rs:296-301`) calls `body()` and discards `body_end_loc()`.
`spin-flow::build_for_range` (`build.rs:726-757`) desugars to a `do` and passes
`self.next_line` (the *following* statement) as the join-target line. The review
claims this can mislocate `(state N)` lines. **But** `for_example.pml` and
`for_select_example.pml` (both multi-line `for` bodies, both in the gated corpus)
match the oracle byte-for-byte today — so for the corpus the `next_line` value
coincides with C's. No failing case exists.

**Fix approach.** For parity/robustness, store `end_line`/`end_file` on
`Stmt::For` (parse via `body_end_loc` in `for_post`) and have `build_for_range`/
`build_for_in` use the for's closing brace for the synthetic join target instead
of `self.next_line`. **Only do this if a future corpus `for` exposes a
mismatch** — otherwise it is churn with no oracle delta.

**Tests.** Add a direct AST location assertion once the field exists; otherwise an
oracle-anchored sim test on a `for` whose body ends on a different line than the
next statement (construct one and compare to `./Src/spin -p`).

**Risk & validation.** `[gate-safe]`. Re-run `corpus_sim`. **Low priority** — no
demonstrated mismatch.

---

### B10 (pass 2) — `a.b@L` silently drops the field chain  `[gate-safe]`
Review: pass-2 BUGS #10 (`expr.rs:247`). **Verdict: REAL — confirmed; same family
as B1 pass 1.** Classification: **bug**, severity **low**.

**Evidence.** `spin.y:866-871` allows `@` only after a bare `PNAME` (or
`PNAME[expr]`), never after a compound `pfld.sfld`. Rust `name_or_recv_poll`
(`expr.rs:245-255`) parses a full `cmpnd` (which may have `.field`) then builds
`RemoteLabel { proc: chan.name, index: chan.index, label }`, **dropping
`chan.field`**. Oracle: `a.b@L` is not a valid remote ref.

**Fix approach.** Fold into B1 pass 1: before constructing `RemoteLabel`, require
`chan.field.is_none()` **and** `chan.name` be a declared proctype; otherwise do not
enter the remote branch (the stray `@` then errors, matching C).

**Tests.** Negative: `a.b@L` must **error** (or not parse as `RemoteLabel`).
Positive: `P@L` (P a proctype) → `RemoteLabel { proc: "P", index: None, label:
"L" }`.

**Risk & validation.** `[gate-safe]`. Re-run all gates. Do **with** B1 pass 1.

---

### B11 (pass 2) — receive typed-message group accepts a trailing comma list  `[gate-safe]`
Review: pass-2 BUGS #11 (`expr.rs:300`). **Verdict: REAL — confirmed.**
Classification: **bug** (over-acceptance), severity **low**.

**Evidence.** `spin.y:996-1011` (`rargs`): `rarg '(' rargs ')'` is a **complete**
`rargs` alternative; it cannot be followed by `, more`. Rust `recv_args`
(`expr.rs:298-313`) parses the first `rarg`, then in its loop, after consuming a
typed `(...)` group, **continues** and consumes `, y`. Oracle (verified):
`ch?tag(x),y` → C **syntax error "saw ','"** (and the symmetric send `ch!tag(x),y`
is also a C error — the Rust `send_stmt` already handles send correctly by *not*
looping after the typed group, so only receive is wrong).

**Fix approach.** In `recv_args`, after consuming a `rarg '(' rargs ')'` typed
group, **return** the flattened list instead of looping (the grammar makes it a
terminal form). Keep the plain `rarg (',' rarg)*` and leading `'(' rargs ')'`
paths.

**Tests.** Negative oracle-anchored: `parse_stmt`/poll `ch ? tag(x), y` and
`ch ?? tag(x), y` must **error**. Positive: `ch ? tag(x, y)`, `ch ? a, b` still
parse.

**Risk & validation.** `[gate-safe]` — no corpus receive uses the bad form
(`pftp.pml`'s typed polls are `?[white]`/`?[red]` bracketed, different production).
Re-run all gates.

---

## SECOND PASS — SIMPLICITY / READABILITY / NITS

### S1 (pass 2) — `validate_decl_shape` next to the grammar  `[gate-safe]`
Review: pass-2 SIMPLICITY #1 (`decl.rs:38`). **Verdict: REAL — this is the
delivery vehicle for B4/B5 pass 2.** Add the validator immediately after
`var_list` in `one_decl`; co-locate unsigned-width defaulting, non-unsigned width
handling, and typed-mtype restrictions. No separate behavior beyond B4/B5p2.

### S2 (pass 2) — `append_field_chain`/`with_suffix` helper  `[gate-safe]`
Review: pass-2 SIMPLICITY #2 (`inline.rs:295`). **Verdict: REAL (style).** The
field-suffix composition (`deepest_ref` + re-attach) is already correct (B1p2 is
stale); extracting `VarRef::with_suffix(base, suffix)` would clarify it and could
be reused by expression/receive/lvalue paths. **Optional, low priority.**

### R1 (pass 2) — `Step` equality comment says it ignores only `line`  `[gate-safe]`
Review: pass-2 READABILITY #1 (`ast/stmt.rs:118`). **Verdict: REAL.** The
`PartialEq` for `Step` (`ast/stmt.rs:120-123`) compares only `kind`, ignoring both
`line` **and** `file`; the comment at 118-119 mentions only `line`. Fix: update
the comment to "ignores source location (`line` and `file`)". Trivial; do with R1
pass 1.

### R2 (pass 2) — table-driven precedence tests  `[gate-safe]`
Review: pass-2 READABILITY #2 (`tests.rs:1`). **Verdict: REAL coverage gap.** The
existing tests (`tests.rs:33-80`) sample a few binary levels but do not enumerate
every `spin.y:79-97` row. **High value** (cheap insurance for every future Pratt
edit). Fix: add a table-driven test that, for each adjacent precedence pair from
the `spin.y` order, asserts the tighter operator nests inside the looser one —
including `==` vs `<`, shifts vs comparisons, `^` vs `&`/`|`, `%`, the conditional
`?:`, receive-poll with surrounding operators, and (post-B2) the full LTL ladder.
Anchor expected groupings to the oracle where ambiguous.

### N1 (pass 2) — inline tests cover only scalar substitution  `[gate-safe]`
Review: pass-2 NITS #1 (`tests.rs:920`). **Verdict: REAL coverage gap.** Add
focused inline tests **before** touching `subst_*`: declaration substitution
(B2p2), compound actuals `f(a.b)` (regression-guard for the already-fixed B1p2),
receive-argument substitution, nested inline calls with compound args, labels
inside expanded inlines, and the recursion-cap/cyclic behavior (N5p1). These guard
the subtle lvalue/receive-binding semantics.

### N2 (pass 2) — missing negative/line-sensitive parser tests  `[gate-safe]`
Review: pass-2 NITS #2 (`tests.rs:338,590`). **Verdict: REAL coverage gap.** Add
the negative tests enumerated under B3/B5p2/B6/B8/N1p1/N3p1/N4p1 (rejected grammar
forms) and direct AST location assertions for each compound statement variant.

---

## Recommended execution order (lowest-risk-highest-value first)

1. **R2 pass 2 — table-driven precedence tests** (`[gate-safe]`). Pure additive
   safety net; will fail on B2 (red), proving the bug, then go green after the fix.
2. **B2 pass 1 — LTL `[]`/`<>`/`X` `%prec NEG` precedence** + R2/R2p1 comment fix.
   High value (real, byte-observable), `[gate-safe`, small, oracle-verified. TDD.
3. **B3 pass 1 — recv poll mandatory `>`** (`[gate-safe]`, oracle-verified, tiny).
4. **B8 pass 2 — non-empty `if`/`do` options** (`[gate-safe]`, verify `{ }` body
   stays legal).
5. **B11 pass 2 — recv typed-group trailing comma** (`[gate-safe]`, tiny).
6. **N1 pass 1 — non-empty `nlst`** (`[gate-safe]`, tiny).
7. **N3 pass 1 — restricted `printm`**; **N4 pass 1 — reject param initializers**
   (`[gate-safe]`, small, oracle-verified).
8. **B5 pass 2 + B4 pass 2 + N2 pass 1**, delivered via **S1 pass 2
   `validate_decl_shape`** (`[gate-safe]`; carefully respect C's fatal/non-fatal
   split — do not over-reject benign `unsigned`/width cases).
9. **B6 pass 1 — `const_expr` for array bounds & channel lengths** (`[gate-safe]`,
   keep `Box<Expr>` to limit blast radius).
10. **B1 pass 1 + B10 pass 2 — remote-ref gating + `RemoteVar` `:` form**
    (`[gate-safe]`; do the cheap gating half first, defer the AST widening unless
    needed).
11. **N1/N2 pass 2 — inline + negative test coverage** (alongside the fixes they
    guard).
12. **S1 pass 1 (`For` substitution), R1/R3 pass 1 + R1 pass 2 (Label struct,
    Step comment), R1 pass 1 (stale comments)** — cleanups, `[gate-safe]`.
13. **B8 pass 1 — `fold_const` wrapping policy** (`[gate-safe]`, removes a
    debug-panic landmine).
14. **N5 pass 1 — cyclic/too-deep inline errors** (`[gate-safe]`, thread
    `Result`).
15. **S2/S3/S4 pass 1, S2 pass 2** — optional style; do only if touching those
    functions.

`[gate-risk]` items to handle last and cautiously: **B6 pass 2 (`run` context)** —
verify all legitimate `run` sites stay green; **R4 pass 1 (`in_for`)** — prefer
the comment-only fix.

## Findings judged NOT worth doing now (with rationale)

- **B1 pass 2 (inline field suffix / R5): STALE.** Already fixed (commit
  `f558228`, green test). The reviewed code no longer exists.
- **B7 pass 2 (`provided` `proper_enabler`):** not a parser concern — it is a
  codegen-time semantic pass; the parser correctly keeps the raw expr. Port it in
  flow/codegen if ever needed.
- **B4 pass 1 (inline return target / `return` outside inline):** C's bad-case
  behavior is a **segfault**, so byte-exact parity is impossible; no corpus
  coverage. Implement only if a corpus model uses `varref = INAME(...)`.
- **B5 pass 1 (`active [NAME]`):** real but no corpus case (all bounds are
  `#define`d). Do via `spin-flow` resolution only if a model needs it.
- **B3 pass 2 (embedded C):** large new surface (AST + lexer capture + renderers),
  zero corpus coverage; defer to the C-emitter phase.
- **B9 pass 2 (`For` end_line):** no demonstrated oracle mismatch; multi-line
  corpus `for` loops are green today. Churn-without-delta unless a failing case
  appears.
- **S2/S3/S4 pass 1, S2 pass 2:** cosmetic; do opportunistically.

## Things the review MISSED

1. **`!!` is a single token in C (sorted-send / O_SND), so `!!x` is a C syntax
   error**, not double boolean negation (oracle: "syntax error saw 'operator:
   !!'"). The Rust expression parser's prefix `!` (`expr.rs:136`) would parse
   `!!x` as `Un(Not, Un(Not, x))`. This is a latent lexer/parser asymmetry the
   review did not flag. Verify the Rust **lexer** merges `!!` to `O_SND` (it does
   for sends, per `follows_token`/send handling) — if the lexer already yields
   `O_SND` for `!!`, the expression-position case still differs (C errors, Rust
   may too). Low priority; add a note/test.
2. **The `pc10` hardcoded special case in `spin-sim/src/ltl.rs:29-32`** is a
   maintenance smell the review never mentioned: it pins one oracle string
   (`...(!(R)&337)...`) to dodge a *different* quirk (unspaced `X(` lexing `&`
   adjacency). It is orthogonal to B2 but should be revisited when LTL rendering is
   hardened; B2 must be re-validated to ensure it does not perturb pc10.
3. **`send_stmt` already correctly rejects `ch!tag(x),y`** (the symmetric case to
   B11 pass 2) — worth an explicit positive note/test so a future "simplification"
   that unifies send/recv arg parsing does not regress the asymmetry the grammar
   actually requires (`margs` has no `arg '(' arg ')' ',' ...` form).
4. **`fold_const` is also used for `select`/`for` range bounds and array
   initializers**, not just array sizes/active counts (the B8-pass-1 overflow
   policy therefore has slightly wider reach than the review implied — same fix,
   broader coverage).
