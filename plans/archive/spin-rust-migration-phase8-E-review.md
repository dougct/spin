# Batch E Review: `spin-pangen` xu / sort byte-exactness

Scope reviewed: uncommitted Batch E diff in `facts.rs`, `fsm.rs`, `globals.rs`, `pant.rs`, and `putstmnt.rs`; surrounding Rust functions; C oracle spans in `Src/pangen2.c`, `Src/pangen5.c`, `Src/sym.c`, `Src/main.c`, `Src/spin.h`, and `Src/spin.y`.

I did not run the test suite, per instruction.

## Findings

### Minor / Latent: `ProcMeta::build` only scans top-level proctype steps for `xr`/`xs`

File: `crates/spin-pangen/src/globals.rs:70-83`

The new xu side-table is populated by iterating only `p.body.0`:

```rust
for step in &p.body.0 {
    if let StepKind::Xu { is_send, chans } = &step.kind { ... }
}
```

C's `setxus` runs from the grammar action for `XU vref_lst` (`Src/spin.y:367`) wherever that step is parsed, and directly ORs into `sym->xu` via `setonexu` (`Src/sym.c:349-377`). If a future valid model places `xr`/`xs` inside a nested block, `atomic`, `if`, `do`, `unless`, or `for`, Rust will miss it and leave both `has_xu` and `chan_xu` wrong.

This is not active for the current corpus: the cited xu models put tags at top level in the proctype body. It is latent and should be fixed before claiming general xu support.

### Minor / Latent: xu collection does not mirror C's structured-channel expansion

File: `crates/spin-pangen/src/globals.rs:75-80`

C handles `xr`/`xs` on a struct symbol by recursively tagging all channel fields (`setallxu`, `Src/sym.c:331-344`). The Rust implementation records only the looked-up `(context, name)` for the syntactic `VarRef` name and does not expand struct fields.

This does not affect Batch E's corpus flip. It is a latent divergence for future models using `xr s` where `s` is a struct containing channels, or field-form channel references if those become supported.

### Nit / Cleanup: remove the empty `ForRange::Range` arm

File: `crates/spin-pangen/src/facts.rs:158-160`

```rust
Stmt::For { body, range, .. } => {
    if let ForRange::Range(..) = range {}
    self.scan_seq_chans(body)
}
```

The empty `if let` is dead code. It does not affect bytes, but it is inconsistent with the newly added `scan_seq_chans_stmt` `For` arm and should be removed when touching this file next.

## Checked Byte-Exactness Points

- `xu==0` strict no-op: confirmed. `Stmt::Send` and `Stmt::Recv` now compute the C predicates from `Src/pangen2.c:2288-2289`; with `xu == 0`, `(xu & (XS|XX)) != XS` and `(xu & (XR|XX)) != XR` are both true, matching the old unconditional global result.
- `glob_args`: confirmed for the supported subset. Send args use `has_global_expr`; recv store vars use `has_global_var`, `eval(...)` uses `has_global_expr`, and const args are false. This matches `glob_args` in `Src/pangen2.c:2235-2248` for supported recv/store forms.
- Send as second-pass merger opener: confirmed for the load-bearing path. `Stmt::Send` opens only when `u_sync == 0`, matching `Src/pangen5.c:337`. Non-xu sends still fail `canfill_in` because `has_global` remains true, so the ~69 non-xu models should be strict no-ops.
- `q_R_check` / `q_S_check` layout: the Rust strings match the C layout at `Src/pangen2.c:2596-2607` and `2751-2759` for supported non-random recv/send paths, including `#if !defined(XUSAFE) && !defined(NOREDUCE)`, tabbing, `q_claim[...]&1/&2`, and `, II);`.
- `Bailout`: confirmed for non-`GenCode`. Send emits `continue;` and recv emits `continue` before the caller's semicolon, matching `Bailout(fd, ";")` / `Bailout(fd, "")` in `Src/pangen2.c:2353-2362`, `2616`, and `2788`.
- `doforward` recv fall-through: confirmed. The recv store backup in `putstmnt` happens first when `!GenCode`; the special-2 dead-var recv path then falls through to special 1 and adds the dead-var backup/zero, matching `Src/pangen2.c:1544-1576`. The cast difference is also correct: recv store uses `read_var`, dead-var reset uses `putname`-style `name_ref`.
- Sorted send xu check: `if sorted` is equivalent for this AST path to C's `has_sorted && now->val == 1` (`Src/pangen2.c:2601`) because `!!` sets both `now->val` and `has_sorted` in `Src/spin.y:708`.
- Symbol identity keying: using resolved `(context, name)` is the right key for current support. It distinguishes params from globals, and global channels tagged in multiple proctypes OR-accumulate on `(None, name)`, as needed for snoopy-style shared globals.
- `XX` deferral: acceptable for Batch E. `leader` and `leader_pre` LTL formulas do not poll channel status, so they do not need `XX`; `pftp` does use LTL `len(...)` and receive probes, so it will need `XX` once LTL/never-claim channel-status polling is ported (`Src/main.c:1386-1396`).

## Simplicity / Design Notes

Keeping `chan_xu` in `ProcMeta` is reasonable for Batch E. `has_global` already needs `ProcMeta`, and both `has_global` and `putstmnt` need access to xu-related facts. A separate typed `ChannelFacts` would be cleaner once channel facts grow beyond `Mpars/u_async/u_sync/xu/XX`, but moving it now would add churn without improving byte-exact coverage.

`PutCtx::with_chans` is acceptable short-term, but the constructor now has an invariant: send/recv output is only byte-exact after channel facts are attached. When the call sites settle, replacing the builder with a required typed channel-facts argument would be a worthwhile consolidation. This is not urgent for Batch E.

## Verdict

No active correctness blockers found for the stated Batch E goal. The sort flip looks consistent with the C oracle, and the non-xu path remains a strict no-op by construction.
