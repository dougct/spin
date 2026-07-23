# Tier 4 — diagnostic-only gaps (W14/W15/W16/W17/W18/W23)

> **What Tier 4 is.** Every item here has **byte-exact pan.\*** already; the port
> only misses a `gen.txt`/stderr diagnostic LINE (or its exact text). Zero
> valid-input exposure — no corpus/fuzzer model hits any of these. Discipline
> unchanged (four pillars, cite `Src/file:line`, synthetic-oracle probe byte-exact,
> never corpus-fit, `./run-tests.sh` per item, DCO sign-off). See
> `plans/PENDING-WORK.md` §Tier-4 for the source table.

## Gate mechanics (how each item is proven)

- **non_fatal / printf that KEEPS artifacts** (W23, W14) → `assert_gen_txt`
  (`stagek_oracle.rs`): diffs the 6 pan.\* **and** `gen.txt` (= oracle stdout,
  captured `2>&1`) byte-for-byte. The port renders diagnostics into `gen.txt` via
  `spin_ast::Diagnostic` on `Program.2` (parse-time) + `parse_time_warnings`.
- **fatal (no artifacts)** (W18) → a byte-exact reject probe comparing the port's
  rendered stdout to the oracle's stdout (new; `assert_rejects` only checks the port
  error *contains* a substring, so a separate exact-text probe is needed).

## Oracle-verified behaviour (probed 2026-07-23, `Src/spin -a`)

### W23 — `label X redeclared` (non_fatal, flow.c:619; artifacts KEPT, exit=nr_errs)

`non_fatal("label %s redeclared", name)` fires from `set_lab` (flow.c:607) when a
label is declared whose name matches an **in-scope** earlier label in the **same
context and inline instance**. C reuses the in-scope symbol, so its exact-`bscp`
`strcmp` (flow.c:617, `old_scope_rules` defaults 0) is equivalent to: an earlier
same-name label's block-scope is an **ancestor-or-equal (string prefix)** of the
new one's scope. Net rule (probe-confirmed):

> L2 redeclares L1 ⟺ `name` equal ∧ `context` equal ∧ `uiid` equal ∧
> `L2.scope.starts_with(L1.scope)` (scope = C `CurScope`, port `cur_scope()`).

Probes: `w23_brace` (`}`→`saw ''}' = 125'`), `w23_semi_stmt`
(`;`→` statement separator near 'skip'`), `w23_three` (**two** diagnostics, one per
redeclaring decl), `m_outer_visible` (outer visible to nested AND later sibling),
`m_closed_block` (closed-block label does NOT leak — exit 0), `m_deep` (level-1
ancestor of level-3), `m_atomic_scope` (`atomic {`/`d_step {` open a scope via `{`),
`c_siblings` (sibling blocks don't collide), `i_caller_vs_inline` (caller vs inline
body → NO collide, uiid differs), `i_two_in_body` (two labels one inline body →
collide), `c_inline_twice` (two calls of one inline → no collide, scope differs).

`uiid` = C's `is_inline()` (spinlex.c:353) = the inline **definition's** id
(spinlex.c:231, per-def, 1-based; 0 = main body). Port: a `cur_uiid` set to the
def's id while its body is re-lexed. The exact numeric value is never rendered —
only used for equality partitioning — so any per-definition-unique nonzero id is
faithful (the port numbers inlines in declaration order).

The `saw`/`near` suffix is the parser LOOKAHEAD after the labeled statement —
exactly the M7.5d `nn_suffix(yychar, yytext)` model (SEMI → the token AFTER the `;`
supplies `yytext`/`lineno`).

**STATUS: CLOSED (byte-exact).** Parser `note_label_decl` (`Parser::note_label_decl`)
records each label as it reduces (name + `cur_ctx` + `cur_uiid` + `cur_scope()`) and
warns when a prior same-name label is scope-visible; `cur_uiid` (per-inline-def) is set
around the inline body re-lex. The `yychar`/`yytext` suffix reuses the M7.5d
`nn_suffix` with a `}`-OS special case + a NEW faithful **`yytext` fix**: the lexer now
carries each token's RAW source spelling (`spin_lexer::Token::text`, C's `yytext`) so a
folded keyword-CONST follower (`skip`/`true`/`false`) prints its word form — this also
removes the lossy `token_text` reconstruction and improves W15's `near` clause. Probes:
`duplicate_label_redeclared_matches_oracle` (15 cases: yychar/scope/uiid/controls) +
sim `duplicate_label_redeclared_warns_then_runs`. Full net green.

### W18 — `label X placed incorrectly` (close_seq, flow.c:162-214; FATAL, no artifacts)

The reject already happens (W5/W6). Gap = the exact multi-line stdout:
```
error: (<file>:<line>) label <X> placed incorrectly
=====> instead of  "<instead>"
=====> always use  "<always>"
```
`<line>` = the first element's node line. `nottop` picks the hint pair:
- 2 (`Label: stmnt unless stmnt`) → `Label: stmnt unless stmnt` / `Label: { stmnt unless stmnt }`
- 3 (atomic) → `atomic { Label: statement ... }` / `Label: atomic { statement ... }`
- 4 (d_step) → `d_step { Label: statement ... }` / `Label: d_step { statement ... }`
- 5 (block) → `{ Label: statement ... }` / `Label: { statement ... }`
(nottop 1/6/7 are escape-guard/do-if-option/can't-happen; 6 is a WARNING not fatal.)
Then `alldone(1)` → no pan.\*. The port must carry the context so its fatal render
matches, and a new probe must byte-compare the port's stdout to the oracle's.

**STATUS: CLOSED (byte-exact).** `spin_flow::Fatal` is now an enum: `NonFatal { line,
msg }` (goto/break/np_/undefined — unchanged rendering) and `LabelPlaced { line, file,
name, nottop }`. `nottop` is derived at the detection site — `build_wrapper_body` from
the atomicity bits (d_step=4, atomic=3, `{…}`=5), `check_operand_label` from a passed
context (a bare `unless` normal=2, escape guard=1; a `{…}` block operand=5). Both
consumers render `LabelPlaced` VERBATIM via `Fatal::placed_incorrectly_text(model_path)`
(new `Error::FatalVerbatim` in `spin_pangen`; the sim pushes the text directly). Probes:
`label_placed_incorrectly_reject_text_matches_oracle` (7 nottop cases, `-a` byte-exact)
+ sim `label_placed_incorrectly_text_matches_oracle` (`-n` byte-exact). The `nottop`-6
do/if-option case is a WARNING (not a fatal) the port does not yet detect — SCOPED.
Full net green.

### W14 — unless-in-d_step (TWO diagnostics)

1. `flow.c:1128` `spin: error, <file>:<line>, unless in d_step (ignored)` — plain
   `printf` (no `nr_errs`), line = the unless's AST node line. Fires for ANY unless
   in a d_step (first-element or mid-stream). **Tractable** (AST line).
2. `dstep.c:214` `non_fatal("'unless' inside d_step - ignored")` — fires only when
   the unless is the d_step's FIRST element (putcode), at the codegen-walk `lineno`,
   which is a **lexer/codegen artifact NOT in the AST** (probe `eof_min`: a 3-line
   file reports line 4; `eof_blanks`: trailing blanks don't change it; `eof_check`:
   reports the last `}`'s line). Reproducing it needs C's exact codegen `lineno`
   threading (pangen1.c sets `lineno = node->ln` mid-walk). **Hard.**

Because (1)+(2) **co-occur** for the first-element shape, closing (1) alone would
make that shape's `gen.txt` mismatch. Decision pending: close the mid-stream-only
case if it can be cleanly isolated, else SCOPE W14 with this concrete reason.

### W16 — array `= {list}` non-`init_ok`: multi-occurrence count + LIFO order
Single occurrence already byte-exact (M7.5d). Multi-occurrence per-`putstmnt`
re-emit count + walk order needs a diagnostic collector threaded through the
codegen walk. **Assess.**

### W15 — D4 `else`+i/o suffix for `;`-separated `::`/`for`/`skip`
Base diag byte-exact; only the trailing `saw`/`near` suffix diverges for those
separators — recursive-descent `peek` ≠ bison's exact reduction lookahead. **Likely
SCOPE** (documented hard).

### W17 — Local `c_state` array-init warning
Moot until the underlying **Local c_state array-init pan.\*** gap is closed first
(pre-existing embedded-C Local-member divergence) — NOT diagnostic-only. **Likely
SCOPE.**

## Outcome (2026-07-23)

**CLOSED byte-exact:** W23 (label redeclared) + W18 (label placed incorrectly) — the two
LABEL diagnostics. Bonus: the faithful `yytext` raw-text fix (lexer carries C's `yytext`),
which also improves W15's `near` clause and removed the lossy `token_text` reconstruction.

**SCOPED (concrete reasons, no valid-input exposure):**
- **W14** — the `dstep.c:214` non_fatal fires at a CODEGEN-WALK `lineno` (pangen1.c sets
  `lineno = node->ln` mid-walk; probe `eof_min`: a 3-line file reports line 4, not in the
  AST). It co-occurs with the tractable `flow.c:1128` printf for the first-element shape,
  so closing only the printf would mismatch. Faithful fix = thread C's codegen `lineno`.
- **W15** — the `else`+i/o `saw`/`near` suffix for `;`-separated `::`/`for`/`skip`
  separators is the bison reduction-lookahead-timing problem (recursive-descent `peek` ≠
  yacc `yychar` there). The yytext HALF is now byte-exact (the W23 raw-text fix); the
  yychar half remains. Faithful fix = model the exact reduction lookahead.
- **W16** — array `= {list}` multi-occurrence count + LIFO order needs a diagnostic
  collector threaded through the codegen walk (single occurrence already byte-exact).
- **W17** — NOT diagnostic-only: the underlying Local `c_state` array-init **pan.\***
  diverges (pre-existing embedded-C Local-member gap) and must be closed FIRST.
- **W18 nottop-6** — a label on a do/if option is a WARNING (not a fatal) the port does
  not yet detect (a separate continue-not-reject path).

## Adversarial review (2026-07-23, Opus-4.8 max + codex/gpt-5.5)

**Opus-4.8 max** — read the diff + C sources (`close_seq`, `set_lab`, `sym.c` lookup,
scope numbering, `non_fatal`), verified every mechanism against `./Src/spin`. **One
BLOCKING finding on VALID input, FIXED:**
- **W23 `->` (ARROW) separator gave the wrong `near`/line.** `note_label_decl` special-
  cased only `Tok::Semi`, but the grammar's MS separator is `SEMI | ARROW` (spin.y:770).
  So `L: skip; L: 1 -> skip` gave `saw '->' near '->'` (oracle: `saw '->' near 'skip'`),
  and a trailing `->` before `}` got the wrong line + yychar too. **FIXED** — `matches!(p0,
  Tok::Semi | Tok::Arrow)` with `yc = p0` (unless a `}`-OS follows); ARROW renders `saw
  '->'`, SEMI ` statement separator`. Added `arrow_mid`/`arrow_tail`/`od_follow`/`fi_follow`
  probes (the old probe set only covered `;`/`}`, which let this slip). All byte-exact.
- Opus VERIFIED faithful (tried to break, could not): multi-digit scope prefix
  (`_1_` ∉ `_10_`), W18 nottop 1-5 in `-a`+`-n` (xxd-verified), W18 file:line for
  inline-body + `#line` labels (finding 2), the `yytext` fix, the `uiid`/`ctx`
  partitioning, the `Fatal` enum (no reject regression), the raw-text capture point
  (finding 3), `cur_uiid` save/restore. **Residual (W15-class, SCOPED):** a redeclaring
  label that is the last step of an if/do OPTION (follower `::`) gets a spurious
  `near '::'` — the yacc reduction-lookahead-timing gap, same family as W15.

**codex** (4 findings, all dispositioned):
1. **nottop-6** — a label on a do/if option is a WARNING (not fatal) C emits + continues;
   the port is silent. **SCOPED** (a distinct warning-continue path — `flow.warnings` +
   `branch_options` detection + no reject — not the fatal placed-incorrectly family).
2. **W18 file under `#line`/inline** — the label parse dropped the token file, so
   `placed_incorrectly_text` fell back to `model_path`. **FIXED** — `stmt.rs` now captures
   `inner_file = peek_file()` into `Stmt::Label.body_file` (corpus still 78/78; the port now
   renders `error: (virt.pml:42) …` exactly for a `#line`-marked label).
3. **W23 `yytext` too large for `c_code` followers** — `Token::text` was sliced AFTER
   `capture_c_body` consumed the C block, so `near 'c_code { int x; }'` vs C's `near
   'c_code'`. **FIXED** — the lexer now captures the raw span RIGHT AFTER `classify`
   (before the embedded-C/timeout/select rewrites advance `pos`).
4. **`spin -a` NonFatal rejects omit C's `<file>:<line>` prefix** (`spin: Error: <msg>` vs
   `spin: <file>:<line>, Error: <msg>`). **SCOPED** — a BROAD pre-existing gap across the
   whole `spin -a` fatal family (flow NonFatal + `first_unknown_label` + `check_fatals`),
   not W18-specific; `-n` is already byte-exact; no `-a` byte-exact gate exists for it. A
   separate reject-text-fidelity pass (each fatal needs its exact line/file, some
   codegen-time).

## Execution order (done)
W23 → W18 → codex/opus review + fixes (2/3) → scope W14/W15/W16/W17 + nottop-6 + finding-4
→ docs.
