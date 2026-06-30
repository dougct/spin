# Dependency map: unblocking Stage C-tail (pan.h H5) via LTL→never claims

Investigation result for "are we ready to tackle the LTL integration to unblock H5?"
Short answer: **the hard part (the Büchi automaton) is ported and validated; the
specific claim-mode emission that `spin -a` uses is NOT yet ported.** Below is the
exact chain.

## Why H5 needs this at all

`pan.h` H5 (per-proctype `_nstatesN`/`minseqN`/`maxseqN`/`_endstateN`) iterates the
proctype list. For an `ltl name { f }` model, `spin -a` generates a **never-claim
proctype** (e.g. diskhead's `ltl p {...}` → claim `p` at `tn1`, `_nstates1 14`).
`spin-flow::build` does NOT lower `ltl` units to claim proctypes, so `g.procs` lacks
the claim → H5 (and eventually pan.t/m/b/c) diverge for every claim model. Reverting
H5 (committed nothing) kept the prefix gate at 68; re-landing needs the claim.

## What `spin -a` actually does (`Src/main.c:1202` `ltl_list`)

For each `ltl name { fm }`, with `analyze` set (`spin -a`):

```c
add_ltl = ["-c", name, "-f", "!(" fm ")"];   // NEGATED formula + claim name
nr_errs += tl_main(4, add_ltl);              // same engine as `spin -f`
// output -> tl_out = fd_ltl = "_spin_nvr.tmp"
// _spin_nvr.tmp is re-parsed after the main file; claims become proctypes.
```

So the inline path is the **same `tl_main` translator**, invoked with:
1. **negated** formula `!(fm)`,
2. **claim mode** `-c name` (named `never name {`, no `-f` assert-wrapping),
3. output to **`_spin_nvr.tmp`** → the claim's `file:line` refs are `_spin_nvr.tmp:N`.

## What we already have (validated)

`spin_ltl::translate(formula) -> Result<String>` is a faithful 2536-line port of
`tl_main`, **validated byte-exact vs `spin -f`** (`crates/spin-ltl/tests/golden.rs`,
`assert_eq!(pass, total)` over `tests/golden_ltl/`). It handles MOST corpus
propositions (array refs `train[0]@Crossed`, comparisons, `len()`, `?[...]`). Gaps:
the `W` weak-until operator + uppercase single-letter props (`patterns.pml`), and some
bare `proc@label` forms (zune/mobile) — a handful of models.

## The gap (verified on `ltl_example`, claim `c6`, golden `_nstates1 = 11`)

`translate()` ports the **default `-f` mode**, whose output differs from `spin -a`'s
claim:

| | `spin_ltl::translate(f)` (`-f` mode) | golden claim (`spin -a`, `-c` mode) |
|---|---|---|
| name | `never {` | `never c6 {` (the ltl name) |
| guard | De Morgan: `((!A) \|\| B)` then asserted | implication-preserving `(!((!A)\|\|B))` |
| body | `atomic { g -> assert(!g) }` + `accept_all: skip` | plain `do :: g -> goto` (no assert) |
| source | n/a | `_spin_nvr.tmp:N` line refs |
| states | ~3-5 | 11 (`maxel`) |

The **predicate** is identical (verified: translate's `(A && !B)` ≡ golden's
`!((!A)\|\|B)`), confirming the same automaton engine — only the **emission mode**
(`-c` claim vs `-f` assert) and **negation** differ.

## Concrete unblock plan (3 steps)

1. **spin_ltl claim-mode (`-c`) emission.** Add a claim-mode entry (e.g.
   `translate_claim(name, formula)`) that mirrors `tl_main`'s `-c` path: named
   `never name {`, no assert-wrapping, the implication-preserving guard form, and the
   caller's negation `!(fm)` applied. Validate against `spin -a`-written
   `_spin_nvr.tmp` claims (new golden corpus), since the existing `.nvr` goldens are
   `-f` mode. Close the `W`/uppercase-prop/`@` gaps as the corpus needs them.
2. **Wire into spin-pangen.** Before flow build, for each `Unit::Ltl`, call
   claim-mode translate → `never name {…}` text → `spin_parser::parse` → `Unit::Never`
   with source file `_spin_nvr.tmp` → inject into the program (claim ordering = after
   user procs, matching `tn`). `g.procs` then includes the claim.
3. **Re-land H5** (now unblocked for claim models) + the non-claim fixes
   (for/select state-count, the `find_min` subtlety, `patterns`). Then H6-H9.

## Readiness verdict

- ✅ Automaton engine (`tl_main`/`spin_ltl::translate`) — ported, validated vs `spin -f`.
- ✅ Parser round-trip (`never {}` → `Unit::Never`).
- ❌ Claim-mode (`-c`) emission matching `spin -a` — **not ported** (step 1).
- ❌ Pipeline wiring (ltl → injected claim proctype) — not done (step 2).
- ⚠️ A few formulas (`patterns` `W`/uppercase, `zune`/`mobile` `@`) need translate gaps closed.

**Net: not ready to "just wire it up" — step 1 (claim-mode emission) is the focused
prerequisite, and it is bounded because the engine is already shared and validated.**

---

## UPDATE — steps 1 & 2-feasibility landed; step-2 wiring hit a perf wall

- **Step 1 DONE** (commit `9d27ba5`): `spin_ltl::translate_claim(name, formula)` emits
  the named `never <name> {`, validated byte-exact vs `spin -a`'s `_spin_nvr.tmp` for
  ltl_example (safety) + diskhead (liveness). `-f` mode unchanged.
- **Step 2 feasibility DONE** (commit `cd1277f`): render(f)→`!(fm)`→translate_claim→
  parse→flow yields a claim proctype whose `maxel` == the oracle `_nstatesN`
  (ltl_example c6=11, diskhead p=14). The chain is correct.
- **Step 2 production wiring (lower_ltl in generate + re-land H5): BLOCKED on a
  `spin_ltl` performance gap.** Wiring it makes `generate()` call `translate_claim`
  for every `ltl` formula. For **patterns.pml (55 LTL-pattern formulas)** that takes
  **>240s** (timed out) vs the **oracle's 67s** for the whole `spin -a patterns.pml`.
  No single formula blows up (each <4s individually), but spin_ltl runs ~3-6× slower
  *per formula* than C, and 55 of them compound past 240s — unacceptable for the test
  gates (corpus_gen/panh_section/panc_section each call `generate()` per model).
  Other multi-ltl models (train, leader_pre, leader) are fast. The wiring was reverted
  (tree green at floor 68); the code is correct, just gated on perf.

### Next focused task: spin_ltl performance pass
Profile the Büchi translation (`crates/spin-ltl/src/tl.rs`) on patterns' formulas and
close the ~3-6× per-formula gap vs the oracle. Likely suspects: the canonical-form
cache (`stored`, linear `Vec` + `insert(0)`) and the node-algebra comparisons
(`isequal`/`ismatch`) being re-walked without memoization on deeply nested formulas
(the golden_ltl corpus is all tiny, so this was never exercised). Once translate is
competitive (or at least bounded), re-land the wiring + H5 (+ the non-claim H5 fixes:
for/select state-count, the `find_min` subtlety, patterns). H5's `states`/`find_min`/
`find_max` are written and proven (corpus prefix gate) — re-applying them is mechanical.

---

## UPDATE 2 — wiring + H5 re-landed & PROVEN (then reverted pending a FLOOR decision)

With translate fast (opt-level, `c12fab4`), I re-applied the full wiring (`claims::lower_ltl`
+ generate() on the lowered program: flow/syms lowered, facts/gen.txt on the original) +
re-landed H5, and ran `panh_section`. **The claim injection works** — the ltl claim models
(diskhead, ltl_example, ltl_always_eventually, leader, leader_pre, salesman1/2, …) that
previously diverged in H5 now MATCH (their injected claim proctype gives the right
`_nstatesN`). Result: **62/77** (patterns skipped for cost). The remaining misses:

- **10 pre-existing H1-H4 divergers** (REM_REFS: ex_3a/bakery/mobile1/2/petersonN/train/zune;
  HAS_PRIORITY: priorities/rtos1; EVENT_TRACE: leader_trace) — unrelated to H5.
- **3 `find_min` (pftp family: App.F.pftp, p337.pftp.ses, p123)** — a latent atomic-wrapper
  **global-Seqno numbering** difference. pftp `init = atomic { run×11 }`: spin-flow numbers
  the atomic WRAPPER *after* its body (wrapper global 295, runs 284-294); C numbers the
  wrapper *first* (284, runs 285+). `find_min` recurses the wrapper (uncounted), so C's min
  is 285, ours 284. **Fixing this changes spin-flow's atomic global numbering — risky** (could
  shift life.pml's dstep `S_NNN` labels), so it needs careful TDD against life's pan.t/m/b.
- **1 for/select (for_select_example)** — `_nstates0` 77 vs 81: spin-flow's `for`/`select`
  lowering emits fewer states than C.
- **1 werkplaats** — a hand-written unnamed `never {}` is `:never:` in spin-flow but `never_0`
  in C (`spin.y` names unnamed claims `never_N`).

### THE BLOCKER IS A POLICY DECISION (FLOOR), not code
H5 is a *deeper* prefix than H1-H4. **patterns matched H1-H4 (it was in the 68) but cannot
match H5** — its `pc10` formula is untranslatable by spin_ltl (a real gap, like the 10
H1-H4 gap-models), so its claim set is incomplete. **Therefore landing H5 forces the
panh floor 68 → 67** (the count of H1-H4+H5-capable models, after the 5 fixes above).

This is not a coverage regression (it ADDS H5 depth to 67 models; patterns joins the
documented "diverges until its gap closes" set) — but it *does* lower the FLOOR NUMBER,
which is the user's explicit guardrail. **So the re-land is gated on the user's OK to move
the panh floor 68→67 with H5**, plus the 3 non-claim fixes (find_min is the risky one).

Everything is reverted to green (floor 68, corpus 32/30/32). The wiring/H5 code is captured
above and in git history (`cd1277f` feasibility) — re-applying is mechanical.
