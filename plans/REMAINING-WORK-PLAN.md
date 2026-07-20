# Remaining Work Plan: Finish the Faithful C to Rust SPIN `spin -a` + Simulator Port

> **⚠️ The live pending-work tracker is now [`PENDING-WORK.md`](PENDING-WORK.md).**
> This file is retained as REFERENCE: the full gap inventory (§3.x), the exact C
> mechanism references, and the closed-item regression knowledge (§4). Its per-gap
> statuses may lag `PENDING-WORK.md`; when they disagree, `PENDING-WORK.md` and the
> code win.
>
> Originally: single, self-contained gap inventory of every difference between the
> Rust port (`crates/`) and the frozen C oracle (`Src/`, Spin 6.5.2, NEVER modified).

## 0. Pillars, Hard Rules, and Safe Oracle Usage

### The four pillars (in priority order)

1. **Correctness** — byte-for-byte identical to the C oracle across the full
   78-model corpus for `pan.{c,h,t,m,b,p}` and `gen.txt`; the simulator matches
   `spin -n` transition-for-transition. This is non-negotiable and outranks the
   other three.
2. **Simplicity** — the smallest faithful implementation of C's mechanism.
3. **Elegance** — idiomatic Rust; shared mechanisms (not copy-paste per model).
4. **NO HACKS** — port C's *real* mechanism, never a corpus-fit constant, magic
   number, or special-case on a model name. Any change must generalize; prove it
   with a synthetic-oracle test (`./Src/spin -a` on a hand-written probe) and/or
   the differential fuzzer, not just "the 78 corpus still passes."

### Hard rules

- **NEVER modify `Src/`.** It is the frozen oracle (Spin 6.5.2, 18 September
  2025). All truth is derived from it.
- **Ratchet floors only go UP**, and a floor raise ships in a commit **separate**
  from the logic change that earned it (`crates/spin-pangen/tests/corpus_gen.rs`
  `FLOOR_PAN_*` / `FLOOR_GEN_TXT`).
- **DCO sign-off** on every commit (`git commit --signoff`).
- A rendering-only port of a feature that has cross-cutting parse-time flags
  (e.g. `merger`/`dataflow` for remote vars) is a HACK — wire the flags too.
- Prefer porting the mechanism to matching today's output; the corpus is a
  witness, not the specification.

### Safe oracle usage (FOOTGUN — read before running the oracle)

- The oracle silently produces empty/garbage artifacts if `spin -a` is invoked
  with a relative or `$PWD`-derived path from inside a scratch dir where `$PWD`
  doesn't resolve. **ALWAYS pass an ABSOLUTE model path to `./Src/spin -a`.** A
  corrupted run once nearly turned a closable model (ltl_gen) into a bogus
  "deferral."
- `/tmp/cmp.sh <abs-model>` — copies the model to a scratch dir, runs the oracle
  with the real absolute path, dumps Rust artifacts to `/tmp/cmp-rust`, and
  prints per-file `diff` line counts (`pan.c pan.h pan.t pan.m pan.b gen.txt`)
  plus `ORACLE_DIR=`. This is the canonical byte-comparison probe.
- `cargo run -q -p spin-pangen --example dump -- <abs-model> <outdir>` — dumps
  Rust artifacts for a single model without the corpus harness.

### Test commands

- Full suite: `./run-tests.sh` — rustfmt `--check`, clippy `-D warnings`
  (workspace), `cargo test` (all corpus/golden gates: lex/parse/pp/sym/flow/sim
  + LTL golden + gen corpus), then the LTL oracle-differential fuzzer
  (`FUZZ_N=500` x 5 seeds default; `FUZZ_N=0` to skip). Run this after every
  milestone, not just per-crate `cargo test`.
- Generator corpus gate: `cargo test -p spin-pangen --test corpus_gen -- --nocapture`
  (prints `gen corpus pan.X: N/78 match` per artifact).
- Corpus manifest: `tests/corpus/MANIFEST.txt` (78 model paths + 1 comment line).

## 1. Definition of Complete

The port is complete when **all** of the following hold.

1. **Byte-exact generator.** `pan.{c,h,t,m,b,p}` and `gen.txt` are byte-for-byte
   identical to the frozen C oracle for **all 78** corpus models, and every
   `FLOOR_*` in `corpus_gen.rs` is `78`.
2. **Green suite.** `./run-tests.sh` is green (fmt, clippy, all corpus gates,
   sim 78/78, LTL fuzz).
3. **Verifier verdict-equivalence (Stage J).** Oracle- and Rust-generated
   verifiers both compile with `cc -O2`, run, and match verdict plus
   state/transition/atomic-step counts and unreached-block summaries for all 78
   models in the default verifier mode (§5).
4. **Every gap classified.** Each documented deferral / latent gap is either
   (a) closed with a synthetic-oracle test proving generalization, or
   (b) explicitly scoped out because it is unreachable from default `spin -a`
   and the currently implemented CLI/API surface. No silent skips that emit
   plausible-but-wrong bytes remain.
5. **Discipline intact.** No `Src/` changes; floor raises are separate,
   signed-off commits.

### In scope (must be faithful)

- The default `spin -a` **generator**: `pan.{c,h,t,m,b,p}` + the `gen.txt` echo,
  for the full Promela language surface exercised (and reachable) by valid input.
- The **simulator** (`spin -n` random simulation), matching the oracle
  transition-for-transition across seeds.
- The full inline-LTL / `never {}` / `ltl {}` claim pipeline that default
  `spin -a` runs (grammar parse → `recursive`/`comwork` render → `tl_main`
  never-claim translation).

### Out of scope without a new CLI/API flag (do not block completion)

- `separate` / `-S1` / `-S2` separate compilation (`Src/main.c` `separate`
  branches; no Rust flag surface).
- Generation options never set by default `spin -a`: `-m` message loss
  (`Src/pangen2.c:2612`), `-r` rendezvous optimization (`Src/pangen2.c:2622`),
  `-o*` optimizer toggles.
- Verifier compile variants `-DSAFETY` / `-DBFS` / `-DBITSTATE` — valuable
  Stage J follow-ups, but do not gate the default verdict comparison.
- Guided-trail replay (`-t`) and `pan_s.*` / `pan_t.*` separate-compilation
  artifacts (the `512` guided.c visited-marker bit is set only on the `-t` path,
  never `-a`).

Reaching completion means: close **patterns** (the one live corpus miss), stand
up Stage J, then run the Stage-K sweep (§3 no-corpus / deferral entries) to
close or explicitly scope every remaining gap.

## 2. Current Status Snapshot

From `cargo test -p spin-pangen --test corpus_gen -- --nocapture` and the
workspace suite (2026-07-08, after closing `patterns`/`pc10` and standing up
Stage J):

```text
gen corpus pan.{c,h,t,m,b,p}: 78/78 match   (all FLOOR_* = 78)
gen corpus gen.txt:           78/78 match   (FLOOR_GEN_TXT = 78)
sim corpus:                   78/78
LTL fuzz + echo fuzz:         green
Stage J (VERIFY_PAN=1):       verifier corpus default: 78/78 match
```

**The generator is byte-exact on all seven artifacts for all 78 corpus models,
and every generated verifier is verdict-equivalent to the oracle (§5).**
`patterns.pml` (the last render miss) and `ltl_gen.pml` are both CLOSED (§3.1/§4).
Everything remaining in §3 is a no-corpus gap, a documented deferral, or
out-of-scope. **Definition-of-Complete (§1) items 1–3 and 5 are satisfied; item 4
(classify every remaining §3 gap) is the Stage-K sweep — the main open work.**

**Stage-K sweep progress:** §3.4 `unless` (CLOSED, commit 0770078 + d296249
tail-gate), §3.2 random `??` recv (CLOSED, commit d296249), §3.3 remote var in
`ltl {}` (CLOSED, commit a816c8e), §3.8 proctype→proctype remote label ref
(CLOSED, commit c9b8ea7), §3.7 run with struct args (CLOSED, commit 0dc704a). Each
byte-exact vs the frozen oracle via `tests/stagek_oracle.rs` synthetic probes. §3.6
struct-field channels (CLOSED, commit 42080e4 — generator + simulator, per-instance
`qmake`/`addqueue`, send/recv on `foo.c`; struct-array-with-chan-field still bails).
**Classified (no code needed):** §3.9 for/select remote bounds — now CLOSED (M7.5e:
`for` + `select` bounds byte-exact incl. label-on-goto); §3.12 deadvar-mtype — NON-ISSUE (c_globals
skips only `hidden&1`, so both always dump mtype consts); §3.10/§3.11 — invalid
input / sim error-only deferrals (§3.8's mutual-ref probe demonstrated §3.10: C fatals
`saw '@'`, Rust lenient). §3.5 embedded C — the largest feature — is now **CLOSED**
(commits 131e57a/5cad679/33db2ff/b483164, four byte-exact sub-stages: global
c_code/c_decl fragments, c_code statements, c_expr expressions, c_state/c_track
tracked state; 20 synthetic probes + a Stage-J compile+run check). §3.14 explicit
`hidden` variable — **CLOSED** (2026-07-10, commit 75b28ba, 8 probes byte-exact).

**Corpus-scoped completeness vs. true completeness.** DoC item 4 is satisfied *for
the 78-model corpus + every synthetic Stage-K probe*. It is **not** satisfied for all
valid input: the new **third-party HSF-SPIN differential corpus** (`tests/thirdparty`,
commit 5e2fc59 — 35 real-world models diffed against the oracle, ratchet gate
`THIRDPARTY_GEN=1`) found **8 MISMATCHes + 1 RUST-BAIL** on real models, i.e. shapes
the 78-model corpus does not cover. These are catalogued as a prioritized bug backlog
in **`plans/HARNESS-FINDINGS.md`** (bug classes: `merge_in` FSM incoming-count;
struct arg not expanded in channel poll `?[…]`; large-boolean merge render; `logval`
field leading-`_` strip; dead-link `#if 0` blocks; `d_step` `fi;;` empty-statement
panic). None fixed yet.

**Remaining no-corpus corners:** §3.15 scalar decl inline-init when
`initialization_ok==0` — a general WRONG-BYTES gap (undercounts states), mechanism
fully mapped (spin.y:434-485), to port with the fuzzer as the net OR gate to a clean
bail. §3.16 sibling/deep empty blocks + labeled-block-unless (rare/invalid). §3.17 sim
nested-chan warning (sim-diagnostic-only deferral). The earlier "all clean bails"
note was inaccurate: §3.14 (now ported) and §3.15 emit(ted) wrong bytes, not bails.

## 3. The Heart: Exhaustive Gap Inventory

Every remaining gap between Rust and the oracle. Each entry has: **status**
(live corpus blocker / no-corpus gap / documented deferral / out-of-scope), the
exact **C refs** (`Src/file:line`), the exact **Rust refs**, the **faithful
mechanism** to port, and the **exit criterion + synthetic oracle test** that
proves generalization. Gaps already closed are in §4 (kept for regression
awareness). Status classes:

- **live corpus blocker** — a corpus model diffs today because of this.
- **no-corpus gap** — reachable by valid `spin -a` input, but no corpus model
  hits it; must be closed with a synthetic oracle test or left as a clean bail.
- **documented deferral** — a specific, understood corner (usually invalid input
  or an absurd construction) intentionally postponed with a clean bail.
- **out-of-scope** — needs a CLI/API flag that does not exist (§1).

### 3.1 Malformed inline-LTL render (`patterns.pml` `pc10`) — CLOSED

**CLOSED** (the header formerly read "LIVE CORPUS BLOCKER" — stale). `patterns` is
byte-exact on all 7 artifacts (`FLOOR_*`=78 "+patterns pc10"); the two-tier
`recursive`+`comwork` render with the token-number leak is ported and the hardcoded
`337`/`pc10` hack is gone (`crates/spin-sim/src/ltl.rs:31` is the generic
`Err(_) => prop.formula.clone()`). Mechanism notes retained below for regression.

The last generator miss (historical). `Examples/LTL/patterns.pml` has 50 inline
`ltl {}` claims; 49 render normally, `pc10` did not. `pc10`'s body is
`[](Q -> (!(S && (!R & X(!R U (T && !R))) U (R||P) || [](!(S && X<>T)))))`. The
fragment `!R & X(...)` is the crux.

**This is a RENDER artifact, not a parse bug.** The Promela grammar parses
`!R & X(...)` cleanly as a bitwise `expr '&' expr` whose right operand is a
`NEXT` node: in `spin.y` precedence, bitwise `'&'` binds **tighter** than
`NEXT`, and `ltl_expr` is reachable as `expr` (`Src/spin.y:872`
`| ltl_expr { $$ = $1; }`; `ltl_expr` productions incl. `NEXT expr %prec NEG`
and `expr UNTIL expr` at `Src/spin.y:886+`). So the tree is
`Bin('&', !R, Next(...))`.

The `gen.txt` echo is produced by `recursive()` (`Src/spin.y:1029-1074`): it has
cases only for temporal/logical operators; **everything else (including bitwise
`'&'`) delegates to `comment()` → `comwork()`** (`Src/pangen3.c:285-536`).
`comwork` renders `'&'` as `(lft&rgt)` (`Src/pangen3.c:310`, `case '&': Cat1("&")`
inside the binary wrap) and recurses into its operands **via comwork** — but
`comwork` has **NO case for `NEXT`**, so the `X(...)` operand hits the
`default:` arm (`Src/pangen3.c:530-534`) which prints the **raw bison token
number** `337` (`fprintf(fd,"%d",now->ntyp)`) and **DROPS the operand subtree**.
Result: `(!(R)&337)`.

Token numbers come from `Src/y.tab.h` (present in the tree but **not**
git-tracked — derive them by NAME): `ALWAYS 332`, `EVENTUALLY 333`, `UNTIL 334`,
`WEAK_UNTIL 335`, `RELEASE 336`, `NEXT 337`. A *differently placed* temporal op
(`X<>T` reached entirely through `recursive()`, never `comwork`) renders normally
as `X (...)`; the leak happens only when a temporal node is an operand of a
Promela-expr operator that `recursive` delegates to `comwork`.

The rendered garbage-but-real string is then fed through `tl_main`
(`Src/main.c:1203-1224` `ltl_list` wraps it as `!(fm)`; `Src/tl_main.c`),
producing a real `never pc10` claim (`_nstates35 44`) and keeping all 50 claims.
Rust rejects the formula in `parse_ltl` (`crates/spin-parser/src/lib.rs:65`),
`gen.txt` leaves the echo blank (`crates/spin-pangen/src/gentxt.rs:42`), and
`claims.rs:76-77` skips the claim — shifting later claim/proctype numbering,
`_nstates*`, `NTRANS`, and `NCLAIMS`.

**Generalizes as:** `a & X b` → `(a&337)`, `a | <>b` → `(a|333)`, while
`a && X b` renders correctly (logical `&&` IS an `Ltl::Bin` handled by
`recursive`).

**Faithful mechanism to port** (do NOT hardcode `337`, `pc10`, or `patterns`):

1. **Parse** the LTL body with `spin.y` precedence so a temporal operator can be
   an operand of a Promela-expr operator. Today Rust's `Expr`
   (`crates/spin-ast/src/expr.rs`) has no temporal variants (they live in `Ltl`,
   `crates/spin-ast/src/ltl.rs`), so `!R & X(...)` is unrepresentable and
   `parse_ltl` rejects it. Add a temporal node representable inside an `Expr`
   operand (carry its token number), wired through
   `crates/spin-parser/src/{lib.rs (parse_ltl), expr.rs (ltl_bp/ltl_factor)}`.
   Keep the operand subtree in the AST so remote-ref / facts counting stays
   faithful (the claim is built from the rendered string, so the subtree is
   dropped there anyway, but facts run on the tree).
2. **Render** via the two-tier `recursive` + `comwork` scheme — including the
   token-number leak — in `crates/spin-pangen/src/{gentxt.rs, comment.rs}`.
   Derive token numbers **by name** from `Src/y.tab.h` (add a cross-check test
   asserting `NEXT==337` etc. from the `%token` order in `spin.y`); never
   hardcode literals.
3. **Claim path** (`crates/spin-pangen/src/claims.rs`): stop silently skipping;
   feed the rendered `!(fm)` through the claim translator
   (`crates/spin-ltl/src/tl.rs`). Preserve the single concatenated `_spin_nvr.tmp`
   cumulative-line-number behavior (multi-claim). If `translate_claim` cannot
   consume the malformed leaf, port the missing `tl_main` tolerance in `tl.rs`
   rather than faking a claim.
4. **Remove the hardcoded pc10 hack** at `crates/spin-sim/src/ltl.rs:29-32` (the
   `Err(_) if compact(...) == "..."` arm that emits the literal `337` string) —
   the general render path replaces it.
5. Re-check multi-claim aggregate behavior after `pc10` is present:
   `crates/spin-pangen/src/{pang.rs, panh.rs}` claim-select case, `Pclaim`,
   `spin_c_typ`, `src_claim` (`Src/pangen1.c:1075-1114`).

**Additional Rust refs:** `crates/spin-parser/src/unit.rs` (`ltl_unit` raw
capture — may stay as storage), `crates/spin-pangen/src/{facts.rs, walk.rs}`
(claim/remote-ref counts), `crates/spin-pangen/src/gentxt.rs:116` (second
`parse_ltl` call site).

**Exit criterion:**

- `patterns` matches byte-for-byte on all seven artifacts; `gen.txt` line 35 =
  oracle `pc10` echo; all 50 claims have bodies; `_nstates35 44`, aggregate
  `Pclaim`, `_NP_`, `NCLAIMS 50`, `NTRANS` agree.
- `cargo test -p spin-pangen --test corpus_gen` reports **78/78** for all seven
  artifacts; floors raised to 78 in a separate commit.
- LTL golden tests + LTL fuzz stay green (well-formed formulas unchanged —
  add compatibility, don't weaken strict parsing).
- **Synthetic oracle tests** (prove mechanism, not corpus-fit): probe
  `a & X b`, `a | <>b`, `a && X b` (correct), `a -> X b`, nested
  `(a & X b) U c`, and a token-name cross-check test (`NEXT==337`, ...) each
  compared to `./Src/spin -a`. **Build the differential fuzzer (§6.B) FIRST** and
  run it over LTL-mixed models before raising the floor.

### 3.2 Random receive `??` statement — CLOSED (2026-07-08, commit d296249)

**DONE.** Ported the destructive `ch??vars` AND the non-destructive random poll
`ch??<vars>` (C's `now->val` 1/3): `putstmnt::recv` threads `random`, emitting the
`Q_has(ch, <is_const,val> pairs)` scan + `XX` backup (store reads `qrecv(ch, XX-1,
…)`); `undostmnt` restores `XX` for the destructive form; `panh` emits the
`int Q_has(int,…)` prototype on `has_random`; `pant` recv gate lifted. Also fixed a
pre-existing latent bug (EVAL field's HAS_CODE `%d?` echo takes a leading `\n`,
pangen2.c:3003). 11 synthetic probes byte-exact (`tests/stagek_oracle.rs`
`random_recv_matches_oracle`). No corpus model uses `??`, so no floor change.

Original notes: Random-receive *statement* `ch??vars` (destructive, scans the queue
for a matching message). The poll *expression* `ch??[args]` and the const/eval-match
recv were already ported; only the destructive `??` **statement** (the `Q_has`
undo path) bailed.

- **C refs:** grammar `Src/spin.y:690,702,850`; recv codegen `Src/pangen2.c:2814-2841`
  (`random receive: val 1 or 3` → `if (!(XX = Q_has(...`); the `nr_bup` extra-slot
  bump `Src/pangen2.c:1443-1450` (`case 'r': if (e->n->val >= 1) nr++; /* random
  recv */` — already handled for poll); undo `Src/pangen1.c:1443-1465`.
- **Rust refs:** `crates/spin-pangen/src/pant.rs:338-344` (bail when `random` is
  set on `ElNode::Recv`), `crates/spin-pangen/src/putstmnt.rs:1776-1800` (recv
  paths; poll at :533).
- **Mechanism:** emit the `Q_has` scan + per-slot backup and the matching undo,
  branching on `now->val` (1/3 = random). The `nr_bup += val>=1` slot is already
  wired for the poll path; reuse it.
- **Exit criterion:** synthetic `./Src/spin -a` probes for `ch??x`, `ch??x,y`,
  `ch??eval(x),c`, and a random recv inside atomic — byte-exact on pan.t/m/b/c;
  add to the corpus (§6.D) with a floor raise.

### 3.3 Remote variable inside `ltl {}` — CLOSED (2026-07-08, commit a816c8e)

**DONE.** A remote *variable* reference `P[i]:v` inside an `ltl {}` formula.
Ported: proctype-seeded parse (`parse_ltl_seeded` /
`parse_program_with_origin_seeded` declare the model's proctypes NameKind::Proctype
so `P` classifies as a PNAME, not a ternary `:`); `comwork_ltl` colon-form render
(vs terse dot form) used by `render_ltl` so BOTH the gen.txt echo AND the translated
claim text carry `P[i]:v` — letting the claim-text re-parse recover the RemoteVar
(the Rust side round-trips claims through text, unlike C which keeps the AST); and a
formula-level remote-var scan in `facts.rs` setting `has_remvar` → forces
`merger=0` + `dataflow=0` (C's REM_VARS/REM_REFS). Byte-exact on all six pan.*
artifacts + gen.txt echo; 8 synthetic probes in `tests/stagek_oracle.rs`
`remote_var_in_ltl_matches_oracle`. Corpus 78/78 + sim 78/78 + Stage J on the
remote-var verifier all green.

**Review fix (commit f233af3):** the adversarial review found a real gap on valid
input — C's `ltl_mode` is a GLOBAL flag (spin.y:201), so EVERY remote var in the
formula (even one nested in a pid/array index) renders with `:`; the initial port
threaded the `ltl` bool only through boolean operands and passed `false` for
indices/args, so a nested remote var re-parsed to the wrong AST (struct access) and
diverged in pan.h/t/m. Fixed by threading `ltl` through every recursive
`comwork_styled` render (RemoteLabel/RemotePc/RemoteVar indices, Run args, and a new
`ltl` param on `put_varref`/`put_varref_pos`/`rarg`). Also: C's ltl_mode echo
(pangen3.c:504-506) renders ONLY `proc[pid]:var` — it DROPS the target-var index —
and the claim is built from that lossy echo, so `var_index` is gated on `!ltl`. 3
added probes: nest_pid / nest_arr / nest_vidx.

- **C refs:** `Src/spin.y:868-871` (`PNAME ':' pfld` → `rem_var`),
  `Src/main.c:1443-1454` (`rem_var`: sets `has_remote++`, `has_remvar++`, and
  crucially `dataflow = 0` / `merger = 0`), render `Src/pangen3.c:496-506`.

### 3.4 `unless` — CLOSED (2026-07-08, commit 0770078; d_step×unless tail CLOSED M7.5f 2026-07-16)

**DONE.** Ported `put_escp` (the escape `escp[]` entries + escape-sequence walk),
the FSM escape edges (`Edge.step: Option`, null-step edges prepended so the
dead-var DFS sees an escape read before the step's own write), `has_unless` →
`#define HAS_UNLESS`, and the flow fixes (UNLESS element line = normal body's; each
operand's `last` = join target). 7 synthetic probes byte-exact (block / multi /
do-loop / atomic / nested / in-do-option / global — `tests/stagek_oracle.rs`
`unless_matches_oracle`). C only accepts `unless` when the normal body ends in `}`.

**d_step/atomic × unless tail — CLOSED (M7.5f, 2026-07-16).** All four shapes are now
byte-exact:
- **Shape 1** `atomic {…} unless …` (direct, unlabeled) — `build_unless` reproduces C's
  `do_unless` else-branch body/wrapper Seqno SPLIT: `build_wrapper_body` numbers the
  body at parse, `wrapper_el` creates the wrapper AFTER the escape (flow.c:267-269).
- **Shape 2** `d_step {…} unless …` (direct) — same split + `put_dstep` calls `put_escp`
  on the d_step head (pangen2.c:1251). `escape_el`'s D_STEP special case (flow.c:487)
  attaches the escape to ONLY the d_step's guard statement (not every inner stmt), so
  the escape start's `merge_in` is 1.
- **Shape 3** `L: atomic/d_step {…} unless …` (labeled) — `build_labeled_wrapper_unless`
  is C's `do_unless` `:` branch: inner wrapper discarded, unless normal = inner seq
  (made_atomic), guard/target numbered BEFORE a FRESH outer wrapper that BYPASSES
  `make_atomic` and is numbered LAST, label lifted (flow.c:247-266).
- **Shape 4** `d_step { {…} unless … }` (unless inside d_step) — `putcode`'s UNLESS-first
  case (dstep.c:213) ignores the escape + recurses into the normal.

Probes: `stagek_oracle.rs` `atomic_direct_unless` / `labeled_wrapper_unless` /
`dstep_direct_unless` / `dstep_contains_unless` (all match). §6.B fuzzer un-steered
(`no_dstep` removed) → 2265/2265, 0 MISMATCH. **Still bailed (`dstep_unless_interaction`,
narrowed):** a d_step whose `unless` is NOT its sole first element (mid-stream / nested /
second `unless` → C's `putCode` `e->sub` fan-out, dstep.c:397) — a degenerate corner no
corpus/gap needs; clean bail, never wrong bytes. **Diagnostic residual (M7.5d — still
DOCUMENTED):** the "unless in d_step (ignored)" warning (flow.c:1128 walk_atomic +
dstep.c:214 put_dstep) is still not emitted — a diagnostic channel now EXISTS (M7.5d),
but the put_dstep message's line is C's gensrc EOF `lineno` (a lexer-position artifact
not carried by the AST) and it never co-occurs with any corpus/fuzzer model; pan.* are
byte-exact. See HARNESS-FINDINGS.md M7.5d.

Original notes: `unless` is parsed and represented in flow; the pangen table walker
bailed.

- **C refs:** `Src/pangen2.c:1165-1183` (`put_escp`), `Src/pangen2.c:1964-2037`
  (nested-unless handling), `Src/flow.c` unless sequencing (`unless_seq`).
- **Rust refs:** `crates/spin-flow/src/build.rs` (`ElNode::Unless`; `unless_seq`
  sub-options), `crates/spin-pangen/src/pant.rs:310` (`node_supported` returns
  `false` for `Unless`), `:558-559` (`unreachable!("unless not yet supported")`).
- **Mechanism:** port `put_escp` — every element in the `normal` sequence gets
  the escape-clause guards prepended as alternative transitions; nested `unless`
  composes escapes. `scan_seq`/`cnt_seq` already descend `Unless` sub-options
  (`pant.rs:1372`), so the counting scaffold exists.
- **Exit criterion:** synthetic single/nested `unless` (with and without atomic)
  vs oracle — byte-exact pan.t/m/b/c; corpus addition + floor raise.

### 3.5 Embedded C: `c_code` / `c_expr` / `c_state` / `c_decl` / `c_track` — CLOSED (2026-07-10, commits 131e57a/5cad679/33db2ff/b483164)

**DONE.** Ported end to end in four byte-exact sub-stages, plus `has_code` (deadvar
disable) and `has_state` (Air=0) wiring shared by all of them.

- **K.5a — global `c_code`/`c_decl` fragments (131e57a).** Lexer raw-captures the
  `[prec]? { body }` (C's `prep_inline`) onto `Tok::C{Code,Decl,Expr}(CBody)`;
  parser assigns the shared running `c_code<N>` name (`Parser::c_code_count`).
  `plunk_c_decls` (before `#include`) / `plunk_c_fcts` (after globals) emit the
  verbatim blocks; `gencodetable` fills `code_lookup[]` (reverse parse order,
  C-string escaped). `has_code` (any embedded C) makes `hidden_globals` return
  empty → a write-only global stays `now.g` (sym.c:678).
- **K.5b — `c_code` statements (5cad679).** `Stmt::CCode`; settr echo `{name}`,
  pan.m `plunk_inline` (`{ sv_save(); … }` + `c_update`), pan.b `sv_restor()`;
  settr `g` flag via `glob_inline`; excluded from merge `eligible` (pangen5.c:135).
  Also fixed a pre-existing d_step-first-ASGN `IfNotBlocked` gap; a c_code as a
  d_step's FIRST statement bails cleanly (`dstep_first_c_code`).
- **K.5c — `c_expr` expressions (33db2ff).** `Expr::CExpr`; renders `( body )`
  (`plunk_expr`), echo `{name}`, `glob_inline` global flag. A precondition
  (`c_expr [p] {…}`) bails cleanly. (A side-effecting c_expr body still emits C's
  `no_side_effects` gen.txt WARNING — a stdout-diagnostic-only divergence, pan.*
  byte-exact.)
- **K.5d — `c_state` / `c_track` (b483164).** New `cstate` module ports the whole
  `c_add_*` family: state-vector Global members, Local P-struct members (incl. the
  frozen oracle's leftover `/* XXX … */` debug line), Hidden globals, the
  `c_state[]`/`c_stack[]` tracking arrays, `c_update`/`c_revert`/`c_stack`/
  `c_unstack` memcpy routines, `globinit`/`locinit` (via `jump_etc`), `HAS_TRACK`,
  `HAS_STACK`, `StackSize`, and the `has_state`→`Air=0` rule.

Byte-exact vs `./Src/spin -a` on 25 synthetic probes across all six artifacts
(`stagek_oracle::{c_code_frag,c_code_stmt,c_expr,c_state,embedded_c_review}_matches_oracle`),
plus combined models verified verdict-equivalent by Stage J (compile at -O2, run,
match counts). Corpus 78/78 (gen + sim) — no corpus model uses embedded C, and
`has_code` is false for all of them.

**Adversarial-review fixes (2026-07-10, a compile-and-run review):**
- **B1 (was BLOCKING):** a `c_state`/`c_track` initializer with an inner `"`/`'`/`\`
  produced uncompilable output — C's ival transform differs from a plain
  quote-strip (globinit: `\`→space+keep-next, spinlex.c:505-510; locinit: only
  `"`→space, :541-543). Ported as `globinit_ival`/`locinit_ival`; a string init
  now compiles (Stage J MATCH).
- **M1:** `c_code` as a `d_step`'s FIRST statement — ported C's `putcode` `default`
  arm (`/* default <C_CODE-token> */`, dstep.c:275); `C_CODE_TOKEN=261` pinned by a
  y.tab.h cross-check test. Gate removed.
- **M2:** `c_expr` guard with a `[precondition]` — ported C's `preruse`
  (spinlex.c:940); `Expr::CExpr` now carries its line for the `uerror`.
- **L1/L2 (scoped, stdout-diagnostic-only):** C's "empty inline definition" warning
  (spinlex.c:1267) and "array initialization error, c_state" non_fatal
  (spinlex.c:480) go to stdout/gen.txt; the Rust pipeline captures no parse
  warnings (a general gap, not embedded-C-specific). pan.* stay byte-exact.

- **C refs:** lexer capture `Src/spinlex.c:1183` (`prep_inline`); render
  `Src/pangen3.c:512-514`; codegen `Src/pangen2.c:3249-3276` (C_EXPR/C_CODE),
  `pangen4.c:185` (undo); tracked state `Src/spinlex.c:375-896` (`c_state`/
  `c_track`/`c_add_*`/`jump_etc`); `has_code`/deadvar `Src/sym.c:655-693`.

### 3.6 Struct-field channels as channels + queue initializers — CLOSED (2026-07-09, commit 42080e4)

**DONE.** Using a struct **field** as a channel (`foo.c!x` / `foo.c?y`, per-instance
queue) and typedef fields initialized as channels (`chan c = [N] of {...}` inside a
typedef). Ported end to end — generator + simulator.

Generator: `spin_sym::Field` now carries the chan field's `= [N] of {…}` init (C's
`Symbol.ini`); `facts` registers a `ChanFacts` per *instance* chan field at the correct
`qmake` qid — globals type-grouped (all top-level chans, THEN struct fields, per
`doglobal` INIV `Types[]` order, pangen1.c:833), locals in pure declaration order
(`dolocal` INIV, pangen1.c:568). SYNC/ASYNC/Mpars count each typedef chan field ONCE at
parse (`count_typedef_chans`, instantiation-independent — verified an uninstantiated
typedef field still bumps ASYNC/Mpars). NQS, the `Q{qid}` structs, `addqueue`, and every
`qsend`/`qrecv`/… case fall out of the existing queue machinery. `pang::walk_struct` INIV
emits `foo.c = addqueue(...)` for an initialized field (uninitialized `chan c;` still
defaults to 0). `pant` drops the send/recv bail (`getNid`/`name` already descend `foo.c`
to the leaf field's Nid). **Still gated:** a struct *array* whose element type has a chan
field bails cleanly (per-element Nids/queues via `ini_struct`'s `for i` unported;
`has_struct_array`, `struct_field_chan_array_bails`).

Simulator: `RefInfo` exposes the leaf's `user_type` + `chan_init` (resolved through the
full `a.b.c` path); the field channel's queue is created lazily on first access
(`ensure_chan` reads the field cell's `chan_init`). Also fixed a latent field-arg width
bug — a recv arg's width came from the *base* symbol's struct type, so `foo.x` was
mis-expanded into the whole struct's leaves; now the full varref is resolved.

10 generator probes byte-exact on all six artifacts + 4 Stage-J verdict-equivalent
(compile+run, -O2) + sim matches `spin -n` on the same shapes (`stagek_oracle::
struct_field_chan_matches_oracle`, `sim_integration::struct_field_channel_send_recv`).
Corpus 78/78 (gen + sim); no corpus model uses an initialized struct-field channel.

- **C refs:** `Src/structs.c:303-319` (`ini_struct` per-element `Sval`),
  `Src/structs.c:338-343` (fresh per-instance/per-element Nids via `cpnn`),
  `Src/structs.c:413-431` (`walk2_struct` per-element loop for struct chan fields
  in `q_cond`), `Src/pangen1.c:971-985` (queue make).

### 3.7 `run` with struct-typed arguments — CLOSED (2026-07-09, commit 0dc704a)

**DONE.** `run Q(structvar)` where a formal is a struct. C's Expand_Ok (spin.y:830)
expands the struct ACTUAL into its scalar leaves at parse time (`run Q(foo.a,foo.b)`),
like a send arg; the callee's struct FORMAL stays whole in the P-struct (`struct T x`)
but genaddproc assigns `par%d` per leaf (`->x.a=par0`, C's `full_name` pangen1.c:1180)
and Npars counts leaves. Per-leaf logval/c_var come from the already-ported
`walk_struct` (dolocal INIV skips the formal via `hidden&16`, LOGV does not). Ported:
`structexp::expand_run_args` (gated on `flat_expandable` — all-scalar), `pang`
`proc_param_bases`/`proc_param_leaves`/`struct_leaf_names`, `globals` Npars leaf count.
6 probes byte-exact. A struct with an array field is invalid input — C fatals `hidden
array in parameter` (pangen1.c:1183); the port now REJECTS it faithfully (M7.5c,
`pang::check_fatals`, probe `invalid_input_fatals_match_oracle`), superseding the former
`run_struct_array_field_bails` partial bail. Corpus 78/78.

- **C refs:** `Src/spin.y:830` (`Expand_Ok`), `Src/pangen1.c:1168-1189` (genaddproc
  param assignment via `full_name`), `Src/pangen1.c:576` (dolocal INIV `hidden&16` skip).

### 3.8 Proctype-to-proctype remote refs + local-var dump side effect — CLOSED (2026-07-09, commit c9b8ea7)

**DONE.** A non-claim proctype referencing another proctype's label `Q@L`. C's
`rem_lab` (main.c:1424) sets the referenced label symbol's `type = LABEL` in the
REFERRING proctype's context (the label name is looked up in P's scope at parse),
so `c_splurge_any(P)` counts it and `c_locals` emits the `local vars proc N (P):`
header — even though `c_var` emits nothing for a LABEL. NB the header is on the
REFERRER (P), not the target (Q). Ported: `c_splurge_any` now also returns true
when P's *decomposed* body contains a `RemoteLabelNum` (the analog of rem_lab's
label symbol), scanned via `walk::seq_visit`. `c_splurge` needs no change (LABEL
→ empty `c_var`). Byte-exact on all six artifacts; 7 probes in
`tests/stagek_oracle.rs` `remote_label_ref_matches_oracle`. Corpus 78/78.

- **C refs:** `Src/main.c:1419-1431` (`rem_lab`), `Src/flow.c:726-760`
  (`fix_dest`, already ported), `Src/pangen1.c:743-778` (`c_splurge_any`/`c_splurge`).
- **Note:** a *mutual* remote ref is invalid input (the second-declared proctype's
  name is a forward PNAME → C's parser fatals `saw '@'`) — that is §3.10.

### 3.9 Remote refs in `for`/`select` bounds — CLOSED (M7.5e, 2026-07-20)

A remote **label** as a loop bound (`for (i : 1 .. (Q[0]@L))`). Absurd input, no
corpus, but now byte-exact on all six artifacts (both `for` and `select`):
- **`remote::decompose`** now decomposes the `ForRange::Range(lo,hi)` bounds (it only
  recursed the body before), like the `Select` arm — so the `for` case no longer bails.
- **`collect_visible_labels`** (pang.rs) walks the `ForRange::Range` bounds too, so the
  referenced label gets its `visstate[..]=1` marker.
- **fix_dest timing** (`spin-flow::build_for_range`/`build_select`): fire `fix_dest` for
  the bound expressions UP FRONT (before the init/guard elements). C fires `rem_lab`/
  `fix_dest` as the bound parses (spin.y:602), so a bound whose label marks a `goto`
  splits with its late `Unique` ahead of the loop scaffolding. `fix_dest` is idempotent
  (turns the goto into a skip), so the init/guard leaf re-scan no-ops. This corner (the
  p123 review note) ALSO fixed the `select` bound, whose earlier byte-exactness was only
  verified for a SIMPLE (non-goto) label.
- **Probe:** `stagek_oracle::for_select_remote_bound_matches_oracle` (6 shapes); sim
  `for_remote_bound_in_sim`. Shared change → corpus 78/78×7 + sim 78/78 + gen_fuzz 0
  MISMATCH + multi-seed sim sweep (SIM_SEEDS 1-8).
- **C refs:** `Src/spin.y:602-608`, `Src/flow.c:966-1090` (`for_index`/`for_body`),
  `Src/flow.c:726` (`fix_dest`). **Rust:** `remote.rs`, `pang.rs`
  (`collect_visible_labels`), `spin-flow/src/build.rs` (`fire_bound_fix_dest`).
- **Residual (review):** `d_step { for (i : 1 .. (Q[0]@L)) … }` — the oracle fatals
  (`'remote reference in d_step'`, `filterbad`); the port emits a model. SAME family-wide
  deferral as `assert`/`expr`/`send`/`select`-bound in a d_step (all leak identically —
  the port does not reproduce the remote-ref-in-d_step fatal; phase8-remote-review.md:149).
  M7.5e made `for` consistent with the already-leaky `select`; the clean close is porting
  `filterbad`'s remote-ref-in-d_step reject for the whole family (an M7.5c-style fatal).

### 3.10 Unknown / forward / undefined label — CLOSED (M7.5c, 2026-07-17)

- Undefined-label `goto` (`goto nowhere`): C fatals `undefined label` (`get_lab(n,1)`,
  `Src/flow.c:688`). PORTED — detected in shared flow `resolve_gotos`
  (`FlowGraph::fatal`) so both `spin -a` (`Err(Error::Fatal)`) and `spin -n` (stderr
  fatal + stop) reject.
- Remote `proc@BADLABEL`: C fatals `unknown labelname` (`remotelab`, `Src/sched.c:1133`).
  PORTED — `ProcMeta::remote_label_defined` + `remote::first_unknown_label`, rejected in
  `generate` (closes `find_lab`'s deferral).
- **Rust refs:** `crates/spin-flow/src/{model,build}.rs` (`fatal`/`resolve_gotos`),
  `crates/spin-pangen/src/{lib,remote,globals}.rs`.
- **Status: CLOSED-WITH-PROBE (M7.5c).** Probe `stagek_oracle::invalid_input_fatals_
  match_oracle` (undef_goto / undef_goto_cross / remote_unknown_label) +
  `sim_integration::undefined_label_goto_fatal`; corpus 78/78 held (valid FORWARD
  `goto L; L: skip` and valid remote refs still resolve). Empty block `{ }` and
  hidden-chan / array-param corners closed in the same milestone (see HARNESS-FINDINGS
  "M7.5c"). A const inline-actual write + nested `={list}` stay documented lenience.

### 3.11 Sim `proc[i]@label` runtime diagnostic — DOCUMENTED DEFERRAL (error case only; reaffirmed M6.2 2026-07-15)

The simulator evaluates `proc[i]@label` via pid lookup, not C's live-slot-order
`remotelab` with its wrong-proctype runtime diagnostic.

- **C refs:** `Src/sched.c:1169-1176` (`remotelab`): walks `run_lst` with
  `i = nproc-nstop+Skip_claim`, and when `--i == prno` finds a process of a
  DIFFERENT proctype it prints `spin: remote reference error on '<name>[<i>]'` +
  `non_fatal("refers to wrong proctype '%s'", …)`, then returns the wrong
  proctype's `pc->seqno` anyway.
- **Rust refs:** `crates/spin-sim/src/sim.rs` (`remote_pc`, documented no-corpus
  gap comment), `remote_label_num`.
- **Status: DEFERRED (error case on INVALID input).** This fires only when a
  remote ref names a slot holding the wrong proctype — invalid input, no corpus.
  Valid refs agree (sim 78/78). M6's objective is faithfulness on VALID input,
  already met. Porting would rewrite `remote_pc` (on the valid corpus path) for
  pure error-case value; the C path itself is a tangle (empirically also hits the
  `_p not found` / `remote ref:` error paths for a mismatched slot). Kept as a
  scoped diagnostic-only divergence, consistent with the other invalid-input
  corners (§3.10, empty block, const inline-actual).

### 3.12 `deadvar` auto-hide of unread mtype constants (`c_globals`) — NON-ISSUE (classified 2026-07-09)

**Not a real gap.** The earlier note assumed C's `c_globals` omits an unread mtype
constant via the deadvar bit `hidden&128` (sym.c:679). It does NOT: C's `c_globals`
loop skips only `hidden&1` (pangen1.c:792), `context`, and `owner` — never `&128`. So
an mtype constant is dumped by `c_globals` UNCONDITIONALLY, and Rust does the same.
Verified byte-exact via synthetic probes with an mtype const (a) used only as a send
field, (b) never used at all, (c) used as an rvalue, (d) compared — all match. The
`&128` auto-hide only affects the state-vector `doglobal`, which already excludes mtype
consts (`is_global_typed`). No action needed; `pang::c_wrapper` comment updated.

### 3.13 Atomic goto-escape / array-element xr/xs — LATENT (mostly closed)

Recorded so a future regression is recognized, not re-derived:

- **Atomic goto-escape "mark-down"** (`Src/pangen2.c:2140` `find_target`,
  `:2178` `seq_has_el`, status int `772 = L_ATOM|CHECK3(256)|find_min(512)`):
  **CLOSED** for dtp/cambridge (§4). The `512` bit is `find_min`'s visited
  marker (`Src/guided.c:79`, runs during `-a`); do not "simplify" it away.
- **Array-element `xr`/`xs`** and **struct-field chan init in `walk_struct`**:
  documented latent — not reached by corpus; guard if extending channel arrays.
- **Struct array with a chan field**: **CLOSED (M5.2, 2026-07-15, commit 74cf21a)** —
  each element gets its own per-instance Nid + queue (`ini_struct`'s `for i`,
  structs.c:313): per-element loops in `scan_decl_struct_chans` (queue set) and
  `struct_field_chan_nids`/`walk2_struct` (`q_cond` Nids). Probe
  `struct_array_chan_field` (6). A `typedef` FIELD that is ITSELF a struct array
  (`typedef T { In inr[2] }`) is the remaining clean bail (`has_struct_array`).

### 3.14 explicit `hidden` variable emission — CLOSED (2026-07-10, commit 75b28ba)

**DONE.** Ported the explicit `hidden` keyword (`hidden&1`) end to end. The keyword
sets the SAME `hidden&1` bit as the dead-scalar auto-hide (`chanaccess`, sym.c:680),
but for a global of ANY type and unconditionally (it ignores the `has_code` gate,
unlike auto-hide). Two fixes: (1) `facts.rs` now computes `has_hidden` = count of
globals declared `hidden` (sym.c:284 / structs.c:118) → `#define HAS_HIDDEN <n>` +
the BFS `#error` guard (previously the field was never assigned, so the whole block
was missing); (2) `globals::hidden_globals` now seeds the hidden set with the
explicit `vis==Hidden` globals (ungated by `has_code`), so the single set feeds the
bare-name init prefix, the `logval` skip, the `c_globals` skip, and the state-vector
exclusion uniformly — fixing the struct case (a hidden `T foo` had kept the `now.`
prefix + logval + c_globals dump). The earlier scalar `hidden byte g` probe only
"passed" by coincidence (a write-only scalar is dead → auto-hidden regardless of the
keyword). Byte-exact vs `./Src/spin -a` on 8 synthetic probes
(`stagek_oracle::hidden_var_matches_oracle`: scalar write-only + genuinely-read,
struct, two hidden vars → `HAS_HIDDEN 2`, array, mtype, nested struct, unsigned
bit-field). Corpus 78/78. Invalid `hidden chan c` / a hidden LOCAL (C fatals `cannot
hide channels` / `cannot hide non-globals`, `dohidden` pangen1.c:864) is now REJECTED
faithfully (M7.5c, `pang::check_fatals`, probe `invalid_input_fatals_match_oracle`).

- **C refs:** `Src/sym.c:281-293` (`:hide:` → `hidden|=1`, `has_hidden++`),
  `Src/structs.c:115-123` (same for `hidden T foo`), `Src/sym.c:673-680`
  (`chanaccess` auto-hide sets the same `hidden|=1`), `Src/pangen1.c:840-880`
  (`do_var`/`dohidden` — LOGV skip, bare INIV prefix), `Src/pangen2.c:367-372`
  (`HAS_HIDDEN` define + BFS guard).

### 3.15 SCALAR decl inline-init when `initialization_ok == 0` — CLOSED (2026-07-10)

**DONE for scalars.** C's `initialization_ok` (flow.c:20) is a GLOBAL: `open_seq(1)`
(the proctype/init/never body, spin.y:352) sets it true; `open_seq(0)` (atomic/d_step/
`{}`/`if`-`do` options, spin.y:715/722/732/758) sets it false; and spin.y:572-573 flip
it **false after the FIRST statement**. So a scalar decl gets an INLINE assignment
element (an extra flow state) whenever it is NOT in the leading run of decls at the
body's top level — inside any nested scope, OR after the first statement (even at the
proctype top level, then named `z` not `_1_1_z`). Ported in `crates/spin-flow/src/
build.rs`: an `init_ok` flag on the builder (true at `build_body` start; flipped false
by the first non-decl step and — via `open_seq(0)` — inside every wrapper/option, since
each wrapper/option is itself a `Stmt` step that flips it before its nested `build_seq`);
`build_inline_decl` emits one `Stmt::Assign` per scalar var (bare → `= 0`, spin.y:435;
`= expr` → `= expr`) using the already-scoped decl name. `xr`/`xs` is a `step` not a
`Stmnt` (spin.y:367) so it does NOT flip `init_ok`. Line stamping mirrors bison's
1-token lookahead: the LAST var in a `byte a=1,b=2` list takes the following statement's
line (`next_line`), earlier vars keep the decl's own line.

**Verification:** byte-exact vs `./Src/spin -a` on 10 synthetic probes across all six
artifacts (`stagek_oracle::nested_scalar_inline_init_matches_oracle`: atomic / plain
block / init-only / bare / after-stmt / d_step / if-option / do-option / expr-init /
multi-var); the **simulator matches `spin -n` transition-for-transition** on the same
shapes; **Stage-J** verdict-equivalent (compile -O2 + run) on a combined nested-decl+
assert model. Corpus 78/78 (gen + sim) — no corpus model declares a scalar outside the
leading top-level run.

**Also DONE:** a non-top-level BARE ARRAY (`byte a[N];`) now inlines `a[0] = 0` (C's
bare NAME node renders element 0, spin.y:434-445) — byte-exact + sim-matched
(`stagek_oracle` probe `bare_array`).

**CLOSED in M5 (2026-07-15):**
- an array `= expr` BROADCAST (`byte a[N] = 5;`): **M5.1a (commit 849025d)** — C keeps
  the startup broadcast with NO inline element (spin.y:474-479); `add_decl_inits` now
  nulls only a non-array scalar. Probe `array_broadcast_init` (7).
- a STRUCT/typedef decl (`T foo;`): **M5.1c (commit eda79b4)** — C's `check_track ==
  STRUCT` NO-CODE inline element (spin.y:434 + pangen2.c:103), ported via
  `is_struct_track` gating the comment/body/backup. Probe `struct_bare_inline` (9).
- struct FIELD default (`typedef T { byte x = 3 }`): **finding 019 (commit 0acb7e7)** —
  gen + sim.

**SCOPED (invalid input):** an array `= {list}` at non-init_ok (`{ byte a[N] = {c0,c1} }`)
is oracle-REJECTED (`non_fatal` "cannot use an array list initializer here",
pangen2.c:3170), NOT a merge chain; the port's leniency is a documented invalid-input
corner (see HARNESS-FINDINGS). A CHANNEL decl correctly keeps its startup `addqueue`.
C refs: `Src/spin.y:434-485`, `Src/flow.c:20/44-48/158`, `Src/pangen2.c:103`.

### 3.16 Consecutive `{}` blocks + deep empty-block flow — CLOSED/SCOPED (M5.3, 2026-07-15)

- **Sibling blocks** (`{ … } { … }`) and **deeply-nested empty blocks** (`{ { chan
  c=…; c!3 } }`): already byte-exact (the earlier "parser rejects"/"flow mis-links"
  notes were STALE) — now regression-guarded by `block_flow_corners`.
- **Labeled-block `unless` normal body** (`L: { x=1 } unless …`): **CLOSED (commit
  e88c6b2)** — C's `do_unless` label-lift (flow.c:247-266) ported as
  `lift_labeled_unless` (inner block's sequence → unless normal; whole unless wrapped
  in a fresh block; label lifted onto the wrapper). Probe `block_flow_corners` (8).
- **Labeled/direct ATOMIC/D_STEP `unless` normal** (`L: atomic {…} unless …`,
  `atomic {…} unless …`): **CLOSED (M7.5f, 2026-07-16)** — see §3.4-tail. A truly EMPTY
  block `{ }` is an oracle syntax error — now REJECTED faithfully (M7.5c, parser
  `body_end_loc`, probe `invalid_input_fatals_match_oracle`), no longer lenient.

### 3.17 Sim diagnostics for nested/exotic channel decls — CLOSED (M6.2, 2026-07-15)

**Ported byte-exact.** The `spin -n` simulator emits `spin: <file>:<line>, Error: place
initialized chan decl of '<name>' at start of proctype ` (trailing space — C's PART2 macro)
for an initialized chan declared where `initialization_ok` is false: inside any nested
sequence (`atomic`/`d_step`/block/if-do option/`for`/`unless`/label body) OR at proctype top
level after the first statement (spin.y:490, gated by `initialization_ok`, flow.c). Ported in
`spin_sim`'s parse-time-warning scan (`ParseWarnScan`, `crates/spin-sim/src/lib.rs`): a
per-chan-init-var, source-order warning interleaved with the enabled/pc_value warnings. C's
`disambiguate` (sym.c:50) scope-prefixes block-local names only in a post-parse pass, so it
prints the SOURCE name — the port recovers it via `strip_scope_prefix` (the parser bakes the
`_seq_seq_` prefix in at parse time). Verified byte-exact across 12 probes (nested atomic/
block/if-option, deep nesting, top-after-stmt, two-nested, decl line, leading-underscore var,
global no-warn, combined-with-enabled ordering both ways); 4 pinned in `sim_integration.rs`.

## 4. Verified Closed (knowledge retained)

Features once open, now byte-exact and floor-ratcheted. Kept so a regression is
recognized and the mechanism is not re-derived. Each was verified against
`./Src/spin -a` (corpus and/or synthetic probes).

- **`ltl_gen.pml`** — the former struct-array blocker. Two fixes: (1) `_nr_pr` /
  `_last` predefs default to **global** in `has_global` (`Src/pangen2.c:2296-2311`;
  `crates/spin-pangen/src/globals.rs` `has_global_var`) — an unresolved non-local
  name is global except `_pid`/`_`/`_priority`; (2) global **struct-array**
  init/dump: `walk_struct`/`c_struct` per-element loop `ix=0..nel` with `foo[ix].`
  (INIV/LOGV) / `foo[ ix ].` (dump, spaces) — `Src/structs.c:442-472`;
  `crates/spin-pangen/src/pang.rs` `do_var_iniv`/`do_var_logv`/`c_var`. Struct
  arrays of scalar (incl. scalar-array + nested scalar-struct) fields are exact;
  chan-field / nested-struct-array-field still bail (§3.6/§3.13).
- **Struct message expansion** (`x!foo` → `x!foo.b,foo.i,foo.c`) — `Expand_Ok`
  (`Src/spin.y:399/588`), `mk_explicit` (`Src/structs.c:576`); a pre-flow
  `structexp` pass. Scalar/nested/array/chan-before-typedef/two-chan/mixed all
  byte-exact.
- **`for` / `select` lowering** (Stage F) incl. `for (structvar in chan)`,
  block-scope naming (`_f0r_t3mp`+CurScope), the `forsel` pre-flow pass, and
  `walk_struct` for struct **locals** — `Src/flow.c:966-1090`,
  `Src/structs.c:435-480`. Both for-models byte-exact on all 7 files.
- **Remote refs family:** remote label `proc[i]@label`
  (`Bin(Eq, RemotePc, RemoteLabelNum)`); remote var `proc[i]:var[j]`
  (`Expr::RemoteVar`, with `merger=0`/`dataflow=0` wired); `REM_REFS`/`REM_VARS`
  counted on the **lowered** tree; `fix_dest` goto-split (`Src/flow.c:750`)
  cross-proctype AND self-ref (`find_maxel`/`Unique++`, only for a GOTO target);
  the sim `active_start = huntele(frst)` parse-time-freeze fix. — `Src/main.c:1419-1454`,
  `Src/flow.c:726-760`, `Src/sched.c:62,158,161`.
- **`p123`** (`fix_dest` goto split + late global Seqno) — byte-exact on all 5
  files.
- **Channels:** per-channel `Q{n}` message structs (`Src/pangen1.c:1365`),
  channel arrays = N queues (NQS counts queues, not declarations), cross-scope
  qid order (locals-first ready order, then globals), rendezvous `boq` handshake
  (`u_sync`-gated, `Src/pangen2.c:2655/2760/3012`), channel-status ops
  (len/full/empty/nfull/nempty), poll expression `ch?[a]`/`ch??[a]`
  (`Src/pangen2.c:3039`), `has_global` for channel-status/poll (xu-aware).
- **mtype:** constant renders via the GLOBAL `_unnamed_` list (value → global name
  or int, `Src/mesg.c:707`), NOT its own namespace; consts registered at their
  `mtype={}` **source** position; typed mtype (`test_mtype`) exact.
- **Claims / LTL:** multi-claim aggregate `P{nrRdy+1}` struct
  (`Src/pangen1.c:133`), `multi_init` claim-select (`Src/pangen1.c:1075`),
  cumulative `_spin_nvr.tmp` line numbers (one temp file, `Src/main.c:1209`),
  never-claim per-state reporting + `IfNotBlocked` suppression
  (`Src/pangen2.c:1741/1757`), LTL claim mtype seeding.
- **Atomic / d_step / merge:** `put_sub`, `patch_atomic` L_ATOM boundary
  (`Src/pangen2.c:2091`), `scan_seq` goto-escape mark-down with `find_target`
  chain + `seq_has_el` (`Src/pangen2.c:2140/2178`, status `772`) — dtp/cambridge
  closed.
- **Trace / notrace** (8.E17): passive monitor at source-order tn, `EVENT_TRACE`
  plumbing, event-scope send/recv guard, add_el special-label-goto `(1)` skip
  (`Src/flow.c:556-566`) — leader_trace, pftp-family closed.
- **Priorities:** `set_priority`/`get_priority`, `run` priority arg, `HAS_PRIORITY`
  — rtos1 closed.
- **Engine (Stage G):** whole-file `pan.c` runtime (`pang.rs emit_engine`),
  all runtime templates transcribed byte-exact (`tools/transcribe_templates.py`),
  src-map / code_lookup / Air / btypes, `doglobal`/`dolocal`/`do_var`/`c_var`/
  `c_splurge`, `genaddqueue`/`genunio`/`genconditionals`/`gensvmap`.
- **pan.h:** P-structs, state-vector, tail macros, `dohidden` dead-var auto-hide.
- **Simulator:** 78/78; split-goto interpreter divergence fixed via `active_start`.

## 5. Stage J: Verifier Verdict-Equivalence Gate

Byte-exact generated files are a proxy; the end goal is that the generated
verifiers **compile and produce the same verification result**.

> **STATUS: DONE (2026-07-08) — `verifier corpus default: 78/78 match`.** Built:
> `tools/oracle/pan_normalize.sh` (canonical volatile-line filter),
> `tools/oracle/diff_gen_compile.sh` (single-model probe, re-runs the LIVE oracle
> — used for non-corpus / fuzzer models), `crates/spin-pangen/tests/compile_verifier.rs`
> (the `#[ignore]` corpus gate + a non-vacuity perturbation test), wired into
> `run-tests.sh` behind `VERIFY_PAN=1`. Two mechanism decisions that deviate from
> the sketch below, both forced by reality and neither weakening the gate:
> 1. **Memory bound `-DMEMLIM=N` (default 512 MB).** Several protocol models
>    (App.F.pftp and the pftp family, …) have an **intractable default search** —
>    `./pan` explored >4M states / 11 GB in seconds and would OOM the machine.
>    `-DMEMLIM` is a *resource cap, not a semantic mode change* (the DFS/POR/verdict
>    logic is untouched): models that fit still reach a full verdict, and
>    intractable ones abort at the **identical deterministic point** on both sides
>    (verified: two runs abort at the same `617603 states` etc.). This is how large
>    verifiers are run in practice.
> 2. **`-O2 → -O1 → -O0` compile ladder** (per-compile timeout). GCC's optimizer is
>    superlinear on SPIN's one giant generated move-`switch`: `patterns.pml`'s
>    50-claim, 500KB+ `pan.c` never finishes `-O1`/`-O2` (>2 min) but compiles at
>    `-O0` in 14s. The optimization level does **not** affect the verdict, and BOTH
>    sides use the SAME level (chosen on the oracle side, reused on the Rust side),
>    so the comparison stays apples-to-apples.
> The oracle side of the corpus gate reuses the captured goldens (they ARE the
> oracle `spin -a` output, guarded by the drift check §6.F) rather than re-running
> the oracle 78×; `diff_gen_compile.sh` re-runs the live oracle for ad-hoc models.
> Normalization deletes ONLY wall-clock/memory-volatile lines (elapsed time, `pan:
> rate`, the memory-stats block, and the periodic `Depth=…t=…R=…` progress
> checkpoints — their deterministic counts are repeated in the final summary).
> **Non-vacuity proven:** capping the generated `maxdepth` changes peterson's
> summary (depth 24→4, 40→8 states), which the comparator flags. Follow-ups
> (unchanged): `-DSAFETY`/`-DBFS`/`-DBITSTATE` variants (scaffolded via `mode` in
> `diff_gen_compile.sh`) and Stage J × the fuzzer (§6.B) on NOVEL models.

> **Sequencing subtlety (do not skip).** On a byte-exact corpus, Stage J is
> largely **tautological** — identical `pan.c` compiles to identical behavior. Its
> real value is **Stage J × the differential fuzzer (§6.B) on NOVEL models** and
> **against intentional perturbations**. So: stand up Stage J on the corpus for
> the compile-and-run plumbing and a regression tripwire, but treat the fuzzer as
> the primary safety net. Build the fuzzer BEFORE trusting risky changes (e.g.
> the §3.1 patterns fix).

### Mechanism / output to match

Compile both verifiers with `cc -O2 -o pan pan.c`, run with a per-model timeout
and `</dev/null`, normalize volatile lines, and compare the semantic summary.
Sample (`hello.pml`):

```text
State-vector 12 byte, depth reached 2, errors: 0
        3 states, stored
        0 states, matched
        3 transitions (= stored+matched)
        0 atomic steps
...
unreached in init
        (0 of 2 states)
```

**Compare:** verdict block (never-claim result, assertion violations, acceptance
cycles, invalid end states), `State-vector`, depth reached, errors, states
stored, states matched, transitions, atomic steps, unreached-state summary
blocks, and any error-trail/verdict text. **Normalize away only** non-semantic
volatile lines: elapsed time, memory usage (platform/compiler dependent).

### Implementation

- `tools/oracle/diff_gen_compile.sh <abs-model> [mode]`:
  1. oracle in scratch A: `Src/spin -a <abs-model>` (ABSOLUTE path — §0 footgun);
  2. Rust in scratch B: `cargo run -q -p spin-pangen --example dump -- <abs-model> B`;
  3. `cc -O2 -o pan pan.c` in each;
  4. run both with timeout, `</dev/null`;
  5. normalize (shared helper) and `diff` the semantic summaries.
- `crates/spin-pangen/tests/compile_verifier.rs`:
  - `#[ignore]` initially (compiles 156 C programs for the full corpus);
  - drive `tests/corpus/MANIFEST.txt`; assert all 78 processed;
  - headline `verifier corpus default: 78/78 match`.
- Wire into `run-tests.sh` behind `VERIFY_PAN=1` (keep default fast); promote to
  a CI lane once stable.

### Risks

- Some verifiers intentionally find errors — compare verdict + counts, not
  success. Use per-model timeouts; surface slow models (`patterns` is large).
- Default mode first; `-DSAFETY`/`-DBFS`/`-DBITSTATE` are follow-ups (§1).

### Exit criterion

- `cargo test -p spin-pangen --test compile_verifier -- --ignored --nocapture`
  → `78/78`.
- `VERIFY_PAN=1 ./run-tests.sh` passes.
- The gate catches an **intentional perturbation** of one generated `pan.m` /
  `pan.b` / transition count in a negative test (proves it is not vacuous).

## 6. Harness Strengthening

Ordered by leverage. **§6.B (the differential generator fuzzer) is the single
most important item** — build and run it BEFORE trusting risky changes like the
§3.1 patterns fix.

### A. Stage J compile-and-run verdict gate

Per §5. Catches: pan.m/pan.b undo bugs, bad state-vector layout, transition-table
bugs that still byte-match superficially, C compile errors, runtime semantic
drift. Effort: medium. Wiring: `tools/oracle/diff_gen_compile.sh`, ignored
`crates/spin-pangen/tests/compile_verifier.rs`, `VERIFY_PAN=1 ./run-tests.sh`.

### B. Differential Promela generator fuzzer for `spin -a` (MOST IMPORTANT)

Catches valid-but-non-corpus combinations of declarations, control flow,
channels, structs, LTL, priorities, and claims that produce wrong `pan.*`. This
is what makes Stage J and the byte-exact corpus non-tautological: it proves the
mechanism generalizes on NOVEL models.

- **Effort:** medium-large.
- **Wiring:** extend `tools/oracle/genmodel.py` (today sim-only, `spin -n1
  -u200`) into a `-a` variant — `tools/oracle/genmodel_gen.py` with feature
  knobs — plus `tools/oracle/gen_fuzz.sh`. For each generated model: run
  `Src/spin -a` (ABSOLUTE path) in a temp dir; run the Rust pangen dump; **diff
  all seven artifacts** (`pan.{c,h,t,m,b,p}` + `gen.txt`); on mismatch save model
  + diffs under `/tmp/spinrs-gen-fuzz`. Deterministic in `(seed, count)` like
  `genmodel.py`. Add `GEN_FUZZ_N=50 ./run-tests.sh` (default 0 or small smoke).
- **Coverage:** start with the supported feature set (every §4 closed feature),
  then add an adversarial mode for each §3 gap **after** it is closed — including
  LTL-mixed formulas with temporal operators as expr operands (exercises the
  §3.1 render path: `a & X b`, `a | <>b`, `a && X b`, nested).

### C. Metamorphic tests

Catches ordering / name-resolution regressions a fixed corpus misses. Effort:
small-medium. Ideas:

- Rename variables/proctypes preserving source order; generated bytes change only
  in predictable names/comments.
- Reorder independent global declarations; compare both versions against the
  oracle.
- Add whitespace/comments/macros around LTL formulas; C-compatible echoes/claims
  must be stable.
- Duplicate a claim set with renamed claim names; check multi-claim ready-order.

Wiring: focused Rust integration tests that generate tiny temp models and diff
selected files against the oracle.

### D. Adversarial corpus additions per closed deferral

Catches regressions in features the 78-model corpus barely covers. Effort:
medium. Add a model to `tests/corpus/MANIFEST.txt` **only after** the feature has
a faithful implementation + oracle golden, then raise the floor in a **separate**
commit. Targets: global/local/nested struct arrays; random `??` recv statement;
remote var in LTL; `unless`; struct-field channel send/recv + initialized chan
fields; proctype-to-proctype remote ref; remote refs in `for`/`select` bounds;
embedded C (once supported).

### E. Multi-seed simulator differential gate

Catches scheduler/RNG paths not covered by `spin -n1 -u200` seed 1 — especially
after flow changes shared by sim and pangen (`spin_flow::build` is shared by both;
the sim corpus gate is the tripwire). Effort: small. Wiring: generalize
`crates/spin-sim/tests/corpus_sim.rs` or add `tools/oracle/sim_multi_seed.sh` for
seeds `1,2,3,4,5,17,99` at `-u200`; keep default `run-tests.sh` at seed 1, add
`SIM_SEEDS=1,2,3,4,5 ./run-tests.sh`.

### F. Oracle-version drift guard

Catches an accidentally different Spin binary or goldens regenerated from a
different oracle. Effort: small. Wiring:

- Keep `tools/oracle/test_oracle_exists.sh`.
- Preflight asserting `Src/spin -V` and `tools/oracle/spin-oracle -V` are exactly
  `Spin Version 6.5.2 -- 18 September 2025` (verified current).
- Optionally hash `Src/spin` or the key sources (`Src/pangen*.c`, `Src/structs.c`,
  `Src/spin.y`, `Src/tl_*.c`, `Src/y.tab.h`).
- Run the preflight in `run-tests.sh` before the corpus gates.

### G. Strengthen `diff_run.sh` gen mode

Today `diff_run.sh <cand> gen <model>` compares **only `pan.c`**
(`tools/oracle/diff_run.sh:28`), hiding pan.h/t/m/b/p and gen.txt regressions.
Effort: small. Wiring:

- Add a `gen-all` mode capturing stdout/stderr as `gen.txt` and diffing all seven
  artifacts.
- Update `crates/spin-cli/tests/differential.rs` to call `run_diff_all("gen-all")`
  once `spin-cli -a` is wired.
- Keep `gen-file:<name>` / `SPIN_GEN_FILE=pan.t` for focused debugging.

## 7. Ordered Milestone Checklist

Each milestone: implement → adversarial review (opus → codex/gpt-5.5) → fix →
`./run-tests.sh` green → raise floor in a **separate** signed-off commit.

1. **Differential generator fuzzer first (§6.B).** Stand up `genmodel_gen.py` +
   `gen_fuzz.sh` over the currently-supported feature set; confirm zero diffs on
   novel valid models. This is the safety net for step 2.
   — *echo-differential fuzzer done (`ltl_echo_fuzz.sh`); the full seven-artifact
   `genmodel_gen.py` generator fuzzer is still TODO.*
2. **Close `patterns` / `pc10` (§3.1). — DONE.** Temporal-in-`Expr` parsing +
   two-tier `recursive`/`comwork` render with the by-name token-number leak; the
   hardcoded sim hack removed. Proven with synthetic oracle probes + the echo fuzzer.
3. **Raise all pangen floors to 78/78** (`corpus_gen.rs`). **DONE** — all seven
   `FLOOR_*` at 78; sim 78/78; LTL + echo fuzz green.
4. **Stand up Stage J (§5). — DONE (2026-07-08).** `pan_normalize.sh` +
   `diff_gen_compile.sh` + ignored `compile_verifier.rs` (memory-bounded via
   `-DMEMLIM`, `-O2→-O1→-O0` compile ladder); `VERIFY_PAN=1 ./run-tests.sh` →
   `verifier corpus default: 78/78 match`; non-vacuity perturbation test passes.
5. **Harness hardening (§6.C/E/F/G)** in small independent commits: `gen-all`
   diff mode, oracle drift guard, multi-seed sim, metamorphic tests.
6. **Stage-K sweep (§3 no-corpus/deferral entries).** For each: port faithfully
   with a synthetic oracle test + corpus addition + floor raise, OR keep a
   documented clean bail with an explicit reason. Suggested order (leverage /
   independence): `unless` (3.4) → random `??` recv (3.2) → remote var in LTL
   (3.3) → struct-field channels + queue init (3.6) → `run` struct args (3.7) →
   proctype-to-proctype remote ref local-vars (3.8) → for/select bounds (3.9) →
   deadvar mtype (3.12) → embedded C (3.5, largest) → invalid-input corners
   (3.10/3.11 — classify/scope, optional).
7. **Extend the fuzzer (§6.B) with an adversarial mode per closed gap** as each
   Stage-K item lands, so no closed feature can silently regress.
8. **Completion check (§1):** floors all 78, `./run-tests.sh` green, Stage J
   78/78, every §3 gap closed-with-test or explicitly scoped. Done.
