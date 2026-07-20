# Stage-E Channels / Atomics Review

## Summary

The Stage-E work is directionally faithful and several delicate byte-level details were ported correctly, but I found one correctness bug that can corrupt generated verifier behavior: multi-field `ch?x,y` undo restores the saved variables from the wrong backup slots. The next highest-risk area is atomic global marking: `put_sub` approximates C's `mark_seq` by forcing `AllGlobal`, but branch edges inside marked atomics still emit `g=0`, and `scan_seq` misses C's conservative "goto out of atomic" rule. The top simplicity win is to stop hand-rolling three or four different sequence/statement traversals; the duplicated walkers are already the root cause of missed C cases.

## Critical

### [Bug] Multi-field recv undo restores backup slots in the wrong order

- Rust: `crates/spin-pangen/src/putstmnt.rs:645`, `crates/spin-pangen/src/putstmnt.rs:151`
- C oracle: `Src/pangen4.c:127`, `Src/pangen4.c:132`

Evidence: forward recv backups are written in source order (`crates/spin-pangen/src/putstmnt.rs:531`), so for `ch?x,y` the old `x` is in `bup.ovals[0]` and old `y` is in `bup.ovals[1]`. In C undo, after the `unrecv` loop, `jj = multi_oval - ii - 1` starts at the first recv backup slot and increments as variables are restored (`Src/pangen4.c:127`, `Src/pangen4.c:132-147`). Rust instead calls `bup_restore_suffix` for each recv arg in source order (`crates/spin-pangen/src/putstmnt.rs:645-650`), and that helper decrements `multi_oval` before choosing the slot (`crates/spin-pangen/src/putstmnt.rs:151-155`). With two recv vars and `multi_oval == 3`, Rust restores `x` from `ovals[1]` and `y` from `ovals[0]`.

Suggested fix: do not use the LIFO `bup_restore_suffix` helper for recv store-var restore. Add a recv-specific restore path that computes the C `jj = multi_oval - ii - 1` base, emits restore statements in source order using explicit `trpt->bup.ovals[jj]` indices, increments `jj`, and only then adjusts the backup cursor consistently with the C `multi_oval -= ii` behavior (`Src/pangen4.c:150`). Add a golden fragment/unit test for `ch?x,y` and preferably a merged case where recv has more than one backup slot.

## Major

### [Bug] Branch edges inside `mark_seq`-marked atomics still emit `g=0`

- Rust: `crates/spin-pangen/src/pant.rs:253`, `crates/spin-pangen/src/pant.rs:274`, `crates/spin-pangen/src/pant.rs:338`
- C oracle: `Src/pangen2.c:2121`, `Src/pangen2.c:2030`, `Src/pangen2.c:2061`

Evidence: C `mark_seq` sets `I_GLOB` on every element in the atomic body, recursing through nested atomic/non-atomic/d_step wrappers and branch option sequences (`Src/pangen2.c:2125-2134`). C then uses those `I_GLOB` bits when emitting branch heads and option edges: the branch head prints `(e->status&I_GLOB)?1:0` (`Src/pangen2.c:2030-2031`) and each option edge prints `(h->this->frst->status&I_GLOB)?1:0` (`Src/pangen2.c:2061-2065`). Rust's `put_sub` forces `PutCtx::AllGlobal` for the inner walk (`crates/spin-pangen/src/pant.rs:338-345`), which fixes leaf `put_el` global flags, but `put_branch` ignores `ctx` and hard-codes the `g` argument to `0` for both branch head and option edges (`crates/spin-pangen/src/pant.rs:253-259`, `crates/spin-pangen/src/pant.rs:274-276`).

Suggested fix: either model `I_GLOB` explicitly on the Rust flow elements for `mark_seq`, or at minimum have `put_branch` consult the forced-global state when emitting the `g` field. The second option needs to cover both the branch head and each option edge, because C reads `I_GLOB` from different elements for those two settrs.

### [Bug] `scan_seq` misses C's conservative goto-out-of-atomic marking

- Rust: `crates/spin-pangen/src/pant.rs:349`, `crates/spin-pangen/src/pant.rs:362`
- C oracle: `Src/pangen2.c:2207`

Evidence: C `scan_seq` returns true not only for direct global references and recursive child sequences, but also for a `GOTO` that can jump outside the current atomic/d_step sequence: it resolves the target and, if `!seq_has_el(s, g)`, returns true as a worst-case global mark (`Src/pangen2.c:2207-2224`). Rust's `scan_seq` only checks `ctx.has_global(&e.node)` and recursively visits structural child sequences (`crates/spin-pangen/src/pant.rs:357-366`). A `goto` out of an otherwise local atomic can therefore fail to trigger `mark_seq` in Rust, while C marks the atomic global.

Suggested fix: port the `GOTO` clause in `scan_seq`: when the element is `ElNode::Goto { target: Some(t), .. }`, check whether the target element is contained in the current sequence; if not, return true. The C also excludes d_step via `!(f->status & D_ATOM)` (`Src/pangen2.c:2207-2208`), which can be added when d_step lands.

### [Bug] `proc_is_safe` uses future local declarations when classifying initializer expressions

- Rust: `crates/spin-pangen/src/globals.rs:96`, `crates/spin-pangen/src/globals.rs:101`
- C oracle: `Src/spin.y:136`, `Src/spin.y:460`

Evidence: C resets `has_ini` before parsing a proctype (`Src/spin.y:136`) and classifies each scalar initializer immediately as the declaration is reduced: `CONST` or a `NAME` whose symbol already has `context` sets `has_ini = 2`; anything else sets `has_ini = 1` (`Src/spin.y:460-467`). Rust first walks the entire body and inserts every declaration name into `locals` (`crates/spin-pangen/src/globals.rs:96-98`), then walks again to classify initializers (`crates/spin-pangen/src/globals.rs:101-104`). That means an initializer can be treated as a safe local `NAME` because of a declaration that appears later in source order, which the C parser would not have known at the point it assigned `has_ini`.

Suggested fix: make `proc_unsafe_flag` a single source-order walk. Seed it with parameters, then for each `VarDecl` add the declared name at the same point C's `vardcl` would have set context and classify that variable's initializer immediately. Do not preload names from later declarations. Add a regression for a scalar initializer that references a name declared later in the same proctype body.

## Minor

### [Simplification/Elegance] The duplicated sequence walkers are now a correctness liability

- Rust: `crates/spin-pangen/src/globals.rs:129`, `crates/spin-pangen/src/facts.rs:142`, `crates/spin-pangen/src/pant.rs:353`, `crates/spin-pangen/src/pant.rs:394`, `crates/spin-pangen/src/pant.rs:744`
- C oracle: `Src/pangen2.c:2121`, `Src/pangen2.c:2198`, `Src/pangen2.c:1046`

Evidence: this diff adds or extends separate recursive walkers for declaration discovery, channel-fact discovery, atomic global scanning, TPE counting, and child-sequence enumeration. They disagree in small but important ways: `scan_seq` needs goto-target awareness, `put_branch` needs mark propagation, `scan_seq_chans_stmt` does not handle `Unless` or `For`, and `walk_decls_stmt` does. C has separate functions too, but they operate over the same `Element` graph and status bits; the Rust versions re-encode traversal shape against AST and flow nodes independently.

Suggested fix: introduce one small traversal utility for "children of a statement/sequence in source order" and one flow-graph utility for "elements in a sequence plus child sequences". Then implement `walk_decls`, `scan_seq_chans`, `scan_seq`, and `cnt_seq` as small callbacks over those shared iterators, with explicit per-walker special cases like C's goto-out rule. This would reduce code and make future C clauses harder to forget.

### [Simplification/Elegance] Channel facts should be a typed context, not a builder side channel

- Rust: `crates/spin-pangen/src/putstmnt.rs:49`, `crates/spin-pangen/src/putstmnt.rs:185`, `crates/spin-pangen/src/pant.rs:70`

Evidence: `PutCtx::new` creates a context with `mpars/u_async/u_sync` all zero, and callers must remember to call `.with_chans(...)` for send/recv rendering. That is a fragile partial initialization pattern in a byte-exact generator; fragment tests can accidentally exercise impossible values, while production code relies on a non-obvious builder call.

Suggested fix: introduce a `ChannelFacts { mpars, u_async, u_sync }` value, store it in `ModelFacts`, and require it in `PutCtx::new` or in a dedicated `PutCtx::for_proc(...)` constructor used by the walker. Leaf tests can still pass explicit test facts, but the production path becomes impossible to under-initialize.

## Nit

### [Simplification/Elegance] `pant.rs` module comments are stale after recv and atomics landed

- Rust: `crates/spin-pangen/src/pant.rs:20`

Evidence: the module header still says enough for 17 models and says channel recv and atomic/d_step still bail (`crates/spin-pangen/src/pant.rs:20-22`), but the current code admits async recv and `SeqKind::Atomic | SeqKind::Block` (`crates/spin-pangen/src/pant.rs:97`, `crates/spin-pangen/src/pant.rs:117`). This is not a runtime bug, but stale scope comments are dangerous in this port because reviewers rely on them to distinguish implemented byte-exact surface from intentional bailouts.

Suggested fix: update the scope paragraph to match the current ratchet values and explicitly say d_step, channel-status expressions, const/eval recv match, random/poll recv, and rendezvous remain gated.

## Confirmed Correct

- `put_el`'s TPE inheritance matches C: Rust uses inherited `(Tt0,Tt1)` when `tt0 != 2`, otherwise `ctx.valtpe(node),0` (`crates/spin-pangen/src/pant.rs:475-481`), matching `Src/pangen2.c:1943-1948`.
- `put_sub`'s two head-edge TPE fields match C for ATOMIC vs NON_ATOMIC: first edge inherits `(Tt0,Tt1)`, second edge uses `TPE` for ATOMIC and inherited values for NON_ATOMIC (`crates/spin-pangen/src/pant.rs:325-334`; C `Src/pangen2.c:1263-1280`).
- Send guard and `qsend` padding match the async/no-xu C path: Rust selects `q_len` only when `u_sync > 0 && u_async == 0`, otherwise `q_full`, then emits sorted flag, args, zero padding to `Mpars`, and trailing arg count (`crates/spin-pangen/src/putstmnt.rs:475-514`; C `Src/pangen2.c:2608-2654`).
- Store-form recv forward rendering matches the C async path for single-field receives: `q_len == 0` guard, `XX=1`, backup before assignment, `fully=1` on the last field, skip `VAR_RANGES` for channel-typed targets, and `simtmp[32]` HAS_CODE echo (`crates/spin-pangen/src/putstmnt.rs:522-581`; C `Src/pangen2.c:2787-3010`).
- `valtpe` for send/recv matches C's fall-through arithmetic: send is `2 + getNid`, recv is `2 + DELTA + getNid` (`crates/spin-pangen/src/putstmnt.rs:587-593`; C `Src/pangen2.c:1113-1132`).
- `getweight` now matches C for recv/send/timeout guard/default: recv `4`, send `2`, guard containing timeout `1`, default `3` (`crates/spin-pangen/src/pant.rs:1075`; C `Src/pangen2.c:3501-3513`).

## Test Gaps

- Add a byte-level pan.b test for `ch?x,y`; the current recv test is single-field only (`crates/spin-pangen/src/putstmnt.rs:947-975`) and cannot catch the backup-slot corruption.
- Add an atomic with an inner `if`/`do` and a global reference so branch-head and option `g` fields are asserted against C's `mark_seq` behavior.
- Add an atomic with a `goto` that exits the atomic body; this should force `scan_seq` true per `Src/pangen2.c:2207-2224`.
- Add `proc_is_safe` tests for source-order edge cases: initializer references a later local declaration, and multiple initializers in one declaration/list if the AST can represent that shape.
- Expand channel send/recv coverage beyond the current one-arg async fragments: multi-field send padding, sorted `!!`, rendezvous-only `q_len` guard, and `Mpars > nargs` zero padding.
