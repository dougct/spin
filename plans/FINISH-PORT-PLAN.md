# Plan: Finish the Faithful C→Rust SPIN `spin -a` + Simulator Port

> **⚠️ The live pending-work tracker is now [`PENDING-WORK.md`](PENDING-WORK.md).**
> This file is retained as REFERENCE: the milestone execution history (M0–M8) with
> per-milestone C-mechanism notes and exit criteria. Remaining work is tracked in
> `PENDING-WORK.md`.

**Goal**: Reach true completion of the SPIN 6.5.2 C→Rust port — the generator and
simulator are byte-/verdict-faithful to the frozen C oracle not only on the
78-model corpus (already met) but on **all valid Promela input**, with every
remaining gap either closed-with-test or explicitly, defensibly scoped out.

**Architecture**: `crates/spin-*` (lexer, parser, ast, sym, flow, fsm, pangen,
sim, ltl, pp, cli). The oracle is `Src/` (Spin 6.5.2, 18 Sep 2025) — **frozen,
NEVER modified**. Truth is derived by running `./Src/spin -a` / `-n` on
hand-written or fuzzed probes and diffing all seven artifacts
(`pan.{c,h,t,m,b,p}` + `gen.txt`) or the simulator trace.

**Tech Stack**: Rust (workspace, `cargo`), C oracle, bash oracle harness under
`tools/oracle/`, Python fuzzers (`genmodel*.py`, `genltl_mixed.py`).

---

## Plan review record

Adversarially reviewed by two independent reviewers (both returned NEEDS_REVISION;
both converged on the same Critical #1). Revisions below are applied.

- **codex / gpt-5.5** (`/tmp/finishplan-codex-review.md`): C1 — M1 root cause
  overclaims the C mechanism (`ana_seq` at `pangen5.c:846/850` DOES build the edge);
  C2 — plan omitted the `d_step`×`unless` clean-bail deferral. Verified the
  futexes→milestone mapping, floors, and out-of-scope exclusions are correct.
- **Opus-4.8, max reasoning** (subagent): confirmed C1 and pinned the *real* likely
  site — `huntele` (`pangen1.c:1266` atomicity-boundary guard), and showed candidate-2
  ("mark d_step-inner ineligible") is ALSO unfaithful (C's `eligible` at
  `pangen5.c:152-158` doesn't special-case them). Suggestions: keep M1 in `spin-pangen`
  (sim-safe; require the multi-seed sim sweep if `spin-flow` is touched); add a
  decision-stream mechanism proof to M1's exit; fix a stale albl doc header.

**Applied:** M1 root-cause rewritten (both candidates removed; re-rooted on
`huntele`/edge-derivation, decision-stream proof + sim-safety added to exit); M5.4
added for `d_step`×`unless`; M2 given a "trace C first" caveat; `build_step` ref
corrected to `fsm.rs`; M8.2 folds the stale albl header fix.

---

## 0. Current State (verified 2026-07-13, this session)

Re-ran the gates to establish ground truth (not trusting stale docs):

```text
gen corpus pan.{c,h,t,m,b,p}: 78/78 match   (all FLOOR_* = 78)
gen corpus gen.txt:           78/78 match   (FLOOR_GEN_TXT = 78)
thirdparty corpora (albl+futexes, 51 runnable):
                              32 MATCH / 5 MISMATCH / 14 ORACLE-REJECT
```

**DONE (Definition-of-Complete items 1, 2, 3, 5 — corpus-scoped):**

- **Generator**: byte-exact 78/78 on all seven artifacts; every ratchet floor at 78.
- **Simulator**: 78/78 (seed 1); 7-seed sweep 546/546 (`SIM_SEEDS=1,2,3,4,5,17,99`),
  now a hard gate (the pftp/rendezvous break-target `Rand()` desync is fixed).
- **Stage J** (verdict-equivalence): 78/78 — every `pan.c` compiles (`-O2→-O1→-O0`
  ladder, `-DMEMLIM`) and its verification verdict/state/transition/atomic-step
  counts match the oracle; 29 corpus models detect real errors end-to-end;
  non-vacuity tripwire passes.
- **Stage-K no-corpus sweep** (most of it): §3.2 random `??` recv, §3.3 remote var
  in `ltl{}`, §3.4 `unless`, §3.5 embedded C (`c_code`/`c_expr`/`c_state`/`c_track`),
  §3.6 struct-field channels, §3.7 `run` struct args, §3.8 proctype→proctype remote
  refs, §3.14 explicit `hidden`, §3.15 scalar + bare-array inline-init — each
  byte-exact on synthetic `stagek_oracle.rs` probes.
- **Harness (§6)**: Stage J (§6.A), generator fuzzer (§6.B, opt-in), metamorphic
  seeds, multi-seed sim hard gate (§6.E), oracle-version drift guard (§6.F),
  `gen-all` diff (§6.G).
- **Third-party HSF-SPIN (albl)**: 27 MATCH / 0 MISMATCH / 8 ORACLE-REJECT — bug
  classes A–F + findings 001–004, 005(#1,#3,#4,#5), 006, 007–009, 011, 012, 012b,
  015 all fixed.
- **Third-party futexes**: 5 MATCH / 5 MISMATCH / 6 ORACLE-REJECT — 013c1/c2
  (drepper_mutex1) + 014 (condvar1..4) fixed.

**OPEN (Definition-of-Complete item 4 — "classify EVERY gap" — the remaining work):**

The 78-corpus is complete; these are shapes the corpus does not cover, found by the
third-party corpora and the §6.B fuzzer. All are on VALID input.

| # | Gap | Where it bites | Kind | Milestone |
|---|-----|----------------|------|-----------|
| **010δ / 013c** | `d_step` as an `atomic`-`if` option over-merges the convergence `.(goto)` join | drepper_mutex3/3b; the 1 remaining §6.B fuzzer mismatch (134/135) | wrong bytes, **verdict-equivalent** | **M1** |
| **011-sub** | `d_step { {…} stmt }` emits a redundant `goto S_00N_0` to the next line | gustedt_mutex1/2 | wrong bytes, **verdict-equivalent** | **M2** |
| **005 #2 residual** | `drepper_mutex2` `src_ln` off-by-one (a distinct pre-existing debug-table divergence, untouched by the `opt_marker` fix) | drepper_mutex2 | wrong bytes (pan.c debug table only), **verdict-equivalent** | **M3** |
| §3.15 rem. | array `= expr` broadcast (put_pinit drop); array `= {list}` per-element merge; struct-bare `T foo;` no-code element | no corpus | wrong bytes | **M5** |
| §3.16 | sibling `{}{}` blocks (parser rejects 2nd `{`); deeply-nested empty blocks flow mis-link; labeled-block-`unless` | no corpus (rare/invalid) | parser/flow gap | **M5** |
| §3.13 | struct-ARRAY with a chan field; array-element `xr`/`xs` | no corpus | clean bail (latent) | **M5** |
| §3.4 tail | `d_step` × `unless` (d_step is an unless normal body, or contains one) — `put_sub`/`putcode` unless handling unported | no corpus (valid, oracle-accepted) | **clean bail today** (`dstep_unless_interaction_bails`) — port or explicitly scope | **M5** |
| §3.17 | sim warning for a nested initialized chan decl | no corpus | sim-diagnostic only | **M6.2 DONE — PORTED byte-exact** |
| §3.11 | sim `proc[i]@label` wrong-proctype runtime diagnostic | error case (invalid input) | sim-diagnostic only | **M6.2 DONE — DOCUMENTED (valid refs 78/78; `saw`-suffix needs parser lookahead)** |
| FOUND_DIVERGENCES2 | `enabled(pid)` / `pc_value(pid)` used OUTSIDE a never claim return 0 in sim (oracle warns + returns live value) | sim | wrong sim value | **M6.1 DONE — PORTED byte-exact** |
| FOUND_DIVERGENCES D1/D2 | sim `printf` `%c`>=128 raw byte; `%x`/`%o` 32-bit view | sim | wrong bytes | **M6.x DONE — PORTED (Vec<u8> output)** |
| FOUND_DIVERGENCES D3/D4 | depth-limit dump after `ch?rv`; `else`+i/o diagnostic | sim | D3 wrong dump / D4 missing warn | **M6.x — D3 already fixed (verified); D4 DOCUMENTED (`saw`-suffix)** |
| §3.10 | unknown / forward / undefined label: Rust lenient, oracle fatals | invalid input | optional-fatal | **M5** |

**Out of scope by design (do NOT chase — need a CLI/API flag that does not exist):**
`separate`/`-S1`/`-S2` compilation; `-m` msg-loss, `-r` rendezvous-opt, `-o*`
optimizer toggles; guided-trail `-t` replay. Verifier compile variants
`-DSAFETY`/`-DBFS`/`-DBITSTATE` are a valuable Stage-J follow-up but do not gate
completion (M7, optional).

---

## 1. Definition of Done (the finish line)

1. **Byte-exact generator** on all 78 corpus models — HELD (regression gate).
2. **Green suite**: `./run-tests.sh` green; `VERIFY_PAN=1` Stage J 78/78;
   `SIM_SEEDS=1,2,3,4,5,17,99` 546/546.
3. **Third-party corpora fully classified**: `THIRDPARTY_GEN=1` shows **0 MISMATCH,
   0 RUST-BAIL** across `albl` + `futexes` — every runnable model is MATCH or a
   justified ORACLE-REJECT (genuinely-invalid vanilla-Spin input).
4. **§6.B generator fuzzer is a HARD GATE**: a scaled campaign
   (`GEN_FUZZ_N≥25`, seeds 1..6, all knobs ON) is 100% clean; `run-tests.sh`
   step 6 flips `WARN`→`bad`.
5. **Every §3 no-corpus gap closed-with-test or explicitly scoped** with a written
   reason (DoC item 4, for *all valid input*, not just the corpus).
6. **Discipline intact**: no `Src/` changes; every fix has a faithful C-mechanism
   port (NO HACKS) + a synthetic-oracle probe; floor/manifest ratchets ship in
   commits separate from logic; DCO sign-off on all commits.

---

## 2. Standing Rules (override defaults — obey exactly)

1. **Four pillars, in order: Correctness, Simplicity, Elegance, NO HACKS.** Port
   C's *mechanism*, not its output on today's corpus. A corpus-fit constant, magic
   number, or model-name special-case is a HACK — even to satisfy a review comment.
   Every fix must generalize; prove it with `./Src/spin -a` on a synthetic probe
   and/or the fuzzer, never "the 78 still pass."
2. **NEVER modify `Src/`.** It is the frozen oracle.
3. **Run the C oracle with an ABSOLUTE model path** in a mktemp scratch dir
   (`/tmp/cmp.sh <abs-model>` is the canonical byte-comparison probe; it litters
   `pan.*` in cwd otherwise, and a relative path silently produces garbage).
4. **After every milestone: extra-thorough adversarial review** — opus pass, then
   `codex`/`gpt-5.5` (background it: `nohup codex exec --dangerously-disable-linux-sandbox
   "<prompt>" > /tmp/<name>-review.md 2>&1 &`, poll, then plan + execute the fixes,
   re-review if needed).
5. **`./run-tests.sh` after every milestone** (not just per-crate `cargo test`).
6. **Ratchet floors / manifest baselines only go UP, in a commit SEPARATE from the
   logic change** (`corpus_gen.rs` `FLOOR_*`, `tests/thirdparty/*/manifest.tsv`).
7. **DCO sign-off** on every commit (`git commit --signoff`).
8. **Verify status against code, not the plan tables** — they go stale; several
   features were already implemented when a table said otherwise.
9. **Proceed autonomously** through steps within a milestone; stop and report at
   milestone boundaries (executing-plans batch checkpoints).
10. `arc lint` is Meta-monorepo only — this repo uses `cargo fmt` + `cargo clippy`
    via `./run-tests.sh`.

### Canonical commands

```bash
./run-tests.sh                                    # full suite (per milestone)
VERIFY_PAN=1 ./run-tests.sh                       # + Stage J 78/78
SIM_SEEDS=1,2,3,4,5,17,99 ./run-tests.sh          # + 7-seed sim sweep
THIRDPARTY_GEN=1 cargo test -p spin-pangen --test thirdparty_gen -- --nocapture
GEN_FUZZ_KEEP=1 bash tools/oracle/gen_fuzz.sh 25 1 2 3 4 5 6   # §6.B campaign
cargo test -p spin-pangen --test corpus_gen -- --nocapture     # 78/78 gate
cargo test -p spin-pangen --test stagek_oracle -- --nocapture  # synthetic probes
/tmp/cmp.sh <abs-model>                           # byte-diff a single model
cargo run -q -p spin-pangen --example dump -- <abs-model> <outdir>
tools/oracle/thirdparty_diff.sh <model> [-DN=.. -DM=..]        # one third-party model
```

---

## Milestone dependency table

| Group | Milestone | Depends on | Can parallelize with |
|-------|-----------|-----------|----------------------|
| A | **M0** Baseline + housekeeping | — | — |
| B | **M1** d_step-in-atomic merge (010δ/013c) | M0 | M3 |
| B | **M3** drepper_mutex2 src_ln (005#2 res.) | M0 | M1 |
| C | **M2** d_step `{…} stmt` redundant goto (011-sub) | M0 | M1, M3 (touches same files — serialize edits) |
| D | **M4** Promote §6.B fuzzer to hard gate | M1, M2, M3 | M5 |
| D | **M5** No-corpus §3 corners | M0 | M4 |
| E | **M6** Simulator completeness | M0 | M4, M5 |
| F | **M7** Harness hardening finish (opt.) | M4 | M6 |
| G | **M8** Completion sweep + archive | all | — |

M1 is the highest-leverage item: it is simultaneously the last §6.B fuzzer
mismatch AND the root cause of drepper_mutex3/3b, and it unblocks the M4 hard-gate.
It is also the highest-risk (a shared FSM-construction change touching every d_step
model) — do it first, carefully, corpus-guarded.

---

## M0 — Baseline verification + housekeeping

**Objective**: Prove the tree is green from a clean state and remove scratch cruft
so later diffs are clean.

### M0.1 Confirm green baseline
- `./run-tests.sh` → ALL CHECKS PASSED.
- `VERIFY_PAN=1 cargo test -p spin-pangen --test compile_verifier -- --ignored --nocapture`
  → `verifier corpus default: 78/78 match`.
- `SIM_SEEDS=1,2,3,4,5,17,99 cargo test -p spin-sim --test multi_seed_sim -- --ignored --nocapture`
  → `546/546`.
- `THIRDPARTY_GEN=1 cargo test -p spin-pangen --test thirdparty_gen` → baseline held
  (32/5/14). *(Verified this session.)*

### M0.2 Housekeeping (separate signed-off commit)
- Remove the stray empty `condvar1/` directory in the repo root (leftover cpp
  scratch from the futexes session — confirm empty with `find condvar1 -type f`
  first).
- Confirm `.gitignore` covers oracle scratch (`pan.*`, `_spin_nvr.tmp`).
- **Do not** delete `FOUND_DIVERGENCES*.md` yet — M6 consumes them; delete/fold in M8.
- Leave the historical `PHASE*_PLAN.md` / `plans/spin-rust-migration-phase8*.md`
  in place (archived in M8).

**Exit**: clean `git status`; suite green; scratch dir gone.

---

## M1 — `d_step` inner-element merge into the outer convergence join (010δ / 013c)

> **STATUS: COMPLETE (2026-07-14).** Split into two faithful fixes:
> (a) **010δ / pan.h/t/b** — `walk_atomic` status-bit fix so a nested `d_step`'s inner
> elements don't acquire the outer `ATOM` bit (commit 3146b8c); (b) **011 / pan.m** —
> `build_wrapper` freezes wrapper-body `extent = last` so the d_step emitter keeps its
> goto-to-tail (commit bc8465b, see M2). Together they flip drepper_mutex3/3b → MATCH
> (013c CLOSED). Gates: corpus 78/78 (7 artifacts) + Stage J 78/78 + LTL fuzz
> 2498/2498 + multi-seed sim 546/546. Manifest ratcheted (commit e3f43bf). The
> §6.B-fuzzer promotion to a hard gate remains M4.

**This is the crux gap.** It is the sole remaining §6.B fuzzer mismatch (134/135)
and the root cause of drepper_mutex3/3b. **Verdict-equivalent** today (compiles,
runs, matches counts) but wrong bytes across pan.t/m/b/h — so it must be fixed
faithfully, not hacked, and must NOT regress the byte-exact 78-corpus.

### Minimal repro (from HARNESS-FINDINGS.md finding 010)
```promela
chan c1 = [0] of { int };
active proctype P() {
  byte l2; bool l1;
  do
  :: (l2 <= 5) ->
    atomic {
      if
      :: (l2 > 1) -> skip;
      :: nempty(c1) -> d_step { l1 = 1 }
      :: else -> skip;
      fi
    }
  :: else -> break
  od
}
```

### Root cause (CORRECTED after adversarial review — read this carefully)

> **Both reviewers (codex + Opus-4.8) flagged that the earlier "C has no chainable
> edge into the join / d_step is one opaque node" framing (inherited verbatim from
> HARNESS-FINDINGS 013c) is CONTRADICTED by the C source.** `ana_seq`
> (`Src/pangen5.c:840-850`) handles `ATOMIC`/`D_STEP`/`NON_ATOMIC` *identically* for
> FSM construction: it sets `t->last->nxt = e->nxt` (`:846` — wires the inner-last to
> the d_step's OWN successor, i.e. the outer join) and then `ana_seq(t)` (`:850`)
> recurses **into** the body, so the d_step's inner elements ARE FSM states in C and
> the inner-last DOES carry an edge to the join. The Rust `Seq` handling
> (`crates/spin-pangen/src/fsm.rs:306,321`) is analogous. **The raw FSM edge is
> present on BOTH sides.** This matches finding 010's own more-careful note
> (`HARNESS-FINDINGS.md:623`: "both sides build the same `t->last->nxt = e->nxt`
> edge, so the divergence is in the merge-chain decision, not the raw FSM edges").

The divergence is **purely in the merge-chain DECISION**, not the FSM edges:
- C's `FSM_MERGER` 1st scan makes the if-convergence `.(goto)` join a **`merge_single`**
  (`Src/pangen5.c:284-289`) because its target is a `DO`, which `eligible()` vetoes
  (`:142` DO, `:144` D_STEP). A `merge_single`-only element renders via `put_el`'s
  GENERIC case (`Src/pangen2.c:1897` — the gate checks ONLY `merge`/`merge_start`) →
  the `settr(…,1,0,…)` placeholder (casenr 1).
- The Rust port reaches the same `.(goto)` via `build_step` **recursion from the
  d_step's inner-last element** and stamps `merge` (a real backup-id, `settr(…,8,8,…)`)
  → NTRANS off by one; with an enclosing `for` the increment is wrongly dropped dead.

### Where the merge decision diverges — hypothesis to CONFIRM, not assume
- Do **not** "remove the FSM edge" (contradicts `:846/:850`) and do **not** "mark
  d_step-inner elements ineligible": C's `eligible` (`Src/pangen5.c:152-158`) does NOT
  special-case d_step-inner elements — an atomic/d_step inner element *skips* the
  `has_global` veto (`!(el->status & (2|4))` is false inside an atomic), so it IS
  eligible. Marking it ineligible would diverge from C's own `eligible`. Both old
  candidate approaches were unfaithful; they are removed.
- The mechanism that keeps the join a `merge_single` in C most likely lives in
  **`huntele`** (`Src/pangen1.c:1229-1275`): its `.`/`GOTO` collapsing (`:1248-1253`)
  interacting with the atomicity-boundary guard `if ((o & ATOM) && !(g->status & ATOM))
  return e;` (`:1266`). When the merge chain follows an edge *derived from* the
  inner-last (which carries `o & ATOM`) toward the non-atomic `DO` head, C's `huntele`
  returns early at the atomicity boundary, so the chain never reaches/absorbs the join.
  This is an **edge-target / `huntele` faithfulness** question. It is a hypothesis —
  **confirm it by the instrumented C-vs-port decision-stream diff (Step 1) before
  writing any code.**

### C refs
- `Src/pangen5.c:840-850` (`ana_seq` ATOMIC/D_STEP/NON_ATOMIC: `t->last->nxt = e->nxt`
  at :846, `ana_seq(t)` recurse at :850 — the shared raw edge),
- `Src/pangen5.c:130-170` (`eligible`/`canfill_in`; `:142` DO veto, `:144` D_STEP veto;
  `:152-158` the `has_global` veto that an atomic-inner element SKIPS),
- `Src/pangen5.c:284-289` (`FSM_MERGER` 1st scan → `merge_single` when the target's
  first edge is not eligible),
- `Src/pangen1.c:1229-1275` (`huntele`: `.`/`GOTO` collapse :1248-1253, atomicity
  boundary guard :1266 — the LIKELY divergence site),
- `Src/pangen2.c:1689-1690,1820` (`merge_mark`), `:1897` (`put_el` generic gate =
  `if (e->merge_start || e->merge) goto non_generic;`), `:2091` (`patch_atomic`),
- `Src/flow.c:1103` (`walk_atomic` NON_ATOMIC conversion — already ported, finding 005#1).

### Rust refs
- `crates/spin-pangen/src/fsm.rs` — `MergeFacts::analyze`, **`build_step` (the merge
  recursion lives HERE, not in pant.rs)**, the port's `huntele`-equivalent / edge-target
  derivation, `DBG_MERGE` trace. This is the primary edit site; it is **pangen-only and
  sim-safe** (the sim walks `spin-flow`'s `FlowGraph`, a different graph — confirmed by
  Opus review).
- `crates/spin-pangen/src/pant.rs` — `put_el`/`put_branch` (consumes the merge decision).
- `crates/spin-pangen/src/dstep.rs` — d_step body walk (emission side).
- **Avoid `crates/spin-flow/src/build.rs` (`build_wrapper`, ~:747) unless unavoidable** —
  that FlowGraph is SHARED with the simulator; a change there needs the full multi-seed
  sim sweep in the exit (see below).

### Faithful mechanism to port
Reproduce C's merge-chain decision so the port ALSO leaves the join `merge_single`
(generic, casenr 1) rather than stamping `merge`. Per the hypothesis above this is
most likely in the port's `huntele`/edge-target derivation (respect the atomicity
boundary when the chain is derived from an atomic inner-last) — NOT the FSM edge set,
NOT d_step-inner ineligibility. **Pin the exact site by the decision-stream diff first.**

### Steps
1. **Reproduce + instrument.** Save the minimal repro; `/tmp/cmp.sh` it to confirm the
   pan.t/m/b/h diff. Build an out-of-`Src` instrumented oracle copy (the 013c/`MERGELOG`
   methodology) logging every `SCAN1`/`merge_single`/`eligible`/`huntele` decision on
   this model; produce the port's `DBG_MERGE` log; **diff the two decision streams to
   pin the EXACT divergent decision** (which element, which target, `merge_single` vs
   `merge`, and *why* — eligibility vs `huntele` collapse-target at the atomicity
   boundary). *(Systematic-debugging Phase 1: no fix until root cause is confirmed.)*
2. **Form a single hypothesis** from the diff (expected: a `huntele`/edge-target
   atomicity-boundary difference). Write it down. Do NOT assume either removed candidate.
3. **Implement the smallest faithful change** in `fsm.rs` (keep it in spin-pangen).
4. **Corpus guard FIRST**: `cargo test -p spin-pangen --test corpus_gen` must stay 78/78
   (every d_step corpus model is the blast radius). Regress → hypothesis wrong → step 1.
5. **Probe**: add `stagek_oracle.rs::dstep_atomic_if_merge_matches_oracle` (repro +
   variants: d_step-option with/without enclosing `for`, nested in `do`, multiple d_step
   options, plain-block option control which is already byte-exact). Byte-exact on all 7.
6. **Decision-stream proof**: assert the post-fix port `DBG_MERGE` stream MATCHES the
   instrumented C stream on the repro — proves the join is `merge_single` for the RIGHT
   reason, not a coincidental byte match. *(Both reviewers required a mechanism proof,
   not bytes-only.)*
7. **Stage J** the repro (compile+run; counts already equal — confirm still equal).

### Exit
- Repro + variants byte-exact **AND** the `DBG_MERGE` decision stream matches
  instrumented C (mechanism proof, not bytes-only).
- corpus 78/78; sim 78/78; **if any `spin-flow` change was needed, also
  `SIM_SEEDS=1,2,3,4,5,17,99` = 546/546** (the shared FlowGraph); Stage J holds.
- `drepper_mutex3.pml` / `drepper_mutex3b.pml` flip MISMATCH→MATCH
  (`tools/oracle/thirdparty_diff.sh drepper_mutex3.pml -DNUM_THREADS=2`).
- Adversarial review confirms faithful (the fix matches C's own `eligible`/`huntele`;
  it does NOT special-case d_step or remove an edge).
- **Separate commit** raises the futexes manifest baseline for the two rows.

---

## M2 — `d_step { {…} stmt }` goto-to-tail (finding 011 sub-issue) — COMPLETE

> **STATUS: COMPLETE (2026-07-14, commit bc8465b).** The original hypothesis below
> was BACKWARDS: the port was not emitting a *redundant* goto — it was **DROPPING** the
> `goto S_00N_0;` that C **keeps** before the successor's label. Tracing the exact repro
> (`d_step { { g=1; g=2 } printf }`) on both sides showed the port's `put_code` never
> hit its `e == last` boundary because the wrapper body's `extent` was `None` (C's
> `close_seq`, flow.c:222, freezes `extent = last` for EVERY sequence; the port did so
> for proctype bodies, branch options, and unless operands but not wrapper bodies). One
> line in `build_wrapper` (`body_seq.extent = body_seq.last`) closes it. Flips
> drepper_mutex3/3b + gustedt_mutex1 → MATCH and clears gustedt_mutex2's pan.m (its
> pan.c src_ln = finding 005 #2 = M3 remains). Probe `dstep_block_then_stmt_matches_oracle`
> (`dstep_block_tail`, 5 shapes). The codex caveat below was right that the mechanism
> was subtler than "suppress a goto" — it was the opposite of a suppression entirely.

**Objective (as originally framed — see STATUS above for the actual resolution)**: A
`d_step` whose first statement is a nested block FOLLOWED by another statement was
believed to emit a *redundant* `goto S_00N_0;`; in fact the port DROPPED a goto C keeps.
Verdict-equivalent; closes gustedt_mutex1/2.

### Root cause (from HARNESS-FINDINGS finding 011)
Finding 011's main case (`d_step { {…} }`) is fixed. The narrower case
`d_step { {…} stmt }` was the wrapper-body `extent` gap (see STATUS above), NOT a
`Dested`/mopup goto-suppression rule as originally hypothesised.

### C refs
- `Src/dstep.c:40-48` (`dested`/`LastGoto`), `:216-219,:285` (`putcode`
  nested-block + second reached block), and the **multiple** goto-emission sites
  around `Dested`/`LastGoto` (`:326`, `:417`) — the mopup/`Dested` goto suppression.

### Rust refs
- `crates/spin-pangen/src/dstep.rs` (`dested`, `LastGoto`, the epilogue goto),
- `crates/spin-pangen/src/pant.rs` (label emission / `just_guards` arm added for 011).

> **Reviewer caveat (codex):** the mechanism is likely **subtler than "suppress a
> goto to the immediate successor"** — `dstep.c` has several goto-emission sites
> gated by `Dested`/`LastGoto` (`:326`, `:417`), so the suppression is stateful, not
> a single local check. TRACE the C emission on the exact repro before implementing;
> do not port a simplified rule.

### Steps
1. Minimal repro: `init { d_step { { skip } skip } }` (+ the gustedt shape). `/tmp/cmp.sh`.
2. **Trace C first** (systematic-debugging Phase 1): instrument `dstep.c`'s
   `Dested`/`LastGoto` state to see exactly which site emits (or suppresses) the goto
   on this repro, and diff against where the port emits `goto S_00N_0`. Only then form
   the hypothesis — the rule may be stateful (mopup), not "target is the next label".
3. Port the suppression faithfully (only when the goto target is the immediate
   textual successor — do not over-suppress real gotos).
4. Corpus 78/78 guard (every d_step model).
5. Probe `stagek_oracle.rs::dstep_nested_block_then_stmt_matches_oracle`
   (single/double nested, block-then-stmt, block-then-two-stmts).
6. gustedt_mutex1/2: `thirdparty_diff.sh gustedt_mutex1.pml -DNUM_THREADS=2` → MATCH.

### Exit
- Repro + variants byte-exact; corpus 78/78; Stage J holds.
- gustedt_mutex1/2 flip MISMATCH→MATCH; **separate** manifest-baseline commit.
- Adversarial review; run-tests green.

---

## M3 — `drepper_mutex2` `src_ln` off-by-one (finding 005 #2 residual)

> **STATUS: COMPLETE (2026-07-14, commit b0dce93).** Turned out to be TWO distinct
> `nn`-line-selection ports, both faithful (C's `nn`, main.c:1344, sets a node's line
> from its first arg token):
> (a) **printf line (drepper_mutex2)** — `nn($3=STRING, PRINT, …)` (spin.y:682) stamps
> the format STRING's line, not the `printf` keyword; the port used the head. Fixed in
> `print_stmt` (publish the string line via `nn_line`, treat `Print` as nn-headed).
> (b) **inline call-site join line (gustedt_mutex2)** — C's join lookahead runs at the
> call site BEFORE `pickup_inline` switches `lineno`/`Fname`, so a join before an inline
> call takes the call-site line/file while the block-wrapper takes the def. Fixed by
> adding `Step::head_file` and giving the expanded-inline wrapper a call-site
> `head_line`/`head_file` with def `line`/`file`; the flow join lookahead reads
> `head_file`. Probes `print_multiline_line_matches_oracle`,
> `inline_call_site_line_matches_oracle`. Gates: corpus 78/78 (7 artifacts) + Stage J
> 78/78 + LTL fuzz 1498/1500 + multi-seed sim 546/546. **ALL 10 runnable futexes now
> MATCH (0 MISMATCH)**; manifest ratcheted (commit a03f614).
>
> **Adversarial review (2×) closed the whole `nn`-line family + the sibling join site:**
> printm line = arg line (commit 777d0f3), set_priority line = value-arg line (dbd1c0e),
> and `build_branch`'s option-boundary join now reads `head_file` (603b4bd, the sibling
> of the `build_seq` fix). Both reviewers verified the two core fixes faithful. A
> separate dead-var/inline-arg over-hide gap they flagged is documented as **finding 017**
> (deferred to M5, not line-stamping). The M4 §6.B-fuzzer promotion is next.

**Objective**: A distinct pre-existing `src_ln` debug-table divergence on
drepper_mutex2, NOT the for-increment `opt_marker` class already fixed. pan.c
error-trail line table only → verdict-equivalent, but wrong bytes.

### Steps
1. `tools/oracle/thirdparty_diff.sh drepper_mutex2.pml -DNUM_THREADS=2`; isolate the
   exact `src_ln{tn}` entry that diverges and the statement shape around it (the
   013c note says "the c1 hunk shrank around it but did not touch it" — so it is an
   independent line-stamping case).
2. Reduce to a minimal synthetic model that reproduces the single `src_ln` off-by-one
   (bisect the futex model down; `/tmp/cmp.sh`).
3. Root-cause the line-stamp against C's `putsrc`/element-line assignment
   (`Src/pangen3.c:122` keep-first; `Src/flow.c` element line assignment) — as with
   005 #2, it is likely a C **call-order / line-lookahead** subtlety, not a keep-first
   race. Port faithfully in `crates/spin-flow/src/build.rs` (the line-stamp source),
   NOT a pan.c post-patch.
4. Corpus 78/78 guard (the src-map touches every model's pan.c debug table).
5. Probe `stagek_oracle.rs::<name>_srcln_matches_oracle` for the minimal shape.
6. drepper_mutex2 → MATCH.

### Exit
- Minimal repro byte-exact on pan.c (and all others unchanged); corpus 78/78.
- `drepper_mutex2` flips MISMATCH→MATCH → **futexes now 0 MISMATCH**; separate
  manifest-baseline commit. Adversarial review; run-tests green.

**After M1+M2+M3: `THIRDPARTY_GEN=1` = 0 MISMATCH, 0 RUST-BAIL across both corpora
(DoC item 3 met).**

---

## M4 — Promote the §6.B generator fuzzer to a HARD GATE

> **STATUS: COMPLETE (2026-07-14).** (1) Clean-sweep `gen_fuzz.sh 25 1..6` (default
> knobs) = **135/135** (was 134/135; M1 closed the last). (2) Knobs-ON campaign
> (`GENFUZZ_{EMBEDDED_C,FORIN_ARRAY,PRIORITY,UNLESS}=1`, 40×8 seeds) surfaced two classes:
> **finding 018** (unless escape-clause I_GLOB via walk-time `mark` — 6 pan.t-only diffs;
> FIXED by a persistent `mark_seq` set, commit 5fba06b, probe `unless_escape_iglob`,
> 4 shapes both directions) and the **d_step×unless documented bail** (11 diffs; the
> generator failed to steer around it — commit 5fde48e threads a `no_dstep` ctx flag,
> restoring the docstring invariant per M5.4). After both: **299/299, 0 MISMATCH**.
> (3) Generator extended to emit the M2 `d_step { {block} stmt }` shape (commit 40247b2;
> M1 d_step-in-atomic-if already appears 71× per 320 models, M3 line-stamping covered by
> stagek probes). (4) **WARN→bad**: `run-tests.sh` step 6 is now a hard gate (default-ON
> smoke count, knobs-ON, skips cleanly without the oracle; commit e41358d) — a deliberate
> perturbation (reintroducing finding 018) is caught (10 MISMATCH → FAIL). (5) Stage J ×
> fuzzer on 12 NOVEL knobs-ON models: **12/12 verdict-equivalent**. Full suite green
> (corpus 78/78×7 + Stage J 78/78 + LTL 1498/1498 + third-party 37 MATCH/0 MISMATCH +
> multi-seed sim 546/546 + gen-fuzz hard gate 40/40). **DoC item 4 (§6.B hard gate) met.**

**Objective**: With 010δ closed (the last of findings 001–010), the default-knob
fuzzer sweep should be 100% clean; make it a blocking gate and run a scaled
adversarial campaign with all knobs ON to surface any remaining hidden class.

### Steps
1. **Clean-sweep check**: `GEN_FUZZ_KEEP=1 bash tools/oracle/gen_fuzz.sh 25 1 2 3 4 5 6`
   with default knobs → expect 135/135 (was 134/135). Triage any residual.
2. **Knobs-ON campaign**: run with `GENFUZZ_EMBEDDED_C=1 GENFUZZ_FORIN_ARRAY=1
   GENFUZZ_PRIORITY=1 GENFUZZ_UNLESS=1` (all closed features) at higher `N`/more
   seeds. Every mismatch is a new finding → append to `HARNESS-FINDINGS.md`,
   root-cause (systematic-debugging), fix faithfully with a probe, corpus-guard,
   loop until zero. *(Findings 001–004 were surfaced exactly this way.)*
3. **Extend the generator** to emit each M1/M2/M3/M5 closed shape (adversarial mode
   per closed gap, §6.B coverage note + §6.D) so no closed feature can silently
   regress: d_step-in-atomic-if, d_step `{…} stmt`, array inline-init variants, etc.
4. **Flip WARN→bad**: in `run-tests.sh` step 6, make a fuzzer mismatch fail the
   suite; set a sane default (`GEN_FUZZ_N` smoke count) or keep opt-in-but-hard.
5. **Stage J × fuzzer on NOVEL models** (`tools/oracle/diff_gen_compile.sh`): for a
   sample of fuzzer models, compile+run both verifiers and compare verdict/counts —
   the non-tautological safety net the byte-exact corpus can't provide.

### Exit
- Scaled campaign (knobs ON) 100% clean over multiple seeds; `run-tests.sh` step 6
  is a hard gate; a deliberate perturbation is caught. Adversarial review; green.

---

## M5 — Close (or explicitly scope) the no-corpus §3 corners

> **STATUS: COMPLETE (2026-07-15).** All §3 corners closed-with-probe or explicitly
> scoped. New byte-exact ports (each a `stagek_oracle` probe, corpus 78/78 gen+sim):
> - **M5.1a** array `= expr` startup broadcast retention at non-init_ok scope
>   (`add_decl_inits` nulls only a non-array scalar) — `array_broadcast_init` (7).
> - **M5.1c** struct/typedef bare-decl NO-CODE inline element (C's `check_track ==
>   STRUCT`, ported via `is_struct_track` gating comment/body/backup) —
>   `struct_bare_inline` (9).
> - **M5.2 §3.13** struct-ARRAY variable with a chan field (per-element queue set +
>   `q_cond` Nid loop, `ini_struct` `for i`) — `struct_array_chan_field` (6).
> - **M5.3c §3.16** labeled-block `unless` label-lift (`lift_labeled_unless`, C's
>   `do_unless` flow.c:247) — `block_flow_corners` (8, incl. sibling `{}{}` and
>   deep-nested empty blocks, which were already closed; regression-guarded).
> - **finding 019** struct FIELD scalar/array default init (`typedef T{byte x=3}`) —
>   gen + sim — `struct_field_default` (7).
> - **finding 017** an inline-actual global is accessed, not auto-hidden (C's
>   `trapwonly`) — `inline_actual_read` (6); clean cross-crate port via `Program.1`.
>
> Explicitly SCOPED (documented, fuzzer-steered / invalid-input):
> - **M5.1b §3.15** nested array `= {list}` — PROVEN oracle-REJECT (`non_fatal`
>   "cannot use an array list initializer here", pangen2.c:3170), not a merge chain.
> - **M5.4 §3.4-tail** d_step/atomic (labeled or direct) as an `unless` normal body —
>   clean bail (`has_wrapper_normal_unless` + `dstep_unless_interaction`); the §6.B
>   fuzzer is provably steered (`stmt_unless` wraps in `{…}` + `no_dstep`). C's
>   body/wrapper `Seqno` split (and the label-lift's `make_atomic` bypass) is a shared-
>   builder restructure beyond a modest extension.
> - **M5.5 §3.10** unknown/forward/undefined label — invalid input (oracle fatals);
>   documented lenience, consistent with the other invalid-input corners (empty block
>   `{ }` syntax error; a const inline-actual written by the body → `3=1` syntax error).
> - **§3.13-tail** a `typedef` FIELD that is ITSELF a struct array (`typedef T { In
>   inr[2] }`) — VALID input, still a clean bail (`has_struct_array`); the `(path,type)`
>   walkers don't loop a nested struct field's own `nel`. Distinct from M5.2 (a struct
>   ARRAY *variable*, which IS closed). No corpus/fuzzer hits it.
>
> **Adversarial review (codex + code-reviewer, 2026-07-15):** both confirmed the core
> mechanisms FAITHFUL (finding-017 threading, `is_struct_track`, M5.2, M5.4 bail,
> finding-019). Two byte-divergences found & FIXED (commit follows): (1) label-lift
> stamped the block's `}` line instead of the LABEL's line (`No->ln`) — diverged
> `pan.c` `src_ln` when the label is on its own line; (2) an inline actual's
> struct-field ARRAY INDEX (`foo(s.a[g])`) missed the index variable. Plus probes for
> both + the direct/labeled atomic-unless bail, and a stale-comment fix.
>
> Gates: corpus 78/78 (7 artifacts) gen + sim; full stagek 59 probes; knobs-ON gen-fuzz
> 0 MISMATCH; third-party 0 MISMATCH held.

Each entry: port faithfully with a synthetic-oracle probe, OR keep a documented
clean bail with a written reason. This satisfies DoC item 4 for all valid input.

### M5.1 §3.15 remaining array/struct inline-init (`initialization_ok == 0`)
Scalars + bare arrays are done. Remaining (each a distinct C mechanism,
`Src/spin.y:434-485`):
- **array `= expr` broadcast** (`byte a[N] = 5;` in a nested scope): C keeps the
  startup broadcast with NO inline element (`spin.y:474-479`). Rust currently DROPS
  the startup broadcast for a nested-block array local — a pre-existing
  `put_pinit`/`do_var_iniv` gap in `crates/spin-pangen/src/pang.rs`. Port the
  broadcast retention.
- **array `= {list}`** (`byte a[N] = {c0,c1};`): C inlines a per-element merge chain
  (`spin.y:447`, `,`-list codegen). Port the list-element inline chain.
- **struct-bare `T foo;`** in a nested scope: C inlines a no-code element
  (`keep_track_off` → `check_track==STRUCT` break, `spin.y:434` + `pangen2.c:103`).
  Port the no-code element.
- Probes in `stagek_oracle.rs`: `array_broadcast_init`, `array_list_init`,
  `struct_bare_inline`. Byte-exact + sim-matched + corpus 78/78.

### M5.2 §3.13 struct-ARRAY with a chan field
- Currently a clean bail (`has_struct_array` in `pant.rs`). Port the per-element
  Nid+queue (`Src/structs.c:313` `ini_struct`'s `for i`, `:338-343` `cpnn`) OR
  keep the bail and document the exact reason + the invalid sub-cases. Decide by
  cost: if the per-element loop is a modest extension of the existing scalar
  struct-field-channel port, close it with a probe; else document the bail.

### M5.3 §3.16 block-flow corners
- **Sibling `{ } { }` blocks**: teach the parser to accept a sequence of blocks
  (`crates/spin-parser`), matching C. Probe `sibling_blocks`.
- **Deeply-nested empty blocks** (`{ { chan c=…; c!3 } }`): fix the flow mis-link /
  extra degenerate `-end-` settr for 2+ empty enclosing blocks
  (`crates/spin-flow/src/build.rs`). Probe `deep_nested_block`.
- **Labeled-block `unless`** (`L: { x=1 } unless (…)`): port C's `do_unless`
  `No->ntyp == ':'` label-lift (`Src/flow.c:246-266`); `build_unless`'s
  `normal_is_block` must accept a `Label`-wrapped block. Probe `labeled_block_unless`.
- Any that are genuinely invalid vanilla-Spin input: document as ORACLE-REJECT-class
  with the exact oracle error, not a silent skip.

### M5.4 §3.4 tail — `d_step` × `unless` (valid input, currently a clean bail)
*(Added after review — codex Critical #2.)* A `d_step` that INTERACTS with an
`unless` (is the normal body of one, or contains one) is valid, oracle-accepted
input but is currently gated to an **empty clean bail**
(`crates/spin-pangen/tests/stagek_oracle.rs::dstep_unless_interaction_bails`,
commit d296249) because C's `put_sub` `put_escp` + `putcode` unless handling is
unported (`REMAINING-WORK-PLAN.md` §3.4). This must be resolved, not left silent:
- **Port** the `put_sub`/`putcode` unless path faithfully (`Src/pangen2.c:1165-1183`
  `put_escp`, `:1964-2037` nested-unless), with a `stagek_oracle` probe covering both
  shapes (d_step as an unless normal body; unless nested in a d_step); OR
- **Explicitly scope** it as a documented clean bail with a written reason — AND, in
  that case, ensure M4's `GENFUZZ_UNLESS=1` generator CANNOT emit the bailed shape
  (else the M4 hard gate would trip on a known bail). Prefer porting; the bail is only
  acceptable if the fuzzer is provably steered around it.

### M5.5 §3.10 unknown/forward/undefined label (invalid input)
- Optionally make Rust fatal to match the oracle (`Src/flow.c:726-760,:741`
  `unknown label`; `crates/spin-flow/src/build.rs:399`, `globals.rs`
  `find_lab`-equivalent returns 0). Low priority; does not block completion — but
  aligning the error surface removes a "Rust accepts what C rejects" corner.
  Decide: implement the fatal, or document as an accepted lenience.

### Exit (M5)
- Each corner either byte-exact with a probe (+ corpus 78/78 + sim) or documented
  as a justified clean bail / ORACLE-REJECT with the C error. The `d_step`×`unless`
  bail is ported OR scoped-with-fuzzer-steering (no silent bail survives).
  `REMAINING-WORK-PLAN.md` §3.4-tail/3.13/3.15/3.16/3.10 updated to CLOSED/SCOPED.
  Adversarial review; green.

---

## M6 — Simulator completeness

**Objective**: Close the remaining sim-only divergences so the simulator is faithful
on all valid input, and reconfirm the multi-seed sweep.

### M6.1 `enabled(pid)` / `pc_value(pid)` outside a never claim (FOUND_DIVERGENCES2)
- Repro (`FOUND_DIVERGENCES2.md`): oracle warns `using enabled()/pc_value() outside
  never claim` and returns the LIVE value (`en=1`, `pc=2`); Rust returns 0.
- C refs: `Src/sched.c` (`enabled`/`pc_value` builtins). Rust:
  `crates/spin-sim/src/sim.rs`.
- Port the live-value evaluation (and the stderr warning, if the sim mirrors
  oracle warnings) so the returned value matches. Probe via `spin -n` differential.

### M6.2 §3.17 nested initialized chan decl warning + §3.11 remote-label diagnostic
- Both are sim-diagnostic-only (the generator + valid refs already match). Decide:
  port the warning text (`place initialized chan decl of 'c' at start of proctype`;
  `remotelab` wrong-proctype diagnostic, `Src/sched.c:1169`) for full fidelity, or
  document as an accepted diagnostic-only divergence with the exact oracle text.

### M6.3 Reconfirm + widen the sim gate
- `SIM_SEEDS=1,2,3,4,5,17,99` → 546/546 (regression). Consider adding a few more
  seeds / larger `-u` depth as a one-off campaign to flush any residual RNG-desync
  class (the pftp break-target class is fixed; confirm no siblings).
- Fold resolved entries out of `FOUND_DIVERGENCES.md` / `FOUND_DIVERGENCES2.md`.

### Exit (M6)
- enabled()/pc_value() match; remaining sim divergences closed or documented;
  multi-seed sweep green. Adversarial review; run-tests green.

---

## M7 — Harness hardening finish (optional / follow-up)

> **STATUS: COMPLETE (2026-07-16).** All three parts delivered as small,
> independent, DCO-signed commits (f843f15, 9b4f039, 3a6e674, 9e0b228):
> - **M7.1 §6.C metamorphic tests** (`crates/spin-pangen/tests/metamorphic_oracle.rs`):
>   four transformation families — rename every ident (source order preserved),
>   reorder independent globals, inject whitespace+comments+`#define` around an
>   inline `ltl{}`, duplicate a named claim under a new name — each applied to a
>   base model and diffed byte-exact vs `Src/spin -a` on the transformed input.
>   Genuinely metamorphic: each mutation must also CHANGE the generated output vs
>   the base (`assert_metamorphic` non-vacuity guard), so a silent no-op transform
>   fails loudly. Oracle-gated (skips without the oracle), runs in `cargo test`.
> - **M7.2 §6.D synthetic corpus** (`crates/spin-pangen/tests/synthetic_corpus.rs`,
>   `tests/synthetic/`, `tools/oracle/capture_synthetic.sh`): the 9 strongest
>   M1/M2/M5 no-corpus probes (d_step-in-atomic-if merge, d_step `{block} stmt`,
>   array broadcast, struct-bare inline, struct-array chan field, labeled-block
>   `unless`, struct-field default, inline-actual read) promoted to a CHECKED-IN
>   golden gate so they get **oracle-free** regression protection in the default
>   `cargo test --workspace` (unlike `stagek_oracle`, which skips without the
>   oracle). Kept **isolated** from `tests/corpus/MANIFEST.txt` on purpose — that
>   manifest is consumed by gates with `== total` invariants (compile_verifier
>   verdict-equiv, corpus_pp exact, multi_seed_sim all-seeds), which would force
>   every hand-written probe to satisfy all of them at once; the isolated gate
>   diffs only the six pan.* artifacts (the set stagek uses) with an exact
>   `ok == total`. Goldens are path-pinned to this checkout exactly like
>   `tests/golden/`. Same shapes are re-verified live by `stagek_oracle.rs`.
>   Surfaced in `run-tests.sh` headline gates (`synthetic corpus: 9/9 match`).
> - **M7.3 Stage-J compile variants** (`crates/spin-pangen/tests/compile_verifier_variants.rs`):
>   a NON-GATING opt-in (`#[ignore]`, its OWN file so `VERIFY_PAN`'s `--test
>   compile_verifier` invocation doesn't pull it in) harness that compiles+runs a
>   6-model sample under `-DSAFETY`/`-DBFS`/`-DBITSTATE` (mirroring the already-
>   scaffolded modes in `diff_gen_compile.sh`) and asserts verdict-equivalence
>   per mode (6/6 × 3). Largely tautological on the byte-exact corpus (identical
>   pan.c both sides) — its value is compiling the mode-`#ifdef` regions the
>   default gate never touches, a regression tripwire, and the plumbing the
>   differential fuzzer reuses on novel models — honestly documented as such.
>
> Gates after M7: `./run-tests.sh` ALL CHECKS PASSED (fmt+clippy clean, 49 test
> binaries, sim 78/78, gen 78/78×7, **synthetic 9/9**, FUZZ 2498, ECHO 2500, GEN
> FUZZ 40/40 0 MISMATCH); metamorphic 4/4; variant harness 6/6×3. No production
> code changed, so Stage-J 78/78, third-party 0 MISMATCH, and multi-seed 546/546
> are structurally unaffected (re-confirmed). Adversarial review: opus self-review
> (added the non-vacuity guard) + codex pass.

Not required for DoC, but completes the safety net and the scoped-out Stage-J
variants. Small, independent commits.

### M7.1 §6.C metamorphic tests
- Rename vars/proctypes preserving source order; reorder independent globals;
  whitespace/comments/macros around LTL; duplicate a claim set with renamed names —
  each diffed against the oracle. Focused Rust integration tests generating tiny
  temp models. Catches ordering / name-resolution regressions a fixed corpus misses.

### M7.2 §6.D adversarial corpus additions
- Promote the strongest synthetic probes (from M1/M2/M5) into
  `tests/corpus/MANIFEST.txt` with oracle goldens, then raise the floor in a
  **separate** commit — only after each feature is faithful.

### M7.3 Stage-J compile variants (scoped-out-by-default, do last)
- `-DSAFETY` / `-DBFS` / `-DBITSTATE` in `diff_gen_compile.sh` (`mode` already
  scaffolded). Valuable but explicitly not gating; mark clearly as follow-up.

### Exit (M7): whichever items are done are green + reviewed; the rest documented as
deferred follow-ups.

---

## M7.5 — Close the remaining deferred / clean-bail gaps (2026-07-16)

**Added after a full validation sweep** (every documented gap/deferral run through
the LIVE oracle + current port and classified by TRUE state, not the doc label).
The sweep confirmed the doc labels EXCEPT one mislabel, and the user chose to close
**everything closable** before M8. Ordered safe→risky; each sub-item: port C's
mechanism faithfully (NO HACKS) → `stagek_oracle` probe → corpus 78/78 guard (+ sim
/ Stage-J where the FlowGraph is shared) → adversarial review → un-steer the §6.B
fuzzer for the newly-closed shape → separate signed-off ratchet commit.

Validation snapshot (all vs `Src/spin -a` + `example dump`, 2026-07-16):
- **VALID-input clean-bails (genuinely open):** `atomic`/`d_step`×`unless` (4 shapes),
  nested struct-array field (`typedef T { In inr[2] }`), remote label in a `for` bound.
- **MISLABEL:** `byte a[N] = {list}` at non-`init_ok` was documented "oracle-REJECTED"
  but the oracle only **non-fatal-warns** and still emits an inline `a[0] = ','` — the
  port DROPS it → real wrong-bytes, not a reject.
- **Invalid-input lenience (port accepts what the oracle hard-fatals):** unknown-label
  `goto`, empty block `{ }`, `hidden chan`, `run Q(struct-with-array-field)`.
- **Diagnostic-only (pan.* already byte-exact):** `else`+i/o "dubious use" (D4),
  parse-time warnings (empty inline def, c_state array-init, c_expr side-effects).
- **Re-verified CLOSED, no regression:** struct-array chan field (M5.2), `run`
  struct-scalar (§3.7), struct recv args, + the 9 synthetic-corpus + all stagek probes.

### M7.5a — array `= {list}` at non-`init_ok` (mislabel → close)
C (spin.y:447 `,`-list codegen) emits an inline element assigning element 0 to the
`,`-node (`a[0] = ','`) + a non_fatal warning; the port drops the whole decl. Port
the `,`-node first-element inline element; correct §3.15 / HARNESS-FINDINGS. Probe +
corpus 78/78 + sim.

### M7.5b — nested struct-array field (`typedef T { In inr[2] }`)
`has_struct_array` bails when a typedef field is itself a struct array because the
`(path, type)` walkers recurse a nested struct field without looping its own `nel`.
Port the per-element loop (C `ini_struct`'s `for i` + `cpnn` + `walk2_struct`,
structs.c:313/342/442). Remove the bail. Probe + corpus + sim.

### M7.5c — faithful fatals for the invalid-input corners — DONE (2026-07-17)
Make the port REJECT what the oracle rejects (it used to emit plausible pan.c):
unknown/undefined label `goto` (flow.c:726-760 `unknown label`), empty block `{ }`
(syntax error), `hidden chan` (fatal), `run Q(struct-with-array-field)`
(pangen1.c:1183 `hidden array in parameter`). Match the oracle's fatal without
breaking any valid model (corpus 78/78 + fuzzer must stay green).

**STATUS (DONE):** new `Error::Fatal(msg)` + `FlowGraph::fatal` surface each C
`fatal()` as a clean reject (no artifacts), matching the oracle. Five corners closed
byte-faithful (probe `invalid_input_fatals_match_oracle`, 14 shapes):
- **undefined-label `goto`** (`get_lab`, flow.c:688) — shared `FlowGraph::fatal`, so
  BOTH `spin -a` (`Err`) and `spin -n` (stderr fatal + stop) reject; sim probe
  `undefined_label_goto_fatal`.
- **remote `proc@BADLABEL`** (`remotelab` "unknown labelname", sched.c:1133) —
  `ProcMeta::remote_label_defined` + `remote::first_unknown_label`, closing `find_lab`'s
  deferral (unblocked by the new error path). `-a`-only.
- **empty brace body `{ }`** — parser `body_end_loc` (no empty-`sequence` production);
  shared, covers proctype/init/never/block/atomic/d_step/for bodies.
- **hidden channel / non-global** (`dohidden`, pangen1.c:864) — `pang::check_fatals`,
  Types[]-then-decl order; `-a`-only.
- **array / struct-array proctype param** (`genaddproc`, pangen1.c:1170) —
  `pang::check_fatals`, C's LIFO `ready`-list order; fires at proctype-decl time (no
  `run`); replaces the old `run_struct_array_field_bails` partial bail.

Gates: corpus 78/78×7 gen + 78/78 sim + synthetic 9/9; gen_fuzz knobs-ON 0 MISMATCH;
multi-seed sim 390/390; fmt+clippy clean. Other invalid-input lenience (jump-into-
d_step, no-runable-process, `else`+i/o [M7.5d], multiple-msg-fields, label-placed-
incorrectly, §3.15 nested `={list}`) stays documented lenience — distinct mechanisms,
out of M7.5c's named scope. The §6.B fuzzer skips all oracle-rejects (checks only the
oracle's pan.c) so it does not gate port-lenience; the stagek probe is the net.

### M7.5d — missing diagnostics — DONE (2026-07-17)
Port the gen.txt/stderr diagnostics the port drops while pan.* already match. New
`Program.2` parse-diagnostic side-table (`spin_ast::Diagnostic`, `render`) filled by
the parser and rendered into gen.txt by `generate`; the sim emits the parse ones too
(C prints them in both `spin -a` and `spin -n`).

**STATUS (DONE):** five diagnostics ported byte-exact (probe `stagek_oracle::
missing_diagnostics_match_oracle`, 22 shapes incl. no-warn controls; sim
`else_io_warning_in_sim` / `empty_inline_warning_in_sim`):
- **D4 `else` combined with i/o** (`if_seq` non_fatal, flow.c:433) — detected in the
  parser (`spin_ast::has_chanref`, shared with `has_badelse` via `walk`), suffix from
  the parser lookahead (`diag::explain`/`nn_suffix`, a port of `explain` main.c:1469 +
  `non_fatal`'s yychar/yytext logic). Byte-exact for `}`/`;`/`od`/`break`; the yacc-
  lookahead suffix for a `;`-separated `::`/`for`/`skip` is a documented residual.
- **empty inline definition** (spinlex.c:1267) — inline bodies are now captured
  empty-tolerant (`inline_body_end_loc`), warned when UNUSED, and REJECTED when USED
  (`expand_inlines` made fallible — the spliced `{ }` re-parses to a syntax error).
  Fixes a prior PANIC on the valid unused case.
- **c_state array-init** (spinlex.c:484) — `cstate::array_init_diags` mirrors
  globinit's Global+Hidden, `ival.is_some()`, reverse-declaration iteration.
- **c_expr side-effects** (spinlex.c:1056) — `diag::c_expr_has_side_effects` ports
  `no_side_effects`/`side_scan`; message + fixed ` near 'c_expr'` suffix.
- **array `= {list}` at non-init_ok** (`cannot use an array list initializer here`,
  pangen2.c:3170, the M7.5a-deferred non_fatal) — recorded by the flow builder
  (`FlowGraph::warnings`), single-occurrence byte-exact. Multi-occurrence COUNT (an
  element re-emitted across pan.m/pan.b) and LIFO walk ORDER are codegen-emission
  artifacts left as a documented residual.

§6.B gen_fuzz un-stripped to compare gen.txt IN FULL except the two residual messages
(array-list, else+i/o) — 275/275 0 MISMATCH; it now gates empty-inline/c_expr/c_state
diagnostics too. Corpus 78/78×7 + sim 78/78 unchanged. **Residuals (documented, no
corpus/fuzzer exposure):** the else+i/o `;`-separated-`::`/`for` suffix, array-list
multi-occurrence count/order, `unless` in d_step (flow.c:1128 + dstep.c:214 — the
put_dstep message's line is C's gensrc EOF `lineno`, a lexer-position artifact), and
too-many-pars-in-send (an invalid-input reject, M7.5c family; per-channel arity
resolution carries a false-reject risk for a zero-exposure case).

### M7.5e — remote label in a `for` bound (§3.9) — DONE (2026-07-20)
`for (i : 1 .. (Q[0]@L))` bailed (empty pan.t/m/b) because the remote label in the
bound was never decomposed. Closed with three small mirror-fixes so the `for` bound
behaves like the already-handled `select` bound:
- **`remote::decompose`** — `Stmt::For` now decomposes the `ForRange::Range(lo, hi)`
  bounds (it only recursed the body before), like `Select`.
- **`collect_visible_labels`** (pang.rs) — same fix: walk the `ForRange::Range` bounds
  so `Q`'s referenced label `L` gets its `visstate[..]=1` marker.
- **fix_dest timing** (`spin-flow::build`) — `build_for_range`/`build_select` fire
  `fix_dest` for the bound expressions (lo/hi) UP FRONT, before building the init/guard
  elements. C fires `rem_lab`/`fix_dest` as the bound parses (spin.y:602), so a bound
  whose label marks a `goto` splits with its late `Unique` numbered ahead of the loop
  scaffolding. `fix_dest` is idempotent (turns the goto into a skip), so the later
  init/guard leaf re-scan is a harmless no-op. This corner (the "p123 review" note) also
  fixed the `select` bound, whose byte-exactness had only been established for a SIMPLE
  (non-goto) label.

Probe `stagek_oracle::for_select_remote_bound_matches_oracle` (6 shapes: for/select ×
simple + label-on-goto, both-bounds, real-body) — all six artifacts byte-exact; sim
probe `for_remote_bound_in_sim`. Shared spin-flow change → gated by corpus 78/78×7 +
sim 78/78 + gen_fuzz 0 MISMATCH + the multi-seed sim sweep (SIM_SEEDS 1-8).

**Residual (review, documented):** `d_step { for (i : 1 .. (Q[0]@L)) … }` — the oracle
FATALS (`'remote reference in d_step'`, flow.c `filterbad`, no pan.c); the port emits a
full model. This is the SAME already-documented family-wide deferral (the port does not
reproduce the remote-ref-in-d_step fatal for `assert`/`expr`/`send`/`select`-bound-in-
d_step either — verified all leak identically; phase8-remote-review.md:149). M7.5e's
for-bound decompose merely made the `for` case consistent with the already-leaky
`select` case (it lost its accidental undecomposed-RemoteLabel bail). Invalid input, no
corpus; the faithful close is to port `filterbad`'s remote-ref-in-d_step reject for the
WHOLE family (an M7.5c-style fatal) — a distinct future item, NOT a for-specific gate
(which would leave `select`/`assert` inconsistent).

### M7.5f — `atomic`/`d_step` × `unless` normal body (§3.4-tail) — DONE (2026-07-16)
The flagged shared-builder restructure. C's `do_unless` (flow.c:244-266) numbers an
atomic/d_step unless-normal with a body/wrapper `Seqno` SPLIT (body at parse, wrapper
in `do_unless` after the escape) and the label-lift form BYPASSES `make_atomic`
(unless-normal elements become non-atomic). Port the split in `build_wrapper` +
`do_unless`; remove `has_wrapper_normal_unless` + `dstep_unless_interaction`. **Shared
FlowGraph (sim) → full corpus 78/78 + multi-seed sim 546/546 + Stage-J guards.** Then
REMOVE the §6.B fuzzer `no_dstep` steering so it exercises the closed shape.

**STATUS (DONE):** all four shapes byte-exact, closed in four commits:
- **F1** (shape 4, `d_step { {…} unless … }`): `putcode` UNLESS-first case (dstep.c:213
  — ignore escape, recurse normal) + `put_dstep` putskip; `dstep_unless_interaction`
  narrowed to only the still-unported fan-out (mid-stream/nested/second unless in a
  d_step, C's `putCode` `e->sub`, dstep.c:397).
- **F2** (shape 1, direct atomic): `build_wrapper` split into `build_wrapper_body` +
  `wrapper_el`; `build_unless` direct-wrapper arm numbers body→escape→wrapper.
- **F3** (shape 3, labeled): `build_labeled_wrapper_unless` (C's `:` branch — inner
  wrapper discarded, guard/target before a fresh outer wrapper that bypasses
  `make_atomic`, numbered last, label lifted); `has_wrapper_normal_unless` DELETED.
- **F4** (shape 2, direct d_step): `put_dstep` calls `put_escp`; `attach_escape`/
  `escape_el` rewritten to mirror C's per-node-type recursion (D_STEP guard-only,
  flow.c:487) fixing `merge_in`; `dstep_unless_interaction` down to the fan-out only.
- **Un-steer + latent fix:** §6.B `no_dstep` removed; the RNG shift surfaced a
  pre-existing d_step-`{block}`-with-DONE2-successor `;`-vs-bare goto bug, fixed
  codegen-only via a `nested` flag in `put_code` (a flow-level `loose_ends` D_ATOM-skip
  was tried and reverted — broke atomic settr on 7 other shapes).

Probes: `atomic_direct_unless` / `labeled_wrapper_unless` / `dstep_direct_unless` /
`dstep_contains_unless` / `dstep_block_done2_successor`. Gates: §6.B 2265/2265 0
MISMATCH (8 seeds, all knobs); corpus 78/78×7; corpus_sim 78/78; stagek 64/64.
**Diagnostic residual → M7.5d:** the "unless in d_step (ignored)" parse-time warning
(flow.c:1128) is not emitted (generator has no diagnostic channel; pan.* byte-exact).

### Exit (M7.5)
Each sub-item byte-exact with a probe (+ corpus/sim/Stage-J where shared) OR, for the
invalid-input corners, a faithful fatal matching the oracle. §6.B fuzzer un-steered
for every newly-closed shape and 0 MISMATCH. `REMAINING-WORK-PLAN.md` §3.4/3.9/3.13/
3.15/3.16 + HARNESS-FINDINGS updated (mislabel corrected). Adversarial review; all
gates green.

---

## M8 — Completion sweep + archive

### M8.1 Definition-of-Done audit (§1)
- All floors 78; `./run-tests.sh` + `VERIFY_PAN=1` + `SIM_SEEDS=…` green;
  `THIRDPARTY_GEN=1` 0 MISMATCH / 0 RUST-BAIL; §6.B hard gate clean; every §3 gap
  CLOSED or SCOPED with a written reason. Tick each item explicitly.

### M8.2 Docs + memory
- Update `plans/REMAINING-WORK-PLAN.md` and `HARNESS-FINDINGS.md` to reflect
  every closed item (0 open findings, or the explicit residual scoped list).
- **Fix the stale albl baseline header** (Opus review S3): `HARNESS-FINDINGS.md:12-13`
  still reads "18 MATCH, 8 MISMATCH, 1 RUST-BAIL" while bugs A–F are all FIXED and
  `tests/thirdparty/albl/manifest.tsv` is 27 MATCH / 0 MISMATCH / 8 ORACLE-REJECT.
  Update the header to match the manifest.
- Append a final `SESSION` block to the rolling memory
  (`.../memory/spin-8e13-remote-refs-design.md`) and refresh its frontmatter counts
  + `MEMORY.md` index line.
- Archive superseded plan files: move `plans/spin-rust-migration-phase8*.md`,
  `PHASE*_PLAN.md`, `PHASE*_REVIEW.md` into `plans/archive/` (keep for history).
- Fold/retire `FOUND_DIVERGENCES*.md` once their entries are closed.

### M8.3 Final adversarial review of the whole diff
- One last opus → codex/gpt-5.5 pass over the cumulative M1–M6 changes; confirm no
  regressions, no hacks. Then declare the port complete.

### Exit: DoC §1 fully satisfied; docs + memory current; final review clean.

---

## Risks & mitigations

- **M1 blast radius** (shared FSM/merge code touches every d_step model). Mitigate:
  corpus-guard as the FIRST post-change check; instrument-then-hypothesize
  (systematic-debugging) before editing; if 3+ fixes fail, question whether the
  port's d_step FSM representation itself needs rework (Phase 4.5) and discuss
  before a 4th attempt.
- **Verdict-equivalent temptation** (010δ/011-sub/005#2 are "only bytes"). The
  NO-HACKS pillar + DoC item 4 require faithful closure, not acceptance — but if a
  faithful fix proves to need a large shared-FSM redesign with real corpus risk, that
  is a genuine STOP-and-discuss point (surface the trade-off; do not hack).
- **Fuzzer hard-gate flakiness**: large-output models under parallel load can give
  transient false RUST-BAILs (documented footgun) — use the cargo ratchet test as the
  reliable signal, generate manifests via individual runs.
- **Oracle drift**: the §6.F guard asserts Spin 6.5.2 — keep it in `run-tests.sh`.

---

## One-line milestone tracker (check off as you go)

- [x] **M0** baseline green + housekeeping
- [x] **M1** d_step-in-atomic merge (010δ/013c) → drepper_mutex3/3b MATCH
- [x] **M2** d_step `{…} stmt` redundant goto (011-sub) → gustedt_mutex1/2 MATCH
- [x] **M3** drepper_mutex2 src_ln (005#2 res.) → futexes 0 MISMATCH
- [x] **M4** §6.B fuzzer promoted to hard gate + campaign clean (finding 018 fixed; d_step×unless steered; knobs-ON 299/299)
- [x] **M5** no-corpus §3 corners closed/scoped (3.15/3.13/3.16/3.10) — M5.1a/1c/2/3c + findings 017/019 ported byte-exact; M5.1b/3.4-tail/3.10 scoped (oracle-reject / fuzzer-steered bail / invalid-input lenience)
- [x] **M6** sim completeness — enabled/pc_value outside claim (live value + parse-time warn), §3.17 nested chan-decl warning, §3.11 documented, printf byte fidelity (%c raw byte via Vec<u8>, %x/%o 32-bit); multi-seed 546/546 + 780/780, sim_fuzz 1200/1200 widened
- [x] **M7** harness finish (optional) — M7.1 metamorphic differential tests (rename/reorder/ltl-ws-macro/dup-claim, non-vacuous); M7.2 isolated §6.D synthetic golden corpus (9 M1/M2/M5 probes, oracle-FREE gate); M7.3 non-gating Stage-J -DSAFETY/-DBFS/-DBITSTATE variant harness
- [ ] **M8** DoC audit + docs/memory + archive + final review
