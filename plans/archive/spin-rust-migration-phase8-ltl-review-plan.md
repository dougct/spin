# Phase 8 LTL Integration — Remediation Plan

Companion to `plans/spin-rust-migration-phase8-ltl-review.md` (the codex/gpt-5.5 review).
This plan is the **Opus reviewer's** cross-verified disposition: every codex finding was
re-checked against the C oracle (`Src/`) and the goldens before being accepted, deferred,
or rejected. Verdict on the change: **faithful, not a hack** for its intended path. The
LTL→never wiring, the H5 layout, the claim ordering, and the facts/flow split are all
byte-correct on the corpus they claim. The disk cache is the one genuinely risky new
surface (impurity + concurrency + a manual staleness salt) and should be hardened or
pulled out before any production crate calls `generate()`.

## Verified baseline (DO NOT REGRESS)
- `./run-tests.sh` ALL CHECKS PASSED.
- pan.t/m/b = **35 / 30 / 32** (`corpus_gen.rs` FLOOR_PAN_T/M/B 35/30/32).
- pan.h **H1-H4 = 68/78**, **H1-H4+H5 = 62/78** (`panh_section.rs` FLOOR_H1H4=68, FLOOR_H5=62).
- gen.txt = 77/78; sim = 78/78; fuzz green; clippy `-D warnings` + fmt clean.
- Verify step for every change below: `./run-tests.sh`; then assert
  pan.t/m/b ≥ 35/30/32, pan.h H1-H4 ≥ 68, H5 ≥ 62, gen.txt ≥ 77, sim 78/78.

Cross-verified anchors (oracle-confirmed, the change is faithful here):
- `never %s {    /* ` opener — `Src/tl_buchi.c:653`, empty name ⇒ two-space `never  {`;
  Rust `tl.rs` `format!("never {claim} {{    /* ")`. Byte-exact. **Faithful.**
- DEFER_LTL hoists every `Unit::Ltl` to EOF (`crates/spin-lexer/src/lib.rs:243-290`,
  mirrors `spinlex.c put_deferred`). This is the linchpin: by parse end the `ltl` units
  are already last, so facts (unit-order `tn`) gives claims a `tn` AFTER user procs and
  `claimnr` = last-declared claim — matching C's `_spin_nvr.tmp` re-read-after-main
  (`Src/main.c:1202-1228`). `lower_ltl` appends `Unit::Never`s at those same positions;
  `spin_flow::build` ignores `Unit::Ltl` and pushes one `ProcEntry` per Proc/Init/Never in
  unit order (`crates/spin-flow/src/build.rs:34-81`). Confirmed on `ltl_example.pml`
  (claim `c6` = tn 1 after `:init:` tn 0; golden `claimnr`/`VERI 1`). **Faithful.**
- H5 byte framing vs `putproc` (`Src/pangen2.c:996-1007`) + post-loop externs
  (`Src/pangen2.c:606-612`): leading `\n`, `\t`-separated `_nstatesN`/`minseqN`/`maxseqN`/
  `_endstateN`, `/* name */`, reverse-decl order, blank-line framing, reverse-`ready`
  `extern src_lnN[]`/`src_fileN[]`. Matches `panh.rs::states`. **Faithful** for the 62.
- `find_min`/`find_max` global-vs-per-proc Seqno: `_nstates`=`maxel`, `minseq`/`maxseq`
  use `.global` (= C `Seqno`, capital, `spin.h:138`), `_endstate` uses `.seqno` (= C
  lowercase, `spin.h:139`). The atomic/d_step recursion (no wrapper Seqno) and `e->sub`
  branch/unless handling match `Src/guided.c:91-105`. The Rust fresh-`HashSet`-per-call
  vs C's persistent `status&512`+`s->minel` cache is **behaviorally equivalent** here:
  elements are disjoint per proctype, and a sub-sequence re-reached within one proc
  contributes `i32::MAX` on the 2nd Rust visit (its real min already folded by the 1st),
  which `min` ignores — same result as C's cached return. **Faithful.** (No find_min bug.)
- Unnamed `ltl {}` ⇒ `ltl_N` (`Src/spin.y:235-241`), same counter in gentxt + claims.
  **Faithful.**

## ACCEPTED — apply now

### A1 (HIGH, ACTIVE). Anonymous source `never {}` must be named `never_N`, not `:never:`
- **Oracle:** `Src/spin.y:226-231` — empty `optname` ⇒ `sprintf(tb, "never_%d", nclaims)`,
  reduced **before** the `claim`-rule `nclaims++` (`spin.y:214`), so the first anonymous
  never is `never_0`. Goldens confirm: `tests/golden/p123.pml/pan.h:143`
  `_nstates3 18 /* never_0 */`, `tests/golden/werkplaats.pml/pan.h:141 /* never_0 */`.
- **Rust today:** parser leaves anonymous never `name = None`
  (`crates/spin-parser/src/unit.rs` never_unit), `spin_flow::build` renders it `:never:`
  (`crates/spin-flow/src/build.rs:70`). H5 then emits `/* :never: */`.
- **Byte-exactness risk:** ACTIVE divergence on `p123.pml` and `werkplaats.pml` (both
  H5-floor exclusions today, so no gate regression — but it blocks them from passing H5).
  H5 is the first section to emit a proc's `/* name */` comment, which is why this
  long-latent gap surfaces now.
- **Fix (not in claims.rs):** name anonymous `never {}` as `never_<n>` at parse time
  (count source `never` claims, 0-based), so every downstream consumer (facts, flow, H5,
  P-structs later) sees the C symbol. This is byte-neutral for every model that has no
  anonymous never (the entire current passing set), and should lift p123/werkplaats once
  their other H5 deltas are also resolved (see D1).
- **Verify:** `./run-tests.sh`; H5 must not drop below 62 (expect p123/werkplaats to move
  closer; ratchet FLOOR_H5 only if they fully pass). Confirm no named-never model changed.

### A2 (MEDIUM, comment-only). Fix the misleading `find_min` attribution in the gate
- **Oracle / evidence:** `tests/golden/App.F.pftp.pml/pan.h:161-164` `_nstates1=36
  minseq1=17 maxseq1=51 _endstate1=35`; Rust emits `_nstates1=35 minseq1=17 maxseq1=50
  _endstate1=34`. `minseq` (the only value `find_min` produces) **matches**; `_nstates`
  (`maxel`), `maxseq` (`.global`), `_endstate` (`.seqno`) are all off-by-one low — a
  pre-existing **flow global-numbering** delta for the pftp family, NOT a `find_min` bug.
- **Risk:** none to bytes; the comment at `crates/spin-pangen/tests/panh_section.rs:22-24`
  ("find_min on the pftp family") points reviewers at the wrong layer.
- **Fix:** correct the comment to "pftp family: a pre-existing flow global-Seqno off-by-one
  (`_nstates`/`maxseq`/`_endstate` differ; `minseq` matches) — not find_min." No code
  change. **Verify:** fmt/clippy clean (`./run-tests.sh`).

## DEFERRED — currently-correct / out-of-active-scope but real

### D1 (MEDIUM, ACTIVE on an already-excluded model). `lower_ltl` silently drops claims ⇒ facts/flow inconsistency on `patterns.pml`
- **Oracle:** `tests/golden/patterns.pml/pan.h:130` `NCLAIMS 50`, `:142` `_nstates50 /* cc5 */`.
  patterns.pml has 55 source `ltl` (`Examples/LTL/patterns.pml`), C itself yields 50.
- **Rust:** `lower_ltl` skips a formula on render/translate/parse failure
  (`crates/spin-pangen/src/claims.rs:52-60`) — e.g. the untranslatable `pc10` — but
  `facts` (on the original) still counts every `Unit::Ltl` (`facts.rs:94-98`). So flow
  can emit fewer claim procs than `NCLAIMS`/`VERI` advertise: an internally inconsistent
  pan.h. codex confirmed Rust H5 tops out at `_nstates49 /* cc4 */`.
- **Why DEFERRED not ACCEPTED:** patterns.pml is already a full corpus exclusion (gen.txt
  AND H5). The output is "knowingly unsupported," so there is no active GATE regression.
  Also note C's own NCLAIMS=50 < 55 source ltl means the Rust facts "1 ltl = 1 claim"
  rule is itself **not** byte-faithful for this model (a separate gap). Fixing properly
  means: (a) making `lower_ltl` surface an explicit unsupported-status rather than
  silently continuing, and (b) reconciling facts' claim count with C's actual NCLAIMS
  (dedup/collapse semantics). Both belong to the patterns.pml-support step, not this PR.
- **NO-HACKS note:** the silent skip is acceptable ONLY because the model is excluded; it
  must not become the pattern for a model we claim to support. Track it.
- **Verify when done:** patterns.pml gen.txt + H5 both match; ratchet floors.

### D2 (MEDIUM, LATENT). pftp-family flow global-Seqno off-by-one
- Pre-existing `spin_flow` numbering delta (see A2 evidence). Out of scope for the LTL
  change; belongs to a flow-numbering investigation for App.F.pftp / p337.pftp.ses / p123.
  Currently an H5-floor exclusion; no active gate regression.

### D3 (LOW, LATENT). facts-on-original / flow-on-lowered invariant is unenforced
- **Verified correct today:** facts on original (`lib.rs:85`), flow/sym/pant on lowered
  (`lib.rs` after `lower_ltl`), and `spin_flow` ignores `Unit::Ltl`
  (`build.rs:34-81`) ⇒ no double count. **Faithful.**
- **Footgun:** nothing in the type system stops a future caller from feeding the LOWERED
  program (which has both `Unit::Ltl` AND the appended `Unit::Never`) into `facts`, which
  would then count each claim twice (`facts.rs:89-98`). DEFERRED: optional ergonomic
  guard (a private `Lowered(Program)` newtype) — byte-neutral, do only if it stays simple.

## The disk cache (scrutinized hardest) — DEFER the hardening, but it is REQUIRED before any production caller

The cache is currently **test-only in effect**: no production crate depends on
`spin-pangen` (`spin-cli` has no deps; `spin-sim` depends on ast/sym/flow/parser/lexer
only — verified). So every risk below is **LATENT today**. But the module doc claims
spin-cli/spin-sim call `generate()` (they do not — fix that overstatement, see S1), and
the cache lives in the public generator path (`lib.rs:82`). Before `generate()` is wired
into any binary, do ONE of:

- **Preferred (SIMPLICITY + NO-HACKS):** remove fs caching from `generate()` entirely and
  move the speedup into the test harness (e.g. a `OnceLock`/in-process memo, or a
  test-only cache wrapper), keeping `generate()` a pure function. This best matches the
  "pure byte-exact generator" contract the whole port is built on. The `opt-level=3`
  override already removes most of the debug-codegen slowness; measure whether the disk
  cache is still needed at all once that lands.
- **If a cache is kept:** harden all three holes below. None is byte-exactness-risky in
  isolation, but each is a *silent-wrong-output* path, which is the worst failure class
  for an oracle port.

### Cache hardening items (cross-verified against `crates/spin-pangen/src/claims.rs`)
- **C1 — staleness footgun (codex HIGH LATENT, confirmed).** `cached_translate_claim`
  returns a cached `.nvr` before translating (`claims.rs:76-79`); the ONLY invalidation is
  the hand-bumped `CLAIM_CACHE_VERSION` (`claims.rs:27-29`). Edit `spin-ltl`'s translation,
  forget the bump ⇒ the gate passes against STALE bytes while the real translator now
  diverges. This silently defeats the byte-exact gate. Fix: derive the salt automatically
  (hash of `spin-ltl` source / a build fingerprint), or store the full `(name, neg)` input
  in the file and re-verify on read, or just drop the cache (preferred).
- **C2 — intra-process write race (codex MEDIUM, confirmed).** Temp name is
  `{key}.{pid}.tmp` — pid only, no thread/nonce (`claims.rs:82`). cargo runs test fns as
  threads in ONE binary; two threads translating the same key share the temp path and race
  write+rename ⇒ a concurrent reader can `read_to_string` a truncated-but-valid-UTF8 file
  and parse garbage as a never claim. Fix: add a per-write nonce/tid to the temp name (the
  rename is the only ordering point), or remove the cache.
- **C3 — bare 64-bit FNV key, no identity check (codex MEDIUM, confirmed).** Key =
  `fnv1a(name\0neg)` (`claims.rs:70-73`); the file stores ONLY the never text. A collision
  between two distinct inputs silently returns the wrong claim. Population is tiny so the
  probability is negligible, but the *principle* is wrong for an oracle port. Fix: store
  the input header and reject on mismatch (turns a collision into a miss), or drop the
  cache.
- **C4 — fallback IS correct (confirmed faithful):** every error path (`read_to_string`,
  `create_dir_all`, `write`, `rename`) falls back to a direct `translate_claim`
  (`claims.rs:76-87`), so the cache is never a hard dependency. The remaining hole is a
  *successful* read of stale/colliding/torn-but-valid-UTF8 content (C1-C3), not an error
  path. Good fallback discipline; the gap is the success path.

## Out of scope
- Anonymous-never naming for **named** never claims (already correct).
- pftp/patterns full support (their own steps; tracked as D1/D2).
- Event-trace `nstates_event` (`Src/pangen2.c:1004-1005`) — correctly deferred to 8.E17;
  `leader_trace.pml` is an H5 exclusion, so the omission is not silently passing. **Faithful.**
- T_ID/_T5 and H6+ (P-structs/state-vector/Head*) — later steps, not part of this change.

## Simplicity / elegance
- **S1 (apply with A2).** Module docs overstate reality: `claims.rs` and `lib.rs` comments
  say spin-cli/spin-sim call `generate()` — they do not (verified). Correct to "no
  production caller yet" so the cache's impurity tradeoff is honestly framed.
- **S2 (optional).** The unnamed-LTL counter (`nltl`) is duplicated in `gentxt.rs:20-30`
  and `claims.rs:36-47`. Currently faithful; a shared helper would be a small cleanup, not
  a correctness fix. Only do it if it reads cleaner.
- **S3.** The cache itself is the main elegance cost — fs state + staleness salt +
  collision handling + concurrency in an otherwise deterministic generator. Removing it
  (C1-preferred path) is the single biggest simplification available.
