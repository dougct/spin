# Phase 7 Simulator Review

Validation observed during review:

- `cargo test -p spin-sim --test sim_integration --test sim_features` passes: 58/58.
- `cargo test -p spin-sim --test corpus_sim` passes: 78/78.

## BUGS

1. `crates/spin-sim/src/sim.rs:209` and `crates/spin-sim/src/sim.rs:257` - Out-of-range array indices are silently clamped to the nearest valid slot. C Spin calls `in_bound`, prints `spin: indexing name[idx] - size is N`, reports a non-fatal indexing error, returns 0 on reads, and suppresses writes. Clamping aliases `a[-1]` to `a[0]` and `a[999]` to the last element, which can mutate or read the wrong state.
   Suggested change: add one indexed-cell access helper that evaluates the index, checks `0 <= idx < vals.len()`, emits the oracle text on failure, and returns `None` for blocked read/write access. Use it from `getval`, `setval`, `ensure_chan`, and dumps instead of `idx.min(...)`. `[oracle-risk]`

2. `crates/spin-sim/src/sim.rs:139` - Parsed expression forms `enabled(...)`, `pc_value(...)`, remote labels, and `np_` currently fall through to 0 in normal expression evaluation. The parser and renderer already expose these forms, so models that print or guard on them will be accepted but simulated incorrectly. `eval_enabled_expr` only helps the priority scheduler; it does not implement Promela's user-visible `enabled(pid)` semantics.
   Suggested change: either implement these cases byte-faithfully from `run.c`/`sched.c` (`pc_enabled`, `pc_value`, `remotelab`, `nonprogress`) or reject them before simulation with an explicit unsupported-feature diagnostic. Silent 0 is the least safe option. `[oracle-risk]`

3. `crates/spin-sim/src/sim.rs:521` - Rendezvous sends inside `d_step` are allowed. C Spin's `complete_rendez` fatals on `orun->pc->status & D_ATOM` with `rv-attempt in d_step sequence`; the Rust path enters `complete_rendez` unconditionally and can complete the handshake.
   Suggested change: before offering a rendezvous message, check the executing element status or pass that status into `do_send`; if it is `D_ATOM`, emit the oracle fatal text and stop the run instead of handshaking. Revalidate because this changes a scheduler edge case. `[oracle-risk]`

4. `crates/spin-sim/src/sim.rs:721` - Struct receive binding only detects local structs. `struct_type_for_var` uses `lookup(Some(ctx), name).and_then(user_type)` but does not fall back through `SymbolTable::resolve`, so a process receiving into a global struct can match and dequeue a multi-field message while leaving the global fields unchanged.
   Suggested change: replace `struct_type_for_var`/`struct_type_for_name` with one context-aware helper based on `sym.resolve(Some(ctx), vr)` and the resolved symbol/user type, preserving the existing local-over-global lookup rule. Add a small oracle-anchored test where a process receives a nonzero struct message into a global struct and then prints the global fields. `[oracle-risk]`

5. `crates/spin-sim/src/state.rs:284` and `crates/spin-sim/src/sim.rs:1656` - Channel layouts for struct-typed message fields are not flattened in the channel metadata. Sends flatten struct values into multiple `msg` cells, but `Channel.fields`/`field_mtypes` still contain one `STRUCT` entry. Queue dumps and later type/mtype rendering then treat the extra cells as plain `int`, so struct fields that are `mtype`, `byte`, bitfields, or nested arrays can print or mask incorrectly.
   Suggested change: build a flattened channel field layout at `make_channel` time, using the same struct leaf traversal used for send/receive, including per-leaf type code, width, user type, and mtype list. Then delete the fallback `fields.get(j).unwrap_or(INT)` behavior in dumps. `[oracle-risk]`

6. `crates/spin-sim/src/sim.rs:752` - Struct leaf expansion ignores array fields. `field_leaf_count` accounts for `f.nel`, but `push_field_refs` emits only one `base.field` ref for a scalar field and does not generate `base.field[0..nel)`. That makes send/receive layout counts disagree with the actual leaf refs for structs containing arrays.
   Suggested change: make the leaf iterator the single source of truth and have it emit one `VarRef` per scalar leaf, including array elements. Derive counts from that iterator instead of maintaining separate count logic. `[oracle-risk]`

7. `crates/spin-sim/src/sim.rs:154` - Division and modulo evaluate the left operand before the right operand. C Spin evaluates the right operand first for `/` and `%` so it can fatal on zero before evaluating the left side. This is observable when the left side has a side effect, such as `run`, send/receive poll, or future expression forms.
   Suggested change: special-case `Div` and `Mod` before the shared `let a = eval(l); let b = eval(r);` path: evaluate `r`, fatal on zero, then evaluate `l`. Leave the other binary operators as they are unless an oracle test proves different ordering. `[oracle-risk]`

8. `crates/spin-sim/src/sim.rs:186` - Shifts use Rust's checked shift behavior in debug builds and can panic for a negative or oversized RHS. C Spin just applies C integer shift semantics on `int`; even if the result is implementation-defined, the simulator should not unwind and skip wrapup.
   Suggested change: decide and document the oracle-compatible behavior for out-of-range shift counts, then implement it explicitly with checked/masked operations and an oracle test. `[oracle-risk]`

## SIMPLICITY

1. `crates/spin-sim/src/sim.rs:491` - `do_send` combines channel readiness, message flattening, type masking, sorted insertion, rendezvous offering, and failure rollback. This makes the genuinely tricky rendezvous path harder to audit.
   Suggested change: split it into `build_message(pid, channel_layout, args) -> Vec<i32>`, `send_async(q, msg, sorted)`, and `send_rendezvous(pid, q, msg)`. Keep the same call order and RNG points; this should be a structural refactor with oracle tests unchanged. `[oracle-safe]`

2. `crates/spin-sim/src/sim.rs:591` - `do_recv`, `recv_ready`, `msg_matches`, and `recv_layout` duplicate the receive matching/layout walk in subtly different forms. The current split is why struct globals and struct arrays can drift between readiness, matching, and binding.
   Suggested change: introduce a `RecvPlan` computed once from `(pid, q, args)` with field offsets, widths, and bind targets; use it for readiness, executable checks, destructive receive, and poll. This reduces both code size and correctness surface. `[oracle-risk]`

3. `crates/spin-flow/src/build.rs:87`, `crates/spin-sym/src/lib.rs:288`, and `crates/spin-sim/src/state.rs:481` - Constant folding is implemented three times with nearly identical operator sets. This invites quiet drift in array sizing, active counts, channel lengths, and runtime initialization.
   Suggested change: move the small integer-only fold into `spin_ast` or a shared helper crate and call it from flow/sym/state. Keep the helper deliberately limited to the current operators; do not make it a general evaluator. `[oracle-safe]`

4. `crates/spin-sim/src/state.rs:505` - Priority-feature detection is a separate AST traversal that mirrors many other expression/statement traversals. It is easy to forget a new expression form, and the simulator already has to understand executable effects at runtime.
   Suggested change: replace the bespoke `*_has_priority` family with a compact AST visitor or fold utility reused by parser/flow/sim metadata passes. The visitor should be generic over `Expr` predicates so priority detection, remote-label collection, and maybe inline substitution can share traversal shape. `[oracle-safe]`

5. `crates/spin-flow/src/model.rs:73` - `Element` stores `sub: Vec<SeqId>` for branches, `unless`, and sequence wrappers, even though each node kind has a different arity and meaning. Many simulator paths rely on magic indexes like `sub[0]`.
   Suggested change: consider moving payloads into `ElNode` variants (`Branch { kind, options }`, `Unless { normal, escape }`, `Seq { kind, body }`). That makes invalid graph states unrepresentable and removes comments explaining which index means what. This is a broad refactor, so do it only behind the existing flow corpus and sim corpus gates. `[oracle-safe]`

6. `crates/spin-parser/src/inline.rs:44` and `crates/spin-parser/src/inline.rs:111` - Top-level inline-call expansion and labelled inline-call expansion duplicate the same clone/substitute/recursive-expand/block-wrap sequence.
   Suggested change: extract `expand_inline_call(def, args, defs, depth) -> Option<Stmt>` or `Option<StepKind>` and have both sites use it. Preserve the label's line handling as-is. `[oracle-safe]`

7. `crates/spin-flow/src/build.rs:764` - `for (x in chan)` is lowered into receive/send rotation with a synthetic `_f0r_t3mpN` local created later by `setval`. That leaks a flow-building detail into simulator variable assignment.
   Suggested change: register synthetic locals in flow metadata or symbol/runtime template construction instead of auto-creating them in `Sim::setval`. The current behavior works, but it couples an AST lowering choice to a string prefix in the interpreter. `[oracle-risk]`

## READABILITY

1. `crates/spin-sim/src/state.rs:453` - The comment says local channels are created lazily on first access, but `Sim::eval_proc_inits` materializes every local channel slot at process startup, matching C `setlocals`/`checkvar`. The comment now contradicts the implementation and the C behavior.
   Suggested change: update the comment to distinguish global channel laziness from local process startup materialization. `[oracle-safe]`

2. `crates/spin-sim/src/sim.rs:488` - The comment still says sorted send and rendezvous are TODO, but both paths are implemented below. This makes a high-risk function look less mature than it is.
   Suggested change: replace the stale sentence with a short note that the function handles async, sorted async, and rendezvous sends. `[oracle-safe]`

3. `crates/spin-sim/tests/corpus_sim.rs:1` - The corpus-gate header still says "Remaining failures need features still in progress" while the ratchet floor is 78 and the gate reports 78/78.
   Suggested change: refresh the file comment so future reviewers do not chase already-closed phase work. `[oracle-safe]`

4. `crates/spin-sim/src/sim.rs:554` - `complete_rendez` starts the weighted scan at `pos = 0` after choosing `Rand()%Priority_Sum`; this matches C's `X_lst = run_lst` then weighted walk, but the code reads like a generic scheduler helper and not a C-shaped scan.
   Suggested change: add a one-line comment saying the scan intentionally starts at the run-list head before applying the weighted offset. `[oracle-safe]`

5. `crates/spin-parser/src/inline.rs:295` - "The argument's own index/field take precedence" is underspecified for textual substitution. For `inline f(x) { x.y = 1 }` called as `f(a.b)`, the current `arg.field.clone().or(orig_field)` drops `.y`, yielding `a.b` rather than appending the original suffix.
   Suggested change: if the current behavior is oracle-confirmed, add an inline-specific test and comment with the C textual example. If not, append the original suffix to the argument's field chain. `[oracle-risk]`

## NITS

1. `crates/spin-sym/src/lib.rs:272` and `crates/spin-sim/src/state.rs:272` - `mtype_name` is meaningful in the symbol table, while runtime `Cell` only keeps the numeric type code. The `let _ = mtype_list` in state is a small smell left over from a previous shape.
   Suggested change: remove the unused local from `add_decl_globals`, or store mtype metadata in `Cell` if runtime value rendering should no longer query `SymbolTable`. `[oracle-safe]`

2. `crates/spin-flow/src/build.rs:367` - `for_temp` has no comment while the other builder fields do. It matters because the simulator has a matching `_f0r_t3mp` string check.
   Suggested change: document it as the counter for synthetic loop temporaries used by lowered `for (x in chan)`. `[oracle-safe]`

3. `crates/spin-sim/src/sim.rs:1753` - `dotted_name` is unused. It may have been useful during struct work, but dead helpers in this file increase scan cost.
   Suggested change: delete it if no upcoming branch needs it. `[oracle-safe]`

4. `crates/spin-sim/src/sim.rs:1130` - The scheduler's `guard > 50_000_000` backstop silently breaks the run without an oracle-style diagnostic. It is probably defensive only, but silent output truncation would be very hard to debug.
   Suggested change: if the backstop is kept, emit an internal diagnostic under `SPIN_TRACE` or make it a debug assertion so production output cannot silently diverge. `[oracle-risk]`
