# Pending Work — the single source of truth for what remains

> **Purpose.** ONE doc listing every item that is **not** a genuine
> closed-with-faithful-port, so we can work through them. Supersedes the
> scattered "residual"/"deferred"/"scoped"/"bail" notes in
> `FINISH-PORT-PLAN.md`, `REMAINING-WORK-PLAN.md`, `HARNESS-FINDINGS.md`, and the
> `FOUND_DIVERGENCES*.md` files. When an item here is closed, mark it CLOSED with
> the commit and move its detail to `HARNESS-FINDINGS.md` for regression history.
>
> **Discipline (unchanged).** Four pillars in order — Correctness, Simplicity,
> Elegance, NO HACKS. Port C's real mechanism (cite `Src/file:line`), prove it
> with a synthetic-oracle probe (`./Src/spin -a` / `-n` on a hand-written model),
> never corpus-fit. NEVER modify `Src/`. `./run-tests.sh` after every item; floor
> ratchets in a separate commit; DCO sign-off. See
> [[no-hacks-faithful-solutions]] and [[post-stage-adversarial-review]].

## Green baseline (verified 2026-07-20, `VERIFY_PAN=1 THIRDPARTY_GEN=1 SIM_SEEDS=1,2,3,4,5,17,99 GEN_FUZZ_N=25 ./run-tests.sh` → ALL CHECKS PASSED)

- Generator byte-exact **78/78 on all 7 artifacts** (`pan.{c,h,t,m,b,p}` + gen.txt); every `FLOOR_*` = 78.
- Simulator 78/78 (seed 1) + multi-seed **546/546** (seeds 1,2,3,4,5,17,99).
- Stage J verifier verdict-equivalence **78/78**.
- Third-party (albl + futexes): **37 MATCH / 0 MISMATCH / 14 ORACLE-REJECT**.
- §6.B generator fuzzer (all knobs ON, N=25 × seeds 1-3): **64/64, 0 MISMATCH**.
- LTL fuzz 2498/2498, echo fuzz 2500/2500, synthetic corpus 9/9, fmt+clippy clean.

**The port is byte-/verdict-faithful on every piece of VALID input we can
generate or find.** Everything below is a shape no gate currently exercises: an
invalid-input reject the port doesn't yet mirror, one valid-input feature that
still clean-bails, a degenerate valid corner, or a stderr/gen.txt diagnostic line
(pan.* already byte-exact). None produces wrong bytes on covered valid input.

## Doc-staleness already corrected (do NOT chase — CLOSED, verified in code)

- **§3.1 patterns/pc10** — `REMAINING-WORK-PLAN.md:180` still headed "LIVE CORPUS
  BLOCKER"; actually CLOSED (all `FLOOR_*`=78 "+patterns pc10", and the hardcoded
  `337` hack is gone — `crates/spin-sim/src/ltl.rs:31` is the generic
  `Err(_) => prop.formula.clone()`).
- **`has_struct_array` bail** — REMAINING-WORK-PLAN.md §3.6/§3.13 and
  `crates/spin-pangen/src/pang.rs:1537-1538` comments claim a live clean bail for
  nested-struct-array chan fields; the gate was REMOVED in M7.5b (no live
  identifier; probe `struct_field_chan_array_matches_oracle`). Comments are stale.
- **Finding 010δ** header (HARNESS-FINDINGS.md:621) says "residual remains"; the
  body + M1/M2 tracker show it RESOLVED.
- **third-party headers** — albl + futexes headers updated this session to the
  current 0-MISMATCH manifests.

*(These stale lines are fixed as part of the M8 consolidation commit.)*

---

## Worklist (priority order)

Legend — **Validity**: VALID (oracle accepts) / INVALID (oracle fatals) / SIM-ERR
(sim error-case only). **Status**: OPEN / IN-PROGRESS / CLOSED / SCOPED (kept with
a concrete written reason).

### Tier 1 — INVALID-input fatals the port doesn't mirror (faithful reject; continues the M7.5c pattern) — ✅ COMPLETE (2026-07-20)

> All of W1–W8 resolved: W1/W2/W3/W4/W5/W6/W7 ported as faithful rejects (commits
> 9a52075, 739d30c, + W2), W8 is not-a-gap. `invalid_input_fatals_match_oracle` = 40
> rejection-parity probes; corpus 78/78 gen+sim held throughout; §6.B fuzzer 0
> MISMATCH; adversarial review found+fixed active[0] (W3) and remote-var-in-condition
> (W7) with no false-rejects of valid input. Residual: W18 (label-placement exact
> `-n` diagnostic text, Tier-4-class).

Faithful close for each = port C's `fatal`/`non_fatal` so `spin -a` returns
`Err(Error::Fatal)` (no artifacts) and `spin -n` prints the stderr fatal + stops,
exactly like the oracle. Infra exists: `pang::check_fatals` + `Error::Fatal`
(gen), the sim fatal path, and the `invalid_input_fatals_match_oracle` /
`sim_integration` probe families (M7.5c). Corpus 78/78 must hold (these are all
invalid input; a valid model must never trip the new reject).

| ID | Item | Oracle fatal (C ref) | Status |
|----|------|----------------------|--------|
| **W1** | `break` outside any loop | `misplaced break statement near 'break'` (`break_dest`, flow.c:830) | **CLOSED** — `spin-flow/src/build.rs` `break_fatal`; rejects `-a` (`Err`) + `-n` (byte-exact, ` near 'break'` = deterministic yytext, main.c:1253); `break_fatal` outranks the goto-LIFO fatal in `resolve_gotos` (O4). |
| **W2** | `const` inline-actual written by body (`inline f(a){a=1} f(3)`→`3=1`) | `syntax error … saw 'operator: ='` | **CLOSED (faithful raw-text re-lex, 2026-07-21)** — the port re-lexes the inline body at each call with the actual's text spliced in for the formal (C's `prep_inline`/`ReDiRect`), so `3=1` fails the real re-parse. Replaces the earlier `body_writes_const_actual` heuristic (deleted); also catches the indexed `a[0]=1` shape the heuristic missed. See the Tier-2 **W10 + W2** row. |
| **W3** | no runable process (no `active`/`init`) | `no runable process` (pangen2.c:675) | **CLOSED** — `pang::no_runable_fatal` (`-a` only; `-n` reports `0 processes created`, matching the oracle). |
| **W4** | same scalar `var` in >1 RECV field (`c?v,v`) | `cannot use var (…) in multiple msg fields` (pangen2.c:2923) | **CLOSED** — `pang::recv_dup_fatal`; RECV-only, scalar-only (send/array/struct/`_` stay valid). |
| **W5/W6** | label on the FIRST element of a `d_step`/`atomic`/`{}` (unified: "label placed incorrectly") | `label … placed incorrectly` (`close_seq`, flow.c:161) | **CLOSED** — `spin-flow` `build_wrapper_body` rejects a first-step `Stmt::Label` (a leading decl/non-first label stays valid; `Label: atomic{…}` valid). Rejects `-a` + `-n`. **Residual:** the exact multi-line `error: (…) =====>` diagnostic TEXT isn't reproduced (`-n` says `spin: … Error: label … placed incorrectly`) — Tier-4-class, tracked as W18. |
| **W7** | remote ref inside a `d_step` — LABEL (`@L`) anywhere; VAR (`:v`) in a condition | `remote reference in d_step` (`filterbad` dstep.c:130 + `remotelab`) | **CLOSED** — `pang::remote_in_dstep_fatal`: LABEL rejected in any statement; VAR rejected in a CONDITION (assert/print/guard/for-select bound) but ALLOWED in an assignment rhs / send arg (byte-exact, `remote_var_in_dstep_assign_ok`); refs OUTSIDE a d_step stay valid. **Closes the §3.9 residual + the whole family.** Review found+fixed the initial "all vars valid" error. |
| **W8** | array-of-struct as a message field | — | **NOT A GAP** — the oracle ACCEPTS it (exit 0, artifacts). `seq_has_struct_chan_arg` is dead defensive code (removed from scope). |

### Tier 2 — VALID-input feature bail / over-rejection (the genuine functional gaps) — W9/W9-tail/W10/W11/W2 ALL CLOSED (2026-07-21)

> W9 (d_step×unless fan-out) CLOSED byte-exact for the direct/mid-stream/non-head/if-do
> shapes (commit 6e668de + Tier-2-review follow-up). W11 (xr/xs array-element
> `setq_claim` name string) CLOSED byte-exact. **W9-tail** (head block/atomic-wrapped
> unless in a d_step) — **now CLOSED byte-exact** (the detectable bail is removed): three
> faithful `putCode`/`CollectGuards` corrections in `dstep.rs` + one `spin-flow` flag. See
> the W9-tail row below.
> **W10 + W2 CLOSED (2026-07-21) — faithful raw-text re-lex** (user-chosen): inline
> bodies are raw-captured at the definition and re-lexed with actuals spliced in at each
> call, exactly like C's `prep_inline`/`ReDiRect`. See the W10+W2 row below.

#### Tier-1/2 adversarial review (2026-07-20, Opus-4.8 max + codex/gpt-5.5)

Two independent reviews of commits `308c5e4..3264b5d`. **No false-rejects** found
(~90+ valid boundary models). Six confirmed findings, all fixed faithfully:

| # | Finding | C ref | Fix |
|---|---------|-------|-----|
| **W9-tail** | d_step head block/atomic-wrapped `unless` → silently-wrong `pan.m` | putcode NON_ATOMIC head-recursion, dstep.c:216→213 | **CLOSED byte-exact (2026-07-21)** — the bail is removed; see the W9-tail row below. |
| **W3** | `active[0+0]`/`[1-1]`/`[2*0]`/`[Z]` count not folded → under-reject + `Addproc` miscount | spin.y:171-188 | `spin_ast::active_count` (fold_const + NAME const-init), shared by `no_runable_fatal` + `Addproc`. |
| **W5/W6** | label on an `unless` operand → under-reject | `do_unless` close_seq 1/2/5, flow.c:229-270 | `build_operand_seq` runs the leading-label check. |
| **W7** | `run` in a d_step → under-reject (bare + assignment) | filterbad dstep.c:118 + GenCode pangen2.c:2443 | `remote_in_dstep_fatal` adds `run` (condition → "run operator"; any → "'run' in d_step sequence"). |
| **W2** | inline const/non-lvalue splice with suffix/read/paren-var → under-reject | ana_stmnt / prep_inline re-lex | **CLOSED via the W10+W2 raw-text re-lex** (below): the spliced body is really re-parsed, so every invalid splice (incl. the indexed `a[0]=1` the heuristic missed) fails naturally; heuristic deleted. |
| **W11** | `xr ch[i]` var index → `"ch[i]"` vs `"ch[((int)i)]"` | putname terse, vars.c:234 | `PutCtx::terse_name` renders the index via terse `putstmnt`. |

| ID | Item | What / oracle | Code site | Difficulty |
|----|------|---------------|-----------|------------|
| **W9** | §3.4-tail `d_step` × `unless` **fan-out** — an `unless` that is NOT the d_step's sole first element (mid-stream / nested / second `unless`) | oracle emits a full verifier; port previously **clean-bailed** | **CLOSED** — `dstep.rs` `put_code` codes the `unless` via its `[normal, escape]` operands as a blocking d_step selection (C `putCode` `e->sub`, dstep.c:397), the SAME machinery as an if/do branch. Byte-exact for the DIRECT / mid-stream / non-head / if-do-option shapes (7 probes, `dstep_unless_fanout_matches_oracle`). The remaining head-wrapped shape is **W9-tail** (now also CLOSED, below). The "unless in d_step (ignored)" warning is W14. |
| **W9-tail** | a `d_step` whose HEAD element (through if/do options and block/atomic wrappers) is an `unless` WRAPPED in a `{…}` block or `atomic` | oracle ACCEPTS (full verifier + a `non_fatal` warning); port previously took a DETECTABLE bail | **CLOSED byte-exact (2026-07-21)** — three faithful `putCode`/`CollectGuards` fixes in `crates/spin-pangen/src/dstep.rs` + one `spin-flow` per-element flag: (1) a DONE2 element ALWAYS continues to `e->nxt`, never breaks on `last` (dstep.c:322) — so the unless's already-emitted normal operand walks into the shared `.` join; (2) C's `;`-continuation tail (dstep.c:406, `e->nxt DONE2`) lives INSIDE the `!e->sub` branch, so it never runs after an `unless`/if/do sub-element (removing a spurious goto); a real-statement leaf whose `nxt` was SYNTHESIZED by `loose_ends` on a bare block (`Element::nxt_from_loose_ends`, `SeqKind::Block`) is suppressed ONLY when that synth target ESCAPED the step (the d_step exit, not `D_ATOM`) — C sees through to a non-DONE2 outer join there; an interior synth target (a do-loop back-edge head, `D_ATOM`) still fires (review W9t-2); (3) `CollectGuards` recurses through a NON_ATOMIC-block option into the wrapped `unless`, ORing its normal+escape guards (dstep.c:154). Also (review W9t-1) `build_branch` is split so a direct if/do `unless` normal numbers its options before the escape. Probes `dstep_head_wrapped_unless_matches_oracle` (11), `dstep_if_do_unless_normal_matches_oracle` (9), `dstep_do_block_option_matches_oracle` (3). Corpus 78/78×6 + sim 78/78 + all dstep probes hold. |
| **W10 + W2** | (W10) unused inline with a lone-separator body `{ ; }`; (W2) an inline that splices INVALID text — a const/non-lvalue actual written (`a=1`), used with a suffix (`a[0]`, `a.x`), read (`x=a[0]`), or a paren-stripped var (`f((y))`) | (W10) oracle ACCEPTS silently; port rejects at parse. (W2) oracle syntax-errors at the call's re-lex; port accepts | `spin-parser` inline capture + expansion | **CLOSED — faithful raw-text re-lex (user-chosen, 2026-07-21).** ONE root cause removed: the port no longer parses inline bodies at the definition. `inline_def` now RAW-CAPTURES the body text (`spin_lexer::capture_inline_def_body` = C's `prep_inline`, spinlex.c:1183 — brace-balanced, string/char-aware, `#`-marker stripped, `firstchar` empty-flag), stored as `InlineDef::raw_body`. `inline::expand_inline_call` re-parses it PER CALL (`stmt::parse_inline_body`, seeded with the program's mtype/typedef/proctype/inline names, at the def's `#line` origin) with each formal textually replaced by its actual's text — the lexer performs the splice via `set_inline_subst` + a `ReDiRect` window (spinlex.c:1851). Actuals are rendered by `canonical_actual` (mtype/const→number = C's `IArg_cont` `%d`, spinlex.c:1987; fully-parenthesized so the re-parse recovers the same tree). ⇒ an UNUSED bogus body is never parsed (W10 accepted), a write to a non-lvalue actual fails the real re-parse (W2 rejected — incl. the indexed `a[0]=1` the old heuristic MISSED). Corpus 78/78 (all 7 artifacts) + sim 78/78 hold; probes `unused_inline_unparseable_body_accepted` (5 shapes) + `inline_write_const_actual`/`_incr_`/`_indexed_` (3 shapes). The whole structural-substitution machinery (`subst_seq/stmt/expr/varref`, `declassify_mtype*`, `body_writes_const_actual`) is DELETED. |
| **W11** | array-element `xr`/`xs` exclusivity (`xr ch[0]`) | oracle's `setq_claim` name string = `"ch[0]"`; port dropped the index → `"ch"` | `pang.rs` `terse_varref` | **CLOSED** — render the index via the terse `comwork` form (const `0`, var `((int)i)`), matching C `putname` `terse=1` (vars.c:235). Byte-exact on const/var/send indices (`xr_xs_array_element_matches_oracle`). |

#### W9-tail adversarial review (2026-07-21, Opus-4.8 code-reviewer + codex/gpt-5.5)

Two independent reviews of `b8f81b4`. Both CONVERGED on two findings (all fixed in
`d7d2920`, corpus 78/78 held); both separately confirmed the DONE2-`last`-break removal
faithful, no CollectGuards double-count, the flag sim-invisible, and the 11 W9-tail
shapes + life.pml byte-exact.

| # | Finding | C ref | Fix |
|---|---------|-------|-----|
| **W9t-1** | a direct `if`/`do` as an `unless`'s NORMAL operand (`if …fi unless …`) → seqno permutation across pan.c/t/m/b — a PRE-EXISTING `build_unless` bug affecting even a plain proctype; `b8f81b4` merely uncovered the d_step form by removing the bail | `do_unless` else branch `open_seq;add_seq(No)`, flow.c:269 (the same body/wrapper split an atomic/d_step normal gets) | split `build_branch` → `branch_options` (options + `do` break label, before the escape) + `branch_element` (guard + join, after); `build_unless` uses the split for a direct if/do normal. Normal path composes them byte-identically. Probe `dstep_if_do_unless_normal_matches_oracle` (9 shapes). |
| **W9t-2** | the `;`-tail synth-leaf suppression was a heuristic (`nxt_from_loose_ends && Stmt`) — both reviewers found a d_step do-loop with a block/atomic OPTION where C fires the `;`-tail but the port suppressed it (pre-existing) | `putCode` `;`-tail = `e->nxt DONE2`, dstep.c:406 | key suppression on whether the synth target ESCAPED the step: an interior target (a do-loop back-edge head, `D_ATOM`) fires; only a target that left the step (the d_step exit) is suppressed (`dstep_block_done2_successor`). Probe `dstep_do_block_option_matches_oracle` (3 shapes). |

#### W10/W2 adversarial review (2026-07-21, Opus-4.8 max + codex/gpt-5.5)

Two independent reviews of commit `29642b2` (the raw-text re-lex). Common inline
models byte-exact (corpus 78/78 + a NEW differential inline fuzzer,
`tools/oracle/inline_fuzz.sh` + `inline_gen.py`, ~1.6k models 0 MISMATCH — the
generator emits no inlines, so this fills the gen_fuzz blind spot the review flagged).
Six findings; **F1/F2/F4 fixed** (commit `c9fe793` — cyclic + struct-field re-lex
fatals, spaceless `run` actual). The remaining shapes are all PRE-EXISTING (present at
`29642b2^`) post-parse-expansion gaps, now handled:

**W19/W20/W22 CLOSED byte-exact + W21 view CLOSED (2026-07-23, parse-time in-scope
inline expansion, M0-M8).** The whole post-parse isolated re-parse was replaced by C's
real mechanism (live-lexer redirect into `{raw_body}` + IArg raw-text splice + in-scope
parse); the detectable-bail machinery below was DELETED. Commits M4 `57ab57e` / M5
`2f0f40b` / M6 `eaf3f45` / M7+M8 `667d16f`, review-fix `465477a`. See
[[spin-inline-parsetime-m0-m8]] and `plans/INLINE-PARSETIME-PLAN.md`.

| ID | Finding | C ref | Status |
|----|---------|-------|--------|
| **W19** | inline body declares a LOCAL → C scope-mangles it per call site (`_1_1_t`, `_1_2_t`) | disambiguate/`set_cur_scope`, sym.c:60 / spinlex.c:1319 | **CLOSED (M4)** — the live in-scope parse drives `scope_seq` + `declare_scoped`; byte-exact. Probe `w19_body_local_scope_matches_oracle`. |
| **W20** | inline ACTUAL with a parse-time-accounted feature (enabled/get_priority/`_last`/`_priority`/`pc_value`/remote) counted ONCE per call regardless of body use (additive 1+N); remote also marks the label (CHECK2) + interns `_p` in the caller (VAR_RANGES/c_splurge) | spin.y:841/864/861, spinlex.c:1846-1849, main.c:1420/1444 | **CLOSED (M6 + review-fix)** — `Program.3` context-tagged actuals + `facts::scan_inline_actuals`/`count_remote_refs`; the review added `pc_value`/`np_` (were never counted — POR-soundness). Probes `w20_actual_accounting`, `m6_feature_actual_corners`, `pcvalue_and_np_accounting`. |
| **W21** | inline body references a symbol declared AFTER the call | spin.y:738/561 | **VIEW CLOSED (M8)**, byte-exact (`w21_declaration_order_view`). The undeclared-var REJECT is **SCOPED** (see below). |
| **W22** | paren-stripped write actual `f((y))` → C splices `(y)=1` (syntax error); also a latent precedence bug on valid compound actuals | spinlex.c:1965 (IArg_cont) | **CLOSED (M5)** — raw IArg token-text splice (not AST re-render): `f((y))` rejects, `g(a+b)`→`a+b*2`. Probes `w22_paren_write_rejects`, `w22_compound_actual_precedence`. |

**Residual follow-ups (documented, low-risk):**
- **W21 undeclared-variable REJECT — SCOPED** (user-confirmed): the port lacks C's general
  `undeclared variable` fatal (spin.y:561) — a broad all-models parser feature with
  false-reject risk; INVALID input, zero corpus/fuzzer exposure. The VIEW is closed.
- **gen.txt warning ordering:** a parse-warning (enabled/pc_value/chan-decl) that precedes
  a `program.2` diagnostic in source order emits after it (gen.txt-only, MINOR, a net
  improvement over pre-M6, no exposure). Faithful fix = record the nn-warnings on
  `program.2` in reduction order (a diagnostic-stream refactor).
- **codex/gpt-5.5 second adversarial review — NOT RUN** (gateway stalled on 3 attempts);
  the Opus-4.8 review completed and all its findings are fixed. Retry codex when stable.

### Tier 3 — SIM invalid-input / error-case handling — W12 + W13 CLOSED (2026-07-21)

| ID | Item | Port vs oracle | Code site | Status |
|----|------|----------------|-----------|--------|
| **W12** | send-arity TOO-MANY in the **simulator** (`m2=[1] of {int}; m2!3,4`) | port kept `[3,4]`; oracle truncates to the field count `[3]` (visible in the timeout queue dump) | `spin-sim/src/sim.rs` `build_message` | **CLOSED** — `build_message` `zip`s values against the channel's expanded slots, so extras are dropped exactly like C's `a_snd` store loop `j < q->nflds` (mesg.c:326). The "too many params in send" warning is `verbose&16`-only (mesg.c:350), never printed by `-n -u`. Probe `send_too_many_args_truncates_to_field_count`; corpus_sim 78/78 + multi-seed 546/546 hold. |
| **W13** | §3.11 sim `proc[i]@label` **wrong-proctype** runtime diagnostic | port `(pid,name)`-keyed lookup → silent 0; oracle prints `remote reference error … refers to wrong proctype` then returns the wrong proctype's `_p` | `spin-sim/src/sim.rs` `remote_pc` | **CLOSED** — rewrote `remote_pc` to C's `remotevar` live-SLOT-order walk (`live_by_index`, = `nproc-nstop`, sched.c:1169-1171): on a proctype-name mismatch it emits the `printf` + `non_fatal` pair (once per eval, byte-exact incl. the count and the end-state re-eval) and STILL returns that slot's pc seqno (sched.c:1177-1179). Valid refs unaffected (multi-seed 546/546 incl. p123 `Receiver[2]`). Probe `remote_ref_wrong_proctype_diagnostic`. |

**Residual (out of Tier 3 scope — send TOO-FEW):** a send with FEWER args than fields
(`m2!3` on a 2-field chan) — the oracle pads the message to `nflds` from its persistent
flat `contents[]` array: `[3,0]` when the slot is fresh (zero-init) but `[3,8]` (STALE
prior-message data) when the slot was reused. The port's per-message `Vec<i32>` queue
model stores only the given values (`[3]`), so reproducing the stale-slot semantics needs
a flat-array queue rewrite. INVALID input, no corpus/fuzzer exposure; tracked separately.

### Tier 4 — DIAGNOSTIC-ONLY (pan.* already byte-exact; only a gen.txt/stderr line differs)

> **W23 + W18 CLOSED byte-exact (2026-07-23)** — the two LABEL diagnostics. Details in
> `plans/TIER4-PLAN.md`. Bonus: a faithful `yytext` raw-text fix (the lexer now carries
> C's `yytext` spelling on `spin_lexer::Token::text`), which removed the lossy
> `token_text` reconstruction and improves W15's `near` clause. W14/W15/W16/W17 remain
> SCOPED with concrete reasons (below).

| ID | Item | Gap | Code site | Status |
|----|------|-----|-----------|--------|
| **W23** | duplicate label `label X redeclared` (non_fatal, flow.c:619) | port omitted the `gen.txt`/`-n` warning; pan.* already byte-exact | `spin-parser` `note_label_decl` + `cur_uiid` + the `yytext` fix | **CLOSED** (byte-exact for `;`/`->`/`}`/`od`/`fi` followers) — name+context+`uiid`+scope-prefix redeclare key; `yychar` = the MS separator (SEMI/ARROW) unless a `}`-OS follows; raw `yytext`. Probes `duplicate_label_redeclared_matches_oracle` (19) + sim `duplicate_label_redeclared_warns_then_runs`. **Residual (W15-class):** a redeclaring label that is the last step of an if/do OPTION (follower `::`) gets a spurious `near '::'` — the same recursive-descent-vs-yacc reduction-lookahead-timing gap as W15; INVALID-input-adjacent, no corpus/fuzzer exposure. |
| **W18** | `label X placed incorrectly` exact multi-line `-a`/`-n` text (flow.c:162-207) | reject faithful (W5/W6); port printed `spin: … Error: …` vs the oracle's `error: (file:line) … =====> …` | `spin_flow::Fatal` enum + `placed_incorrectly_text` + `Error::FatalVerbatim` | **CLOSED** — `nottop` derived (atomic=3/d_step=4/`{…}`=5/normal=2/escape=1); verbatim render in both consumers. Probes `label_placed_incorrectly_reject_text_matches_oracle` (7, `-a`) + sim `label_placed_incorrectly_text_matches_oracle` (7, `-n`). nottop-6 (do/if-option WARNING) SCOPED. |
| **W14** | "unless in d_step (ignored)" warning | not emitted (pan.* exact) | `flow.c:1128` printf (unless AST line, tractable) + `dstep.c:214` non_fatal | **SCOPED** — `dstep.c:214`'s lineno is a CODEGEN-WALK artifact (pangen1.c `lineno = node->ln`; a 3-line file reports line 4) not in the AST, and it co-occurs with the printf, so partial closure mismatches. Faithful fix = thread C's codegen `lineno`. |
| **W15** | D4 `else`+i/o suffix for `;`-separated `::`/`for`/`skip` | the trailing `saw`/`near` suffix diverges only for those separators | `spin-parser/src/diag.rs` (`nn_suffix`) | **SCOPED** — the yytext half is now byte-exact (W23 raw-text fix); the yychar half is the bison reduction-lookahead timing (recursive-descent `peek` ≠ yacc `yychar`). |
| **W16** | array `= {list}` at non-`init_ok`: multi-occurrence **count** + LIFO **order** | single occurrence byte-exact; per-`putstmnt` re-emit count / walk order diverge | `spin-flow/src/build.rs` (`FlowGraph::warnings`) | **SCOPED** — needs a diagnostic collector threaded through the codegen walk. |
| **W17** | Local `c_state` array-init warning | moot — the underlying **pan.* for a Local c_state array-init also diverges** | `spin-pangen/src/cstate.rs` | **SCOPED** — NOT diagnostic-only; must close the Local c_state pan.* gap FIRST. |

### Tier 5 — CLI/flag-gated options (IN SCOPE; see `plans/TIER5-PLAN.md`)

The flag surface now exists (`GenOpts`/`SimOpts` + `*_with_opts`, T5.0); every flag is
OFF by default so the `spin -a`/`spin -n` corpus path is byte-identical. Status:

- **D1 `-S1`/`-S2`** separate compilation — **DONE** (T5.1; `pan_s.*`/`pan_t.*` byte-exact).
- **D2 `-m`** message-loss generation + sim — **DONE** (T5.2).
- **D3 `-o4`** rendezvous optimization (`no_recvs`) — **DONE** (T5.3).
- **D4 `-o1`/`-o3`/`-o2`** optimizer toggles — **DONE** (T5.4a/b); `-o5`/`-o6`/`-o7` SCOPED OUT (legacy/niche, ON-path unported; reject `Unsupported`).
- **D5 `-DSAFETY`/`-DBFS`/`-DBITSTATE`** variant smoke — **DONE** (T5.5, opt-in non-gating).
- **D6 `-t`** guided-trail replay + `find_min`/`find_max` + the `512` visited bit — **DEFAULT (non-claim) DONE** (T5.6; `crates/spin-sim/src/trail.rs`, gate `VERIFY_TRAIL=1`). SCOPED sub-items: never-claim/`ltl` trails (`-2 start_claim`), acceptance cycles (`-1`), and the verbose `-v` per-step trace (all need `comment()` + claim scheduling). Permuted trails (`-5..-8`) ARE handled (exact message + stop).

---

## Notes on faithfulness for the INVALID-input tier

Porting an invalid-input `fatal` is faithful (it makes the port reject exactly
what the oracle rejects) and matches the already-shipped M7.5c corners
(undefined-label goto, remote bad label, empty block `{}`, hidden chan/non-global,
array/struct proctype param). The one hard constraint: a new reject must **never**
fire on VALID input — so every Tier-1 item is corpus-guarded (78/78) and, where
resolution is ambiguous (e.g. per-channel send arity across arrays / struct fields
/ locals — the reason too-many-pars generator-side was deferred), the item stays
**SCOPED with the concrete false-reject risk** rather than shipped as a hack.
