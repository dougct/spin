# Plan: Parse-Time (In-Scope) Inline Expansion — close W19/W20/W21/W22

> **Status: PLANNING ONLY (2026-07-22).** This document plans the rearchitecture of
> the SPIN C→Rust port's `inline` expansion from the current **post-parse isolated
> re-parse** to C's real **parse-time, in-scope** mechanism (`getinline` /
> `pickup_inline` / `check_name` ReDiRect splice). It closes the four pre-existing
> inline gaps the current design bails on (W19/W20) or under-rejects (W21/W22),
> deleting the special-case machinery once obsolete. **Nothing here is implemented
> yet.** Mirror the milestone style of `plans/TIER5-PLAN.md` /
> `plans/FINISH-PORT-PLAN.md`: per-item C-mechanism cites (`Src/<file>:<line>`),
> exact Rust edit sites, oracle-reference recipe, probe/gate strategy, difficulty,
> risks, exit criteria. Every C claim below was verified against the frozen 6.5.2
> source and, where noted, by RUNNING `Src/spin -a` on hand-written probes.

---

## 0. Intro — the decision, and THE inviolable constraint

The port currently expands inlines as a **post-parse AST pass** (`crates/spin-parser/
src/inline.rs`): the body is raw-captured at its definition (faithful — C's
`prep_inline`), but re-lexed/re-parsed in an **isolated** `Parser` per call
(`stmt::parse_inline_body`), seeded with the whole program's symbol classifications
and starting from a fresh block-scope. This is byte-exact on every VALID inline the
harness exercises, but the isolation loses call-site context and produces four
pre-existing gaps (memory note `spin-w10w2-inline-relex.md`; `PENDING-WORK.md`
Tier-2 W19–W22):

| ID | Shape | Oracle | Current port | Root cause of the gap |
|----|-------|--------|--------------|-----------------------|
| **W19** | body declares a LOCAL (`inline f(){int t; …} f();f()`) | ACCEPTS; per-call scope-mangled `_1_1_t`, `_1_2_t` | **bails** (`seq_declares_local` → `Program.3` → `Error::Unsupported`, exit 3) | isolated re-parse cannot reproduce the file-global lex-order `scope_seq` counter |
| **W20** | actual carries a parse-time-accounted feature (`enabled`/`get_priority`/`_last`/`_priority`/remote), used 0..N times in body | ACCEPTS; `HAS_ENABLED`/`NOREDUCE`/`HAS_LAST`/`REM_REFS` = **1 (call-site) + N (body uses)** | **bails** (`actual_has_accounted_feature`) | post-parse `facts` walk sees only the expanded body (unused → 0, used-once → 1); the call-site `+1` is lost |
| **W21** | body reads a symbol declared AFTER the call (`inline chk(){assert(gv==0)} init{chk()} int gv;`) | REJECTS `undeclared variable: gv` | **over-accepts** | whole-program seed gives the body a symbol view it should not have (declaration order) |
| **W22** | paren-stripped write actual (`inline f(a){a=1} f((y))` → C splices `(y)=1`) | REJECTS `syntax error … saw 'operator: ='` | **over-accepts** | `canonical_actual` renders from the parsed AST, folding `(y)`→`y` → splices `y=1` |

**The decision (already made by the user):** close all four together by porting C's
parse-time in-scope expansion, then DELETE the obsolete special-case machinery
(`parse_inline_body`, `canonical_actual` + its helpers, `build_seed`, and the W19/W20
detectable bails `seq_declares_local` / `actual_has_accounted_feature`).

### The four pillars still bind (Correctness > Simplicity > Elegance > NO HACKS)

- Port C's **real mechanism**; cite `Src/<file>:<line>`. Never corpus-fit; never emit
  plausible-but-wrong bytes. `Src/` is the frozen 6.5.2 oracle — **read-only forever**.
- Prove each step with a **synthetic-oracle probe** (`Src/spin -a` on a hand-written
  model, diffed byte-for-byte) — `crates/spin-pangen/tests/stagek_oracle.rs`,
  `crates/spin-sim/tests/sim_integration.rs`.
- DCO sign-off on every commit; floor/manifest ratchets in a SEPARATE commit.

### THE inviolable constraint — the regression net (run after EVERY step)

**The default byte-exact/verdict-exact core must never regress.** The net that
guards it:

1. **Corpus generator 78/78 × 7 artifacts** (`cargo test -p spin-pangen --test
   corpus_gen`), including the **5 corpus inlines** — `Examples/abp.pml`
   (`phase`/`recv`, multi-param), `Examples/life.pml` (`print_board`, no-arg),
   `Examples/LTL/diskhead.pml` (`disk_io`/`Serve_client`/`Handle`, incl. the
   **labelled call** `progress_N: Serve_client(N)`), `Examples/LTL/salesman1.pml`
   & `salesman2.pml` (`travel2`, single-param) — plus the third-party futexes
   inlines (`condvar*`, `atomics.pml`).
2. **Corpus simulator 78/78** (`corpus_sim`) + **multi-seed 546/546**
   (`SIM_SEEDS=1,2,3,4,5,17,99`). The simulator consumes the SAME expanded AST, so
   any expansion change is a sim change too.
3. **The differential inline fuzzer** `tools/oracle/inline_fuzz.sh` (+ `inline_gen.py`)
   — ~1.6k random VALID inline models, **0 MISMATCH** on all 7 artifacts. This is the
   ONLY harness that exercises the inline machinery (the main `genmodel_gen.py` emits
   no inlines). **It is not in `run-tests.sh` — run it explicitly after every step**:
   `bash tools/oracle/inline_fuzz.sh 40 1 2 3 4 5`.
4. **Stage J verdict-equivalence 78/78** (`VERIFY_PAN=1`), **third-party 0 MISMATCH**,
   **§6.B gen-fuzz** 0 MISMATCH, **fmt+clippy** clean — the full
   `VERIFY_PAN=1 THIRDPARTY_GEN=1 SIM_SEEDS=1,2,3,4,5,17,99 GEN_FUZZ_N=25 ./run-tests.sh`.

**Sequencing rule:** the first real step (M1) is a **provable no-op** — it swaps the
expansion *timing* (post-parse → parse-time) while keeping the actual-rendering
(`canonical_actual`) and the W19/W20 bails IDENTICAL, so all four gates above stay
byte-identical. Every later step is a small, independently-gated behavior addition.

---

## 1. C mechanism — the parse-time in-scope flow (cited, self-contained)

An implementer needs no further C reading. All line numbers are `Src/`.

### 1.1 Input routing: the lexer reads the body, not the file

`Getchar()` (`spinlex.c:99-117`) is the single character source. When `Inlining >= 0`
(≥ 0 means "inside an inline body") it routes to `getinline()` (`:116`) instead of
`getc(yyin)`. `getinline()` (`spinlex.c:312-341`):
- reads from `ReDiRect` first (`:316-321`) — the **spliced actual text** for the
  formal currently being substituted; on its `'\0'` it clears `ReDiRect` and resumes;
- otherwise reads from `Inliner[Inlining]` (`:324`) — the **raw body text**;
- on the body's terminating `'\0'` (`:327-339`) it RESTORES `lineno`/`Fname` from the
  calling point (`Inline_stub[Inlining]->cln/cfn`), does `Inlining--`, and returns
  `Getchar()` — i.e. pops back to the enclosing body or the file.

So inline bodies form an implicit stack of char cursors; `ReDiRect` is a transient
one-actual overlay on top of the current body.

### 1.2 Definition capture (`prep_inline`, `spinlex.c:1182-1317`) — already ported

At `inline nm ( params ) { body }` (`spin.y:281-285` `ns`), `prep_inline`:
- marks each formal's symbol `hidden |= 32` (`:1190-1195`);
- skips whitespace/newlines to the opening `{` (`:1209-1229`), recording `dln`/`Fname`
  (`:1230`) — the definition line/file the body is later re-lexed at;
- copies the brace-balanced body verbatim into `Buf1`, prefixed with `\n#line dln
  "Fname"\n{` (`:1239`) and terminated at the matching `}` (the `}` IS kept in the
  buffer, `:1246-1272`), STRIPPING every column-0 `#` line marker (`:1274-1277`
  `do_directive`), string/char-literal-aware (`:1288-1310`), tracking `firstchar`
  (empty-body warning, `:1267`);
- stores it via `def_inline` into the `IType` (`cn` = body text, `params` = formals).

**Port parity:** `spin_lexer::capture_inline_def_body` (`crates/spin-lexer/src/lib.rs:
578`) already does exactly this (marker strip, brace balance, string/char aware,
`firstchar`), returning `raw_body` (inner text only — NOT the wrapping `{ }`), `dln`,
`dfn`, closing-brace line/file, and `empty`. **This half stays; no change.** The one
delta from C: the port stores the inner text without the `#line\n{ … }` envelope; the
consumer re-wraps (§2.3).

### 1.3 Actual token-text capture (`IArg_cont`, `spinlex.c:1965-2017`)

The grammar sets `IArgs++` at the INAME before the arg list and `IArgs--` after
(`spin.y:738-742` for a bare call, `:745-749` for `varref = INAME(...)`). While
`IArgs` is set, `yylex` (`:1965`) accumulates each actual's **raw token text** into
`IArg_cont[IArgno]`, with a nesting counter `IArg_nst`:
- `(` : if outermost (`IArg_nst++ == 0`) reset `IArgno=0` and clear slot 0 (`:1970-
  1973`) — i.e. the **call's own outer `(` is dropped**; a nested `(` is appended
  (`:1975-1976`) — **inner parens are KEPT**;
- `)` : if `--IArg_nst > 0` append it (`:1978-1981`); the outermost `)` is dropped;
- `,` at nesting 0 : start a new slot `IArg_cont[++IArgno]` (`:1968-1969`) — **splits
  args**;
- `CONST` with a `'` (char literal): render `'%c'` (`:1983`); other `CONST`: render
  `%d` from `yylval->val` (`:1987-1988`) — **a number OR an mtype value (both lex as
  CONST) renders by NUMBER**;
- operators (`->`,`::`,`;`,`++`,`<=`,`==`,`=`,`!`,`&&`,…): their fixed spelling
  (`:1993-2016`);
- everything else (a NAME): its `yytext`.

Tokens are `strcat`-concatenated with **no separators**, so `run Q()` captures as the
single mangled `runQ()`. Verified live: `f((y))` captures `(y)` (inner paren kept);
`f(3+4)` captures `3+4` (no auto-parens).

### 1.4 Call setup (`pickup_inline`, `spinlex.c:1076-1112`)

At the call reduce (after the arg list, `spin.y:740`/`:747`): `find_inline` locates the
`IType`; `Inlining++` (`:1081`, cap `MAXINL=32`); saves `cln=lineno`/`cfn=Fname` (the
**calling point**, `:1083-1084`); checks arity (`:1087-1090`, `wrong nr of params`);
copies each `IArg_cont[j]` into `tmp->anms[j]` (`:1092-1096`); switches
`lineno=tmp->dln`/`Fname=tmp->dfn` (`:1098-1099`, the **def** origin); points
`Inliner[Inlining]` at the body (`:1100`); runs the **cyclic** check (`:1107-1110`,
same `IType` already on the stack → `cyclic inline attempt`); and sets `last_token =
SEMI` (`:1111`) so no spurious semicolon is inserted at the body boundary.

**Why the parser hasn't consumed a body token yet:** the mid-rule action
`{ pickup_inline; IArgs-- }` at `spin.y:739-742` sits between `r_par` and the trailing
`Stmnt`; after shifting `)` the LALR state has the single item `INAME l_par args r_par
. {} Stmnt`, so bison takes a **default reduction** of the empty mid-rule WITHOUT a
lookahead read. `pickup_inline` therefore fires before the first body character is
read; the very next `Getchar()` comes from `getinline()`. The trailing `Stmnt`
(`spin.y:743` `{ $$ = $7 }`) then parses the body — which, thanks to the `#line…\n{`
prefix and kept `}`, is a complete `{ … }` `NON_ATOMIC` block (`spin.y:732-737`).

### 1.5 Formal → actual splice (`check_name`, `spinlex.c:1851-1891`)

While lexing a body name `s`, if `Inlining >= 0 && !ReDiRect` (`:1851` — the `!ReDiRect`
guard means we are in the body, not already inside a spliced actual): scan the formals
(`:1854`); on a match whose actual text differs (`:1855-1856`, `strcmp(s,anms[i]) !=
0` self-subst guard) —
- **cyclic fatal** (`:1865-1876`): the actual equals another formal's name;
- **struct-field fatal** (`:1878-1888`): the formal name occurs in the actual adjacent
  to a `.`;
- otherwise set `ReDiRect = anms[i]` (`:1889`) and `return 0` → the actual text is
  spliced in and lexed in place of the formal.

`_last`/`_priority` are counted here too (`:1845-1849`, `has_last++`/`has_priority++`)
— every time the name is lexed, at the call-site arg parse AND at each body re-lex.

### 1.6 Block-scope counting (`spinlex.c:1708-1717`) → W19

`lex()` bumps a **file-global** scope counter on every brace it TOKENIZES: `{` does
`scope_seq[scope_level++]++` (`:1709-1711`), `}` does `scope_level--` (`:1713-1716`);
`set_cur_scope` (`:1319-1331`) renders `CurScope = _<scope_seq[0]>_…_<scope_seq[L-1]>_`.
`disambiguate` (`sym.c:60-81`) renames a variable declared while `context` is set and
`scope_level > 0` to `<CurScope><name>`. **`scope_seq[i]` is never reset** — it is
monotonic per level across the whole file.

Because each inline call's body is a fresh `{ … }` block, two calls `f();f()` at the
same enclosing level bump `scope_seq[bodyLevel]` to 1 then 2, so a body local `t`
becomes `_1_1_t` then `_1_2_t`. **Verified live** (`/tmp/inlchk/w19.pml`): pan.h emits
both members; pan.c inits/logs both.

### 1.7 Declaration-order symbol visibility → W21

The body is lexed at the call site against the symbol table **as built so far**. A
variable reference reduces through `cmpnd` (`spin.y:551-565`); if the symbol has no
`type` (never declared) and we are not inside a name-suppressed context
(`!NamesNotAdded && !Embedded`), it `fatal`s `undeclared variable: %s` (`:559-562`).
So `inline chk(){assert(gv==0)} init{chk()} int gv;` rejects — at the call, `gv` is
not yet declared (**verified live**: `undeclared variable: gv saw 'operator: =='` at
line 1 = the def line; declaring `int gv;` BEFORE the call ACCEPTS). This is a
**general** parse-time mechanism, not inline-specific.

### 1.8 Feature accounting at arg-parse time → W20

`has_enabled++` (`spin.y:841`, when the `enabled(...)` expr rule reduces),
`has_priority++` (`get_priority`, `spin.y:842`; `_priority`, `spinlex.c:1848`),
`has_last++` (`_last`, `spinlex.c:1846`), and the remote counters `rem_lab`/`rem_var`
(`main.c:1423`/`:1447`, driving `REM_REFS`, and `rem_var` also forces
`dataflow=merger=0`, `:1449-1450`) fire as a **side effect of parsing the actual
arguments** (which are real expressions under `IArgs`), regardless of body use — then
AGAIN at each body re-lex of that actual. Net (oracle-confirmed, §0 table, **verified
live** for remote): the accounted count = **1 (call-site arg parse) + N (uses in
body)**. So `f(enabled(0))` unused → `HAS_ENABLED 1` + `NOREDUCE 1`; a remote actual
`f(Q[0]@L)` unused → `REM_REFS 1`, used once → `2`, used twice → `3`.

### 1.9 c_code / c_expr pseudo-inlines (NOT this port's target)

`c_code`/`c_decl`/`c_expr` also go through `prep_inline` (`spin.y:312-349`) but are
NEVER call-expanded — they are embedded-C fragments captured as `CODE_FRAG`. The port
handles them separately via the lexer's `capture_c_body` + `Tok::CCode/CDecl/CExpr`.
**They are out of scope here** (see the risk note, §5).

---

## 2. Target design in the port

### 2.0 Where things stand in the port (verified in code)

- **Pull-based parser** (`crates/spin-parser/src/lib.rs`): `struct Parser { lx: Lexer,
  buf: VecDeque<Token>, syms, scope_seq/scope_level/scope_frames, … }`. Tokens are
  pulled on demand in `ensure`/`bump`; block scope is tracked in `bump` (`lib.rs:342-
  353`) on the `{`/`}` tokens, mirroring C's lexer counting; `declare_scoped`
  (`:182`) / `resolve_scoped` (`:196`) implement `disambiguate`; the `syms` table is
  live during the parse.
- **Lexer redirect scaffolding** (`crates/spin-lexer/src/lib.rs`): `set_inline_subst`
  (`:154`), `inline_actual_for` (`:167`, with the cyclic + struct-field fatals),
  `push_back_str` (`:446`), and the `redirect_until` window (`:369-376`) — currently
  driven ONLY by the isolated `parse_inline_body`.
- **Post-parse expander** (`crates/spin-parser/src/inline.rs`): `expand_inlines`
  (called at `unit.rs:53`/`:94`) walks the AST replacing each `Stmt::InlineCall {
  name, args }` with a re-parsed `Stmt::Block`, discarding the call-site `args`.
- **Facts** (`crates/spin-pangen/src/facts.rs`): `scan_body` (`:696`) walks the
  EXPANDED body for `has_enabled`/`has_priority`/… ; `count_remote_refs` (`:365`)
  walks the lowered bodies + ltl formulas for `REM_REFS`. Neither sees a discarded
  call-site actual.

### 2.1 The core: fire a lexer redirect at the inline-call reduce

Recognize the inline call where the port already does — in `stmt()`
(`crates/spin-parser/src/stmt.rs:326-331`, an `INAME` followed by `(`). Instead of
building `Stmt::InlineCall`, perform C's `pickup_inline` + trailing-`Stmnt` inline:

1. Consume `INAME` and `(`.
2. **Parse the actuals** as an expression list (arity + W20 retention) WHILE capturing
   each actual's IArg token text (§2.4). Keep the parsed `Vec<Expr>` and the
   `Vec<String>` texts.
3. Consume `)`. Arity-check against the def's formals (`wrong nr of params`).
4. **`pickup_inline`-equivalent** on the LIVE lexer: install the formal→actual-text
   subst map and **push the body text as the current input source** (§2.2), switching
   the lexer's `line`/`file` to the def's `dln`/`dfn`. Set `self.last = Tok::Semi`
   (C's `last_token = SEMI`) so no ASI fires at the boundary, and require the parser
   lookahead `buf` to be EMPTY at this point (drain/assert — precedent:
   `inline_def` already asserts this before `capture_inline_def_body`).
5. **Parse one block** by pulling tokens — which now come from the body source. The
   body's `{`/`}` flow through `bump` → live `scope_seq` counting (§2.5, W19). A
   nested inline call inside the body recurses through this same path (§2.2).
6. When the block's closing `}` is consumed, the body source is exhausted; the lexer
   pops it, restoring `line`/`file`, and the next token comes from the enclosing
   source (C's `getinline` pop).
7. Build the expanded `Step`/`Stmt::Block` with the finding-005#2 line/file stamping
   (§2.6, W-005#2), attaching the retained call-site actuals for facts (§2.7, W20).

The parser's `nn_line`, ASI (`in_seq`/`par_cnt`), and `syms` state are the LIVE
values — which is exactly what makes W19/W21 fall out.

### 2.2 The body input-source stack (the key lexer change)

C's `Inliner[MAXINL]`/`Inline_stub[MAXINL]`/`Inlining` is a stack of char cursors.
The port must mirror it so **nested** inline calls work. Two viable shapes:

- **(Preferred) Explicit source stack in the `Lexer`.** Add `struct InlineSource {
  chars: Vec<char>, pos: usize, subst: Vec<(String,String)>, name: String,
  redirect_until: usize, save_line: u32, save_file: Option<String>, dln: u32,
  dfn: Option<String> }` and a `Vec<InlineSource>` on `Lexer`. `push_inline_source`
  saves the current `line`/`file`, sets them to `dln`/`dfn`, and pushes. `getchar`
  reads from the top source (its `ReDiRect`-equivalent first — but see §2.4, the port
  does the splice at token granularity, not char), popping on exhaustion and restoring
  `line`/`file` (C `getinline` `:327-339`). The per-source `subst`/`redirect_until`
  replace today's single `inline_subst`/`redirect_until` fields. This is the most
  faithful port of C's stack and keeps `line`/`file`/`scope` on the shared Lexer/Parser
  (so scope counting is automatically file-global).
- **(Alternative) Flat `push_back_str` with a sentinel.** Splice `{`+raw_body+`}`+SENT
  into `self.chars` at `pos`; pop the subst stack when `getchar` hits SENT. Simpler but
  needs a private-use sentinel char (the port strips `\0`), and interleaving with the
  existing `push_back_str` (select/timeout rewrites) is fiddly. **Not recommended.**

Go with the explicit source stack. The body text pushed is `{` + `raw_body` + `}`
(re-wrapping C's envelope, §1.2) so the trailing `Stmnt` parses a self-terminating
`NON_ATOMIC` block whose `}` is the last body char (the block parser stops there, and
the source is then exhausted).

### 2.3 What the parser calls to parse the body

After the push, call the existing block-statement path (the `{ sequence }` parser used
by `Stmt::Block` / `body_end_loc`) so the wrapping `{`/`}` are tokenized and drive
`bump` scope counting. It returns the `Sequence` and the closing-brace line/file — map
to `Stmt::Block(seq, end_line, end_file)`, exactly today's shape.

### 2.4 Actual token-text capture (IArg_cont) → W22

Capture each actual's text as C's `IArg_cont` does — **from the token stream, not the
raw source substring** (raw source would keep inter-token spaces, breaking the
spaceless `runQ()` rule §1.3). Design: a parser field `iarg: Option<Vec<String>>` (one
`String` per actual slot). During the inline-call arg parse, toggle it on right after
consuming the call's `(` and off right before `)` (so the OUTER parens are naturally
excluded), and append each consumed token's canonical spelling in `bump` when active,
tracking paren nesting so a `,` at nesting 0 starts a new slot and inner `(`/`)` are
appended. Token→text mapping mirrors `spinlex.c:1983-2016`:
- `Tok::Const(v)` → `v` decimal (an mtype actual is a `Const` here too → renders by
  number; the char-literal `'%c'` special-case is AST-equivalent since it re-lexes to
  the same `CONST`, so `%d` is acceptable — note it);
- operators → their fixed spelling;
- `Tok::Name(w)` → `w`;
- keep the spaceless concatenation (so `run Q()` → `runQ()`, matching C — and the body
  re-lex then rejects it, which is C's behavior).

This **subsumes `canonical_actual`**: it preserves `(y)` verbatim (W22) and never
auto-parenthesizes a compound actual, so `f(a+b)` splices `a+b` (C), not `(a+b)`
(today's `canonical_actual`) — a genuine tree difference when the formal sits inside a
larger body expression (e.g. body `x = P * 2`, actual `a+b`: C → `a+(b*2)`, old →
`(a+b)*2`).

The subst map is then `formal[i] → iarg[i]`, installed via `set_inline_subst`
(per-source). The existing `inline_actual_for` cyclic/struct-field fatals and the
`redirect_until` window (`crates/spin-lexer/src/lib.rs:167-191, 369-376`) are reused
UNCHANGED — they already implement `check_name` `:1851-1891`.

### 2.5 Body-local scope mangling → W19

No new mechanism: the body's `{ … }` is tokenized inside the LIVE parser, so `bump`
(`lib.rs:342-353`) bumps `scope_seq`/`scope_level` for the body block, and
`declare_scoped` (`decl.rs:113`) mangles a body-declared local to `<cur_scope><name>`
using the monotonic `scope_seq`. Two calls at the same level → `_1_1_t`, `_1_2_t`
(§1.6). W19 falls out; the `seq_declares_local` bail is deleted.

### 2.6 Declaration-order symbol visibility → W21 (see §4 scope note)

Because the body is parsed against the LIVE `syms` table, the whole-program `build_seed`
is gone — a body reference classifies against symbols declared *before* the call, C's
declaration-order view. **BUT** rejecting an undeclared variable (`gv` in W21) requires
the port to actually *have* the `undeclared variable` fatal (`spin.y:561`), which it
does NOT today (the port is lenient on undeclared names generally — verified: the port
accepts a bare undeclared varref). Closing W21's *reject* therefore depends on a
**general** parse-time undeclared-variable check with broad blast radius. See M5 — it
is the riskiest item and a candidate to keep SCOPED.

### 2.7 Call-site actual accounting → W20

Retain the parsed call-site `Vec<Expr>` on the expanded node so `facts` can add C's
`+1`. Concretely, either (a) add `Stmt::Block { …, inline_actuals: Vec<Expr> }`
(default empty) or (b) introduce `Stmt::InlineExpansion { actuals: Vec<Expr>, body:
Sequence, … }` that lowers like a block everywhere except facts. Then:
- `facts::scan_body` (`facts.rs:696`) runs its `count` closure over the retained
  actuals ONCE per call (so `enabled`/`get_priority`/`_last`(as `Var`)/`_priority`
  each add their `+1`, driving `HAS_ENABLED`/`NOREDUCE`/`HAS_LAST`/`has_priority`);
- `facts::count_remote_refs` (`facts.rs:365`) counts `RemoteLabel`/`RemoteVar` in the
  retained actuals ONCE per call (the `REM_REFS +1`), plus a `RemoteVar` actual sets
  `has_remvar` (forcing `dataflow=merger=0`, C `:1449-1450`).
The body uses are already counted (they are in the expanded AST). Net = 1 + N (§1.8).
Then delete the `actual_has_accounted_feature` bail. **Prove the additive model**
against the live oracle (unused/once/twice) for each feature.

### 2.8 What changes / what is deleted

| File | Change |
|------|--------|
| `crates/spin-lexer/src/lib.rs` | Add the `InlineSource` stack + `push_inline_source`/pop; move `inline_subst`/`redirect_until` per-source; keep `inline_actual_for`, `formal_used_as_field`, `capture_inline_def_body`, marker-strip logic. |
| `crates/spin-parser/src/lib.rs` | New `iarg` capture field + `bump` accumulation; drain/assert `buf` empty at the redirect; set `self.last = Semi` at the splice. |
| `crates/spin-parser/src/stmt.rs` | Inline-call handling in `stmt()`/`sequence_inner`: parse actuals + capture text, `pickup_inline`, push body, parse block, stamp `Step` (005#2), attach actuals. **Delete `parse_inline_body`.** Handle labelled `L: f(…)` (diskhead). |
| `crates/spin-parser/src/unit.rs` | Maintain an inline-def registry (name→params/raw_body/dln/dfn) as `inline_def` parses (so the call site can look it up); **remove the `expand_inlines` calls** (`:53`/`:94`); drop `prescan_inline_names` reliance for forward calls (§4). |
| `crates/spin-parser/src/inline.rs` | **DELETE** `parse_inline_body` usage, `canonical_actual` + all `canonical_*`/`binop_str`/… helpers, `build_seed`, `seq_declares_local`, `actual_has_accounted_feature`. Keep only what survives (finding-017 actual-var collection → move to the parse-time path; see M4). Likely the whole module is deleted or shrinks to a couple of helpers. |
| `crates/spin-ast/src/{stmt,unit}.rs` | Add the retained-actuals carrier (§2.7); `InlineDef.raw_body` stays (still captured at def). `Stmt::InlineCall` may be removed once no path produces it. `Program.3` (bail) may be removed once no inline bails. |
| `crates/spin-pangen/src/facts.rs` | `scan_body` + `count_remote_refs` include retained actuals (§2.7). |

---

## 3. Milestones (ordered; corpus green throughout)

Each: C mechanism (cited) → exact Rust edits → oracle-reference recipe → probe/gate →
difficulty → risks → exit. Run the **full regression net (§0)** after every one.

### M1 — Parse-time in-scope expansion swap (provable NO-OP) — **HIGH RISK / LARGE**

The crux. Move expansion from the post-parse AST pass into the parser's inline-call
reduce, KEEPING actual rendering (`canonical_actual`) and the W19/W20 bails identical,
so output is byte-identical on the whole net.

**C mechanism.** §1.1, §1.4, §1.5 (`getinline`, `pickup_inline`, `check_name`),
§1.2 (capture, already ported).

**Rust edits.**
- Lexer: add the `InlineSource` stack + `push_inline_source`/pop (§2.2); route
  `getchar` through the top source; move `inline_subst`/`redirect_until` per-source.
- Parser: inline-def registry in `unit.rs`; inline-call handling in `stmt.rs`
  (`pickup_inline` → push `{`+raw_body+`}` → parse block → `Stmt::Block`), reusing
  `canonical_actual` for the subst text FOR NOW; `self.last = Semi` + `buf`-empty
  drain at the splice; **retain the finding-005#2 stamping** (`Step.line =
  def.dln`, `head_line = call-site line`, and the labelled `L: f(…)` `body_line =
  def.dln`, per `inline.rs:174-273`).
- Keep `seq_declares_local` / `actual_has_accounted_feature` as **pre-expansion
  guards** at the call site (detect on the parsed body/actuals; still bail → exit 3),
  so W19/W20 shapes stay bailed exactly as today.
- Remove the `expand_inlines` calls; keep the module compiling (its helpers still used
  for `canonical_actual` + the two bails).

**Oracle reference.** No new behavior — the proof is the net. Additionally re-run the
existing inline probes (`stagek_oracle.rs`: `unused_inline_unparseable_body_accepted`,
`inline_write_const_actual*`, `inline_actual_read`, `inline_call_site_line_matches_
oracle`, `inline_unsupported_shapes_bail`) — all must still pass byte-identically.

**Probe/gate.** The FULL net (§0): corpus_gen 78/78×7, corpus_sim 78/78, multi-seed
546/546, `inline_fuzz.sh 40 1 2 3 4 5` 0 MISMATCH, Stage J 78/78, third-party 0
MISMATCH, gen-fuzz 0 MISMATCH. **This is the milestone — it must be a bit-for-bit
no-op.** Add a mechanism unit test asserting the parse-time path and the (soon-deleted)
isolated path produce the identical AST on the 5 corpus inlines + a dozen fuzz seeds
(non-vacuity: the swap actually took the new path).

**Difficulty: HIGH. Risk: HIGH** (touches the parser's hot loop + the lexer core; the
`buf`-empty invariant and ASI-at-boundary are the sharp edges). **Mitigations:** land
the lexer source-stack first behind the still-live isolated path (dead until wired);
gate the switch behind the net; if a fuzz model diverges, it is a REAL finding — root
cause, do not corpus-fit.

**Exit.** Byte-identical on the entire net; the parse-time path is the only path taken;
mechanism test proves the AST parity; review confirms no default-path byte change.

---

### M2 — W19: body-local scope mangling — **MEDIUM**

**C mechanism.** §1.6 (`scope_seq`/`disambiguate`).

**Rust edits.** Delete the `seq_declares_local` pre-expansion bail. Nothing else — the
live `bump` scope counting + `declare_scoped` already mangle a body local (§2.5).
Confirm `declare_scoped` fires at the body's scope level (proctype body = level 1, an
inline body's `{ }` = level 2 → mangled).

**Oracle reference.** `Src/spin -a /tmp/inlchk/w19.pml` (`inline f(){int t; t=1}
init{f();f()}`) → pan.h `_1_1_t`+`_1_2_t`, pan.c inits/logs both (verified live).

**Probe/gate.** `stagek_oracle.rs::inline_body_local_scope_matches_oracle`: the base
W19, + 3 calls (`_1_3_t`), + a body local referenced in the body (`t=1; x=t` →
resolves to the mangled name), + two DIFFERENT bodies each with a local (independent
`scope_seq` columns), + a body local inside a nested `{ }` in the body (`_1_1_1_t`).
Byte-exact on all 7 + sim. Un-steer `inline_gen.py` to emit body-locals as VALID
(remove the ~15% bail-skip steering); `inline_fuzz.sh` 0 MISMATCH.

**Difficulty: MEDIUM. Risk: MEDIUM** — the mangled name must also thread through the
sim (state vector member names). Run multi-seed sim. **Watch:** a body local shadowing
an outer local; a body local with an array/struct type.

**Exit.** W19 shapes byte-exact + sim-matched; bail deleted; fuzzer un-steered 0
MISMATCH; corpus/multi-seed green; review.

---

### M3 — W22: raw actual token-text capture (IArg_cont) — **MEDIUM**

**C mechanism.** §1.3 (`IArg_cont`, `spinlex.c:1965-2017`).

**Rust edits.** Implement the `iarg` token-text capture (§2.4) and build the subst map
from it instead of `canonical_actual`. `canonical_actual` becomes dead (deleted in M6).

**Oracle reference.** `Src/spin -a`:
- W22 reject: `inline f(a){a=1} init{int y; f((y))}` → `syntax error … saw 'operator:
  ='` (verified live) — the port must now surface the re-parse error (exit → `Err`,
  no artifacts).
- Tree-difference: `inline g(p){x = p * 2} init{int a,b,x; g(a+b)}` → C splices `a+b *
  2` = `a+(b*2)`; diff pan.* to confirm the port matches C (old `canonical_actual`
  would have parenthesized).
- Spaceless `run` actual, char-literal actual, mtype actual (render by number),
  indexed/struct-field actuals — each diffed.

**Probe/gate.** `stagek_oracle.rs::inline_actual_iarg_text_matches_oracle` (paren-kept
W22 reject, compound-in-larger-expr tree, mtype/const/char/index/field, spaceless
run). `inline_fuzz.sh` 0 MISMATCH with the generator emitting compound-expr actuals in
larger body expressions (add that shape to `inline_gen.py`). Corpus 78/78 unchanged
(the oracle IS IArg_cont, so a byte-exact corpus is already IArg_cont-consistent).

**Difficulty: MEDIUM. Risk: MEDIUM** — the paren-nesting/comma slotting at the exact
token boundaries; interaction with the lookahead buffer (accumulate at `bump`
consume-time, not `peek`). **Watch:** a nested inline call passed AS an actual (rare —
C captures its text raw, then re-lexes → nested expansion); `enabled(...)`/`run`/recv
actuals whose token spellings must round-trip.

**Exit.** W22 rejects; the compound-in-expr tree matches C; corpus/fuzz/sim green;
`canonical_actual` is dead; review.

---

### M4 — W20: call-site actual feature accounting — **MEDIUM**

**C mechanism.** §1.8 (`has_enabled`/`has_priority`/`has_last`/`rem_lab`/`rem_var`
fire at arg parse + per body use; additive 1+N).

**Rust edits.** Retain the parsed call-site `Vec<Expr>` on the expanded node (§2.7);
`facts::scan_body` + `count_remote_refs` include them once; move the finding-017
actual-var collection (`collect_actual_vars` → `Program.1` `hidden_globals`) onto the
parse-time path (it is currently done in `expand_inlines`). Delete the
`actual_has_accounted_feature` bail.

**Oracle reference.** `Src/spin -a` (all verified-live models under `/tmp/inlchk`):
- `f(enabled(0))` unused → `HAS_ENABLED 1` + `NOREDUCE 1`; used once → `2`;
- `f(Q[0]@L)` remote unused/once/twice → `REM_REFS 1/2/3`;
- `_last` / `_priority` / `get_priority(x)` actuals unused vs used → the `HAS_LAST` /
  `has_priority` +1 additive counts;
- a `RemoteVar` actual → `has_remvar` forces merger/dataflow off (diff pan.h `MERGED`
  and the merge codegen).

**Probe/gate.** `stagek_oracle.rs::inline_actual_accounting_matches_oracle` (the
additive matrix above, each unused/once/twice). Un-steer `inline_gen.py` to emit
feature-actuals as VALID; `inline_fuzz.sh` 0 MISMATCH. Corpus 78/78 unchanged. Stage J
on the remote/enabled models (verdict-equivalence — POR soundness).

**Difficulty: MEDIUM. Risk: MEDIUM** — the AST-carrier for retained actuals is a
cross-crate change (`spin-ast` → parser + facts + sim). The sim must treat the carrier
as a plain block (no double-execution of the actuals). **Watch:** an actual used AND
carrying a feature (both the +1 and the per-use count); nested-call actuals (the retained
Vec must be the OUTER call's actuals).

**Exit.** The additive model byte-exact for every feature; POR soundness confirmed via
Stage J; bail deleted; corpus/fuzz/sim green; review.

---

### M5 — W21: declaration-order visibility + undeclared-variable reject — **HIGH RISK / consider SCOPING**

**C mechanism.** §1.7 (`cmpnd` undeclared fatal `spin.y:561`; declaration-order symbol
table).

**Two parts, with very different cost/risk:**
- **(a) Declaration-order VIEW — cheap, already delivered by M1.** Dropping
  `build_seed` and parsing the body against the live `syms` gives the body the correct
  ordered view of mtype/typedef/proctype/inline names. This part is free once M1 lands
  (verify a forward-declared *proctype/mtype* referenced in a body classifies per
  order).
- **(b) The undeclared-variable REJECT — expensive, broad blast radius.** The port has
  NO general `undeclared variable` fatal (verified: it accepts bare undeclared
  varrefs). Porting `spin.y:561` faithfully means tracking every variable
  declaration's presence (C's `sym->type`) and fataling on a reference to an untyped
  symbol at `cmpnd`-reduce — across ALL models, not just inlines. That risks
  false-rejecting valid corpus/fuzz input if the port's declaration tracking is
  anywhere incomplete (globals, proctype params, struct fields, `hidden`, for-in temps,
  the `_`/`_pid`/`_nr_pr`/`np_` predefineds, mtype constants, `NamesNotAdded`/`Embedded`
  suppression contexts — `spin.y:559`).

**Recommendation: SCOPE part (b) as a documented, separately-gated follow-up (or a
standalone milestone AFTER the inline rearchitecture), NOT part of the inline swap.**
Rationale: (1) it is a *general* parser feature that merely happens to also fix W21;
(2) its false-reject risk is exactly the class the project treats as SCOPE-with-reason
(`PENDING-WORK.md` "Notes on faithfulness for the INVALID-input tier"); (3) W21 is
INVALID input with no corpus/fuzzer exposure (valid models declare before use). If
pursued: build the C `sym->type` model incrementally, corpus-guard 78/78 after every
predefined/param/struct case, and add `stagek_oracle.rs::undeclared_variable_matches_
oracle` (the W21 body-forward-ref + a dozen non-inline forward-ref shapes) — the reject
must NEVER fire on valid input.

**Difficulty: HIGH. Risk: HIGH (false-rejects).** **Exit (if pursued):** W21 rejects
byte-exact (`undeclared variable: gv saw 'operator: =='`, line = def line); corpus
78/78 + fuzz + third-party show ZERO new rejects on valid input; review. **Exit (if
scoped):** part (a) verified; part (b) documented in `PENDING-WORK.md` with the
concrete false-reject reason and the exact C ref.

---

### M6 — Delete obsolete machinery + final review — **LOW–MEDIUM**

**Rust edits.** Delete `parse_inline_body`, `canonical_actual` + all `canonical_*` /
`binop_str` / `unop_str` / `probe_str` helpers, `build_seed`, `seq_declares_local`,
`actual_has_accounted_feature`, and whatever remains of `inline.rs` (fold the surviving
finding-017 helper into the parse-time path, or keep a 1-function module). Remove
`Stmt::InlineCall` if no path produces it; remove `Program.3` if no inline bails
(confirm no OTHER consumer sets it). Update the module docs (`inline.rs` header,
`InlineDef` doc) to describe the parse-time mechanism.

**Probe/gate.** Full net green; `cargo build` has no dead-code warnings for the deleted
items; fmt+clippy clean. **Adversarial review** per `post-stage-adversarial-review`
(Opus-4.8 max, then codex/gpt-5.5): specifically probe nested/recursive/cyclic calls,
labelled calls (diskhead), `run`/recv/enabled actuals, empty-inline splice, `} unless`
at a body boundary, ASI at the body boundary, and a body ending in a comment/marker.

**Difficulty: LOW–MEDIUM. Risk: LOW** (deletion, but confirm nothing else referenced
the deleted symbols). **Exit.** Machinery gone; net green; review clean; docs updated.

---

## 4. Cross-cutting design notes & subtleties (verify, don't assume)

- **Forward inline call (call before def).** C REJECTS `init{f()} inline f(){skip}`
  with `syntax error saw ''(' = 40'` (verified live) — `f` is not classified `INAME`
  until its def is parsed. The port's `prescan_inline_names` (`unit.rs:46`) currently
  classifies it early → would over-accept. The parse-time path needs the def in the
  registry at the call site anyway, so **drop the prescan** and classify `INAME` only
  after `inline_def` runs — MORE faithful (removes a deviation) and required for the
  registry lookup. Add a probe for the forward-call reject.
- **`buf`-empty invariant at the splice.** After consuming `)`, the parser must not
  have pulled a post-call token into `buf` (else it parses as body). Recursive-descent
  `arg_list` peeks only `)`; `expect_char(')')` consumes it, leaving `buf` empty. Drain
  or `debug_assert!(buf.is_empty())` at the splice (precedent: `unit.rs:272`).
- **ASI / SEMI at the body boundary.** C sets `last_token = SEMI` (`:1111`) so no semi
  is inserted between the call context and the body's `{`. The port must set
  `self.last = Tok::Semi` before parsing the body (its ASI reads `self.last`/`buf.back`
  in `ensure`, `lib.rs:232`). Also confirm the body's trailing `}` interacts correctly
  with a following `unless`/`;` in the ENCLOSING context after the source pops.
- **`head_line`/`file` (finding 005#2) stamping.** The join lookahead before an inline
  call takes the CALL-SITE line/file; the wrapper block element takes the DEF line/file
  (`inline.rs:174-191`); the labelled `L: f(…)` block takes the DEF line/file for its
  `body_line`/`body_file` (`inline.rs:251-273`, diskhead `progress_N`). Reproduce
  exactly at the parse-time call site (easier there — both lines are in hand).
- **Nested / recursive / cyclic.** Nested calls recurse through the same call-site path
  (a new source pushed on the stack). The cyclic fatal is already in `inline_actual_for`
  for the actual-equals-formal case (`:1865`); the SELF-recursive `inline r(){r()}`
  cyclic (`pickup_inline` `:1107-1110`, `cyclic inline attempt on: r`, verified live)
  must be enforced at push time by checking the def-name stack (MAXINL=32 depth cap →
  `inlines nested too deeply`). The current recursion cap (`inline.rs:297`, depth 200)
  is a placeholder — replace with C's name-on-stack cyclic check + the 32 cap.
- **c_expr / c_code pseudo-inlines.** They share `prep_inline` in C but are NOT
  call-expanded (§1.9); the port handles them via `capture_c_body` / `Tok::CCode…`.
  The new IArgs capture and source stack must be INERT for them (a `c_expr` inside an
  expression must not trigger inline-arg capture). Verify with an embedded-C corpus
  model (`c_expr`/`c_code` present in several corpus/thirdparty models) — corpus must
  stay green.
- **Char-literal actual.** C renders a char-CONST actual as `'%c'` (`:1983`); the port
  renders `%d`. AST-equivalent (both re-lex to the same `CONST`) — note it, don't
  chase, unless a probe shows a text-scan (`formal_used_as_field`) difference.
- **Sim parity.** The simulator consumes the SAME AST. Every expansion change is a sim
  change — the multi-seed sweep (546/546) is a HARD gate on M1/M2/M4 (mangled member
  names, retained-actual carrier). Run it, don't assume.

---

## 5. Risks & mitigations

- **Cardinal risk: regressing the byte-exact core.** M1 is a *provable no-op*; every
  later step is independently gated. After EVERY step run the full net (§0) INCLUDING
  `inline_fuzz.sh` (not in `run-tests.sh` — the only inline coverage). Any fuzz
  divergence is a real finding (root-cause, faithful fix), never a corpus-fit.
- **The parser hot loop (M1).** The `buf`-empty invariant, the `self.last = Semi`
  boundary, and the source-stack pop timing are the sharp edges. Land the lexer source
  stack dead-first; switch behind the net; add the AST-parity mechanism test.
- **W21 false-rejects (M5).** The general undeclared-variable fatal can false-reject
  valid input if declaration tracking is incomplete — the exact reason the project
  scopes ambiguous invalid-input rejects. **Recommend scoping part (b)**; if pursued,
  corpus-guard after every predefined/param/struct case.
- **Nested/cyclic depth.** Port C's name-on-stack cyclic check + `MAXINL=32`; do not
  ship the depth-200 placeholder.
- **IArg text edge cases (M3).** Spaceless concatenation, inner-paren keep, comma
  slotting, mtype→number — pin each with a probe; the compound-in-larger-expr tree is
  the one that proves IArg_cont beats `canonical_actual`.
- **c_expr interference.** Keep the IArgs capture + source stack inert for embedded C;
  guard with an embedded-C corpus model.
- **Oracle drift.** The §6.F guard asserts Spin 6.5.2 in `run-tests.sh` — keep it;
  every reference above assumes the frozen build.

### Kept scoped (with reason)

- **M5 part (b) — the general `undeclared variable` reject (W21's actual reject).**
  Off the critical path of the inline rearchitecture; a broad parser feature with
  false-reject risk; INVALID input with no corpus/fuzzer exposure. Parse-time
  expansion delivers the declaration-order VIEW (part a); the reject is a documented
  follow-up. Reason mirrors `PENDING-WORK.md` "Notes on faithfulness for the
  INVALID-input tier."
- **Char-literal actual rendered `%d` not `'%c'`.** AST-equivalent; note, don't chase.

---

## 6. Recommended execution order

1. **M1** parse-time swap (provable no-op) — foundation; everything depends on it.
2. **M2** W19 body-local scope (bail delete; falls out of M1).
3. **M3** W22 raw IArg actual text (subsumes `canonical_actual`).
4. **M4** W20 call-site actual accounting (bail delete).
5. **M6** delete obsolete machinery + adversarial review + docs.
6. **M5** W21 — part (a) verified along the way; part (b) SCOPED (or a separate,
   heavily corpus-guarded milestone if the user wants the reject).

Rationale: land the risky no-op swap first (widest blast radius, but gated to
byte-identical), then the three self-contained behavior additions that "fall out"
of the new architecture, delete the dead machinery, and leave the one broad/risky
reject (W21b) scoped.

---

## 7. Docs to update (in the M6 / final-sweep commits)

- **`PENDING-WORK.md`** — Tier-2 rows **W19/W20 → CLOSED** (bails removed; probes);
  **W21/W22** → W22 CLOSED, W21 CLOSED-or-SCOPED per M5 outcome (with the concrete
  reason if scoped). Update the "task #20 (parse-time expansion)" reference and the
  green-baseline note (record the un-steered `inline_fuzz` coverage).
- **`HARNESS-FINDINGS.md`** — record the parse-time rearchitecture + each W19/W20/W22
  probe and any adversarial-review findings (same cadence as M1–M7.5).
- **Memory** — supersede `spin-w10w2-inline-relex.md` (its "KEY ARCHITECTURAL INSIGHT:
  post-parse expansion is the root of W19–W22" is now RESOLVED) with a parse-time
  status note; append to `MEMORY.md` index.
- **Module docs** — `crates/spin-parser/src/inline.rs` header, `spin_ast::InlineDef`
  doc, and `crates/spin-lexer/src/lib.rs` inline-source-stack docs: describe the
  parse-time mechanism and drop the "isolated re-parse / deferred" language.

---

## 8. One-line milestone tracker

- [ ] **M1** parse-time in-scope expansion swap (provable byte-for-byte no-op)
- [ ] **M2** W19 body-local scope mangling (`_1_1_t`/`_1_2_t`; bail deleted)
- [ ] **M3** W22 raw IArg actual token-text capture (subsumes `canonical_actual`)
- [ ] **M4** W20 call-site actual feature accounting (1+N; bail deleted)
- [ ] **M6** delete obsolete machinery + adversarial review + docs
- [ ] **M5** W21 declaration-order view (part a done) + undeclared-var reject (part b: PORT or SCOPE)
