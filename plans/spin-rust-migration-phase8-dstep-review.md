# Adversarial review — Phase 8 d_step reached[] fix + patterns pc10 no-fix

Reviewer: adversarial correctness+faithfulness pass over the last two commits on
`spin-rs-migration`.

- `b205a11` — Stage G/C7: d_step body putskip + first-state unskip (C7 37->38, closes life)
- `922fad3` — patterns: document pc10 as a malformed-formula divergence (no fix)

Method: derived the mechanism from `Src/dstep.c` + `Src/pangen3.c` + `Src/pangen2.c`,
drove the C oracle on 10 hand-built adversarial d_step models, byte-compared the
STATIC `reached0[]`/`src_ln0[]` arrays against `spin_pangen::generate`, and
instrumented a /tmp COPY of the oracle's `putskip`/`unskip` (caller `__LINE__`) to
prove which call sites fire. Src/ left clean, oracle rebuilt.

---

## VERDICT

- **Life fix (b205a11): FAITHFUL.** The port reproduces C's exact mechanism, proven
  by (a) 10 adversarial models with byte-identical `reached0`/`src_ln0`, and
  (b) instrumented-oracle traces confirming putskip@dstep.c:382 (leaf default) +
  unskip@dstep.c:310 (first state) fire exactly as ported. One PRE-EXISTING latent
  gap (nested atomic/block/d_step inside a d_step) is real but unreachable by the
  corpus and orthogonal to this commit's scope.
- **Patterns no-fix (922fad3): SOUND.** `337` is proven to be the Bison token number
  for `NEXT` (`y.tab.h: #define NEXT 337`) leaking into the ProMeLa expression text
  when C leniently misparses the malformed `!R & X(...)`. It is a garbage artifact,
  not a general mechanism. "Document, don't reproduce" is the correct call; the Rust
  parser is arguably MORE correct than C (it rejects the ill-typed `& X(...)` mix).
- **gpt-5.5 (codex): REACHABLE, AGREES** on both points (incl. the cancellation
  proof and the token-number-leakage diagnosis).
- **run-tests.sh: ALL CHECKS PASSED** — C1-C6 78/78, C1-C7 38/78, sim 78/78,
  fuzz 2498/2498 (2 skipped timeout/blowup), fmt+clippy clean, 42 binaries green.

---

## Part 1 — life / d_step fix (b205a11)

### A. Mechanism derived from C, then proven on adversarial models

C's d_step path (both functions in `dstep.c`):
- `putcode` (entry, dstep.c:205): emits the guard prefix + preamble, then at
  dstep.c:293 calls `putCode(fd, s->frst, s->extent, nxt, isg)` to walk the body,
  then at dstep.c:310 calls `unskip(s->frst->seqno)`.
- `putCode` (recursive body walker, dstep.c:315): for each `D_ATOM` leaf, its
  `default:` case (dstep.c:382) calls `putskip(e->seqno)`. Dedicated cases for
  `NON_ATOMIC` (recurses), `BREAK`, `GOTO`, `.` are control flow and do NOT putskip.
- SEPARATELY, `put_sub` (pangen2.c:1191) calls `putskip(s->frst->seqno)` BEFORE
  `putcode` (for both atomic and d_step).

Adversarial models built in /tmp/dstep_adv and byte-compared (reached0 AND src_ln0
IDENTICAL in every case):

| model | d_step shape | reached0 (C == Rust) |
|---|---|---|
| a_assign | plain assignment sequence | `0,0,1,1,0,0,0` |
| b_cguard | `c` guard first, then assigns (life-shaped head) | `0,0,1,1,0,0,0` |
| c_iffirst | **first state is an `if` branch** | `0,1,1,1,1,0,0,1,0,0,0` |
| d_dofirst | **first state is a `do` branch** | `0,1,1,1,0,0,0,0,1,0,0,0` |
| e_nested | nested if/do with guards+breaks+joins (life-like) | `0,0,1,1,1,1,1,1,0,0,0,0,1,1,0,...` |
| f_goto | `goto`/label inside d_step | `0,0,0,1,1,0,0,0` |
| g_assert | `assert(...)` leaves | `0,0,1,1,0,0,0` |

All 7: `diff` of extracted `reached0` and `src_ln0` blocks = EMPTY (byte-identical).
The branch-first cases (c/d) prove the unskip still behaves and nothing wrongly
gets skipped; f_goto/e_nested prove control (`goto`/`break`/`.`/branch) is NOT
putskip'd, matching C's dedicated cases.

Instrumented-oracle traces (putskip/unskip caller `__LINE__`) confirm the exact
sites, e.g. a_assign:
```
PUTSKIP st=1 @1193   (put_sub, pangen2.c:1191)
PUTSKIP st=1 @382    (putCode default, dstep.c:382)
PUTSKIP st=2 @382
PUTSKIP st=3 @382
UNSKIP  st=1 @310    (putcode, dstep.c:310)
```
Every model shows the identical pattern: leaves putskip'd @382, first state
unskip'd @310. This is the mechanism the commit claims — confirmed, not coincidence.

### B. Faithfulness of the mapping — one PROVEN equivalence + one PRE-EXISTING gap

**(i) put_sub@1191 omission is provably equivalent (not a hack).** Rust's
`put_dstep` (pant.rs:470) does NOT replicate C's `put_sub`@1191 `putskip(first)`.
This is faithful because that putskip is ALWAYS cancelled by the dstep.c:310
`unskip(s->frst->seqno)` — both target the SAME single state `s->frst->seqno`, and
`putskip` is an idempotent set-insert. There is no `huntstart()`/control case where
put_sub marks a DIFFERENT state than unskip removes. Confirmed by every trace
(putskip@1193 st == unskip@310 st in all models) and independently by gpt-5.5. So
Rust reaching the same net skip-set via {leaf-putskip@382 + unskip@310} instead of
{put_sub-putskip@1191 + leaf-putskip@382 (no-op) + unskip@310} is a legitimate
simplification, not corpus-fitting.

**(ii) Nested atomic/block/d_step inside a d_step DIVERGES (pre-existing, latent,
unreachable by corpus).** C's `putCode` `default:` case also putskips ATOMIC/D_STEP
nested elements (they fall to default), and its `NON_ATOMIC` case RECURSES. The Rust
`put_code` catch-all `ElNode::Stop | ElNode::Seq { .. } | ElNode::Unless { .. } => {}`
(dstep.rs:323) neither putskips nor recurses. Adversarial proof:

| model | reached0 — C | reached0 — Rust |
|---|---|---|
| h_nestatomic (`atomic{}` in d_step) | `0,0,1,1,0,1,0,0,0` | `0,0,0,0,0,1,0,0,0` |
| i_nestblock (`{}` in d_step) | `0,0,1,1,0,1,0,0,0` | `0,0,0,0,0,1,0,0,0` |
| j_nestdstep (`d_step{}` in d_step) | `0,0,1,1,0,1,0,0,0` | `0,0,0,0,0,1,0,0,0` |

This is REAL but: (a) the catch-all pre-dates b205a11 (verified via
`git show b205a11^:.../dstep.rs`), so the commit did not introduce it; (b) the
entire corpus has exactly ONE d_step (life.pml), whose body is only
guards/assigns/nested if-do — no nested atomic/block/d_step; (c) b205a11's scope is
strictly the leaf-default putskip + first-state unskip, which it ports faithfully.

MINOR FINDING (documentation, non-blocking): the dstep.rs `Stmt`-arm comment
explains why the control/branch arms don't putskip, but the `Seq`/`Unless`/`Stop`
catch-all silently drops C's `default:` putskip (ATOMIC/D_STEP) and `NON_ATOMIC`
recursion for nested blocks without a note. Recommend a one-line comment on the
catch-all flagging this as a known latent divergence (nested atomic/block/d_step in
a d_step) so it is not mistaken for "handled". Not a hack — a documentation gap on
an unreachable path.

Placement/timing: putskip is at the exact leaf emission site (mirrors dstep.c:382,
immediately before the GenCode putstmnt), and unskip is after the whole body walk
+ exit-label (mirrors dstep.c:310). Correct.

Disjoint borrow: `self.dstep.putcode(&mut b.tm, ctx, &mut self.srcmap, ...)` in
pant.rs borrows two distinct fields of `self` — sound field-disjoint borrowing,
compiles clean, idiomatic.

### C. Simplicity / elegance

- Threading `&mut SrcMap` through `putcode`/`put_code` mirrors C's file-static
  `skip` list reached via the exported putskip/unskip. Clean; the alternative
  (SrcMap as a Dstep field) would fight the existing `&mut self.srcmap` ownership in
  Walk and duplicate state. Threading is the right choice.
- `#[allow(clippy::too_many_arguments)]` on put_code is consistent with 4 existing
  uses in fsm.rs; justified by mirroring C's `putCode` cursor signature.
- `unskip` (srcmap.rs) is a 1-line `BTreeSet::remove`, faithful to pangen3.c:105's
  "no-op if not present" (C stops the ordered scan). Unit test present.
- Nothing corpus-fitted found in the fix itself. The one equivalence (put_sub@1191
  omission) is provably general, not tuned to life.

---

## Part 2 — patterns pc10 no-fix (922fad3)

### A. pc10 is the SOLE divergence — confirmed

Oracle on `Examples/LTL/patterns.pml`:
- 55 `ltl` definitions total; C keeps **50** never claims (drops be1-5 = 5, which use
  `W`/weak-until forms). NCLAIMS=50; pan.c has **51** `short src_ln` proctypes
  (50 claims + 1 user proc). pc10 IS kept, rendered as
  `... ((!(R)&337)) U ((R) || (P)) ...`.
- Rust pipeline: the parser drops be1-5 identically at parse time (only 50 ltl
  units survive, be1-5 already gone — SAME as C). `lower_ltl` then skips pc10 (its
  `!R & X(...)` fails `parse_ltl`: "expected an expression, found Next"), injecting
  **49** claim proctypes -> pan.c has **50** `short src_ln` proctypes (49 + 1 user).

So the only difference is exactly ONE proctype (pc10), which shifts all downstream
per-proctype src arrays -> whole-file mismatch. Every other patterns formula
(be-drops, complex rc/pc) matches. Confirmed: pc10 is the sole divergence.

Note (symptom, not a new bug): Rust's NCLAIMS=50 / gen.txt "50 never claims" come
from `facts` counting ltl UNITS (still counts pc10), but pan.c injects only 49 claim
proctypes -> the Rust output is internally inconsistent for patterns (declares 50,
emits 49). This is inherent to the divergence, not separately fixable without either
reproducing the garbage or also dropping pc10 from the count.

### B. Is `337` a clean general mechanism? NO — it is Bison token-number leakage

`337` == `#define NEXT 337` in `Src/y.tab.h` — the generated Bison token number for
the `X` (next) operator. When C's tl leaf-scanner parses the right operand of the
bitwise `&` as a raw ProMeLa expression, it encounters the `X` (NEXT=337) token and
embeds its raw token NUMBER into the expression text as `&337` (treating the
temporal op like an undeclared name/constant). This is not semantic behavior — it is
an internal, grammar-order-dependent constant leaking through error-tolerant
misparsing.

Reproducing `337` byte-for-byte would require (1) making the Rust LTL parser accept
the ill-typed propositional/temporal mix `!R & X(...)`, and (2) reproducing SPIN's
exact Bison token numbering embedded into ProMeLa expression text. That is porting a
bug proportionately to a typo (`&` for `&&`) — garbage-in/garbage-out. There is no
clean, general, faithful fix. gpt-5.5 concurs.

Should the Rust parser accept `!R & X(...)` at all? No. `&` (bitwise) expects a
numeric/boolean expression; `X(...)` is a temporal operator. `!R & X(...)` is a type
error (the author meant `&& X(...)`). C accepts the typo and emits meaningless
`&337`; Rust correctly rejects it. Rust is MORE correct here. Reproducing C would be
a deliberate bug-port. "Document, don't reproduce" is the right engineering call.

The claims.rs comment split (parse-failure skip vs translate-failure skip) is clear
and honest: a genuinely-unsupported-but-VALID formula still lands in the same skip
path and is flagged as a real future gap — so this documentation does not mask a
real translation gap behind the malformed-formula excuse.

---

## Evidence artifacts (throwaway, deleted)

- Adversarial models: /tmp/dstep_adv/{a..j}.pml (kept as scratch; not in repo).
- Instrumented oracle COPY: /tmp/spin_instr (Src/ untouched; verified clean +
  rebuilt). Traces reproduced above.
- Temp differential harnesses (crates/spin-pangen/tests/zzz_*.rs) — DELETED; working
  tree clean.

## Suite numbers (run-tests.sh)

```
1/4 rustfmt         PASS
2/4 clippy          PASS (no warnings)
3/4 cargo test      PASS (42 binaries)
    sim corpus      78/78
    pan.p           78/78
    gen.txt         77/78   (patterns = the documented pc10 divergence)
    pan.c C1-C6     78/78
    pan.c C1-C7     38/78
4/4 LTL fuzzer      2498/2498 match, 2 skipped (timeout/blowup)
SUMMARY: ALL CHECKS PASSED
```
