# SPIN-RS — Remaining Gaps, Deferrals & Residuals (definitive audit)

> **What this is.** A single, brutally-honest catalogue of everything in the Rust
> port of SPIN 6.5.2 (`/home/dougct/Spin`) that is *not* a clean byte-faithful
> port: every gap, deferred item, scoped-out corner, documented residual, TODO,
> bail, test-coverage hole, and missing-vs-C capability. Produced by an
> independent full sweep of `crates/`, the planning docs (`plans/`), the rolling
> memory, and the C oracle's flag surface (`Src/`), cross-checked against the
> code at HEAD (`3c7b700`, spin-rs-migration).
>
> **Audit date:** 2026-07-27. **Method:** doc review + three independent code
> sweeps (comment markers, generator/flow bail sites with FATAL-vs-GAP
> classification, harness/test gates) + direct live-code verification of every
> new or contested finding. Where a doc said "SCOPED/deferred" but the code now
> handles it, it is reconciled in §3. Where the code bails/diverges but no doc
> tracks it, it is flagged **NEW**.
>
> This doc does **not** supersede `PENDING-WORK.md` (the live worklist); it is a
> wider-angle inventory that also covers structural gaps (CLI, MSC, sim display
> flags), harness coverage holes, and stale comments that `PENDING-WORK.md`
> intentionally excludes.

---

## 1. Executive summary

**The port is byte-/verdict-faithful on the entire default path and on every
valid input any gate exercises.** Verified green baseline (per `PENDING-WORK.md`,
re-confirmed against code): generator byte-exact **78/78 × 7 artifacts**,
simulator **546/546** multi-seed, Stage-J verifier verdict-equivalence **78/78**,
third-party **37 MATCH / 0 MISMATCH**, §6.B generator fuzzer 0 MISMATCH, LTL/echo
fuzz clean. Tiers 1–4 of the historical worklist are closed; all six Tier-5
CLI/flag milestones (T5.0–T5.6) have landed with every flag OFF by default.

**Nothing below produces wrong bytes on covered valid input.** The remaining
items fall into six buckets:

| # | Bucket | Count | Touches default byte-exact path? |
|---|--------|-------|----------------------------------|
| A | **Valid-input feature GAPs** (oracle emits output, port refuses or silently diverges) | **5** | No — all no-corpus / flag-gated / niche |
| B | **Flag-gated / rare-valid residuals** (pan.* byte-exact; a stdout/gen.txt line or exact reject text diverges) | **~12** | No |
| C | **Invalid-input lenience** (port accepts, or mis-renders the reject text for, input the oracle `fatal`s on) | **~6** | No (invalid input) |
| D | **Test/harness coverage holes** | **~13** | Indirect (weakens the safety net) |
| E | **Out-of-declared-scope structural gaps** (never claimed: CLI driver, MSC output, verbose/interactive sim, utility flags) | **large** | No |
| F | **Stale / contradictory comments** (behaviour landed; comment not updated — or a comment claims a bail that no longer exists) | **~6** | No, but 1 masks a real silent-divergence risk |

**Headline count:** ~50 distinct category-(a) "real gap" comment markers exist in
source (≈37 concentrated in `spin-pangen`), but after FATAL-vs-GAP
classification the **genuine valid-input feature gaps reduce to 5** (A1–A5
below). The rest are correct rejects, defensive safety nets, invalid-input
lenience, diagnostic-only text, or documented flag scope-outs.

**The single most important finding:** there are **zero** `todo!()`/
`unimplemented!()` macros and **zero** known wrong-bytes on the default path.
_(Update 2026-07-28: **A5 is RESOLVED** — the feared silent divergence never
existed; the feature was ported at M7.5b, now proven byte-exact + pinned. The A5
adversarial review did surface one genuine adjacent byte-divergence, **A6**
(comma-group struct-chan `Nid` reversal), off the default path and
verdict-equivalent — now **FIXED & pinned**. The "zero wrong-bytes on the default
path" claim still holds.)_ The original audit-time concern was **A5
(nested struct-array-with-chan-field)** — a no-corpus, no-fuzzer shape where a
stale comment claimed a bail that no longer existed.
_(Update 2026-07-29: **A3, A4/F1-F7, A6, D1/D2 and now A2 are all DONE.** The
`_:never_template:_` empty-claim injection is ported byte-exact — no-claim `-S1` no
longer refuses; the genuine valid-input feature gaps are down to **A1 (scoped-out)**
only.)_

_(Update 2026-07-29 session 2 — diagnostic/reject-parity sweep. Each item was
**re-verified empirically against the oracle first** (the audit had stale/misclassified
entries again). **DONE (byte-exact, probed):**_
- _**B6** — `Error::Fatal { msg, loc }` + `spin: <file>:<line>, Error:` prefix, threaded
  for the flow `non_fatal` family (undefined-label goto / misplaced break / np_) + recv
  double-store + the new C1/C5 fatals. Commit `00c3e84`._
- _**C1** — `fsm::check_goto_fatals`: self-loop "infinite goto loop" + non-self cycle
  "confusing control structure" (huntele, pangen1.c:1240-1272). Commit `00c3e84`._
- _**C5** — `active [NAME]` undeclared / non-const fatals (spin.y:177-188), tightened
  after review: literal-`CONST` check (not `fold_const`) + declaration-order visibility.
  Commits `00c3e84` + review-fix._
- _**C7** — inline label-in-block W18 line = call site (rval inline) vs def line (plain).
  Commit `00c3e84`._
- _**B12** — a duplicate name in ONE `mtype = {...}` is a REJECT ("name %s appears twice",
  sym.c:442) — the audit's "keep dup + non_fatal" was WRONG. Commit `2a4a028`._
- _**B5** — do/if-option label = C's `close_seq(6)` NON-fatal warning (pan.* byte-exact,
  the 11-line block to gen.txt, parse-time so before ltl echoes). Commit `2a4a028`._
- _**B3** — the array `={list}` cross-proctype order now matches C's ready-list LIFO
  (per-unit segment reversal); within-proctype / re-emit were already byte-exact. Commit
  `2a4a028`._

_**Reclassified from the audit:** C2 (scalar recv-dup already rejected; C excludes
array/struct) and C4 (A3 made `return`-outside-inline a parse reject) collapse into B6._

_**Reverted / documented residuals** (invalid-input or diagnostic-only, exotic/ungated,
none on the corpus byte-exact path or verdict; a faithful port needs infra disproportionate
to the value, and a partial one would be a hack — see §2.B/§2.C for detail):_
- _**C3** (cross_dsteps "jump into d_step" / Rjumpslocal "non_local jump") — the initial
  blanket `D_ATOM` port FALSE-REJECTED valid Promela (goto out of a d_step nested in a
  `{}`/`atomic` block, which C accepts); reverted to the pre-existing lenience. Guard test
  `goto_out_of_dstep_in_block_not_rejected`._
- _**B1** (W14 unless-in-d_step): the `dstep.c:214` half fires at a codegen-walk `lineno`
  not in the AST._
- _**B2** (W15 else+i/o suffix): the `yychar` reduction-point lookahead (`saw '}'` vs
  `statement separator`) — needs bison lookahead modelling; the `yytext` half is byte-exact._
- _**B4** (Local c_state array-init): a latent embedded-C Local pan.* gap must be closed first._
- _**B7/B8/B10/B9** (`-S1`/`-S2` reject/warning polish, `-m` xs-tag order): flag-gated,
  low exposure; B8 is deliberately unported (a partial per-source warning would be a hack)._
- _**B11** (gen.txt parse-warning vs `program.2` order): needs a unified reduction-order
  diagnostic side-table; the common orderings are already byte-exact._
- _**C6** (sim `enabled`/`pc_value` in a local init → C's line-0 fatal): sim invalid-input._
- _**Remote unknown-label reject text**: C prints a 2-line `spin: label '<l>' (proctype P)`
  + `unknown label '<l>' near '<l>'` block; the port rejects with the bare core message._
- _**d_step-nested-block-goto pan.m**: a pre-existing codegen divergence on the (valid but
  exotic) goto-out-of-d_step-in-block shape — verdict-equivalent, ungated._

_**Remaining after this sweep = E-class (structural, needs a project-goal decision) + A1
(permanently scoped-out).** All B/C residuals above are honestly bounded, not silently
wrong.)_

**Structural reality worth stating plainly:** the user-facing program does not
exist yet. `crates/spin-cli/src/main.rs` is a **12-line stub** that prints only
the version string; all differential testing calls the library entry points
(`generate` / `simulate*`) directly. `crates/spin-msc/src/lib.rs` is **empty**.
The port is a faithful *library* implementation of `spin -a` generation and
`spin -n`/`spin -t` simulation, not yet a drop-in `spin` binary (§E).

---

## 2. The gap catalogue

Fields per item: **category** · **status** (UNIMPLEMENTED / SCOPED-OUT /
DEFERRED / DOCUMENTED-RESIDUAL / TEST-GAP / STALE-COMMENT / CLOSED-SINCE-DOC) ·
**location** (port `file:line` + C `Src/file.c:line`) · **trigger** · **close**
(what it takes) · **risk**.

Severity legend: **P0** default byte-exact path (none open) · **P1** valid-input
feature gap · **P2** flag-gated/rare-valid diagnostic residual · **P3**
invalid-input lenience · **P4** test/harness · **P5** out-of-declared-scope.

---

### 2.A — Valid-input feature GAPs (oracle emits output; port refuses or diverges) — the genuine functional holes

#### A1 · `-o5` / `-o6` / `-o7` optimizer toggles — SCOPED-OUT (permanent) — **P1 (niche flag)**
- **Location:** `crates/spin-pangen/src/opts.rs:37-45` + gate `opts.rs:88-95` → `Error::Unsupported`; C `Src/main.c:744` (ccache), `:750` (old_priority_rules), `:755` (implied_semis), `optimizations()` `main.c:711`.
- **Trigger:** passing `-o5` (case caching), `-o6` (pre-6.2 priority codegen), or `-o7` (pre-6.3 implied-semicolon parse rule). Oracle supports all three.
- **Close:** `-o5` needs a genuinely different codegen emitter (case-cache ON path, `pangen2.c:1712`); `-o6` needs the legacy GET_P/SET_P priority codegen (`pangen3.c:399,406`); `-o7` is a parse-layer change (implied semicolons off). Each is legacy/niche with no forward value.
- **Risk:** Low. Off by default; rejected loudly (never wrong bytes). Deliberately permanent per `TIER5-PLAN.md` §T5.4c.

#### A2 · `-S1` (separate compilation, model side) on a model with **no claim** — **DONE 2026-07-29**
- **Location:** `crates/spin-pangen/src/lib.rs` (injection + facts adjustment), `crates/spin-pangen/src/claims.rs` (`never_template_unit`/`NEVER_TEMPLATE`), `crates/spin-flow/src/build.rs` (`Unit::Never` empty-body arm); C `Src/pangen2.c:318-324` (`_:never_template:_` injection) + `:434/:441` (`VERI`/`claimnr`).
- **Resolution:** ported C's actual mechanism. When `separate == 1` and the lowered program has no claim, the port appends a synthetic `Unit::Never` named `_:never_template:_` with an EMPTY body (C's `s->minel = -1`) and adjusts facts exactly as C's `mk_rdy`+`fproc` do: `has_claim = true` (→ `VERI` + the claim block), `claimnr = tn` (the template's proctype number = the next `tn`), `nr_rdy += 1` (→ `VERI np_ = nrRdy`), while `nclaims` stays 0 (→ `#define NCLAIMS 0`). `spin_flow` builds a bare empty sequence for the empty Never body (no `-end-`/`Stop`, `maxel == 0`, `last == None` → `_nstates{tn} 0`/`_endstate{tn} 0`); everything else (P-struct, `procname[]`/`Btypes[]`, extern stubs, `ini_claim`/`step_claim` glue, the walk-skip) is the SAME shared path a real claim takes under `-S1`. Byte-exact per `separate_s1_model_side_matches_oracle` (new `s1_noclaim`/`s1_noclaim_multi` cases) + a 16-shape + 7-edge-case out-of-band sweep (bare/init/struct/hidden/remote/arrays/mtype/dstep/atomic/multiproc/rv-chan/priority/timeout/unless/for/if + trace/notrace/c_code/c_state/types). The parser rejects a real `never {}`, so an empty Never body is uniquely this synthetic template — no default-path (`separate==0`) exposure.
- **Exit criterion:** the intended workflow links — a no-claim `pan_s.*` (S1, template reserves the claim slot) + a real claim's `pan_t.*` (S2) compile+link with `cc -fcommon` into a working verifier (byte-exact with the oracle both sides). A no-claim S1 + no-claim S2 does NOT link (undefined `reached2`/`src_ln2`/`src_file2`, the np_ demon tables) — but the oracle's OWN output fails identically, so this is a faithful SPIN property, not a port defect.
- **Review (2 independent worktree agents, both CLEAN — no byte-divergence, no regression):** (1) byte-divergence/regression focus: 60+ no-claim `-S1` shapes byte-exact, facts numbering correct in every shape, default path 50/50, `-S2` no-claim 12/12, `is_empty()` guard proven safe (parser rejects `never{}`/`never{;}`/`never{{}}`; the only empty-body `Never` site is the template). (2) integration/link focus: 38+ shapes + 24/24 Examples + 39/39 golden byte-exact, 5 link scenarios (real claims A/B/C/L/F link in and FIND their violations, proving the template only reserves the slot), the `nclaims==0 && has_claim==true` combination confirmed safe at every `nclaims>1` guard site. Two nits fixed (a `t0` binding tidiness, an off-by-one test comment). Pre-existing non-A2 note (both flagged): a no-runnable-process model under `-S1` — the oracle late-`fatal`s ("no runable process", pangen2.c:675) leaving a *dangling partial* `pan_s.c`, while the port rejects cleanly with no artifacts (its established policy, verdict-equivalent); A2 *improves* alignment here (pre-A2 = `Unsupported`, now the oracle's exact error class, modulo the B6 file:line prefix).
- **Risk:** None. Off unless `-S1`; the empty-Never path is unreachable on the default path.

#### A3 · `return <expr>` inside an inline-with-return-value — **DONE 2026-07-28 (commit `d64d0b6`)**
- **Location:** `crates/spin-parser/src/stmt.rs` (`inline_call` rval param, `varref_led_stmt` dispatch, `Tok::Return` rewrite, `step` `pending_return_loc`), `crates/spin-parser/src/lib.rs` (`inline_rval` stack, `return_inline_ctxs`), `crates/spin-ast/src/unit.rs` (`Program.4`), `crates/spin-pangen/src/pang.rs` (`k` gate); C `return_statement` `Src/spinlex.c:298-310`, `Src/spin.y:745/751`.
- **Resolution:** ported C's actual mechanism — `x = f(...)` with `return e` rewrites (at parse time) to the assignment `x = e` (the call's l-value target). NOT control flow: code after runs, multiple returns re-assign, generated code is a plain assignment (no new codegen). The assign takes the call-site line (C's `nn(h, ASGN, h, n)`); C's `lookup("rv_")` k-bump is ported via `Program.4` → the empty `#ifdef VAR_RANGES` block. `Stmt::Return` was removed from the AST (C never yields a RETURN node). Invalid returns (plain-call inline; bare top-level, which C SEGFAULTS on) are rejected cleanly at parse time (C4). Byte-exact per `a3_inline_return_rval` (gen, 5) + sim probes; adversarial review (self, after both agents flaked) verified 11 valid shapes byte-exact incl. array/struct l-value, two-returns-in-if, rv_-in-init, nested rval, multi-line line attribution.
- **Residual:** the sole edge is C7 (a `L: return` inside the inline expands to `{ L: x=e }` — a labeled statement in a block — which C rejects via a general W18 rule the port doesn't yet apply; PRE-EXISTING, independent of A3, see C7).

#### A4 · Per-channel `Q{n}` message structs / per-channel `Docase` arms — **RESOLVED 2026-07-28 (both comments were STALE; the code emits them)**
- **Location:** `crates/spin-pangen/src/panh.rs` `tail` (queue structs) + `crates/spin-pangen/src/pang.rs` `genconditionals` (Docase arms); C `Src/pangen1.c:1381-1418`, `Src/pangen2.c:897-964`.
- **Resolution:** confirmed by direct read + oracle: `panh::tail` emits one `typedef struct Q{qid}` per queue (reverse-qid `qtab` order) + the generic `Q0`, and `genconditionals` emits the per-channel `Docase` arms (top-level chans) and `walk2_struct` `done_case` arms (struct chan fields), iterating `all_names`. Both were byte-exact all along (corpus 78/78 on pan.h with channel-bearing models). The two "not yet emitted / deferred" comments were stale and are now corrected.
- **Risk:** None.

#### A5 · Nested struct-**array** field whose element type has a `chan` field — **RESOLVED 2026-07-28 (audit claim was STALE — feature already ported)**
- **Location:** `crates/spin-pangen/src/pang.rs` `walk_struct_iniv`; C `Src/structs.c:313/342/442`.
- **Trigger:** `typedef T { chan c = [1] of {int} }; typedef U { T arr[2] }; U u;` — a struct field that is itself an array of structs carrying a chan field, with per-element queue materialization.
- **Resolution:** the audit's "silent divergence" claim was **wrong** — it was written from the stale `has_struct_array` comment + `walk_struct_iniv` alone. The per-element `cpnn` Nid/queue mechanism was **already ported at M7.5b**: `struct_field_chan_nids::assign` (the Nid pass) loops `f.nel` for nested struct-array fields, `push_struct_chan_queues` (the qid pass) loops `f.nel`, and the INIV/LOGV/walk2_struct/c_struct walkers all loop `nel`. Proven byte-exact on all six generator artifacts by the new `a5_nested_struct_array_chan_matches_oracle` probe (6 cases incl. the highest-risk NEVER-TOUCHED global, verified non-vacuous: the oracle emits per-element `addqueue(...,1,0)`/`addqueue(...,2,0)` + `q_cond` arms + c_chandump), and on the simulator by `a5_nested_struct_array_chan_never_touched_dump`/`_partial_dump` (dump-time `ini_struct` materialization of a never-referenced global). The stale `pang.rs` comment (F4) was corrected.
- **Risk:** None. No silent divergence exists; the shape is now pinned by dedicated probes on both the generator and simulator sides.

#### A6 · Comma-group struct-channel `Nid` reversal — **FOUND & FIXED 2026-07-28 (surfaced by the A5 adversarial review — a genuine pre-existing byte-divergence)**
- **Location:** `crates/spin-pangen/src/pang.rs` `struct_field_chan_nids::assign` Phase 1; `crates/spin-sym/src/structs.rs` `Field::group`/`lower_fields`; C `Src/structs.c:335-342` (`cpnn`).
- **Trigger:** two or more `chan` fields in ONE comma-separated declaration inside a typedef (`typedef T { chan a, b }`), poll-referenced (`nfull(t.a)`/`nempty(t.a)`) — including inside a nested struct-array element (the A5 shape). NOT the corpus: every corpus typedef declares one chan per line.
- **Bug:** C's `cpnn` assigns per-instance channel `Nid`s in POST-order over the cloned field list (recurses `->rgt` before assigning the node's Nid), so within one comma group the fields REVERSE (`chan a, b` → `a`>`b`), while separate declarations stay forward. The port's Phase 1 iterated the flattened field list forward, emitting the wrong `q_cond` `Done_case` `case N:` label in pan.c. **Byte-only, verdict-equivalent** (both reviewers confirmed: `q_cond` dispatches on the clone Nid, but `t->qu[i]` derives from the template Nid via `getNid`, so for struct fields these arms are unreachable in BOTH oracle and port). Still fixed for byte-fidelity (four pillars: port C's real mechanism).
- **Fix:** added `Field::group` (the comma-group index, set in `lower_fields`); Phase 1 now iterates groups forward and reverses chan Nids within each group, mirroring `cpnn`. Pinned by `struct_chan_comma_group_nid_matches_oracle` (4 cases: partial/full/mixed/nested-array). Full suite ALL CHECKS PASSED.
- **Risk:** None (fixed + pinned).

---

### 2.B — Flag-gated / rare-valid diagnostic residuals (pan.* byte-exact; a stdout/gen.txt line or exact reject text diverges)

These are all cases where the generated `pan.*` (and, where relevant, the
verifier verdict) are byte-exact, but a diagnostic *message* or its *ordering* or
its *exact reject text* diverges. Zero valid-input pan.* exposure.

#### B1 · W14 — "unless in d_step (ignored)" warning not emitted — DOCUMENTED-RESIDUAL — **P2**
- **Location:** `crates/spin-pangen/src/lib.rs:383`, `crates/spin-pangen/src/dstep.rs:201,540`; C `Src/flow.c:1128` (printf, AST line) + `Src/dstep.c:214` (`non_fatal`, codegen-walk lineno).
- **Trigger:** any `unless` inside a `d_step`. pan.* already byte-exact (M7.5f).
- **Close:** the `dstep.c:214` half fires at a codegen-walk `lineno` (a lexer/codegen artifact not in the AST — a 3-line file reports line 4) and co-occurs with the `flow.c:1128` printf, so partial closure mismatches. Needs C's codegen `lineno` threading. `TIER4-PLAN.md` W14.
- **Risk:** None to pan.*; diagnostic-only.

#### B2 · W15 — `else`+i/o `saw`/`near` suffix for `;`-separated `::`/`for`/`skip` — SCOPED — **P2**
- **Location:** `crates/spin-parser/src/diag.rs` (`nn_suffix`); `FOUND_DIVERGENCES.md` (the one live entry); C `Src/flow.c:433` (`if_seq`), `non_fatal`'s `if (yychar>0)`.
- **Trigger:** `else` beside channel i/o in one selection, followed by `;` then `::`/`for`/`skip`. Base diagnostic byte-exact; only the trailing lookahead suffix diverges. The `yytext` half is now byte-exact (Tier-4 raw-text fix); the `yychar` half remains.
- **Close:** model bison's exact reduction-point lookahead (recursive-descent `peek` ≠ yacc `yychar`).
- **Risk:** None to pan.* or run result; discouraged construct only.

#### B3 · W16 — array `={list}` non-`init_ok`: multi-occurrence count + LIFO order — SCOPED — **P2**
- **Location:** `crates/spin-flow/src/build.rs:788` (`FlowGraph::warnings`; comment "deferred to M7.5d" is stale — the *single-occurrence* warning IS ported); C `Src/pangen2.c:3170`.
- **Trigger:** two or more `byte a[N] = {list}` at non-`init_ok` positions. Single occurrence byte-exact; the per-`putstmnt` re-emit count and LIFO walk order diverge (also cross-proctype grouping, `lib.rs:391`).
- **Close:** thread a diagnostic collector through the codegen walk.
- **Risk:** None to pan.*.

#### B4 · W17 — Local `c_state` array-init warning — SCOPED (not diagnostic-only) — **P2→P1 latent**
- **Location:** `crates/spin-pangen/src/cstate.rs:356-357`; C `Src/spinlex.c:484`.
- **Trigger:** a Local `c_state` with a malformed array init. **Not** diagnostic-only: the underlying **pan.* for a Local c_state array-init also diverges** (a pre-existing embedded-C Local-member gap). The warning is moot until the pan.* gap is closed first.
- **Close:** close the Local c_state pan.* gap, then the warning.
- **Risk:** Low (no corpus/fuzzer hit), but note this is a latent *pan.* divergence, not purely a diagnostic — see also cstate.rs:288-296 (`-S2` global c_state extern block unmodeled).

#### B5 · W18 nottop-6 — label on a do/if option (a WARNING, not a fatal) — SCOPED — **P2/P3**
- **Location:** `crates/spin-flow/src/model.rs:226`; C `close_seq` `Src/flow.c` nottop==6.
- **Trigger:** a label placed on a do/if option. C emits a warning and continues; the port is silent (the fatal placed-incorrectly family, nottop 1–5, IS handled byte-exact).
- **Close:** a distinct warning-continue path (`flow.warnings` + `branch_options` detection, no reject).
- **Risk:** None to pan.*.

#### B6 · `spin -a` NonFatal rejects omit C's `<file>:<line>` prefix — SCOPED (broad) — **P2/P3**
- **Location:** the whole `spin -a` fatal family (`crates/spin-pangen/src/lib.rs` Display + `check_fatals` + flow NonFatal + `first_unknown_label`); C prints `spin: <file>:<line>, Error: <msg>`.
- **Trigger:** any invalid input that the generator `fatal`s on. The port prints `spin: Error: <msg>` (no file:line). `spin -n` is already byte-exact; only `-a` lacks the prefix, and no `-a` byte-exact reject-text gate exists.
- **Close:** thread each fatal's exact line/file (some are codegen-time).
- **Risk:** None to pan.* (these are rejects); reject-text fidelity only.

#### B7 · `-S1`/`-S2` "incompatible with separate compilation" — reject text residuals — DOCUMENTED-RESIDUAL — **P2 (flag-gated)**
- **Location:** `crates/spin-pangen/src/lib.rs:187-200,453,472`; C `Src/main.c:1371-1408`.
- **Trigger:** a claim with i/o / side-effecting assign / `timeout` under `-S1`/`-S2` (correctly rejected, B-class). The exact 2-line stdout (`spin: never, saw …` + `Error: … near '<kw>'`) and the rare `Ntimeouts && Etimeouts` timeout exception are not reproduced (rejects with the core message).
- **Close:** reproduce the exact 2-line stdout + the timeout exception.
- **Risk:** None (invalid input under a flag).

#### B8 · `-S2` allowed-poll "also polls channel '<c>'" warning — DOCUMENTED-RESIDUAL — **P2 (flag-gated)**
- **Location:** `crates/spin-pangen/src/lib.rs:190-200`; C `Src/main.c:1386-1396`.
- **Trigger:** a claim under `-S2` that polls a channel (`len`/`full`/`ch?[…]`). C warns (non-uniformly: explicit-never body polls warn before echoes; `ltl len` warns after its echo; `ltl full` doesn't warn) — a partial port would be a hack, so deliberately unported. `pan_t.*` byte-exact regardless.
- **Close:** port both per-source warning mechanisms faithfully.
- **Risk:** None to pan_t.*.

#### B9 · `-m` xs-tag warning source-ordering — DOCUMENTED-RESIDUAL — **P2 (flag-gated)**
- **Location:** `crates/spin-ast/src/parsewarn.rs:77`, `crates/spin-pangen/src/lib.rs:401`; C `Src/sym.c:354`.
- **Trigger:** an `xs`-tagged channel under `-m`. The warning is emitted, but its placement relative to the `parse_time_warnings` + `program.2` diagnostic groups can diverge (no gate combines them).
- **Close:** unify the diagnostic ordering side-table.
- **Risk:** None to pan.*.

#### B10 · `-S2` + provided proctype: dangling `put_pinit` provided cases — DOCUMENTED-RESIDUAL — **P2 (flag-gated)**
- **Location:** `crates/spin-pangen/src/pant.rs:285`; C `Src/pangen1.c` put_pinit provided path.
- **Trigger:** a `provided(...)` proctype + claim under `-S2`. C emits dangling put_pinit provided cases (a claim isn't `Addproc`'d under S2); the port emits none.
- **Close:** mirror C's dangling-case emission.
- **Risk:** Low (flag-gated corner).

#### B11 · gen.txt warning ordering (enabled/pc_value/chan-decl before a program.2 diagnostic) — DOCUMENTED-RESIDUAL — **P2**
- **Location:** `crates/spin-pangen/src/lib.rs:401` (ltl-echo/gensrc interleaving) + `PENDING-WORK.md` §W10/W2 residuals; parse-warning vs `program.2` order.
- **Trigger:** a parse-warning (enabled/pc_value/chan-decl) that precedes a `program.2` diagnostic in source order emits after it. gen.txt-only, a net improvement over pre-M6.
- **Close:** record nn-warnings on `program.2` in reduction order (a diagnostic-stream refactor).
- **Risk:** None (gen.txt-only).

#### B12 · mtype `= {a, b, a}` duplicate name — DOCUMENTED-RESIDUAL — **P3 (invalid-adjacent)** — **NEW-in-code (only in old memory, not PENDING-WORK)**
- **Location:** `crates/spin-ast/src/mtype.rs:48-54` (`add`); C `Src/spin.y` `nlst` + `sym.c:436-444`, the `name appears twice` non_fatal.
- **Trigger:** a duplicated mtype name. C keeps a list node per source occurrence → an extra `printm` case for the dup **plus** a "name appears twice" non_fatal. The port *drops* the dup, so a malformed model's `printm` omits that case AND the diagnostic is missing.
- **Close:** keep list nodes per occurrence (complicates value/position numbering for well-formed lists) + emit the non_fatal.
- **Risk:** Low. Malformed input, no corpus.

---

### 2.C — Invalid-input lenience (port accepts, or mis-renders the reject for, input the oracle `fatal`s on)

Bailing/rejecting is *correct* for the vast majority of invalid input (the
FATAL-MATCH family in `pang::check_fatals`, `spin-flow::Fatal`, and the parser —
all cite their Src lines and were validated in Tier 1). The items below are the
*residual* invalid-input corners the port does **not** yet reject exactly like C.

#### C1 · goto-chain depth > 32 ("infinite goto loop") — DEFERRED — **P3**
- **Location:** `crates/spin-pangen/src/pant.rs:1216-1222` → returns `None` (treats the goto as non-firing). C rejects an infinite goto loop upstream.
- **Trigger:** a cycle of goto jumps deeper than 32. Port emits a partial prefix instead of C's fatal (codex-review MAJOR, zero-corpus).
- **Close:** port C's goto-cycle fatal. **Risk:** Low (invalid input).

#### C2 · double-entry recv `q?x,x` (non-scalar / eval path) — DEFERRED — **P3**
- **Location:** `crates/spin-pangen/src/putstmnt.rs:1417`; C fatal on a double-entry recv. (The *scalar* case `c?v,v` IS rejected byte-exact via `recv_dup_fatal`, W4.)
- **Trigger:** the broader double-store recv shape at the putstmnt level. Not ported (the scalar W4 reject covers the common case).
- **Close:** extend the reject to the putstmnt path. **Risk:** Low.

#### C3 · `cross_dsteps` — jump into a d_step sequence — DEFERRED — **P3**
- **Location:** `crates/spin-pangen/src/pant.rs:371`; C `cross_dsteps` fatal.
- **Trigger:** a `goto` into the middle of a d_step sequence. C fatals; port does not (codex-review MINOR).
- **Close:** port `cross_dsteps`. **Risk:** Low (invalid input).

#### C4 · `return` outside any inline — DEFERRED (invalid half of A3) — **P3**
- **Location:** `crates/spin-pangen/src/pant.rs:528` (bails to empty); C `fatal("return statement outside inline")`.
- **Trigger:** a bare `return` in a proctype. C rejects; port emits a partial prefix.
- **Close:** reject when `Stmt::Return` is not in an inline-rval context (pairs with A3). **Risk:** Low.

#### C5 · `active[n]` with a non-const/undeclared count — DOCUMENTED-RESIDUAL — **P3**
- **Location:** `crates/spin-ast/src/unit.rs:65-68` (`active_count` defaults an unfoldable count to 1); C `fatal`s on an undeclared/non-const NAME. (The const-fold path IS handled — `active[0]`/`[1-1]`/`[Z]` under W3.)
- **Trigger:** `active[undeclared] proctype`. Port assumes 1 runnable; C rejects.
- **Close:** reject the unfoldable-non-const case. **Risk:** Low.

#### C6 · `enabled(_pid)` / `pc_value(_pid)` in a local process init — DOCUMENTED-RESIDUAL — **P3 (sim)**
- **Location:** `crates/spin-sim/src/sim.rs:226`; C fatal (line 0).
- **Trigger:** `enabled(_pid)` in a local var init during process startup. A line-only divergence on invalid input in an exotic spot.
- **Close:** reproduce C's line-0 fatal exactly. **Risk:** Low (invalid input, sim only).

#### C7 · A labeled statement inside a `{ }` block — DOCUMENTED-RESIDUAL — **P3 (W18-family)** — **NEW (found by the A3 review, 2026-07-28)**
- **Location:** the parser's label-placement check (W18 nottop, `crates/spin-flow`); C `close_seq` nottop "label placed incorrectly".
- **Trigger:** `{ L: x = 5 }` — a label on a statement nested inside a plain `{ }` block (not the top of a proctype body). C rejects (`label L placed incorrectly / instead of "{ Label: statement ... }"`); the port accepts. PRE-EXISTING and independent of A3, but A3 surfaces it: `L: return e` inside an inline expands the body to a block `{ L: x=e }`, hitting exactly this case. (`L: x=5` at the top level of a body IS accepted by both.)
- **Close:** extend the W18 nottop label-placement check to reject a label inside a nested block (a Tier-4 W18 extension, same family as B5's nottop-6). **Risk:** Low (invalid input; the port never emits wrong bytes — it accepts a malformed model).

---

### 2.D — Test / harness coverage holes

These do not change any output; they weaken the safety net (a future regression
in an unexercised area could go undetected).

#### D1 · Simulator fuzzer not wired into `run-tests.sh` — **RESOLVED 2026-07-28 (commit pending)**
- `tools/oracle/sim_fuzz.sh` is now wired as an opt-in lane (step 6b, `SIM_FUZZ_N=100 ./run-tests.sh`), modeled on the gen_fuzz lane: parses `FUZZ: M/N match`, FAILS on any mismatch, skips cleanly without the oracle/python3. Default OFF (keeps the default run fast), like `SIM_SEEDS`/`THIRDPARTY_GEN`. Validated 60/60 match at N=20×3.

#### D2 · Inline fuzzer not wired into `run-tests.sh` — **RESOLVED 2026-07-28 (commit pending)**
- `tools/oracle/inline_fuzz.sh` is now wired as an opt-in lane (step 6c, `INLINE_FUZZ_N=40 ./run-tests.sh`): parses `INLINE FUZZ: M/N match`, FAILS on any mismatch, skips cleanly without the oracle/python3. Default OFF. Validated 49/49 match (1 oracle-rejected) at N=10×5. The `gen_fuzz` generator still emits no inlines, so this lane is the inline expander's only differential coverage.

#### D3 · Default suite compiles/runs no verifier — TEST-GAP — **P4**
- Stage J (`VERIFY_PAN`), search-mode variants (`VERIFY_PAN_VARIANTS`), and trail replay (`VERIFY_TRAIL`) are all opt-in. A plain `./run-tests.sh` verifies pan.* *bytes* but never confirms the generated C builds and verifies (gen_fuzz diffs artifacts only, does not compile). Verdict-equivalence is only proven when `VERIFY_PAN=1`.

#### D4 · Third-party corpus + multi-seed sim are opt-in — TEST-GAP — **P4**
- `THIRDPARTY_GEN=1` (albl + futexes) and `SIM_SEEDS=...` are not run by default. Regression against real-world models / extra seeds is only caught in the full gate.

#### D5 · Source-only checkout runs almost no differential gates — TEST-GAP — **P4**
- `stagek_oracle`, `metamorphic_oracle`, `multi_seed_sim`, `trail_replay`, `gen_fuzz`, both LTL fuzzers, and `thirdparty_gen` **all skip silently** when the oracle binary is absent. On a checkout without `Src/spin`/`tools/oracle/spin-oracle`, `cargo test` runs only the checked-in goldens (`corpus_sim/pp/gen/lex/parse/sym/flow`, `synthetic_corpus` (9), `panh_section`, `panc_section`, LTL `golden`).

#### D6 · Several `corpus_*` gates are non-differential — TEST-GAP — **P4**
- `corpus_lex.rs` / `corpus_parse.rs` are *coverage ratchets* ("N models tokenize/parse without error", FLOOR=78), not byte-differential (no oracle token/AST dump). `corpus_sym.rs` / `corpus_flow.rs` are "must-not-panic" smoke tests. Only `corpus_gen`/`corpus_sim`/`corpus_pp` are truly differential.

#### D7 · gen.txt diagnostics partly excluded from the fuzzer — TEST-GAP — **P4**
- `gen_fuzz.sh` strips two diagnostics before diffing gen.txt (`cannot use an array list initializer here`, `dubious use of 'else' combined with i/o` — i.e. W16/W15). `stagek_oracle.rs` and `metamorphic_oracle.rs` diff only the 6 pan.* (not gen.txt). So gen.txt fidelity is gated only by `corpus_gen` (78 fixed models) + stagek's `missing_diagnostics_match_oracle`.

#### D8 · Generator fuzzer steers away from many constructs — TEST-GAP — **P4**
- `genmodel_gen.py` never emits: inlines (at all), chan fields inside typedefs, remote-ref loop bounds, `run` of a struct param with an array field (invalid), nested for/select reusing the same control var, and (unless knobs are ON) embedded-C / for-in-array / priority / unless. The four `GENFUZZ_*` knobs are OFF by default (forced ON only in `run-tests.sh` step 6). A bare `gen_fuzz.sh` therefore exercises far less than the canonical run.

#### D9 · Simulator fuzzer steers away from most corners — TEST-GAP — **P4**
- `genmodel.py` (sim side) explicitly avoids struct/typedef, for-in, channel select/priority, STDIN, c_code/c_expr bodies, `%e` mtype edge cases, rendezvous timing races, `unless`, and all scheduling nondeterminism (multi-proc uses only atomic printf bursts). Its stated intent is "exercise the common paths, not the corners." So simulator behaviour on those corners is pinned only by the fixed corpus + stagek probes.

#### D10 · Stage-J variants sample only 6 models & are self-described tautological — TEST-GAP — **P4**
- `compile_verifier_variants.rs` (`-DSAFETY/-DBFS/-DBITSTATE`) samples 6 models, is non-gating, and is "largely tautological on the byte-exact corpus" (identical pan.c on both sides). Value = compile-mode smoke only.

#### D11 · Trail-replay corpus lane skips all claim models — TEST-GAP — **P4**
- `trail_replay_corpus_matches_oracle` skips every never/ltl/trace model (safety-path only); 20 of ~36 corpus models skipped. Consistent with the `-t` claim-trail scope-out (E-class / A-adjacent), but means claim-trail replay is untested by construction.

#### D12 · A third-party model dir is not gated — TEST-GAP — **P4**
- `tests/thirdparty/report/` (21 `.pml`/`.prm` models) has no `manifest.tsv`, so `thirdparty_gen`'s `corpus_dirs` does not pick it up — those models are present but ungated.

#### D13 · The three `spin-cli` differential tests are `#[ignore]` stubs — TEST-GAP — **P4**
- `crates/spin-cli/tests/differential.rs:31/37/43` (`differential_pp/_sim/_gen`) shell out to a `target/release/spin` CLI that is a placeholder; ignored "reached at Phase 6/7/8". They do not exercise the real CLI (because there isn't one — §E1).

---

### 2.E — Out-of-declared-scope structural gaps (never claimed; listed for completeness)

The port targets `spin -a` generation and `spin -n`/`-t` simulation via library
APIs. The following whole capabilities are simply absent. None is a regression;
they bound "what a drop-in `spin` binary would still need."

#### E1 · No real CLI / option parser / `spin -V` parity — UNIMPLEMENTED — **P5**
- **Location:** `crates/spin-cli/src/main.rs` (12 lines; prints only `Spin Version 6.5.2 -- 18 September 2025`). C `main()` parses ~40 option letters (`Src/main.c:900-1047`).
- **Trigger:** running the port as a `spin` binary. All flag parsing, file-argument handling, `spin` with no args, exit codes, and version/usage banners are absent. Every differential probe bypasses the CLI and calls `generate`/`simulate*` directly.
- **Close:** a `main.c`-faithful arg parser dispatching to `GenOpts`/`SimOpts`. The mechanism surface (GenOpts/SimOpts) exists; only the driver is missing.

#### E2 · No MSC / message-sequence-chart output (`-M`, `-c` columns) — UNIMPLEMENTED — **P5**
- **Location:** `crates/spin-msc/src/lib.rs` (empty). C `columns` (`Src/main.c:907` `-c`, `:929` `-M`), the column/MSC renderer.
- **Trigger:** `spin -c` (column trace) / `spin -M` (PostScript MSC). Entirely unimplemented.

#### E3 · No verbose/interactive/utility simulator display flags — UNIMPLEMENTED — **P5**
- **Location:** `SimOpts` (`crates/spin-sim/src/lib.rs:26-38`) carries only `m_loss`, `s_trail`, `ntrail`, `trailfile`. Absent: `-v` (verbose, `main.c:1021`), `-g`/`-l` (global/local var values each step, `:918`/`:928`), `-p`/`-pp` (all statements, `:939`), `-i`/`-I` (interactive / inline-only, `:920`/`:921`), `-b` (no-print), `-B` (no-wrapup), `-j`/`-J` (jumpsteps / java order), `-h` (seedy), `-q` (queue-empty end state).
- **Trigger:** any non-default simulator display/interaction mode. The port emits the default `-n` trace only.
- **Note:** the `-t` guided-trail verbose (`-v`) per-step trace is specifically scoped in `crates/spin-sim/src/trail.rs` (needs `comment()` — the statement-text renderer).

#### E4 · No `-t` never-claim / acceptance-cycle trail replay — SCOPED — **P5 (A-adjacent)**
- **Location:** `crates/spin-sim/src/trail.rs:118` (`-t replay of never-claim trails is not yet supported`), `:131` (`acceptance-cycle trails … not yet supported`); C `guided.c` `-2`/`-1` records.
- **Trigger:** replaying a `.trail` produced by a verifier run that found a claim/liveness violation (a `-2 start_claim` or `-1 cycle` record). Default (non-claim) `-t` replay IS done and byte-exact; permuted trails (`-5..-8`) ARE handled. Both scoped arms emit a clear "not yet supported" note and stop (never wrong bytes).
- **Close:** `start_claim`/`Have_claim` pid-shift + `Never claim moves to line N [comment]` output (needs `comment()`, shared with E3's verbose).

#### E5 · No utility / preprocessing / AST-export flags — UNIMPLEMENTED — **P5**
- Absent: `-d` (dumptab symbol-table dump, `main.c:910`), `-A` (export_ast, `:902`), `-C` (Caccess channel-access info, `:906`), `-e`/`-L` (never-claim product / strict, `:913`/`:927`), `-f`/`-F`/`-N` (LTL formula/file / never-from-file from the command line, `:916`/`:914`/`:931` — the port parses in-model `ltl{}`/`never{}` only), preprocessor control `-D`/`-E`/`-U`/`-P` (`:908`/`:911`/`:1018`/`:936` — `spin-pp` handles cpp but not these CLI knobs), `-Z` (preprocess-only), `-X`/`-x`/`-Y` (xspin GUI hooks), `-O` (old_scope_rules), `-W` (norecompile), `-T` (notabs).
- **Close:** each is a distinct feature; most are low-value for a verification-focused port.

#### E6 · Embedded-C is printed, not executed/semantically modelled — DOCUMENTED (by design) — **P5**
- **Location:** `crates/spin-ast/src/stmt.rs:7` (comment "c_code/c_expr not yet modelled" — partly stale: the *codegen* IS ported, §3.5). C only *prints* c_code on `-n`/`-t` replay too (`guided.c:128-137`).
- **Trigger:** a model whose behaviour depends on embedded-C side effects. The port (like C on replay) prints the fragment and warns `c_code fragments remain uninterpreted`; it does not execute it. This matches C's simulator behaviour, so it is faithful for `-n`/`-t`, but the fragments are never interpreted (a fundamental sim limitation shared with the oracle).

---

### 2.F — Stale / contradictory comments (no behavioural gap, but misleading — recommend cleanup)

Verified against live code; each is a comment describing a state that no longer
holds. Listed because they actively mislead a reader auditing "what's left."

| # | Location | Comment says | Reality |
|---|----------|--------------|---------|
All seven **FIXED 2026-07-28** (docs/dead-code cleanup commit; each verified against
current code before rewriting). F2 additionally *deleted* the dead `set_nextlab0`.

| # | Location | Comment said | Fix applied |
|---|----------|--------------|-------------|
| F1 | `crates/spin-pangen/src/pant.rs:28-31` | "Still gated (bail): d_step (WIP), random recv `??`, poll-into-var statement, STRUCT-typed send/recv args, unless, never-claim reporting" | Rewritten: d_step (W9), all recv modes (pant.rs:508-516), unless (W9) are handled; the still-gated items are whole-STRUCT send/recv args (model-level `seq_has_struct_chan_arg`, live at pant.rs:143) and `Stmt::Return` (A3). |
| F2 | `crates/spin-pangen/src/putstmnt.rs:394` | "NextLab[0] … set by the blocking-sel bailout … not yet wired" | `set_nextlab0` was genuinely DEAD (no callers; `push/pop_nextlab` are used) — **deleted** it + the misleading comment. |
| F3 | `crates/spin-pangen/src/pant.rs:522-524` | "c_code INSIDE a d_step needs the GenCode plunk form — gate that out via `dstep_has_c_code`" | Rewritten: `Stmt::CCode => true` unconditionally; c_code-in-dstep handled via dstep GenCode. (`dstep_has_c_code` doesn't exist.) |
| F4 | `crates/spin-pangen/src/pang.rs` `walk_struct_iniv` | "Still bails: struct array whose element type has a chan field (`has_struct_array`)" | Fixed in the A5 commit — feature fully ported, byte-exact; no bail exists. See A5/A6 (RESOLVED). |
| F5 | `crates/spin-flow/src/build.rs:788` | "the warning is deferred to M7.5d" (array `={list}` non_fatal) | Rewritten: single-occurrence warning IS ported (M7.5d); only multi-occurrence count/order remains (W16/B3). |
| F6 | `crates/spin-pangen/src/dstep.rs:201,540` | reference "M7.5d" as pending | Relabelled to the W14 residual (B1), still open (M7.5d is closed). |
| F7 | `crates/spin-ast/src/stmt.rs:7` | "Embedded-C statements (c_code/c_expr) are not yet modelled" | Rewritten: `Stmt::CCode` codegen IS ported (§3.5); only semantic execution is absent (E6). |

Additional stale doc lines already noted in `PENDING-WORK.md` §"Doc-staleness" and
confirmed here: `spin-sim/src/ltl.rs:31` is the generic `Err(_) => formula.clone()`
(the pc10 `337` hack is gone); `panh` header prose claiming "pan.h 28/78" is stale
(`FLOOR_PAN_H = 78`).

---

## 3. CLOSED since the docs (or comments) said otherwise — reconciliation

Items that older docs/comments list as OPEN/SCOPED but the code at HEAD now
handles. Do **not** chase these.

| Was tracked as open/scoped | Where | Actual state at HEAD |
|---|---|---|
| **d_step × unless fan-out** (W9) incl. head-wrapped (W9-tail) | REMAINING-WORK §3.4-tail, pant.rs:28 comment | **CLOSED byte-exact** (dstep.rs putcode; probes `dstep_*`). pant.rs comment stale (F1). |
| **Random `??` recv / poll-into-var** | pant.rs:28 comment, REMAINING-WORK §3.2 | **CLOSED** (d296249); `stmt_supported` accepts all recv modes (pant.rs:508). |
| **Struct-field channels** (§3.6) | pant.rs:1797 comment cluster, 8e13 memory | **CLOSED** (42080e4 + chan-array follow-up); per-instance queues. |
| **for/select remote bounds** (M7.5e) | REMAINING-WORK §3.9, 8e13 memory "for bails clean" | **CLOSED byte-exact** (0e05f8f); only `d_step{for(…@L…)}` leaks (family-wide C fatal, C-class). |
| **`patterns`/pc10 LTL render** | REMAINING-WORK header "LIVE CORPUS BLOCKER" | **CLOSED**; ltl.rs:31 generic, hardcoded 337 gone. |
| **`has_struct_array` bail** | REMAINING-WORK §3.6/§3.13, pang.rs comment | **Gate removed** (M7.5b). But see A5/F4 — the *feature* for the deep-nested shape is still unported and now silent, not bailed. |
| **W19/W20/W21/W22 inline parse-time expansion** | INLINE-PARSETIME plans, W10/W2 review | **CLOSED** (parse-time in-scope expansion M0-M8); structural-subst machinery deleted. W21 undeclared-var *reject* still SCOPED (C-adjacent). |
| **W23 / W18 label diagnostics** | Tier-4 plan | **CLOSED byte-exact** (d00b4eb). |
| **`-m`, `-o1/-o2/-o3/-o4`, `-S1`/`-S2`, `-t` (default)** | FINISH-PORT/REMAINING "out of scope without a flag" | **DONE** (Tier 5 T5.1-T5.6). The "out of scope by design" blocks in `FINISH-PORT-PLAN.md:102` and `REMAINING-WORK-PLAN.md:96` are superseded. |
| **enabled/pc_value outside never claim; %c/%x/%o printf; else+i/o base diag** | FOUND_DIVERGENCES D1-D4 | **CLOSED** (M6.x); only the W15 suffix remains (B2). |
| **M7.5a-f no-corpus §3 corners** (array `={list}`, nested struct-array field, invalid-input fatals, missing diagnostics) | FINISH-PORT M7.5 | **CLOSED/SCOPED** per PENDING-WORK; the surviving pieces are B1-B4, A5, C-class. |
| **c_code-in-d_step bail** | pant.rs:522 comment | **CLOSED** (handled via dstep GenCode); comment stale (F3). |

---

## 4. Recommended next steps (ranked)

Ranked by *risk × value*, honouring the four pillars (Correctness > Simplicity >
Elegance > NO HACKS) and the inviolable "default path stays byte-exact" constraint.

1. **A5 — nested struct-array-with-chan-field.** ✅ **DONE 2026-07-28.** Investigated
   and found the audit claim was STALE: the feature was already fully ported at
   M7.5b (per-element `ini_struct`/`cpnn` loops in every walker + the Nid/qid
   passes). Proven byte-exact by new probes on both the generator
   (`a5_nested_struct_array_chan_matches_oracle`, 6 cases incl. never-touched
   global) and simulator (`a5_nested_struct_array_chan_never_touched_dump`/
   `_partial_dump`); the stale F4 comment was corrected. No silent divergence
   existed. *(No feature port or bail was needed.)*

2. **F1-F7 — comment cleanup.** Low effort, high clarity value: the `pant.rs`
   walker header (F1), the two "not yet wired/M7.5d" labels (F2, F5, F6), the
   c_code-in-dstep gate (F3), and the c_code "not modelled" note (F7) actively
   mislead. A single docs commit; no behaviour change.

3. **A4 — confirm/resolve the per-channel `Q{n}` struct comment (panh.rs:597).**
   Either prove it stale (corpus is 78/78 on pan.h) and delete it, or find the
   real sub-shape and port `genaddqueue`. Cheap to confirm; removes a scary
   comment that tensions with the headline "78/78 pan.h" claim.

4. **A3 — `return <expr>` inside an inline-with-rval.** ✅ **DONE 2026-07-28** (commit
   `d64d0b6`). Ported C's `return_statement` return→assign rewrite (+ the `rv_` k-bump
   via `Program.4`, + the call-site line, + `Stmt::Return` removed) + the C4 reject.
   Byte-exact (11 shapes); only residual is the pre-existing W18 label-in-block corner
   (C7). *(A5/A6/A4/F1–F7 also done — see §2/§3.)*

5. **D1/D2 — wire `sim_fuzz.sh` and `inline_fuzz.sh` into `run-tests.sh`** (behind
   opt-in env vars, like the others). The simulator and the inline expander are
   the two largest subsystems with *no* fuzz coverage in the canonical suite;
   both have historically surfaced real byte-divergences. Test-infra only.

6. **Diagnostic residuals B1-B6, B11 (the W14/W15/W16/W18-6 + gen.txt-ordering
   family).** pan.* already byte-exact, so these are polish. The tractable ones
   are B3/B11 (a diagnostic collector / reduction-order side-table); B1/B2 need
   codegen `lineno` / bison-lookahead modelling (harder, lower value). Batch as a
   "diagnostic-stream fidelity" pass.

7. ~~**A2 — no-claim `-S1` template-never injection**~~ **DONE 2026-07-29** (byte-exact,
   the `_:never_template:_` empty-claim; see §2.A A2). Remaining separate-compilation
   residuals are the `-S2` reject/warning polish (B7/B8/B10) — flag-gated, valid-but-rare,
   low exposure.

8. **C1-C5 invalid-input rejects.** Faithful (reject exactly what C rejects), but
   zero valid-input exposure and each needs its own C-mechanism port. Do
   opportunistically, as a "reject-parity" batch, only after the above.

9. **A1 (`-o5/-o6/-o7`) — leave SCOPED-OUT.** Legacy/niche, disproportionate
   cost; the loud `Error::Unsupported` is the correct behaviour.

10. **E1-E5 structural (real CLI, MSC, verbose/interactive sim, utility flags).**
    Only if the project goal shifts from "faithful library" to "drop-in `spin`
    binary." E1 (the arg parser) is the enabler for everything else and is
    mostly plumbing over the existing `GenOpts`/`SimOpts` surface; E2/E3/E5 are
    each substantial standalone features. Not required for byte-exact fidelity.

---

## Appendix — where each source was reconciled

- **Live worklist:** `plans/PENDING-WORK.md` (2026-07-27) — authoritative; Tiers 1-4 + Tier-5 status.
- **Flag plans:** `plans/TIER5-PLAN.md` (T5.0-T5.6 mechanisms + scope-outs), `plans/TIER4-PLAN.md` (W14-W18/W23 diagnostics).
- **Sim divergences:** `FOUND_DIVERGENCES.md` (W15 the one live entry).
- **Superseded:** `plans/FINISH-PORT-PLAN.md:102`, `plans/REMAINING-WORK-PLAN.md:96` ("out of scope without a flag" — now Tier 5).
- **Rolling memory:** `spin-tier5-cli-flags.md`, `spin-8e13-remote-refs-design.md`, `spin-m75*.md`, `spin-tier4-label-diagnostics.md`, `spin-inline-parsetime-m0-m8.md`.
- **Code (verified at HEAD):** the file:line citations throughout §2 were read directly; the FATAL-MATCH vs GAP classification of every bail site in `spin-pangen`/`spin-flow`/`spin-parser` was confirmed against `Src/*.c` line references.
