# Phase 4 sub-plan — Parser + AST (`spin-ast`, `spin-parser`)

Generated from `Src/spin.y` (70 productions, 1165 lines), `Src/spin.h`
(`Lextok`/`Symbol`), and the precedence table. Read alongside the main plan and
`spin-rust-migration-review.md`. **This sub-plan should be reviewed before its
steps are executed** — it commits to two architectural decisions (below) and
absorbs work the main plan had nominally placed in Phases 3/5.

---

## 1. The central reality: parser ⇄ lexer ⇄ symbol table are one loop

ProMeLa cannot be parsed with a clean lexer→parser pipeline. The Phase-3 lexer
deliberately deferred three things that are *parser-driven*, and Phase 4 must
implement the feedback loop that drives them:

1. **Identifier classification.** `check_name` (`spinlex.c:1815`) needs the symbol
   table to return `NAME` vs `UNAME` (typedef), `PNAME` (proctype), `INAME`
   (inline), or `CONST` (mtype value). The parser populates that table as it
   reduces `utype`/`proctype`/`mtype`/`inline` declarations, *then* later names
   tokenize differently. ⇒ Phase 4 owns a **symbol-table-lite** sufficient for
   classification (full typing is Phase 5).
2. **Automatic semicolon insertion.** `lex()` synthesises `SEMI` based on parser
   state (`in_seq`, `last_token`, `par_cnt`, `follows_token`). ⇒ the parser must
   expose that state to the scanner.
3. **`inline`/`select` expansion and `c_code`/`c_expr` body capture** (Step 3.5):
   grammar actions call `prep_inline`/`def_inline`/`pickup_inline`
   (`spin.y:312`, `spinlex.c:1183`). ⇒ implemented here.

**Implication:** `spin-parser` drives a stateful `spin_lexer::Lexer` *pull-style*
(ask for the next token, having set `ltl_mode`/`in_for`/ASI state and consulted
the symbol table), rather than consuming a pre-made `Vec<Token>`. Step 4.1 adds a
thin "token source" adapter over the Phase-3 `Lexer` exposing that state.

---

## 2. Architectural decisions

> **DECIDED (architect):** **D1b — idiomatic typed enums** for the AST, and
> **D2 — hand-written recursive-descent + Pratt** parser.
>
> Consequence to manage: the C pretty-printer (`reprosrc.c`) and codegen
> (`pangen*`) switch on a generic `ntyp` and walk `lft`/`rgt`. With typed enums we
> will add a **lowering/bridge** at the Phase 6/8 boundary (each enum variant
> knows its `ntyp` + child layout) so those phases can still emit byte-identical
> output. Keep variants carrying every field the C node carries (`val`, `sym`,
> `ln`, `ismtyp`, …) so nothing needed downstream is lost. Re-evaluate before
> Group C if a construct fights the enum shape.

### D1 — AST shape: mirror `Lextok` on an arena (recommended)

C's AST is a single universal node `Lextok { ntyp, val, sym, ln, fn, lft, rgt,
sq, sl, ismtyp, indstep, uiid }` built by `nn(sym, ntyp, lft, rgt)` (`main.c:1338`).
Two options:

- **(D1a, recommended) Faithful `Lextok` node in an index arena** (like the
  proven `spin-ltl` arena). One `NodeId`-keyed struct with an `ntyp: u16` tag and
  `lft`/`rgt`/`sym`/`val`/`sq`/`sl` fields. Pros: 1:1 with C (every `nn(...)` and
  every field access ports line-for-line), shared-pointer fidelity (which already
  mattered for byte-identity in LTL), trivial review against `spin.y` actions.
  Cons: less "Rust-idiomatic" than enums.
- **(D1b) Idiomatic typed enums** (`Expr`, `Stmt`, `Decl`, …). Pros: type safety.
  Cons: the C actions, pretty-printer (`reprosrc.c`), and codegen (`pangen*`) all
  switch on `ntyp` and walk `lft`/`rgt` generically — idiomatic enums force a
  translation layer at every step and raise the risk of byte-diffs in Phases 6/8.

**Recommendation: D1a.** Byte-identity across pretty-print + 26 KLOC of codegen is
the hard constraint; mirroring `Lextok` keeps the C→Rust mapping mechanical. Put
the node + `ntyp` constants in `spin-ast`; reuse the `spin-lexer` `Tok`→`ntyp`
mapping. (The `spin-ltl` arena already validated this approach end-to-end.)

### D2 — Parser: hand-written recursive descent + Pratt expressions (recommended)

The C parser is yacc/LALR, but its actions are imperative `nn()` tree-building and
it relies on the lexer-hack feedback loop (§1) that a regenerated LALR table does
not naturally express. A hand-written recursive-descent parser with a Pratt
expression parser driven by the exact `%left/%right` table (`spin.y:79-97`) gives
direct control over the lexer state, symbol-table side effects, and error text.

**Recommendation: D2 hand-written.** (Alternative `lalrpop`/`pomelo` rejected:
harder to thread the lexer-hack state and to match Spin's exact diagnostics.)

### Precedence table (from `spin.y:79-97`, tightest last)
`ASGN`(R) < `SND O_SND RCV R_RCV` < `IMPLIES EQUIV` < `OR` < `AND` <
`ALWAYS EVENTUALLY` < `UNTIL WEAK_UNTIL RELEASE` < `NEXT`(R) < `|` < `^` < `&` <
`EQ NE` < `GT LT GE LE` < `LSHIFT RSHIFT` < `+ -` < `* / %` < `INCR DECR` <
`~ UMIN NEG`(R) < `DOT`.

---

## 3. Production inventory → steps (dependency order)

70 productions grouped bottom-up. Each step is the standard TDD loop:
**(a)** failing unit test (snippet → AST snapshot via `insta`), **(b)** run/fail,
**(c)** implement the production (port the `spin.y` action), **(d)** pass,
**(e)** commit. Line numbers cite `spin.y`.

### Group A — Foundations (no grammar yet)
- **4.1 Token source + parser state.** Adapter over `spin_lexer::Lexer` exposing
  pull-`next()`, `ltl_mode`/`in_for`, and ASI inputs (`last_token`, `par_cnt`,
  `in_seq`). Port `follows_token` (`spinlex.c:1356`) + the `\n`→`SEMI` rule.
- **4.2 `spin-ast`: `Lextok` node + arena + `ntyp` constants + `nn()`** (D1a).
  Unit-test construction, child access, `Debug`.
- **4.3 symbol-table-lite** in `spin-sym` (or a parser-local stub): intern names;
  record `utype`/`proctype`/`inline`/`mtype` kinds so `check_name` classifies.
  (Full typing = Phase 5; here only what classification needs.)

### Group B — Expressions (`spin.y:778-1014`)
- **4.4** `aname`/`NAME`/`CONST` leaves; `const_expr` (782).
- **4.5** `varref`→`cmpnd`→`pfld`/`sfld` (538-572): names, `[idx]`, `.field`.
- **4.6** `expr` arithmetic/bitwise/relational/logical via Pratt + full precedence
  (802-874). Include `l_par expr r_par`, `~`/`-`(UMIN)/`!`(NEG), `INCR/DECR`,
  `LSHIFT/RSHIFT`, `EQ..LE`.
- **4.7** `Expr`→`Probe` channel polls `FULL/EMPTY/NFULL/NEMPTY`, `len`, `enabled`,
  `eval`, `pc_value`, `run`, `get_priority`, `timeout`, `np_` (898-926).
- **4.8** `full_expr` + `ltl_expr` (879-897) with `ltl_mode` toggling.
- **4.9** arg lists: `args`/`margs`/`arg`/`prargs`/`two_args`/`rarg`/`rargs`/`nlst`
  (951-1014).

### Group C — Statements (`spin.y:572-777`)
- **4.10** `Stmnt` assignment family `ASGN`/`INCR`/`DECR` (659+).
- **4.11** `Special` send/recv `!`/`!!`/`?`/`??`, sorted/random, `varref@label`
  (588-658).
- **4.12** `stmnt` control: `IF`/`FI`, `DO`/`OD`, `options`/`option`/`SEP`
  (572-577, 754-765), `BREAK`/`GOTO`/label/`ELSE`.
- **4.13** `atomic`/`d_step`/`unless`, `assert`, `printf`/`printm`.
- **4.14** `for_pre`/`for_post`/`select`/`IN`/`DOTDOT` (578-587) — drives `in_for`.
- **4.15** `semi`/`MS`/`OS` separators (770-777) — the ASI counterpart.

### Group D — Declarations (`spin.y:362-537`)
- **4.16** `one_decl`/`decl_lst`/`decl`/`var_list`/`ivar`/`vardcl` (362-537):
  `vis TYPE osubt var_list`, array bounds, initialisers, `asgn`.
- **4.17** `ch_init` channel decl `[len] of {types}` (495), `typ_list`/`basetype`/
  `oname` (931-950).
- **4.18** `c_list`/`vref_lst`/`osubt`/`vis` (378-432).

### Group E — Sequences & units (`spin.y:102-361`)
- **4.19** `body`/`sequence`/`step` (352-377) — `in_seq` + ASI integration.
- **4.20** `proctype`/`proc`/`inst` (129-190): `active`, `priority`, `provided`,
  formal params.
- **4.21** `init`/`claim`(never)/`events`(trace) (191-260).
- **4.22** `utype` typedef (261-273) + `nm`; register `UNAME`.
- **4.23** `ns`/`inline` (281-293) + `def_inline`/`pickup_inline` (**Step 3.5**),
  `select` expansion.
- **4.24** `c_fcts`/`cstate`/`ccode`/`cexpr` (287-351) + `prep_inline` body capture
  (**Step 3.5**).
- **4.25** `ltl`/`ltl_body`/`optname`/`optname2` (201-243) — bridges to `spin-ltl`.
- **4.26** `mtype` declaration + numbering hook (Phase-5 overlap; numbering must
  match the oracle since it appears in generated code).
- **4.27** `program`/`units`/`unit` (102-121) — top level; `l_par`/`r_par`.

### Group F — Gate
- **4.28** Parser differential gate (deferred-green): add the corpus
  parse→pretty-print test now; it passes at the end of Phase 6.

---

## 4. Validation
- Per production: `insta` snapshot of the AST for hand-picked snippets.
- Structural: parse every corpus model (after `preprocess`) without error — extend
  `spin-lexer`'s corpus harness to `spin-parser`.
- Authoritative: Phase-6 pretty-print byte-identity vs the oracle (the real gate).
- Negative corpus (`tests/corpus/bad/`): malformed inputs → match oracle
  diagnostics + exit code (per the review's MEDIUM-4 recommendation).

## 5. Risks
- **Lexer-hack loop (§1)** — highest. Get 4.1/4.3 right before grammar work.
- **mtype numbering / typedef layout** overlap Phase 5; pull forward only what
  classification needs, defer the rest.
- **inline/c_code (4.23/4.24)** are the most intricate; isolate and test against
  the models that use them (`grep -l 'inline\|c_code' Examples/*.pml`).
- **Error/diagnostic parity** — needs the negative corpus to verify.
- **AST decision (D1)** — if D1a proves awkward for a construct, reassess before
  Group C, not after.

## 6. Estimate
~28 numbered steps (several multi-production), each 1 TDD commit; Groups B–E are
parallelizable internally. Recommend executing in batches of ~3 with checkpoints,
per the executing-plans skill.
