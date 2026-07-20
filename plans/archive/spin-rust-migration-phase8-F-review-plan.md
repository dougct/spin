# Batch F review — remediation plan

Companion to `plans/spin-rust-migration-phase8-F-review.md` (codex/gpt-5.5 review,
cross-verified against `Src/pangen2.c`/`Src/pangen1.c`/`Src/spin.h`). The review confirmed
the core `all_global`/`mark` de-hacking is **faithful, not a hack** (leaves use
`mark||has_global` with AllGlobal; branch/seq heads use `mark` only), the blurb/tr_map byte
layouts + placements are correct, `case_cache→Option<i32>` is the right shape,
`emit_provided` is faithful, and leaving pathfinder pan.m/pan.b (hidden-variable AST
slicing) is genuinely out of Batch F's scope.

## Verified baseline (do not regress)
`./run-tests.sh FUZZ_N=0` = ALL CHECKS PASSED; corpus pan.t/m/b = **32/28/29**; clippy
`-D warnings` + fmt clean. pathfinder.pml is byte-exact on pan.t.

## ACCEPTED — applied now (small, faithful, byte-neutral completions of the de-hacking)

Both are LATENT (no corpus model activates them) but are trivially-faithful completions of
the exact features Batch F implements, so — per **NO HACKS** (don't leave a known divergence
behind a feature we just touched) — they are folded into Batch F rather than deferred. Each
is byte-identical on the corpus (gated/guarded so the active 78 models are unchanged), so the
floor stays raisable to 32 from this batch.

### F-A1 — `tr_map` for a `d_step` under `merger=0` (review #1)
- **C oracle:** `tr_map(uniq-1, e)` is emitted *before* the `/*->*/ trans[...]` d_step line
  (`pangen2.c:1241`), exactly as it is after a normal leaf (`1959`).
- **Change:** in `put_dstep`, call `self.tr_map(&mut b.tt, casenr, eid)` immediately before
  the `/*->*/` settr line (`casenr` = the d_step's case number = `uniq-1`).
- **Byte-exactness risk:** none. `tr_map` is gated `!merger`; the only corpus d_step model
  (life) is merged (`merger=1`), so it is a strict no-op on all 78 models. Activates only
  for a future `provided`+`d_step` model.
- **Verify:** `./run-tests.sh` ALL PASS; corpus stays 32/28/29.

### F-A2 — nested wrapper head inherits the atomic `I_GLOB` mark (review #2)
- **C oracle:** `mark_seq` recursively sets `I_GLOB` on every element of a marked atomic,
  including nested `NON_ATOMIC`/atomic wrapper heads (`pangen2.c:2125-2134`); the wrapper
  head prints `(status&I_GLOB)?1:0`.
- **Change:** in `put_sub`, the head `g` flag becomes `iglob = (ctx.mark() || scan) as i32`
  (was `scan as i32`). `ctx.mark()` is the *inherited* outer-atomic mark, captured before the
  inner walk sets it — so a wrapper nested inside an already-marked atomic gets `g=1`, while a
  top-level wrapper is unchanged (`mark()=false → iglob=scan`). This finishes the de-hacking
  claim (the temporary `mark` is meant to emulate recursive `I_GLOB` for **all** consumers,
  not just leaves/branches). The inner-walk mark inheritance was already correct (the
  `else { false }` arm leaves `mark` at its outer value).
- **Byte-exactness risk:** none. No corpus model nests a `{…}`/atomic wrapper inside a
  global-referencing atomic, so `ctx.mark()` is false at every wrapper head on the 78 models.
- **Verify:** `./run-tests.sh` ALL PASS; corpus stays 32/28/29.

## DEFERRED — not a hack, currently-correct (review #3)
### F-D1 — `provided()` / `blurb` / `tr_map` gated on `!merger` vs `has_provided`
- **Verdict: DEFER (Low, latent design-coupling), not a divergence.** `ModelFacts` defines
  `merger = !has_provided` (`facts.rs:120-121`), so `!merger ⟺ has_provided` *by construction*
  for every input today. Using `!merger` is therefore correct, not a stand-in for a value it
  could disagree with. It would only matter if Rust later modelled a "-no-merging without
  provided" mode (which SPIN's `-o`/DELTA flags can, but which is unported and out of scope).
- **Action when that lands:** add an explicit `has_provided` to `ModelFacts` and gate
  `emit_provided` (and the `blurb`/`tr_map`/prelude comments) on it. Byte-neutral refactor.

## Out of scope (confirmed)
- **pathfinder pan.m/pan.b** — the hidden-variable rendering (`l_state` → bare, not
  `now.l_state`) is SPIN's automatic AST-slicing / `o_store` analysis (a Stage C/G feature),
  unrelated to the pan.t transition metadata / source annotations / `provided()` tail Batch F
  implements. Tracked for the hidden-variable / slicing step.
