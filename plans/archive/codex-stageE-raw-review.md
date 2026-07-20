**(a) Correctness / Byte-Exactness Bugs**

- **CORRECTNESS:** `printf` comments drop arguments. [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:587) renders only `printf('<fmt>')`, but C appends each print argument in the human-readable comment (`printf('fmt',x,...)`) at [Src/pangen3.c](/home/dougct/Spin/Src/pangen3.c:448). Any admitted `printf("%d", x)` will diverge in both `pan.t` settr text and `pan.m` `// STATE` comments.

- **CORRECTNESS:** `printm` is admitted by the gate but not rendered. [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:113) returns supported for `Stmt::Printm`, while [putstmnt.rs](/home/dougct/Spin/crates/spin-pangen/src/putstmnt.rs:345) has no `Printm` arm and will hit `unreachable!`; `comment_node` also has no `Printm` text. C renders it at [Src/pangen2.c](/home/dougct/Spin/Src/pangen2.c:3205) and [Src/pangen3.c](/home/dougct/Spin/Src/pangen3.c:468). This is a scoping hole: it should bail until implemented.

- **CORRECTNESS:** Undo handling misses `run` inside `PRINT` and assignment RHS. [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:647) returns `false` for `Print`, but C `any_undo` returns `any_oper(now, RUN)` for `PRINT`/`ASSERT` at [Src/pangen4.c](/home/dougct/Spin/Src/pangen4.c:208). Separately, Rust assignment undo at [putstmnt.rs](/home/dougct/Spin/crates/spin-pangen/src/putstmnt.rs:384) restores the lhs but does not `check_proc(rhs)`, while C does at [Src/pangen4.c](/home/dougct/Spin/Src/pangen4.c:163). Admitted models like `x = run P()` or `printf("%d", run P())` will leave the spawned process un-undone in `pan.b`.

- **CORRECTNESS:** Generic `true` guard handling is missing. `Expr::Const(1)` is admitted by [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:120), but `put_el` always goes through `case_cache`. C maps a non-merged `'c'` whose lhs is constant `1` to generic case `1` and calls `putskip` at [Src/pangen2.c](/home/dougct/Spin/Src/pangen2.c:1901). A standalone `true`/`1` statement will get a unique Rust case and different settr `forw`.

- **CORRECTNESS:** `getweight` ignores `timeout`. [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:677) always returns `3`; C returns `1` for `TIMEOUT` and for guards containing timeout at [Src/pangen2.c](/home/dougct/Spin/Src/pangen2.c:3501). Since `Expr::Timeout` is admitted at [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:120), `_m` will diverge for in-scope timeout guards.

- **CORRECTNESS:** Dead-variable emission order is reversed for multiple dead vars. Rust appends uses in [fsm.rs](/home/dougct/Spin/crates/spin-pangen/src/fsm.rs:263) and then prepends dead entries in [fsm.rs](/home/dougct/Spin/crates/spin-pangen/src/fsm.rs:319). C prepends `Val[]` uses in `ana_var`, then prepends again when moving to `dead`, restoring original encounter order: [Src/pangen5.c](/home/dougct/Spin/Src/pangen5.c:543), [Src/pangen5.c](/home/dougct/Spin/Src/pangen5.c:407). A guard reading two dying locals will assign different `bup.ovals[]` slots and emit dead-reset comments in the wrong order.

- **CORRECTNESS:** VarRef subexpressions are not gated. [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:118) treats every `Expr::Var` as supported, and `Stmt::Assign` checks only the RHS at [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:111). But [putstmnt.rs](/home/dougct/Spin/crates/spin-pangen/src/putstmnt.rs:280) renders array indices via `expr()`, which can hit unsupported channel/remote refs. C’s `putname` does render those index expressions at [Src/pangen2.c](/home/dougct/Spin/Src/pangen2.c:3401). The gate should recurse through `VarRef.index` / fields or bail.

- **CORRECTNESS:** `has_global` is incomplete for hidden globals and unsafe run targets. [globals.rs](/home/dougct/Spin/crates/spin-pangen/src/globals.rs:112) treats every global symbol as global, but C excludes hidden globals at [Src/pangen2.c](/home/dougct/Spin/Src/pangen2.c:2297). [globals.rs](/home/dougct/Spin/crates/spin-pangen/src/globals.rs:95) hardcodes `RUN -> false`, while C returns `proc_is_safe` at [Src/pangen2.c](/home/dougct/Spin/Src/pangen2.c:2250). Either case can flip the settr `g` flag.

I did not find a concrete bug in the p95.2-style `merge_mark` lifecycle, `nrhops` counting, scalar/merged `multi_oval` restore order, or the `/* m: */ reached%d[]` tail for the currently covered one-hop local merge. `FSM_DFS` and `good_dead` also match the C return-value semantics for the exercised leaf-linear cases.

**(b) Faithfulness Gaps**

- **FAITHFULNESS:** `ccache` is absent. [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:200) always allocates fresh cases; C can reuse prior cases and preserve `uniq` via [Src/pangen2.c](/home/dougct/Spin/Src/pangen2.c:1712) and [Src/pangen2.c](/home/dougct/Spin/Src/pangen2.c:1860). This is fine while scoped off, but it will be a byte-exact blocker once duplicate-case sharing is enabled.

- **FAITHFULNESS:** `has_lab` / `CHECK2` are omitted in `eligible` / `canfill_in` at [fsm.rs](/home/dougct/Spin/crates/spin-pangen/src/fsm.rs:555), while C blocks those merges at [Src/pangen5.c](/home/dougct/Spin/Src/pangen5.c:122). This is out of scope now, but it must become a gate before labels or remote refs are admitted.

- **FAITHFULNESS:** `Det` and `m_loss` paths are skipped. Rust `doforward` and `_m` emission at [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:376) / [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:304) omit C’s deterministic-proctype check and send loss delta at [Src/pangen2.c](/home/dougct/Spin/Src/pangen2.c:1533) / [Src/pangen2.c](/home/dougct/Spin/Src/pangen2.c:1825).

- **FAITHFULNESS:** `run` rendering lacks C validation side effects: parameter count, mtype checks, priority bounds, and claim/eventmap fatal checks. Rust emits `addproc` at [putstmnt.rs](/home/dougct/Spin/crates/spin-pangen/src/putstmnt.rs:224); C covers the extra checks at [Src/pangen2.c](/home/dougct/Spin/Src/pangen2.c:2433).

- **FAITHFULNESS:** `fsm_dfs` treats an unknown state as “no read reachable” at [fsm.rs](/home/dougct/Spin/crates/spin-pangen/src/fsm.rs:350). C fatals on a missing state at [Src/pangen5.c](/home/dougct/Spin/Src/pangen5.c:66). That masks malformed FSM construction when branches/gotos arrive.

**(c) Simplifications / Hacks To Eliminate**

- [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:132) / [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:199) would benefit from a `WalkCtx` bundling `g`, `merge`, `marks`, `PutCtx`, `tn`, and `uniq`; the current `too_many_arguments` signatures make counter ownership hard to audit.

- [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:376) clones the node and [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:379) clones the dead list only to avoid borrows. The functions can be structured around borrowed element facts.

- `Bup` and `PutCtx` split one C state machine (`YZ[]`, `CnT[]`, `multi_oval`, `multi_needed`, `multi_undo`) across two structs. That made the restore ordering harder to verify. A single per-case backup context would make the invariants explicit.

- [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:47)’s grow-on-demand `cnt()` is defensive but hides underflow/overstep bugs that C would expose through fixed `CnT[]` discipline.

**(d) Risks For Next Stages**

- The linear `putproc` walk at [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:152) will need replacement with a faithful `put_seq` traversal before branches, gotos, atomic/d_step, escapes, or unless can land.

- The FSM builder currently models one edge per state at [fsm.rs](/home/dougct/Spin/crates/spin-pangen/src/fsm.rs:139). Branches and escapes will stress edge ordering, incoming counts, and `FSM_DFS` short-circuit behavior.

- Merge stubbing via the external `marks` map at [pant.rs](/home/dougct/Spin/crates/spin-pangen/src/pant.rs:215) is correct for the current chain, but it will become fragile with ccache, labels, gotos, and lab-transfer behavior from [Src/pangen2.c](/home/dougct/Spin/Src/pangen2.c:1650).

- The support gate is too syntactic. Before widening scope, `expr_supported` needs to validate nested `VarRef` index/field expressions and statement-specific undo/rendering support, not just top-level enum variants.

I could not run `cargo test -p spin-pangen` because the session is read-only and escalation was rejected by the harness, so this review is source-based.