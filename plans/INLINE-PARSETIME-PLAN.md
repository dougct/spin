# Plan: Parse-Time (In-Scope) Inline Expansion — close W19/W20/W21/W22

> **Status: PLANNING ONLY (2026-07-22). This is the CANONICAL plan we follow.**
> It consolidates two independent drafts — Opus-4.8 (`INLINE-PARSETIME-PLAN-opus.md`)
> and codex/gpt-5.5 (`INLINE-PARSETIME-PLAN-codex.md`), both preserved for provenance
> — reconciled after verifying every load-bearing claim against the frozen SPIN 6.5.2
> oracle. It rearchitects the port's `inline` expansion from the current **post-parse
> isolated re-parse** to C's real **parse-time, in-scope** mechanism, closing the four
> pre-existing inline gaps. **Nothing here is implemented yet.** `Src/` is the frozen
> oracle — **read-only forever**. Four pillars bind: **Correctness > Simplicity >
> Elegance > NO HACKS**; cite `Src/<file>:<line>`; prove each step with a
> synthetic-oracle probe; DCO sign-off; floor/manifest ratchets in a separate commit.

---

## 0. The decision, and THE inviolable constraint

The port expands inlines as a **post-parse AST pass** (`crates/spin-parser/src/inline.rs`):
the body is raw-captured at its definition (faithful — C's `prep_inline`), but re-lexed/
re-parsed in an **isolated** `Parser` per call (`stmt::parse_inline_body`), seeded with
the whole program's symbol classifications and starting from a fresh block scope. This
is byte-exact on every VALID inline the harness exercises, but the isolation loses
call-site context and produces four gaps:

| ID | Shape | Oracle | Current port | Root cause |
|----|-------|--------|--------------|------------|
| **W19** | body declares a LOCAL (`inline f(){int t;…} f();f()`) | ACCEPTS; per-call `_1_1_t`,`_1_2_t` | **bails** (exit 3, `seq_declares_local`) | isolated re-parse can't reproduce the file-global lex-order `scope_seq` |
| **W20** | actual carries an accounted feature (`enabled`/`get_priority`/`_last`/`_priority`/remote) | ACCEPTS; count = **1 (call-site) + N (body uses)** | **bails** (exit 3, `actual_has_accounted_feature`) | post-parse `facts` walk sees only the expanded body; the call-site `+1` is lost |
| **W21** | body reads a symbol declared AFTER the call | REJECTS `undeclared variable` | **over-accepts** | whole-program seed gives the body a symbol view it should not have |
| **W22** | paren-stripped write actual (`f((y))`→`(y)=1`); **and compound actual in a larger body expr** | REJECTS `(y)`; splices raw text (no auto-parens) | **over-accepts `(y)`; AND ships WRONG BYTES on a valid compound actual** | `canonical_actual` renders from the parsed AST, folding/parenthesizing |

**Decision (user-chosen):** close all four together by porting C's parse-time in-scope
expansion, then DELETE the obsolete machinery (`parse_inline_body`, `canonical_actual`
+ helpers, `build_seed`, the W19/W20 bails). W21's *reject* is scoped — see §7.

### THE inviolable constraint — the regression net (run after EVERY milestone)

The default byte-/verdict-exact core must never regress. Net:

1. **Generator corpus 78/78 × 7 artifacts** (`corpus_gen`), incl. the **5 corpus
   inlines**: `Examples/abp.pml` (`phase`/`recv`, multi-param), `Examples/life.pml`
   (`print_board`, no-arg), `Examples/LTL/diskhead.pml` (`disk_io`/`Serve_client`/
   `Handle`, incl. the **labelled call** `progress_N: Serve_client(N)`),
   `Examples/LTL/salesman1.pml`+`salesman2.pml` (`travel2`) — plus third-party
   futexes inlines (`condvar*`, `atomics.pml`).
2. **Simulator** `corpus_sim` 78/78 + **multi-seed 546/546** (`SIM_SEEDS=1,2,3,4,5,17,99`).
   The sim consumes the SAME expanded AST — every expansion change is a sim change.
3. **The differential inline fuzzer** `tools/oracle/inline_fuzz.sh` (+ `inline_gen.py`)
   — ~1.6k random VALID inline models, **0 MISMATCH** on all 7 artifacts. This is the
   ONLY harness exercising the inline machinery (`genmodel_gen.py` emits no inlines).
   **Not in `run-tests.sh` — run explicitly after every step:**
   `bash tools/oracle/inline_fuzz.sh 40 1 2 3 4 5`.
4. **Stage J** 78/78 (`VERIFY_PAN=1`), **third-party** 0 MISMATCH, **§6.B gen-fuzz**
   0 MISMATCH, **fmt+clippy** — the full
   `VERIFY_PAN=1 THIRDPARTY_GEN=1 SIM_SEEDS=1,2,3,4,5,17,99 GEN_FUZZ_N=25 ./run-tests.sh`.

**Sequencing rule (both drafts agree):** the risky foundation is landed as a chain of
**provable no-ops** — the lexer source-stack lands dead-first, actual-text capture is a
no-op, and the parser switch keeps `canonical_actual` + the bails so it is byte-identical
on the whole net. Only then are behaviors added, each independently gated.

## 0.5 Findings verified THIS session (oracle-confirmed; they shape the plan)

- **W22 is also a LATENT CORRECTNESS BUG on VALID input.** `inline g(p){x=p*2} …
  g(a+b)` → oracle `x = (a+(b*2))` (raw splice `a+b*2`); current port `x = ((a+b)*2)`
  (`canonical_actual` parenthesizes). **Different computations, both accepted.** The
  corpus/fuzzer never emits a compound actual inside a larger body expression, so it is
  latent — but the port ships wrong bytes here today. The IArg raw-text capture (M5)
  fixes it. → M5 gets a VALID-input precedence probe, not just the `(y)` reject.
- **The port lacks a general `undeclared variable` fatal.** `init{assert(zz==0)}` (no
  inline, `zz` never declared) → oracle rejects `undeclared variable: zz`; port ACCEPTS
  (exit 0). So W21's *reject* needs the general fatal (`spin.y:561`), a broad all-models
  parser feature with false-reject risk — NOT an inline-specific fix. → W21 reject is
  **SCOPED** (§7); the parse-time rearchitecture delivers only the declaration-order
  VIEW (§4 M8a).
- Re-confirmed live: W19 `_1_1_t`/`_1_2_t`; W20 additive `REM_REFS` 1/2/3 (unused/once/
  twice), unused `enabled`→`HAS_ENABLED 1`+`NOREDUCE 1`; W21 rejects `undeclared
  variable: gv saw 'operator: =='`; W22 rejects `syntax error saw 'operator: ='`;
  forward inline call (call before def) → oracle rejects (`INAME` unclassified until def).

---

## 1. C mechanism — the parse-time in-scope flow (cited, self-contained)

All line numbers `Src/`. An implementer needs no further C reading.

**1.1 Input routing.** `Getchar()` (`spinlex.c:99-117`) is the single char source; when
`Inlining >= 0` it routes to `getinline()` (`:312-341`), which reads `ReDiRect` first
(the spliced actual text, `:316-321`), else `Inliner[Inlining]` (the raw body, `:324`);
on the body's `'\0'` it RESTORES `lineno`/`Fname` from the calling point (`cln`/`cfn`),
`Inlining--`, and returns `Getchar()` (`:327-339`). Inline bodies form a stack of char
cursors; `ReDiRect` is a transient one-actual overlay.

**1.2 Definition capture (`prep_inline`, `spinlex.c:1182-1317`) — already ported.**
Skips to `{`, records `dln`/`Fname`, copies the brace-balanced body verbatim (kept `}`),
strips column-0 `#` markers (`do_directive`), string/char-aware, tracks `firstchar`
(empty-body warning). Port parity: `spin_lexer::capture_inline_def_body`
(`crates/spin-lexer/src/lib.rs:564-685`) → `InlineDef::raw_body` (inner text only). **Stays.**

**1.3 Actual token-text capture (`IArg_cont`, `spinlex.c:1965-2017`).** `IArgs++` at the
INAME before args, `IArgs--` after (`spin.y:738-742` bare, `:745-749` for `varref=INAME`).
While set, `yylex` accumulates each actual's raw token text: outer call `(`/`)` dropped,
**inner parens KEPT** (`:1970-1981`), `,` at nesting 0 splits args (`:1968-1969`), char
CONST → `'%c'` (`:1983`), numeric/mtype CONST → `%d` (`:1987-1988`), operators → fixed
spelling (`:1993-2016`), NAME → `yytext`; **concatenated with NO separators** (so
`run Q()`→`runQ()`). Verified: `f((y))`→`(y)`; `f(a+b)`→`a+b` (no auto-parens).

**1.4 Call setup (`pickup_inline`, `spinlex.c:1076-1112`).** At the call reduce:
`find_inline`; `Inlining++` (cap `MAXINL=32`); save `cln`/`cfn` (call point); arity check
(`wrong nr of params`); copy `IArg_cont[j]`→`anms[j]`; switch `lineno=dln`/`Fname=dfn`;
`Inliner[Inlining]`=body; **cyclic** check (same `IType` on stack → `cyclic inline
attempt`); `last_token=SEMI` (no spurious semi at the boundary). The mid-rule action fires
via a **default reduction** (no lookahead read), so the next `Getchar()` is the first body
char; the trailing `Stmnt` (`spin.y:743`) parses the body as a `{…}` `NON_ATOMIC` block.

**1.5 Formal→actual splice (`check_name`, `spinlex.c:1851-1891`).** Lexing a body name
`s` with `Inlining>=0 && !ReDiRect`: match a formal (`:1854-1856`), then cyclic-fatal
(`:1865`) / struct-field-fatal (`:1878`) / set `ReDiRect=anms[i]` and `return 0` (`:1889`)
— splice the actual text. The `!ReDiRect` guard = the actual is not itself re-substituted.
`_last`/`_priority` counted here every time lexed (`:1845-1849`).

**1.6 Block-scope counting → W19 (`spinlex.c:1708-1717`).** Every tokenized `{` does
`scope_seq[scope_level++]++`, `}` does `scope_level--`; `set_cur_scope` (`:1319-1331`)
renders `_<seq0>_…_<seqL-1>_`; `disambiguate` (`sym.c:60-81`) renames a block-local to
`<CurScope><name>`. `scope_seq[i]` is **never reset** (monotonic per level, file-global).
So `f();f()` → body locals `_1_1_t`, `_1_2_t`.

**1.7 Declaration-order visibility → W21.** The body lexes against the symbol table **as
built so far** (`check_name` ends in `lookup(s)`, `:1893-1900`); a variable ref with no
`type` fatals `undeclared variable` at `cmpnd` (`spin.y:551-563`) unless suppressed
(`NamesNotAdded`/`Embedded`). So a body reading a symbol declared AFTER the call rejects.
**Note:** the *reject* requires this general fatal, which the port LACKS (§0.5) → scoped.

**1.8 Feature accounting at arg-parse time → W20.** `has_enabled++` (`spin.y:841`),
`has_priority++` (`get_priority` `:842`; `_priority` `spinlex.c:1848`), `has_last++`
(`_last` `spinlex.c:1846`), remote `rem_lab`/`rem_var` (`main.c:1423`/`:1447`, driving
`REM_REFS`; `rem_var` also forces `dataflow=merger=0`, `:1449-1450`) fire as a side effect
of **parsing the actual arguments**, regardless of body use — then AGAIN per body re-lex.
Net (oracle-confirmed): count = **1 (call-site) + N (body uses)**.

**1.9 c_code/c_expr pseudo-inlines (NOT this target).** Share `prep_inline`
(`spin.y:312-349`) but are never call-expanded (embedded-C `CODE_FRAG`); the port handles
them via `capture_c_body`/`Tok::CCode…`. **Out of scope** (§7).

---

## 2. Current port state (verified in code)

- **Pull-based parser** (`crates/spin-parser/src/lib.rs`): `Parser { lx, buf:
  VecDeque<Token>, syms, scope_seq/scope_level/scope_frames, … }`; tokens pulled on demand
  in `ensure`/`bump`; block scope tracked in `bump` (`:331-357`) on `{`/`}`;
  `declare_scoped`(`:182`)/`resolve_scoped`(`:196`) = `disambiguate`; `syms` live.
- **Lexer redirect scaffolding** (`crates/spin-lexer/src/lib.rs`): `set_inline_subst`
  (`:150-158`), `inline_actual_for` (`:160-190`, cyclic + struct-field fatals),
  `push_back_str`, `redirect_until` window (`:359-377`) — driven ONLY by the isolated
  `parse_inline_body` today.
- **Post-parse expander** (`crates/spin-parser/src/inline.rs`): `expand_inlines`
  (`unit.rs:53`/`:94`) replaces each `Stmt::InlineCall{name,args}` with a re-parsed
  `Stmt::Block`, discarding the call-site `args`; `canonical_actual` (`:353-510`) renders
  actuals from the AST (folds parens — the §0.5 bug).
- **Facts post-parse** (`crates/spin-pangen/src/facts.rs`): `scan_body` (`:696`) walks the
  EXPANDED body; `count_remote_refs` (`:348-399`) recomputes `REM_REFS` after LTL lowering
  and **overrides** `facts.has_remote` (`lib.rs:135-138`) — neither sees a discarded actual.

---

## 3. Target design

**3.1 Fire a lexer redirect at the inline-call reduce.** In `stmt()`
(`stmt.rs:325-345`, an `INAME` then `(`): parse the actuals as an expr list (arity + W20
retention) WHILE capturing each actual's IArg token text; consume `)`; arity-check; then
`pickup_inline`-equivalent on the LIVE lexer — install the formal→actual-text subst and
**push the body `{`+raw_body+`}` as the current input source** (switch line/file to
`dln`/`dfn`); set `self.last = Tok::Semi` and require `buf` empty; parse ONE block by
pulling tokens (now from the body); on the closing `}` the source is exhausted and pops,
restoring line/file. Build the expanded `Stmt::Block` with 005#2 stamping and the retained
actuals. `nn_line`/ASI/`syms`/scope are the LIVE values — which is what makes W19/W21(view)
fall out.

**3.2 Lexer inline-source stack (the key lexer change).** Mirror C's
`Inliner`/`Inline_stub`/`Inlining` stack so nested calls work:
```rust
struct InlineFrame { name: String, chars: Vec<char>, pos: usize,
    subst: Vec<(String,String)>, redirect_until: usize,
    save_line: u32, save_file: Option<String>, dln: u32, dfn: Option<String> }
```
`Vec<InlineFrame>` on `Lexer`; `push_inline_source` saves+switches line/file and pushes;
`getchar` reads the top frame (its ReDiRect-equiv first — but the port splices at token
granularity, §3.3), popping on exhaustion + restoring line/file (C `getinline`). Per-frame
`subst`/`redirect_until` replace today's single fields. Reuse `inline_actual_for` +
`redirect_until` window UNCHANGED (they already implement `check_name:1851-1891`). Keep
`push_back_str` (select/timeout rewrites) working through the same abstraction.

**3.3 Actual token-text capture (IArg_cont) → W22.** From the TOKEN stream, not the source
substring (spaces would break the `runQ()` rule). Parser field `iarg: Option<Vec<String>>`;
toggle on right after the call's `(`, off right before `)` (outer parens excluded);
append each consumed token's canonical spelling in `bump` when active, tracking paren
nesting (`,` at 0 → new slot; inner `(`/`)` appended). Token→text = `spinlex.c:1983-2016`:
`Const(v)`→decimal (mtype actual is a `Const` → by number); **char literal → `'%c'`**
(match C exactly — cheap, removes the text-scan caveat); operators → fixed spelling;
`Name(w)`→`w`; spaceless concat. **Subsumes `canonical_actual`**: preserves `(y)` (W22
reject) and never auto-parenthesizes (fixes the §0.5 latent bug — `g(a+b)` into `x=p*2`
splices `a+b*2`=`a+(b*2)`, not `(a+b)*2`). Subst map = `formal[i]→iarg[i]`.

**3.4 AST retention for W20.** Retain the parsed call-site `Vec<Expr>` on the expanded
node so `facts` adds C's `+1`. Preferred: a `Program` side table (mirrors the `.1/.2/.3`
analysis-only pattern, `spin-ast/src/unit.rs:13-46`) — one entry per call
`{name, args, line, file}`. Serves (a) `Program.1` hidden-global actual reads (must record
vars read in actuals even when the body ignores them — finding-017), and (b) `ModelFacts`
one-shot accounting. **Accounting only — never synthesize body behavior.** The expanded
body still scans normally (used actuals add per-use counts). Equality ignores the side
table (analysis-only), like `.1/.2/.3`.

**3.5 Line/file stamping (005#2) — preserve exactly.** Wrapper/body state line/file from
the DEF (`InlineDef.start_line`/`start_file`); head line/file for a preceding if/do join
from the CALL SITE; labelled `L: f(…)` body line/file from the DEF (diskhead `progress_N`,
`inline.rs:251-273`). Easier at the parse-time call site (both lines in hand). Prove with
the 5 corpus inlines + a labelled-call probe.

**3.6 What is deleted (once proven).** `parse_inline_body`; `canonical_actual` + all
`canonical_*`/`binop_str`/`unop_str`/`probe_str`; `build_seed`; `seq_declares_local`;
`actual_has_accounted_feature`; the `expand_inlines` calls; `Program.3` bail plumbing +
the generator early-return (`spin-pangen/src/lib.rs:109-116`); `Stmt::InlineCall` + its
walker arms (no dead arms left); most/all of `inline.rs`. Move the finding-017
actual-var collection onto the parse-time path.

---

## 4. Milestones (ordered; corpus green throughout)

Consolidated from both drafts: codex's fine-grained de-risked foundation (separate the
lexer stack / capture / switch, each a no-op) + Opus's "the switch is a provable
byte-for-byte no-op" discipline + Opus's W21 scope split + the §0.5 findings. Run the
**full net (§0)** after EVERY milestone.

### M0 — Baseline + probe harness — **SMALL**
Freeze the observable baseline and write the failing tests FIRST (TDD). Add
`stagek_oracle.rs` probes for W19/W20/W22 (assert the current bail/behavior now, with the
oracle-accepted target documented) + a `pan.h`-define/state-local grep helper. Add the
**§0.5 compound-actual precedence** probe (currently the port emits `(a+b)*2` vs oracle
`a+(b*2)` — a failing valid-input test that M5 fixes). Gate: full net.

### M1 — Lexer inline-source stack, landed DEAD-FIRST — **MEDIUM-HIGH**
Implement the `InlineFrame` stack (§3.2) on the main lexer; adapt `set_inline_subst`/
`inline_actual_for`/`redirect_until` to per-frame; keep the isolated `parse_inline_body`
driving it via a compatibility wrapper (so the existing ~1.6k inline_fuzz models stress
the new primitive BEFORE parser integration). Tests: nested-frame EOF restoration, the
`!ReDiRect` window, cyclic/struct-field guards still match C. **Mechanical no-op** for all
generated artifacts. Risk: line/file + pushback around the stack — mitigated by the
compat path exercising it first.

### M2 — Actual token-text capture, no-op — **MEDIUM**
Port `IArg_cont` capture (§3.3) but DON'T use it for substitution yet (expansion still
uses `canonical_actual`). Parser unit tests: `f((y))`→`(y)`; `f(1+2,(x),'a')`→C-normalized;
comma splits only at nesting 0; mtype→`%d`, char→`'%c'`. Risk: capture mode must see
exactly the `IArgs` tokens — no lookahead past `)` while active. Output unchanged.

### M3 — Parser switch to parse-time in-scope expansion (provable NO-OP) — **HIGH / the crux**
Move expansion into the call reduce (§3.1): inline-def registry in the parser; push
`{`+raw_body+`}`; parse the block; `self.last=Semi` + `buf`-empty drain; 005#2 stamping
(§3.5). **KEEP `canonical_actual` for the subst text AND keep `seq_declares_local`/
`actual_has_accounted_feature` as pre-switch guards** (still bail exit 3) so behavior is
byte-identical. Remove the `expand_inlines` call only after the net is green (here or M7).
Add an AST-parity mechanism test (parse-time path vs the still-live isolated path produce
the identical AST on the 5 corpus inlines + a dozen fuzz seeds; non-vacuous: the new path
is actually taken). **This milestone IS the net** — bit-for-bit no-op on corpus 78/78×7,
sim 546/546, inline_fuzz 0 MISMATCH, Stage J, third-party, gen-fuzz. Sharp edges: the
`buf`-empty invariant, ASI at the boundary, source-pop timing. Any fuzz divergence is a
REAL finding (root-cause, never corpus-fit).

### M4 — W19: body-local scope mangling — **MEDIUM** (impossible before M3)
Delete the `seq_declares_local` bail. Nothing else — the live `bump` scope counting +
`declare_scoped` mangle a body local (`_1_1_t`/`_1_2_t`). Probe
`inline_body_local_scope_matches_oracle`: base W19, 3 calls (`_1_3_t`), body-local
referenced in body (resolves to mangled), two different bodies each with a local
(independent columns), a local in a nested `{}` in the body (`_1_1_1_t`). Byte-exact on
all 7 + **sim** (mangled names are state-vector members — run multi-seed). Un-steer
`inline_gen.py` to emit body-locals as VALID; inline_fuzz 0 MISMATCH. Watch: shadowing;
array/struct-typed body local. Off-by-one in the scope counter is the classic bug.

### M5 — W22: raw actual text drives substitution (+ fixes the §0.5 latent bug) — **MEDIUM**
Feed the M2 captured text into the subst map instead of `canonical_actual` (now dead).
Probes: (a) **valid-input precedence** — `g(p){x=p*2} … g(a+b)` must now emit
`x=(a+(b*2))` (the §0.5 fix, byte-exact vs oracle); (b) `f((y))` reject (`syntax error
saw 'operator: ='`, no artifacts); (c) mtype/const/char/index/field/spaceless-run actuals;
(d) valid `f(y)` still byte-exact. Un-steer `inline_gen.py` to emit compound actuals in
larger body exprs + redundant-paren/non-lvalue actuals; inline_fuzz 0 MISMATCH. Watch:
paren-nesting/comma slotting at exact token boundaries (accumulate at `bump` consume-time,
not `peek`); a nested inline call passed AS an actual.

### M6 — W20: call-site actual feature accounting — **HIGH** (riskiest behavior)
Retain call-site `Vec<Expr>` (§3.4); `facts::scan_body` + `count_remote_refs` scan them
ONCE per call (additive 1+N); move finding-017 actual-var collection onto the parse-time
path; delete the `actual_has_accounted_feature` bail. **Reconcile the remote override:**
`count_remote_refs` overwrites `facts.has_remote` after `analyze` (`lib.rs:135-138`) —
make the call-site count additive (explicit field/helper), not overwritten. Probes
`inline_actual_accounting_matches_oracle`: `enabled` unused/once → `HAS_ENABLED`+`NOREDUCE`;
remote unused/once/twice → `REM_REFS 1/2/3`; `_last`/`_priority`/`get_priority`; a
`RemoteVar` actual → `has_remvar` forces merger/dataflow off (diff pan.h + merge codegen).
**Stage J** on the remote/enabled models (POR soundness — this is why it's cardinal: wrong
`NOREDUCE` changes the verifier). Sim must treat the carrier as a plain block (no
double-execution). Un-steer the fuzzer's feature-actuals; inline_fuzz 0 MISMATCH.

### M7 — Delete obsolete machinery + adversarial review — **LOW-MEDIUM**
Delete everything in §3.6; remove the `expand_inlines` call; confirm no dead match arms /
no other `Program.3` consumer. `cargo build` no dead-code warnings; fmt+clippy. Update
`inline_fuzz.sh` rc-3 comment (only oracle rejects skip now). **Adversarial review** per
[[post-stage-adversarial-review]] (Opus-4.8 max → codex/gpt-5.5): grep for `InlineCall`,
`expand_inlines`, `canonical_actual`, `seq_declares_local`, `actual_has_accounted_feature`,
`Program.3`; probe nested/recursive/cyclic, labelled calls, `run`/recv/enabled actuals,
empty-inline splice, `} unless` at a boundary, ASI at the boundary. Max gate:
`… GEN_FUZZ_N=25 ./run-tests.sh` + `inline_fuzz.sh 80 1..10`.

### M8 — W21: declaration-order VIEW (done) + undeclared-var reject (SCOPED) — see §7
**Part (a) — VIEW, free from M3:** dropping `build_seed` + parsing against live `syms`
gives the body the ordered view of mtype/typedef/proctype/inline names. Verify a
forward-declared *proctype/mtype* referenced in a body classifies per order; verify the
valid inverse (`int gv;` BEFORE the call) is byte-exact. **Part (b) — the undeclared-var
REJECT: SCOPED** (§7; requires the general `spin.y:561` fatal the port lacks — broad
false-reject risk, invalid-input, zero exposure). Document in PENDING-WORK with the C ref.

---

## 5. Cross-cutting subtleties (verify, don't assume)

- **Forward inline call / prescan.** C rejects a call-before-def (`INAME` unclassified
  until the def parses — verified). The port's `prescan_inline_names` (`unit.rs:46`) may
  over-accept. Opus says DROP it (more faithful + needed for the registry); codex says
  PRESERVE the *minimum* inline-name predeclaration ("exists for real included models").
  **Reconciliation: VERIFY why the prescan exists** (git blame / included-model coverage)
  BEFORE dropping — corpus-guard 78/78. If safe, drop it (add a forward-call reject probe);
  if a multi-file/include model needs it, preserve only inline-name predeclaration, never
  leaking variables/proctypes.
- **Inline `return` / `varref = INAME(...)`.** C supports it (`spin.y:745-748`,
  `tmp->rval`, `return_statement`→`rv_`/lhs assignment, `spinlex.c:298-310`). **VERIFY
  whether the port supports inline returns today**; if not, keep this form scoped as a
  separate probe and do NOT regress ordinary calls while touching the path (codex's catch).
- **char-literal actual → decimal `%d` (DECISION, taken at M2).** C renders a char CONST
  as `'%c'` (spinlex.c:1983), but the port's `Tok::Const(i64)` does not preserve char-ness
  (`'a'` and `97` both lex to `Const(97)`), and the existing byte-exact `canonical_actual`
  already renders char actuals decimal. `%d` is AST-equivalent (both re-lex to the same
  CONST) and preserves the no-op property; the only divergence is the raw-text scan in the
  cyclic/struct-field fatals, which for a char actual has no realistic trigger. Documented
  residual; not chased.
- **`buf`-empty + ASI at the splice.** After `)`, no post-call token in `buf` (else it
  parses as body); drain/`debug_assert!` (precedent `unit.rs:272`). Set `self.last=Semi`
  (C `last_token=SEMI`) before the body; confirm the body's `}` interacts correctly with a
  following `unless`/`;` in the ENCLOSING context after the pop.
- **Nested / recursive / cyclic.** Nested → new frame (LIFO). Port C's name-on-stack
  cyclic check (`pickup_inline:1107-1110`, `cyclic inline attempt on: r` — verified) +
  `MAXINL=32` (`inlines nested too deeply`); **replace the depth-200 placeholder**
  (`inline.rs:297`).
- **Sim parity.** Every expansion change is a sim change — multi-seed 546/546 is a HARD
  gate on M3/M4/M6 (mangled member names, retained-actual carrier). Run it.
- **Embedded-C inert.** The IArgs capture + source stack must be INERT for `c_expr`/
  `c_code`/`c_decl` (§1.9); guard with an embedded-C corpus model (present in several
  corpus/thirdparty models) — corpus stays green.

---

## 6. Risks & mitigations

- **Cardinal: regressing the byte-exact core.** M1/M2/M3 are provable no-ops; every later
  step independently gated. Run the full net INCLUDING `inline_fuzz.sh` after EVERY step.
  Any fuzz divergence = real finding (root-cause, faithful fix), never corpus-fit.
- **Parser hot loop (M3).** `buf`-empty invariant, `self.last=Semi` boundary, source-pop
  timing. Land the lexer stack dead-first (M1); switch behind the net (M3); AST-parity test.
- **W20 POR unsoundness (M6).** Wrong `NOREDUCE`/`REM_REFS` changes the verifier while
  still compiling. Remote refs counted in two places — make additive, not overwritten;
  Stage J verdict-equivalence on remote/enabled models.
- **W21 false-rejects (M8b) → SCOPED.** The general undeclared-var fatal can false-reject
  valid input if declaration tracking is incomplete (predefineds `_`/`_pid`/`_nr_pr`/`np_`,
  proctype params, struct fields, `hidden`, for-in temps, mtype consts,
  `NamesNotAdded`/`Embedded`). Exactly the class the project scopes with a reason.
- **Nested/cyclic depth.** Port C's name-on-stack check + `MAXINL=32`; don't ship depth-200.
- **Constant capture (M5).** mtype/char/number must render by C's CONST rule (`%d`/`'%c'`),
  not source spelling — else mtype substitution silently diverges. Unit-test it.
- **Oracle drift.** §6.F guard asserts Spin 6.5.2 in `run-tests.sh` — keep it.

---

## 7. Scope decisions (documented, with reasons)

- **W21's undeclared-variable REJECT — SCOPED (not part of this rearchitecture). [USER-CONFIRMED 2026-07-22.]**
  Verified: the port lacks a general `undeclared variable` fatal (accepts a bare undeclared
  varref the oracle rejects). Rejecting `gv` = porting `spin.y:561` faithfully across ALL
  models — a broad parser feature with real false-reject risk, that merely also fixes W21.
  W21 is INVALID input with zero corpus/fuzzer exposure (valid models declare before use).
  Parse-time expansion delivers the declaration-order VIEW (M8a); the reject is a documented
  follow-up (its own heavily corpus-guarded milestone if the user later wants it). Mirrors
  PENDING-WORK "Notes on faithfulness for the INVALID-input tier."
- **Embedded-C pseudo-inlines (`c_code`/`c_decl`/`c_expr`)** — keep on the existing capture
  path; the new machinery stays inert. Not Promela inline calls.
- **Inline `return` / `varref=INAME(...)`** — verify support; scope as a separate probe if
  unsupported today (don't regress ordinary calls).
- **Exact diagnostic suffix text for W21/W22 rejects** — behavior/no-artifact outcome first;
  exact `saw '…'` suffix is Tier-4-class (W15 family) if it diverges.

---

## 8. Docs to update (M7 / final-sweep)

- **`PENDING-WORK.md`** — Tier-2 **W19/W20/W22 → CLOSED** (bails removed; probes; note the
  §0.5 latent-bug fix under W22); **W21 → part(a) CLOSED / reject SCOPED** with the C ref +
  false-reject reason. Update the "task #20 (parse-time expansion)" reference + green-baseline
  (record un-steered `inline_fuzz` coverage). Move W21's residual reject to a scoped row.
- **`HARNESS-FINDINGS.md`** — regression-history entry for the parse-time rearchitecture +
  each W19/W20/W22 probe + the §0.5 latent-bug + adversarial-review findings.
- **Memory** — supersede `spin-w10w2-inline-relex.md` ("post-parse expansion is the root of
  W19-W22" → RESOLVED); note the deleted machinery + the §0.5 fix; refresh `MEMORY.md`.
- **Module docs** — `inline.rs` header, `spin_ast::InlineDef`, `spin-lexer` inline-source
  stack, `spin-parser::stmt/unit`: describe the parse-time mechanism; drop "isolated
  re-parse / post-parse / deferred" language. Update `inline_fuzz.sh` rc-3 comment.

---

## 9. One-line milestone tracker

- [x] **M0** baseline + probe harness — 4 ignored target tests (W19/W20/W22×2), suite 77 pass/4 ignored, all 4 confirmed failing with expected modes (2026-07-22)
- [x] **M1** lexer inline-source stack (saved-source stack — C's getinline/pickup_inline; refined from the §3.2 sketch to a saved flat-buffer stack, lower blast radius). Isolated `parse_inline_body` routed through it. NO-OP verified: gen 78/78, sim 78/78, inline_fuzz 141/141 0 MISMATCH, lexer/parser/stagek green, fmt+clippy clean (2026-07-22)
- [x] **M2** actual token-text capture (IArg_cont) — `IargCapture` + `tok_iarg_text` + `begin/end_iarg` + `bump` hook (unused; wired at M5). Char/mtype CONST render DECIMAL (C's %d; char is AST-equivalent to '%c' and matches the port's existing `canonical_actual` — see §5). Unit test `iarg_capture_matches_c_iarg_cont`; corpus_gen 78/78 unchanged (2026-07-22)
- [x] **M3** parser switch to parse-time in-scope expansion — `inline_call` now redirects the live lexer into `{raw_body}` (push_inline_source) + parses the body block IN the live parser (scope/syms/registry live); post-parse `expand_inlines` no longer called (kept dead via `#![allow(dead_code)]`, removed at M7). Kept `canonical_actual` + W19/W20 bails (no-op). New: parser inline registry, incremental `MtypeTable`, 005#2 stamping via `inline_wrapper_loc` (step + labelled-call), cyclic/MAXINL checks, `lex_err` surfaced after body parse. Found+fixed 2 (W2 probe message = block-parse "expected '}'"; masked cyclic/struct-field fatal via lex_err). **FULL GATE ALL PASSED**: gen 78/78×7, sim 78/78 + multi-seed 546/546, Stage J 78/78, third-party 0 MISMATCH, gen-fuzz 0 MISMATCH, inline_fuzz 141/141, LTL 2498/2499 (2026-07-22)
- [x] **M4** W19 body-local scope mangling — deleted the `seq_declares_local` bail; the body now parses IN the live parser, so `bump`'s file-global `scope_seq` counter (spinlex.c:1708, never reset — confirmed spin.y:357 only resets `scope_level`) + `declare_scoped` reproduce C's per-call mangling (`_1_1_t`/`_1_2_t`) exactly. Un-ignored `w19_body_local_scope_matches_oracle` (4 probes byte-exact: two/three-calls, two-bodies shared column, nested-block-local); dropped the W19 cases from `inline_unsupported_shapes_bail` (only the M6 feature-actual bail remains). New sim probe `inline_body_local_is_per_call_scoped` (independent per-call locals, `3+4=7`). Un-steered `inline_gen.py` body-locals (now MATCH, not skip) + updated the `inline_fuzz.sh` rc-3 comment. **FULL NET ALL PASSED**: gen 78/78×7, sim 78/78 + multi-seed 546/546, Stage J 78/78, third-party 37 MATCH, gen-fuzz 64/64 0 MISMATCH, synthetic 9/9, LTL 2498/2500, inline_fuzz 170/170 0 MISMATCH (body-locals now matched), fmt+clippy clean (2026-07-22)
- [x] **M5** W22 raw actual text — `inline_call` now feeds the M2 IArg token-text capture into the subst map (`def.params.zip(iarg_text)`) instead of `canonical_actual`. Fixes the §0.5 latent precedence bug (`g(a+b)` into `x=p*2` now splices `x=a+b*2`=`(a+(b*2))`, not `(a+b)*2`) and rejects `f((y))` (inner parens kept → `(y)=1` fails at body parse; probe message = block-parse `expected '}'`, same signature as the W2 probes). **Adversarial fuzz finding (root-caused, not steered):** an mtype actual mis-spliced as its NAME (`mB`) instead of decimal value (65 MISMATCH) — C renders every CONST incl. an mtype constant as `%d` (spinlex.c:1987), but the port's lexer emits a bare `Name` for an mtype (parser-classified). FIX: the `bump` capture resolves a `Name` via the incremental mtype table before the mutable borrow. Verified `true`/`false`/`skip` already lex to `Const` (no divergence); char actual `'a'` renders `97` in both (splice difference invisible post-re-lex — inert residual confirmed live). Un-ignored `w22_paren_write_rejects` + `w22_compound_actual_precedence_matches_oracle`; new probe `m5_mtype_and_paren_actual_matches_oracle`. Un-steered `inline_gen.py` (bare/paren/mtype compound actuals + `gv=p*2+1` larger-expr body). inline_fuzz 438/438 + 737/737 0 MISMATCH. **FULL NET ALL PASSED**: gen 78/78×7, sim 78/78 + multi-seed 546/546, Stage J 78/78, third-party 37 MATCH, gen-fuzz 64/64 0 MISMATCH, synthetic 9/9, LTL 2497/2500, fmt+clippy clean (2026-07-22)
- [x] **M6** W20 call-site actual feature accounting — the parser retains each inline call's actuals tagged with the enclosing caller context (`Program.4 = Vec<(ctx, Vec<Expr>)>`, PRESERVED through lowering), and `facts` adds C's once-per-call parse-time accounting (additive 1+N with the expanded body's per-use count): `scan_inline_actuals` (has_enabled/has_priority/has_last/has_remvar) + `count_remote_refs` (REM_REFS) + `scan_body` `_last` counting (a pre-existing body gap, now closed). The `actual_has_accounted_feature` bail is deleted. **Remote-actual per-caller effects ported** (C `rem_lab`/`rem_var` at parse time even for an unused formal): `collect_check2` marks the referenced label globally (CHECK2/`glob`) from `Program.4`, and `body_refs_remote`/`proc_makes_remote_label_ref` fire the caller's VAR_RANGES block / `c_splurge` header — with the LABEL-vs-VAR asymmetry (a `:var` actual interns a type-0 pfld name → empty VAR_RANGES only; an `@label` actual → both). **Adversarial fuzz finding (root-caused):** the un-steered `enabled()` actuals exposed a PRE-EXISTING generator gap — the `enabled()`/`pc_value()`-outside-never-claim gen.txt warning (main.c:1409) was only in the sim; MOVED `parse_time_warnings`/`ParseWarnScan` to `spin-ast` (shared by sim+generator) + extended it to scan `Program.4` actuals (an unused `enabled()` actual still warns). Old `inline_unsupported_shapes_bail` → byte-exact `inline_feature_actual_matches_oracle` (assert_gen_txt). New probes `w20_actual_accounting` (4) + `m6_feature_actual_corners` (6: get_priority/_priority/_last/enabled-used/two-enabled/remote-var). Un-steered `inline_gen.py` feature actuals + `inline_fuzz.sh` rc-3 comment. inline_fuzz 570/570 0 MISMATCH (incl. gen.txt). **FULL NET ALL PASSED**: gen 78/78×7, sim 78/78 + multi-seed 546/546 (shared `parse_time_warnings` move is a sim no-op), Stage J 78/78 (POR-equivalent), third-party 37 MATCH, gen-fuzz 64/64 0 MISMATCH, synthetic 9/9, LTL 2498/2500, fmt+clippy clean (2026-07-23)
- [x] **M7** delete obsolete machinery — `inline.rs` reduced from 510 lines to ~30 (only `collect_actual_vars` survives; deleted `expand_inlines`/`expand_seq`/`expand_stmt`/`expand_inline_call`/`parse_inline_body`/`build_seed`/`canonical_actual`+all `canonical_*`/`binop_str`/`unop_str`/`probe_str`/`Ctx`/`seq_declares_local`/`actual_has_accounted_feature`). Removed the `Program.3` detectable-bail field (no live setter post-M4/M6) — reindexed the call-site actuals `.4`→`.3`, dropped the parser `inline_bail` field + plumbing + the `generate()` early-return (kept the `Error::Unsupported` variant for future use). Removed the now-dead `Stmt::InlineCall` AST variant + its 8 walker arms (parse-time expansion never constructs it). fmt+clippy clean; inline_fuzz 184/184 0 MISMATCH. **FULL NET ALL PASSED** (deletion is a verified no-op): gen 78/78×7, sim 78/78 + multi-seed 546/546, Stage J 78/78, third-party 37 MATCH, gen-fuzz 64/64 0 MISMATCH, synthetic 9/9, LTL 2498/2500. (Adversarial review MOVED to after M8 per user — two independent reviews, Opus-4.8 max + codex/gpt-5.5, focus correctness/simplicity/elegance/no-hacks.)
- [x] **M8** W21 declaration-order VIEW (part a, CLOSED) — the parse-time in-scope parse against the LIVE symbol table reproduces C's call-site re-lex view: a global/mtype declared AFTER the inline DEF but BEFORE the call is visible in the body (byte-exact). Probe `w21_declaration_order_view_matches_oracle` (3 cases: global-between-def-and-call, mtype-between, global-before-all). **Part (b) — undeclared-var REJECT: SCOPED** (§7, user-confirmed): verified the port over-accepts a body symbol declared AFTER the call (oracle rejects `undeclared variable: gv saw 'operator: ='`); the reject needs the general `spin.y:561` fatal (broad all-models feature, false-reject risk, INVALID input, zero corpus/fuzzer exposure) — documented in PENDING-WORK as a separate follow-up.

### Adversarial review (post-M8, per user) — outcome
- **Opus-4.8 max — DONE, all findings fixed (commit `465477a`, full net ALL PASSED).** Verdict: M4-M8 correct + byte-exact, NO BLOCKER. Fixed pre-existing adjacent gaps it surfaced: `pc_value()` never counted (missing HAS_PCVALUE+NOREDUCE — POR-unsound; now `scan_body`+`scan_inline_actuals`, spin.y:864); `np_` never counted (wrong HAS_NP 1-vs-2; now `scan_body`, spin.y:861); `np_`-outside-a-claim over-accepted → now a shared `flow.fatal` reject (`spin_ast::first_nonprogress_outside_claim`, main.c:1413) in both `spin -a` and `spin -n`. Plus NITs: `Program.4`→`.3` comment misnomer, stale deleted-fn comment refs, `dump.rs` exits (not panics) on a parse error. New probes `pcvalue_and_np_accounting`/`np_outside_claim_rejects` + sim `np_outside_never_claim_fatal`. Finding #4 (rare gen.txt warning-ordering, MINOR, net-positive) documented as a residual.
- **codex/gpt-5.5 — NOT RUN.** The codex ai-gateway stalled (0% CPU, no output) on 3 attempts (~2h wall-clock); user said to drop it for now. RETRY when the gateway is stable (brief preserved at `plans/REVIEW-BRIEF-M4-M8.md`).
