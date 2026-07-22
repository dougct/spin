# Plan: Parse-Time Inline Expansion for the C->Rust SPIN Port

> **Status: PLANNING ONLY (2026-07-22).** Nothing here is implemented yet.
> This plan closes W19/W20/W21/W22 together by replacing the current post-parse
> isolated inline re-parse with C's real parse-time, in-scope mechanism. `Src/`
> is the frozen SPIN 6.5.2 oracle and remains read-only.

## 0. Intro and Inviolable Constraint

The current port is byte-exact on the default path, and that is the constraint
that governs every milestone:

- default corpus: **78/78 models x 7 artifacts** (`pan.{c,h,t,m,b,p}` +
  `gen.txt`);
- simulator: default corpus plus the multi-seed sweep must remain byte-exact;
- inline regression net: the 5 corpus models that use inlines plus the
  differential inline fuzzer (`tools/oracle/inline_fuzz.sh`, about 1.6k models,
  currently 0 MISMATCH when unsupported shapes are detected-bailed);
- no plausible-but-wrong bytes: if a step is not proven byte-exact, it does not
  ship.

The four pillars still bind: **Correctness > Simplicity > Elegance > NO HACKS**.
Port C's real mechanism, cite `Src/<file>:<line>`, prove each behavior with
synthetic oracle probes (`./Src/spin -a` on hand-written models, diffed
byte-for-byte), and run `./run-tests.sh` after every milestone. Do not modify
`Src/`.

Canonical gate after each milestone:

```bash
./run-tests.sh
VERIFY_PAN=1 THIRDPARTY_GEN=1 SIM_SEEDS=1,2,3,4,5,17,99 GEN_FUZZ_N=25 ./run-tests.sh
bash tools/oracle/inline_fuzz.sh 40 1 2 3 4 5 6 7 8
```

The inline fuzzer is mandatory here because the regular generator fuzzer does
not emit inline definitions/calls (`tools/oracle/inline_fuzz.sh:2-18`).

## 1. C Mechanism: What Must Be Ported

### 1.1 Definitions are raw-captured, not parsed

The grammar reduces an inline definition through `ns : INLINE nm l_par ...`
and calls `prep_inline($2->sym, $5)` after the formal list (`Src/spin.y:281-284`).
`prep_inline` validates that each formal is a `NAME` (`Src/spinlex.c:1190-1195`),
marks the inline symbol `PREDEF` (`Src/spinlex.c:1203-1205`), skips whitespace to
the body `{` (`Src/spinlex.c:1207-1229`), records the definition line/file
(`dln = lineno`, `Src/spinlex.c:1230`), and stores body text with a leading
`#line` wrapper for normal inlines (`Src/spinlex.c:1238-1240`).

The body is brace-balanced and string/char-aware (`Src/spinlex.c:1244-1316`).
Column-zero cpp markers are stripped via `do_directive` (`Src/spinlex.c:1274-1278`),
so body re-lexing later sees compact line numbering from the inline's opening
brace. The closing brace completes `def_inline` (`Src/spinlex.c:1261-1267`) and an
empty body only emits the empty-inline warning (`Src/spinlex.c:1267-1270`).

Important consequence: braces inside an inline definition are not counted in the
main parse's block scope until the inline is called and the body is re-lexed.

### 1.2 Calls redirect the active lexer, then parse the replacement statement

In statement position, the grammar recognizes `INAME l_par args r_par`, increments
`IArgs` before parsing actuals, calls `pickup_inline`, decrements `IArgs`, and then
parses the replacement `Stmnt` (`Src/spin.y:738-743`). The assignment-return form
`varref ASGN INAME(...) Stmnt` follows the same flow and passes the lhs as `rval`
(`Src/spin.y:745-748`).

`pickup_inline` finds the definition, stores the call-site line/file in
`tmp->cln/tmp->cfn`, checks arity, copies captured actual strings from
`IArg_cont`, switches `lineno/Fname` to the definition line/file, installs
`Inliner[Inlining] = tmp->cn`, sets `Inline_stub[Inlining] = tmp`, rejects cyclic
inline recursion, and forces `last_token = SEMI` to avoid an extra implied semi
at the redirect boundary (`Src/spinlex.c:1076-1112`).

The lexer then pulls characters from the inline body. `getinline` returns chars
from `ReDiRect` first, then from `Inliner[Inlining]`; when the body ends, it
restores `lineno/Fname` to the call site, decrements `Inlining`, and resumes the
outer input with `Getchar()` (`Src/spinlex.c:313-340`). `uninline` can push one
character back into either `ReDiRect` or the current inline body (`Src/spinlex.c:343-350`).

### 1.3 Actual arguments are captured as token text during the call parse

While `IArgs` is set, `yylex` appends each actual's token spelling into
`IArg_cont` (`Src/spinlex.c:1965-1990` and following operator spelling cases).
Only the outermost call parentheses are dropped. Inner parentheses are preserved:
`f((y))` captures `(y)`, so a body `a=1` splices `(y)=1` and C rejects it.
Commas split actuals only at nesting level 0 (`Src/spinlex.c:1968-1979`).

Constants are normalized by token value: character constants are rendered as
`'%c'` (`Src/spinlex.c:1983-1986`) and numeric/mtype constants as decimal `%d`
(`Src/spinlex.c:1987-1990`). This is not an AST pretty-printer; it is raw token
capture with C's `CONST` normalization.

### 1.4 Formal uses splice the captured actual text

`check_name` classifies identifiers. Before a normal symbol lookup, if `Inlining`
is active and `ReDiRect` is not active, it compares the scanned name against each
formal (`Src/spinlex.c:1851-1857`). If it matches and the actual text is not
identical, it:

- rejects a cyclic substitution where the actual text equals any formal name
  (`Src/spinlex.c:1865-1875`);
- rejects use of a formal as a struct field/base when the actual text contains
  that formal adjacent to `.` (`Src/spinlex.c:1878-1888`);
- sets `ReDiRect` to the actual text and returns `0`, causing the lexer to rescan
  from the actual (`Src/spinlex.c:1889-1890`).

The `!ReDiRect` guard matters: names inside the spliced actual are lexed normally
but are not recursively substituted by the same inline window.

### 1.5 Feature accounting happens while parsing actual tokens

C counts some facts at parse/lex time, so inline actuals count at the call site
even if the inline body never uses the formal:

- `enabled(expr)` increments `has_enabled` in the expression production
  (`Src/spin.y:841`), and later drives `HAS_ENABLED`/`NOREDUCE`.
- `get_priority(expr)` increments `has_priority` (`Src/spin.y:842`).
- `_last` and `_priority` identifier tokens increment `has_last`/`has_priority`
  in `check_name` (`Src/spinlex.c:1845-1849`).
- remote label/var references increment remote counters during parse
  (the port docs already mirror `rem_lab`/`rem_var`; see current
  `crates/spin-pangen/src/facts.rs:348-365`).

Because the actual text is later re-lexed for each formal use in the body, C's
remote-count behavior is additive: one count for the call-site actual plus one
per body use. Oracle probes verified:

- unused `f(Q[0]@L)` -> `REM_REFS 1`;
- used once -> `REM_REFS 2`;
- used twice -> `REM_REFS 3`;
- unused `f(enabled(0))` -> `HAS_ENABLED 1` and `NOREDUCE 1`.

### 1.6 Inline body locals use the live scope counter

The lexer increments `scope_seq[scope_level]` and then `scope_level` on every
tokenized `{`; it decrements on `}` (`Src/spinlex.c:1708-1716`). `set_cur_scope`
builds the current prefix from the active `scope_seq` entries
(`Src/spinlex.c:1319-1331`). `sym.c` later prepends that scope prefix in
`disambiguate` for block-local symbols (`Src/sym.c:50-81`), and `lookup` resolves
names by context/owner and the active `CurScope` prefix (`Src/sym.c:84-104`).

Since inline bodies are tokenized during the caller's parse, an inline-local
declaration consumes the caller's live scope sequence. Thus:

```promela
inline f(){int t; t=1}
init{f();f()}
```

is accepted, and `pan.h` contains distinct `_1_1_t` and `_1_2_t`.

### 1.7 Declaration order is real visibility

`check_name` ends by doing `lookup(s)`, then classifies typedef/proctype/inline
names based on the symbol table as built so far (`Src/spinlex.c:1893-1900`).
The grammar's variable-reference path fatals if a non-embedded name has no type
after lookup (`Src/spin.y:551-563`). Because the inline body is re-lexed at the
call site, it sees only declarations already parsed at that point, not declarations
that appear later in the file. Therefore:

```promela
inline chk(){assert(gv==0)}
init{chk()}
int gv;
```

rejects with `undeclared variable: gv` at the call expansion.

### 1.8 Returning from the body preserves ASI and source stamps

`pickup_inline` sets `last_token = SEMI` (`Src/spinlex.c:1111`) so redirect entry
does not create an extra implied semicolon. On body EOF, `getinline` restores the
call-site line/file before returning to outer input (`Src/spinlex.c:327-338`).
The proctype `body` production also resets `scope_level` only as error recovery for
an unmatched body (`Src/spin.y:352-358`); normal scope is still driven by tokenized
braces.

For codegen line numbers, C's behavior is subtle but already documented in the
current port: a block wrapper element for an inline body takes the inline
definition line/file, while a preceding if/do join lookahead may need the call-site
head line/file. The existing code preserves that in the post-parse expander
(`crates/spin-parser/src/inline.rs:174-191`, labelled-call special case
`crates/spin-parser/src/inline.rs:251-273`). The parse-time path must preserve the
same observable stamps.

## 2. Current Rust State

The Rust parser is pull-based: `Parser` owns `Lexer` and lazily fills a
`VecDeque<Token>` in `ensure` by calling `self.lx.pull()`
(`crates/spin-parser/src/lib.rs:86-100`, `:227-293`). Tokens are consumed through
`bump`, which tracks parens and the C-style block scope counter/frames on `{` and
`}` (`crates/spin-parser/src/lib.rs:331-357`). It also maintains a live symbol
classification table `syms` for mtype/typedef/proctype/inline names
(`crates/spin-parser/src/lib.rs:40-53`, `:217-225`).

Inline definitions are already raw-captured, which is correct. `inline_def`
declares the inline name, parses formals, then calls
`Lexer::capture_inline_def_body()` and stores `InlineDef::raw_body`, start/end
line/file, and the empty flag (`crates/spin-parser/src/unit.rs:248-300`).
`capture_inline_def_body` mirrors `prep_inline`: it skips to `{`, records line/file,
brace-balances, strips cpp markers, and does not token-count definition braces
(`crates/spin-lexer/src/lib.rs:564-620`, `:624-685`).

The wrong part is call handling. `stmt.rs` recognizes an inline call and emits
`Stmt::InlineCall { name, args }` (`crates/spin-parser/src/stmt.rs:325-345`).
`parse_program` then calls `expand_inlines` after the whole program has been parsed
(`crates/spin-parser/src/unit.rs:43-55`, seeded variant `:75-95`). `inline.rs`
builds a full-program seed, reparses each raw body in a new parser, and splices the
resulting AST (`crates/spin-parser/src/inline.rs:40-76`, `:161-350`). That loses:

- live scope sequence for body-local declarations -> W19;
- call-site declaration-order visibility -> W21;
- exact actual token text -> W22, because `canonical_actual` renders from AST and
  folds redundant parens (`crates/spin-parser/src/inline.rs:353-510`);
- parse-time feature accounting for unused actuals -> W20.

The lexer already has a formal-to-actual substitution path, but only for the
isolated body lexer. `set_inline_subst` stores the map
(`crates/spin-lexer/src/lib.rs:150-158`), `inline_actual_for` ports the cyclic and
struct-field guards (`crates/spin-lexer/src/lib.rs:160-190`), and `pull` pushes
actual text back into the character stream with a `redirect_until` window
(`crates/spin-lexer/src/lib.rs:359-377`). The parse-time implementation should
reuse this logic, but attach it to the main lexer as an inline-source stack.

Facts are post-parse. `ModelFacts::analyze` walks final AST bodies
(`crates/spin-pangen/src/facts.rs:167-346`), and `scan_body` counts
`enabled`, `get_priority`, `_priority`, remote refs, I/O, bad else, etc.
(`crates/spin-pangen/src/facts.rs:696-800`). `count_remote_refs` recomputes remote
refs after LTL lowering (`crates/spin-pangen/src/facts.rs:348-399`). Therefore the
new parser path must retain call-site actual expressions once per call for facts,
because unused actuals disappear from the expanded body by design.

Current probe status, verified this session:

- W19 and W20 exit 3 with `Error::Unsupported`;
- W21 and W22 currently accept, while C rejects them;
- the C oracle confirms W19/W20 accepted with the expected defines/scoped locals,
  and W21/W22 rejected with the expected diagnostics.

## 3. Target Design

### 3.1 Parser shape

Replace `Stmt::InlineCall` production with parse-time expansion:

1. At the inline-call reduce in `Parser::stmt`, parse the callee name and actual
   argument expressions as today.
2. During actual parsing, also capture each actual's C-style raw token text. The
   captured text, not `canonical_actual`, feeds formal substitution.
3. Validate arity and push an inline redirect onto the main lexer:
   definition body text, definition line/file, call-site line/file, inline name,
   formals, captured actual strings, and an optional assignment return lhs for the
   `varref = INAME(...)` grammar form.
4. Clear parser lookahead before redirecting. This must be enforced by design:
   the call path cannot have prefetched body-following tokens before the redirect,
   or line/ASI behavior will drift.
5. Set the parser/lexer boundary state equivalent to C's `last_token = SEMI`.
6. Continue parsing by calling the ordinary statement/body path. The replacement
   tokens now come from the inline body and therefore use the current parser state,
   current scope frames, and current symbol table.
7. When the inline body reaches EOF, the lexer restores the call-site input and
   line/file, and parsing continues.

This keeps body-local declarations, nested inline calls, labels, `if/do` options,
ASI, and declaration-order symbol visibility in the same parser pass as C.

### 3.2 Lexer changes

Convert the current single `inline_subst` + `redirect_until` body-reparse mode into
a stack of active inline sources on the main lexer. A small struct is enough:

```rust
struct InlineFrame {
    name: String,
    chars: Vec<char>,
    pos: usize,
    def_line: u32,
    def_file: Option<String>,
    call_line: u32,
    call_file: Option<String>,
    subst: Vec<(String, String)>,
    redirect_until: usize,
}
```

The exact representation can differ, but behavior must match C:

- `pull` reads from the top inline frame while present, and restores the outer
  stream at frame EOF (`Src/spinlex.c:313-340`);
- actual text splices must be lexed through the same scanner but protected by the
  `!ReDiRect` window (`Src/spinlex.c:1851-1890`);
- nested inline calls push another frame and return in LIFO order;
- source line/file while inside body are the definition line/file; when the body
  ends, restore the call-site line/file;
- `uninline`-like pushback must work for select expansion, timeout expansion, and
  actual splices. Prefer one source abstraction over ad hoc `chars.splice` against
  only the outer buffer.

Keep `capture_inline_def_body`; it already matches C's definition-time raw capture.

### 3.3 Actual token-text capture

Add parser/lexer cooperation for `IArgs`:

- When parsing an inline call's `(` ... `)`, enable an actual-capture mode before
  consuming the outer `(` and disable after the outer `)`, matching
  `Src/spin.y:738-741`.
- Capture token spellings as C does while still returning normal tokens to the
  parser. This is best done in the lexer because it knows the original token class,
  constant value, and operator spelling.
- Preserve inner parentheses, split commas only at nesting 0, drop only the
  outermost call parens, and render constants as C does (`Src/spinlex.c:1965-1990`).

This deletes `canonical_actual`, `canonical_varref`, `canonical_recv_arg`,
`binop_str`, `unop_str`, and `probe_str`.

### 3.4 AST retention for W20

Add a side table to `Program` for call-site actual expressions, for example:

```rust
pub struct InlineActualUse {
    pub name: String,
    pub args: Vec<Expr>,
    pub line: u32,
    pub file: Option<String>,
}
```

Store one entry per inline call, after actual expressions are parsed and before
the redirect is installed. This serves two current consumers:

- `Program.1` hidden-global actual reads: the existing set must still record
  variables read in actuals, even when the body ignores them.
- `ModelFacts`: scan the retained actual expressions once per call for
  parse-time-accounted features. The expanded body is still scanned normally, so
  used actuals naturally add one count per body use.

Do not use the side table to synthesize body behavior. It is accounting only.

### 3.5 AST/output shape

The final AST should contain the expanded inline body as ordinary `Stmt::Block`
/ nested statements, not `Stmt::InlineCall`. Keep `Unit::Inline` definitions in
the program, as C keeps inline definitions as top-level declarations that do not
become executable code.

The line/file stamping must preserve the current post-parse expander's observable
behavior:

- wrapper/body state line/file from the inline definition (`InlineDef.start_line`
  / `start_file`);
- head line/file for a preceding if/do join lookahead from the call site where C
  looked ahead before `pickup_inline`;
- labelled-call `L: f(...)` body line/file from the inline definition, as currently
  handled in `inline.rs:251-273`.

This likely needs explicit parser state: capture the call token's line/file before
redirect, then when the parsed replacement statement is wrapped into a `Step`, set
`head_line/head_file` to call-site values while keeping the replacement statement's
definition-origin line/file. Do not rely on incidental token locations until this
is proved by the existing 5 corpus inline models plus targeted labelled-call probes.

### 3.6 What gets deleted

Once parse-time expansion is proven, delete:

- `parse_inline_body`;
- `crates/spin-parser/src/inline.rs` as an expansion pass, or reduce it to tiny
  shared helpers only if genuinely needed;
- `expand_inlines` calls from `parse_program` and seeded variants;
- `build_seed`;
- `canonical_actual` and all render helpers;
- `seq_declares_local` and the W19 bail;
- `actual_has_accounted_feature` and the W20 bail;
- `Program.3` unsupported-inline bail plumbing and the generator early return for
  it (`crates/spin-pangen/src/lib.rs:109-116`);
- the `Stmt::InlineCall` AST variant if no longer needed by any transitional
  test. Any leftover match arms in walkers should disappear, not become dead code.

## 4. Milestones

Execute in order. The early milestones should be behavior-preserving on all
currently supported models; the first behavior-expanding milestones must remove
only the corresponding detectable bail or invalid-input overacceptance.

### M0 - Baseline and probe harness

**Objective.** Freeze observable baseline and add/confirm the targeted probes
before changing code.

**Changes.**

- Add or confirm synthetic oracle tests for W19/W20/W21/W22 in
  `crates/spin-pangen/tests/stagek_oracle.rs`.
- The W19/W20 tests should initially assert the current Rust exit-3 bail, with
  comments documenting the oracle-accepted target. W21/W22 should be marked as
  expected-fail or ignored until their milestone, depending on existing test style.
- Add a small helper to grep `pan.h` defines (`HAS_ENABLED`, `NOREDUCE`,
  `REM_REFS`) and state-vector locals (`_1_1_t`, `_1_2_t`).

**Oracle proof.**

```promela
inline f(){int t; t=1} init{f();f()}
inline f(a){skip} active proctype P(){int x; f(enabled(0))}
inline f(a){a} proctype Q(){L: skip} active proctype P(){f(Q[0]@L)}
inline chk(){assert(gv==0)} init{chk()} int gv;
inline f(a){a=1} init{int y; f((y))}
```

Expected C behavior: W19 accepted with `_1_1_t`/`_1_2_t`; W20 accepted with
call-site feature counts; W21/W22 rejected as described in `PENDING-WORK.md`.

**Gate.** Full default gate plus `bash tools/oracle/inline_fuzz.sh 40 1 2 3 4 5`.

**Difficulty.** Small.

**Risks.** None if tests are added as current-state documentation or ignored
target tests.

### M1 - Capture actual token text during normal parse (no behavior change)

**Objective.** Port `IArg_cont` capture without yet using it for expansion.

**Changes.**

- Add lexer support for begin/end inline-argument capture, returning `Vec<String>`
  after the outer `)` is consumed.
- Capture token spellings in `pull` after token classification and before parser
  classification side effects are lost. Constants must render with token value,
  not source spelling.
- Keep parsing actual expressions exactly as today; store captured text next to
  parsed `Vec<Expr>` temporarily in the parser call path.
- Add parser unit tests for:
  - `f((y))` captures `(y)`;
  - `f(1+2, (x), 'a')` captures C-normalized strings;
  - nested calls/commas split only at nesting 0.

**Oracle proof.** Use C rejection of `inline f(a){a=1} init{int y; f((y))}` as the
later end-to-end proof; in this milestone the proof is lexer-level fixture parity.

**Regression gate.** Full default gate plus inline fuzzer. Output should be
unchanged because expansion still uses `canonical_actual`.

**Difficulty.** Medium.

**Risks.** ASI and lookahead: capture mode must see exactly the tokens that C sees
inside `IArgs`. Do not let `peek_at` prefetch beyond the call `)` while capture is
active.

### M2 - Main-lexer inline frame stack behind a no-op switch

**Objective.** Implement the source-redirection primitive on the main lexer, but
do not route production inline calls through it yet.

**Changes.**

- Replace or generalize `inline_subst`/`redirect_until` with an inline frame stack
  in `crates/spin-lexer/src/lib.rs`.
- Preserve existing isolated reparse behavior by adapting `set_inline_subst` or a
  compatibility wrapper to use the new frame/substitution logic on a one-off lexer.
- Add tests for nested inline-frame EOF restoration and `!ReDiRect` substitution
  window.

**Oracle proof.** Existing W10/W2 tests remain byte-exact; cyclic and struct-field
guard tests still match C (`Src/spinlex.c:1865-1888`).

**Regression gate.** Full default gate plus inline fuzzer. This must be a
mechanical no-op for generated artifacts.

**Difficulty.** Medium-high.

**Risks.** Source stacks can break line/file and pushback behavior. Keep the
compatibility path first so current inline fuzzer coverage stress-tests the new
lexer primitive before parser integration.

### M3 - Parse inline bodies in-scope at call sites

**Objective.** Replace post-parse expansion with C's parse-time call reduction for
supported models, while keeping old fallback only temporarily if needed.

**Changes.**

- Store inline definitions in `Parser` as they are parsed: name, formals, raw body,
  start/end line/file, empty flag.
- In `Parser::stmt`, when `Tok::Name(n)` is an inline and followed by `(`, parse
  actuals, fetch captured actual strings, validate arity, install the inline frame,
  set `last`/ASI state equivalent to C's `last_token = SEMI`, and parse the
  replacement statement immediately.
- Make `sequence`/`step` receive the parsed replacement as ordinary AST. Preserve
  call-site `head_line/head_file` and definition-origin wrapper line/file.
- Keep post-parse `expand_inlines` as a disabled fallback only until this milestone
  passes corpus + inline fuzzer; then remove the call from `parse_program` in this
  same milestone or the next no-op cleanup.

**Oracle proof.**

- Existing 5 corpus inline models must remain byte-exact.
- Labelled-call source stamp probe: `L: f(...)` where `f` body starts in a different
  file/line through cpp or a multi-line model; compare `pan.c` source map.
- Nested inline call probe: inline body calls another inline, including a later
  inline definition name that was predeclared.

**Regression gate.** Full default gate, inline fuzzer, simulator multi-seed.

**Difficulty.** High.

**Risks.** This is the largest behavioral switch. The main hazards are accidental
lookahead beyond the call before redirect, ASI at body boundaries, and source-line
stamps around joins/labels. Keep the diff small and review every changed pan.*
line for the corpus inline models.

### M4 - W19: body-local declarations use live scope

**Objective.** Remove the inline-local declaration bail by relying on parser
scope state during the redirected body parse.

**Changes.**

- Ensure inline body braces are consumed by the main parser and therefore update
  `scope_seq`, `scope_level`, and `scope_frames` through `Parser::bump`
  (`crates/spin-parser/src/lib.rs:331-357`).
- Ensure `declare_scoped` and `resolve_scoped` see inline-body locals exactly as
  ordinary nested block locals (`crates/spin-parser/src/lib.rs:176-203`).
- Delete `seq_declares_local` and the W19 unsupported-bail path.

**Oracle proof.**

```promela
inline f(){int t; t=1}
init{f();f()}
```

Diff all artifacts; `pan.h` must contain both `_1_1_t` and `_1_2_t`, and `pan.c`
initialization/logging must refer to both exactly as C.

**Regression gate.** Full default gate plus inline fuzzer with body-local cases no
longer skipped.

**Difficulty.** Medium after M3; impossible before M3.

**Risks.** Scope counter off-by-one. Compare not only names, but declaration order
in state structs and initialization code.

### M5 - W21: declaration-order symbol visibility

**Objective.** Make inline bodies resolve symbols against the parser state at the
call, not a full-program seed.

**Changes.**

- Delete `build_seed` and all full-program seeding for inline body parses.
- Ensure the inline definition name prescan/predeclaration is still only for inline
  names where C permits it. Other categories (globals, proctypes, typedefs, mtypes)
  must be declared only when their units reduce in source order.
- Add explicit tests for body references to globals/proctypes declared before vs
  after the call.

**Oracle proof.**

```promela
inline chk(){assert(gv==0)}
init{chk()}
int gv;
```

Rust must reject like C:

```text
spin: m.pml:1, Error: undeclared variable: gv	saw 'operator: =='
```

Also prove the valid inverse:

```promela
int gv;
inline chk(){assert(gv==0)}
init{chk()}
```

byte-diffs clean.

**Regression gate.** Full default gate plus inline fuzzer. Invalid-input rejection
must not affect valid corpus models.

**Difficulty.** Medium.

**Risks.** Inline names are special: C stores definitions raw and can call an
inline defined later only if the call name is classified as `INAME` by the time it
is lexed. The current prescan exists for real included models; preserve the
minimum predeclaration needed for inline names without leaking variables/proctypes.

### M6 - W22: raw actual text drives substitution

**Objective.** Delete AST rendering of actuals and use captured `IArg_cont` text.

**Changes.**

- Feed captured actual strings from M1 into the inline frame's formal substitution
  map.
- Delete `canonical_actual` and helpers.
- Keep C's cyclic and struct-field substitution fatals in the lexer.

**Oracle proof.**

```promela
inline f(a){a=1}
init{int y; f((y))}
```

Rust must reject like C:

```text
spin: m.pml:1, Error: syntax error	saw 'operator: ='
spin: m.pml:3, Error: aborting (ana_stmnt)
```

Also prove the valid `f(y)` case remains accepted and byte-exact.

**Regression gate.** Full default gate plus inline fuzzer. The fuzzer must include
redundant-paren actuals and non-lvalue actual writes.

**Difficulty.** Medium.

**Risks.** Constant spelling and operator spelling. A body using an mtype actual
must see the decimal constant because C's actual capture prints `CONST` as `%d`.

### M7 - W20: call-site actual feature accounting

**Objective.** Remove the W20 unsupported bail and count actual features once per
call, in addition to body-use counts.

**Changes.**

- Extend `Program` with retained inline call-site actuals and update equality to
  ignore the new side table if it is analysis-only, following the current `.1/.2/.3`
  pattern (`crates/spin-ast/src/unit.rs:13-46`).
- While parsing each inline call, collect:
  - variables read by actuals into the existing actual-read set for auto-hidden
    behavior;
  - the parsed `Vec<Expr>` into the new actual side table for facts.
- Teach `ModelFacts::analyze` to scan retained actuals exactly once per call using
  the same counting logic as `scan_body`, but only for parse-time-accounted facts:
  `enabled`, `get_priority`, `_last`, `_priority`, remote label/var, and the
  derived `NOREDUCE` effects. Do not double-count ordinary body expressions except
  through the already-expanded body scan.
- Reconcile `count_remote_refs`: it currently overrides `facts.has_remote` after
  lowering (`crates/spin-pangen/src/lib.rs:135-138`). Add call-site remote counts
  there as well, or preserve them from `analyze`, so the final override remains
  additive: call-site actuals + lowered body refs + LTL formula refs.
- Delete `actual_has_accounted_feature` and the W20 bail.

**Oracle proof.**

```promela
inline f(a){skip}
active proctype P(){int x; f(enabled(0))}
```

must accept with `HAS_ENABLED 1` and `NOREDUCE 1`.

Remote-count probes:

```promela
inline f(a){skip}       /* REM_REFS 1 */
inline f(a){a}          /* REM_REFS 2 */
inline f(a){a; a}       /* REM_REFS 3 */
proctype Q(){L: skip}
active proctype P(){f(Q[0]@L)}
```

Diff `pan.h` and all artifacts.

**Regression gate.** Full default gate plus inline fuzzer. The fuzzer should stop
skipping W20 shapes; any remaining skip should be oracle rejects only.

**Difficulty.** High.

**Risks.** Remote refs are counted in two places today (`analyze` and
`count_remote_refs`). The final value must be additive, not overwritten. This is
the cardinal W20 unsoundness risk because `NOREDUCE`/POR defines can change the
verifier's semantics.

### M8 - Delete obsolete machinery and final review

**Objective.** Remove fallback code and prove the tree is simpler and fully
parse-time for inline calls.

**Changes.**

- Remove `crates/spin-parser/src/inline.rs` or reduce it to genuinely shared data
  only. Remove `mod inline` if empty.
- Remove `parse_inline_body`, `Stmt::InlineCall`, all walker arms for it, and
  generator unsupported-bail handling for `Program.3`.
- Update docs/comments that still say inline expansion is post-parse.
- Update `tools/oracle/inline_fuzz.sh` comments: rc 3 should no longer be an
  expected inline skip for W19/W20; only oracle rejects should skip.
- Run an adversarial review pass focused on whether any old special case remains.

**Oracle proof.**

- All W19-W22 probes byte-exact or reject-exact.
- Existing W10/W2 raw re-lex probes still pass.
- Corpus inline models byte-exact on all seven artifacts.

**Regression gate.** Maximum gate:

```bash
VERIFY_PAN=1 THIRDPARTY_GEN=1 SIM_SEEDS=1,2,3,4,5,17,99 GEN_FUZZ_N=25 ./run-tests.sh
bash tools/oracle/inline_fuzz.sh 80 1 2 3 4 5 6 7 8 9 10
```

**Difficulty.** Medium.

**Risks.** Dead compatibility code can mask a failed parse-time route. The final
review should grep for `InlineCall`, `expand_inlines`, `canonical_actual`,
`seq_declares_local`, `actual_has_accounted_feature`, and `Program.3`.

## 5. Risks and Mitigations

**Cardinal risk: regressing the byte-exact core.** Inline models are few in the
main corpus, so run the inline fuzzer after every milestone, not just the final
step. Any corpus artifact diff outside targeted inline models is a stop-the-line
bug.

**ASI/SEMI at redirect boundaries.** C sets `last_token = SEMI` in `pickup_inline`
(`Src/spinlex.c:1111`). The Rust parser's ASI lives in `ensure`
(`crates/spin-parser/src/lib.rs:227-293`) and `last` is updated in `bump`
(`crates/spin-parser/src/lib.rs:331-357`). The parse-time redirect must set the
equivalent state before pulling the inline body's first token, and must restore
outer input without inventing a separator.

**Lookahead before redirect.** `peek_at(1)` is currently used to detect inline
calls (`crates/spin-parser/src/stmt.rs:325-328`). The implementation must ensure
no lookahead beyond the call `)` remains buffered when redirect is installed.
Drain or avoid speculative reads in the call parser.

**Nested and recursive inline calls.** C pushes inline frames and rejects cyclic
reuse of the same inline stub (`Src/spinlex.c:1107-1110`). Port this as a stack of
active inline names/definition IDs. Preserve the existing nested-depth protection
only as a faithful equivalent, not as a silent no-op.

**Labelled-call source stamps.** Current post-parse code has hard-won behavior for
`L: inline(...)` (`crates/spin-parser/src/inline.rs:251-273`). Parse-time expansion
must explicitly prove this with a labelled-call oracle diff, especially for
join-lookahead lines.

**`varref ASGN INAME(...)` return form.** C supports this grammar
(`Src/spin.y:745-748`) through `tmp->rval`; `return` inside the inline becomes an
assignment to `rv_`/the lhs through `do_inline` logic near `Src/spinlex.c:300-308`.
If the port does not currently support inline returns fully, keep this scoped as a
separate probe before changing behavior. Do not accidentally regress ordinary
inline calls while touching this path.

**Embedded-C pseudo-inlines.** `prep_inline` also captures `c_code`/`c_expr` bodies
(`Src/spinlex.c:1197-1203`), but these are not Promela inline calls and should stay
on the existing embedded-C capture path (`crates/spin-lexer/src/lib.rs:688-710`).
Keep them scoped out of the parse-time inline-call rearchitecture unless an oracle
probe shows interaction.

**Actual capture and constants.** C captures token text but rewrites `CONST` by
value. If the port captures raw source spelling for numbers/mtypes/chars, W22 may
close while mtype substitution silently diverges. Unit-test constant capture.

**Remote-count override.** W20's remote accounting can be lost if
`count_remote_refs` overwrites `facts.has_remote` after `analyze`. Make additive
call-site actual counts an explicit field or helper and test unused/used/twice.

## 6. Documentation to Update When Implemented

- `plans/PENDING-WORK.md`: mark W19/W20/W21/W22 CLOSED with commit and oracle
  probes; remove the W19/W20 detectable-bail language.
- `plans/HARNESS-FINDINGS.md`: add a regression-history entry for parse-time inline
  expansion, including W19-W22 probes and inline-fuzzer command/result.
- Memory note `/home/dougct/.claude/projects/-home-dougct-Spin/memory/spin-w10w2-inline-relex.md`:
  update from "full fix anticipated" to "parse-time in-scope expansion landed";
  note deleted special-case machinery.
- `tools/oracle/inline_fuzz.sh`: remove or narrow the rc-3 skip comment once W19/W20
  no longer bail.
- Rust module docs in `spin-lexer`, `spin-parser::stmt`, `spin-parser::unit`, and
  `spin-ast::stmt/unit` that still describe post-parse inline expansion.

## 7. Recommended Scope Boundaries

Keep these scoped unless a targeted oracle probe proves they are part of W19-W22:

- exact diagnostic suffix text for invalid W21/W22 beyond the already tracked
  parser diagnostic machinery; behavior/rejection and no-artifact outcome matter
  first;
- embedded-C pseudo-inlines (`c_code`, `c_decl`, `c_expr`) beyond preserving their
  current capture behavior;
- CLI/API flag work and Tier-5 options;
- broader parser lookahead refactors unrelated to inline calls.

The riskiest milestone is **M7 (W20 accounting)** because a missed call-site
feature can emit a verifier with wrong reduction defines while still compiling.
The riskiest mechanical switch is **M3**, where the main parser starts consuming
inline body tokens in-scope.
