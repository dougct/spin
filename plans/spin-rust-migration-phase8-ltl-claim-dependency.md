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
