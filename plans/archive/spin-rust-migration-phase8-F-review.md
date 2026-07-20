# Batch F Review: `spin-pangen` pan.t / provided / source annotations

Reviewed uncommitted diff `/tmp/batchF.diff` against:

- Rust: `crates/spin-pangen/src/pant.rs`, `crates/spin-pangen/src/putstmnt.rs`
- C oracle: `Src/pangen2.c` (`blurb`, `tr_map`, `put_sub`, `put_el`, `put_seq`, `mark_seq`, `has_global`), `Src/pangen1.c` (`provided`), `Src/spin.h` (`I_GLOB`)

I did not modify source files.

## Findings

### 1. Medium / LATENT: `tr_map` is still missing for `d_step` when `merger == 0`

Rust adds `Walk::tr_map` and calls it after normal leaves with `casenr > 2`:

- `crates/spin-pangen/src/pant.rs:648-652`

That matches `put_el`:

- `Src/pangen2.c:1958-1959`

But the C oracle also emits `tr_map(uniq-1, e)` for `d_step` before the `/*->*/ trans[...]` line:

- `Src/pangen2.c:1233-1242`

Rust’s `put_dstep` emits the pan.t transition directly and never calls `self.tr_map(...)`:

- `crates/spin-pangen/src/pant.rs:454-466`

Before/after behavior:

```text
C oracle, merger=0 d_step:
        tr_2_src(<casenr>, "<file>", <line>);
/*->*/  trans[...]= settr(... "D_STEP<line>", ...)

Rust today:
/*->*/  trans[...]= settr(... "D_STEP<line>", ...)
```

This is not an active pathfinder blocker because pathfinder has `provided` but no `d_step`, and life has `d_step` but no `provided` (`merger == 1`, so `tr_map` is a no-op in C too). It becomes an active byte divergence for any supported model combining a `provided` clause with a `d_step`.

### 2. Medium / LATENT: non-atomic `{...}` wrapper heads inside a marked atomic do not inherit `I_GLOB`

The split itself is directionally correct: `PutCtx::all_global` is permanent `AllGlobal`, while `PutCtx::mark` is the temporary `I_GLOB` stand-in:

- `crates/spin-pangen/src/putstmnt.rs:45-54`
- `crates/spin-pangen/src/putstmnt.rs:283-302`

For leaves and branch heads this matches C:

- leaf: `Src/pangen2.c:1938` uses `(status&I_GLOB)?1:has_global(e->n)`
- branch head/option: `Src/pangen2.c:2030-2031`, `2061-2065` use only `I_GLOB`
- `AllGlobal` only short-circuits `has_global`: `Src/pangen2.c:2271-2272`

However, `mark_seq` recursively sets `I_GLOB` on every element in the marked sequence, including nested `NON_ATOMIC` wrapper elements:

- `Src/pangen2.c:2125-2134`

Rust’s `put_sub` computes the wrapper head `g` flag as:

- `crates/spin-pangen/src/pant.rs:367-392`

```rust
let scan = kind == SeqKind::Atomic && self.scan_seq(ctx, body);
let iglob = scan as i32;
...
settr(..., {iglob}, ...)
```

That is faithful for a top-level `ATOMIC`, but not for a non-atomic block nested inside an already-marked atomic. In C, the outer `mark_seq` has already set `I_GLOB` on that nested wrapper, so the nested wrapper head prints `g=1`. In Rust, `kind == SeqKind::Atomic` is false for the `{...}` wrapper, so `iglob=0` even while `ctx.mark()` is already true.

Before/after behavior for a shape like:

```promela
byte g;
init { atomic { g = 1; { byte x; x = 1 } } }
```

```text
C oracle:
    nested NON_ATOMIC wrapper settr(..., g=1, ...)

Rust today:
    nested NON_ATOMIC wrapper settr(..., g=0, ...)
```

This is latent if no corpus model has this exact nested-block-in-marked-atomic shape. It is still in-scope for Batch F’s `mark_seq` de-hacking claim, because the claimed temporary mark is meant to emulate recursive `I_GLOB`, not just leaf and branch consumers.

### 3. Low / LATENT design coupling: `provided()` emission is gated on `!merge.merger`, while C gates on `has_provided`

C emits the `provided(...)` function only under `has_provided`:

- `Src/pangen1.c:289-308`
- per-proctype cases: `Src/pangen1.c:1156-1166`

Rust emits it under `!merge.merger`:

- `crates/spin-pangen/src/pant.rs:90-94`

Today this is equivalent because `ModelFacts` defines merger as off iff the model has a provided clause:

- `crates/spin-pangen/src/facts.rs:120-121`

So this is not an active divergence. It is a residual conflation: if Rust later supports an explicit “no statement merging” mode without `provided`, C would not emit `provided()`, while Rust would. The same coupling appears in comments describing `merger=0` as “a provided model” around `prologue`, `blurb`, and `tr_map`.

## Non-Findings

- The core `AllGlobal` / `mark` split is faithful for the motivating pathfinder case. `provided` no longer forces branch head/option `g=1`; leaves still see `AllGlobal` through `has_global`, matching `Src/pangen2.c:1938` and `2272`.
- `blurb` placement for branch and atomic/non-atomic heads is byte-shaped correctly: C prints the newline inside `blurb` after a `);`, while Rust emits `);\n` then the comment. For both `merger` states the byte layout is equivalent.
- Normal leaf `tr_map` placement is correct: after the completed settr line and only for `casenr > 2`, matching `Src/pangen2.c:1956-1959`. Returning `Some(1)` for the `.`/`GOTO` special and `None` for unreachable stubs is the right shape.
- `emit_provided` iterates proctypes in reverse declaration order with declaration `tn` values and renders provided clauses in the current proctype context, matching `ready` traversal plus `put_pinit`.
- Leaving pathfinder pan.m/pan.b unchanged is genuinely out-of-scope for Batch F. The described `l_state` hidden-variable rendering belongs to name/symbol rendering and AST-slicing, not to the pan.t transition metadata, source annotations, or `provided()` tail implemented here.

## Overall

Batch F removes the original A2 stand-in in the important pathfinder path. I would not call the new split a hack; the remaining risk is that the temporary `mark` is still a coarse emulation of recursive `I_GLOB` status. The two concrete oracle gaps above are narrow, but they are real byte-divergence cases once those model shapes enter the accepted surface.
