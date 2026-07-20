# Batch D deep review: d_step / merge-fold

I found no proven ACTIVE byte-divergence in the current 78-model corpus from Batch D itself. The corpus ratchet still passes at `pan.t/m/b = 30/27/28`; the gaps below are LATENT unless explicitly noted. They matter because the Rust walker now admits `SeqKind::DStep` and channel leaves broadly enough that the next d_step model in the corpus can hit them without another support gate.

## Findings

### 1. IF/DO-headed d_step guard collection is a stub that disables the whole d_step

- Severity: High
- Classification: LATENT
- Rust: `crates/spin-pangen/src/dstep.rs:104`, `crates/spin-pangen/src/dstep.rs:110`, `crates/spin-pangen/src/dstep.rs:323`
- C oracle: `Src/dstep.c:146`, `Src/dstep.c:150`, `Src/dstep.c:220`, `Src/dstep.c:227`
- Before: for a d_step whose first executable element is `if`, Rust emits `if (!(1)) continue;` because `collect_guards()` always returns false and writes no guard expression.
- After: match `CollectGuards`: walk each option's `huntstart`, OR the executable guards, recurse through nested `NON_ATOMIC`/`IF`, handle the `.` then `DO` special case, and render `else`, send, recv, and expr guards using `TestOnly` semantics.
- Activation: a model like `init { d_step { if :: x > 0 -> x-- :: else -> x++ fi } }`, or a d_step whose first element is the `.` before a `do`, will diverge immediately in pan.m. The current `life.pml` d_step starts with a plain expr guard (`moveall > 0`), so it does not exercise this.

### 2. Several legal d_step head forms are omitted, so Rust skips C's guard preamble

- Severity: High
- Classification: LATENT
- Rust: `crates/spin-pangen/src/dstep.rs:97`, `crates/spin-pangen/src/dstep.rs:115`
- C oracle: `Src/dstep.c:212`, `Src/dstep.c:216`, `Src/dstep.c:236`, `Src/dstep.c:246`, `Src/dstep.c:262`, `Src/dstep.c:272`
- Before: only expr and `if` heads have Rust preamble code; send, recv, else, assignment, leading `NON_ATOMIC`, leading `UNLESS`, and leading `.`/`DO` fall through `_ => {}`.
- After: port the full `putcode` head switch: `UNLESS` warns and recurses into its normal sequence, `NON_ATOMIC` emits just guards first, recv/send use `TestOnly`, else emits the `boq`/`o_pm` check, and assignment emits `IfNotBlocked`.
- Activation: any future d_step starting with `q!v`, `q?v`, `else`, `{ ... }`, `unless`, or assignment will have different executable C before `reached[]`. For example, C emits `IfNotBlocked` for assignment-headed d_steps; Rust currently emits no blocker preamble.

### 3. Nested block bodies inside a d_step are silently dropped

- Severity: High
- Classification: LATENT
- Rust: `crates/spin-pangen/src/dstep.rs:198`, `crates/spin-pangen/src/dstep.rs:282`
- C oracle: `Src/dstep.c:338`, `Src/dstep.c:341`, `Src/dstep.c:343`
- Before: `ElNode::Seq { .. }` in `put_code` is a no-op. This covers Rust `SeqKind::Block`, `SeqKind::Atomic`, and `SeqKind::DStep`.
- After: for `NON_ATOMIC`/plain block, recurse into the inner sequence with `(frst, extent, e->nxt, isguard = 0)` as C does. For nested atomic/d_step, reject like C's `filterbad`, not silently ignore.
- Activation: `init { d_step { { x = 1; }; x = 2 } }` would omit the inner assignment from the inline d_step case. Nested `atomic` or nested `d_step` should be an oracle fatal, not an empty codegen arm.

### 4. C's d_step legality checks are not enforced on the recursive body

- Severity: Medium
- Classification: LATENT
- Rust: `crates/spin-pangen/src/dstep.rs:271`, `crates/spin-pangen/src/dstep.rs:282`
- C oracle: `Src/dstep.c:110`, `Src/dstep.c:120`, `Src/dstep.c:129`, `Src/dstep.c:132`, `Src/dstep.c:135`, `Src/dstep.c:138`, `Src/dstep.c:339`
- Before: Rust renders supported `assert`, `printf`, expr, assignment, send, recv, and no-ops `Stop`/`Seq` without a `filterbad` equivalent.
- After: before rendering each non-branch element, enforce C's `filterbad`: reject process termination, nested d_step, nested atomic, `run` inside assert/print/expr, and remote refs inside assert/print/expr.
- Activation: a future model containing `d_step { assert(run P()) }`, `d_step { atomic { x=1 } }`, or a d_step end-state will currently produce Rust output instead of C's fatal diagnostic.

### 5. GenCode channel send/recv still use normal-transition blocking and backup behavior

- Severity: High
- Classification: LATENT
- Rust: `crates/spin-pangen/src/putstmnt.rs:215`, `crates/spin-pangen/src/putstmnt.rs:572`, `crates/spin-pangen/src/putstmnt.rs:613`, `crates/spin-pangen/src/putstmnt.rs:619`
- C oracle: `Src/pangen2.c:2353`, `Src/pangen2.c:2608`, `Src/pangen2.c:2616`, `Src/pangen2.c:2787`, `Src/pangen2.c:2788`, `Src/pangen2.c:2864`
- Before: inside a d_step, `send()` emits `if (q_full(...)) continue;` and `recv()` emits `if (q_len(...) == 0) continue;`, bypassing `Bailout`. `recv()` also always backs up receive targets through `bup_target`, even though C wraps receive backups in `if (!GenCode)`.
- After: route send/recv block checks through `bailout()` so non-guard d_step channel operations emit `Uerror("block in d_step seq")`, and skip receive target backups under `GenCode` because `sv_save()`/`sv_restor()` owns the rollback.
- Activation: a future supported model with `d_step { q!1 }` or `d_step { q?x }` will diverge in pan.m. The walker already admits simple send/recv leaves via `stmt_supported`, so this is not protected by the support gate.

### 6. `OkBreak` and `Mopup` are not faithful for d_step break destinations and escaping gotos

- Severity: Medium
- Classification: LATENT
- Rust: `crates/spin-pangen/src/pant.rs:371`, `crates/spin-pangen/src/pant.rs:409`, `crates/spin-pangen/src/dstep.rs:229`, `crates/spin-pangen/src/dstep.rs:312`
- C oracle: `Src/pangen2.c:1215`, `Src/pangen2.c:1216`, `Src/dstep.c:51`, `Src/dstep.c:61`, `Src/dstep.c:63`, `Src/dstep.c:66`
- Before: `put_dstep` never sets an `OkBreak` equivalent, and `mopup()` only trims `tojump` and clears `jumpto`. If a d_step's last element is a `break`, or a goto targets outside the d_step, Rust neither emits the deferred `S_NNN_0: /* break-dest */` label nor reports C's non-fatal "goto ... breaks from d_step seq".
- After: compute `OkBreak` from the final break's resolved successor before `putcode`, and implement the `Mopup` loop over `Jumpto`/`Tojump`: emit the break-dest label for `OkBreak`, warn for other escapes, then retain only special global exit labels.
- Activation: a d_step ending in `break` inside a surrounding `do`, or a d_step with a goto escape, will produce missing labels or missing diagnostics.

### 7. Per-d_step label bookkeeping loses C's function-wide label scope

- Severity: Medium
- Classification: LATENT
- Rust: `crates/spin-pangen/src/dstep.rs:41`, `crates/spin-pangen/src/dstep.rs:48`, `crates/spin-pangen/src/dstep.rs:73`, `crates/spin-pangen/src/dstep.rs:141`, `crates/spin-pangen/src/pant.rs:409`
- C oracle: `Src/dstep.c:18`, `Src/dstep.c:19`, `Src/dstep.c:79`, `Src/dstep.c:88`, `Src/dstep.c:92`, `Src/dstep.c:299`
- Before: every `put_dstep` creates a fresh `Dstep` with empty `tojump`, `jumpto`, and `done2`. C's `Tojump`/`Special` and element `DONE2` bits persist across d_step emissions, and `Mopup` intentionally keeps special exit labels with `Special=2`.
- After: keep label bookkeeping at the verifier-function/proctype generation scope, or otherwise model the C invariant that an already-emitted `S_NNN_0` label is not emitted again by a later d_step case.
- Activation: multiple d_steps that target the same successor label can make Rust emit duplicate C labels in pan.m. A single d_step, like `life.pml`, does not expose this.

### 8. Blocking-selection numbering resets for each d_step

- Severity: Low
- Classification: LATENT
- Rust: `crates/spin-pangen/src/dstep.rs:37`, `crates/spin-pangen/src/dstep.rs:49`, `crates/spin-pangen/src/dstep.rs:219`, `crates/spin-pangen/src/dstep.rs:224`
- C oracle: `Src/dstep.c:319`, `Src/dstep.c:409`, `Src/dstep.c:411`, `Src/dstep.c:412`
- Before: Rust stores `bno` in `Dstep` and initializes it to zero in every `Dstep::new`.
- After: make the counter static at the same scope as C's `static int bno`, so `nr.0`, `nr.1`, ... continue across all d_step blocks in the generated function.
- Activation: any model with two branch-containing d_steps will byte-diverge in the `Uerror("blocking sel in d_step (nr.N, near line L)")` text.

### 9. The d_step settr tail omits `tr_map`, `put_escp`, and the m_loss send-head suffix

- Severity: Low
- Classification: LATENT
- Rust: `crates/spin-pangen/src/pant.rs:411`, `crates/spin-pangen/src/pant.rs:415`, `crates/spin-pangen/src/pant.rs:424`
- C oracle: `Src/pangen2.c:21`, `Src/pangen2.c:1227`, `Src/pangen2.c:1228`, `Src/pangen2.c:1241`, `Src/pangen2.c:1251`
- Before: Rust always emits `_m = {weight}; goto P999;` and the `settr(...)` line only. It does not append `+delta_m; delta_m = 0` for an `m_loss` send-headed d_step, does not emit `tr_2_src` in non-merger mode, and does not call `put_escp(e)`.
- After: mirror C's tail: append the m_loss suffix when enabled and the first statement is a send, call `tr_map(casenr, e)` when `!merger`, and emit d_step wrapper escapes through `put_escp`.
- Activation: `spin -m`/message-loss generation with a send-headed d_step, non-merger output, or an unless escape attached to the d_step wrapper. Current Batch D corpus generation uses the merged path and `life.pml` is expr-headed.

## Simplicity / elegance findings

### 10. The C-shaped `putcode`/`put_code` names and magic label comments are easy to misuse

- Tag: Simplicity
- Classification: LATENT maintainability risk
- Rust: `crates/spin-pangen/src/dstep.rs:80`, `crates/spin-pangen/src/dstep.rs:152`, `crates/spin-pangen/src/dstep.rs:142`, `crates/spin-pangen/src/dstep.rs:194`, `crates/spin-pangen/src/dstep.rs:213`
- C oracle: `Src/dstep.c:204`, `Src/dstep.c:314`, `Src/dstep.c:301`, `Src/dstep.c:334`, `Src/dstep.c:406`
- Before: Rust mirrors C's visually similar `putcode`/`putCode` split as `putcode`/`put_code`, and carries `/* 1 */`, `/* 2 */`, `/* 3 */` without local semantic names.
- After: keep byte output identical, but rename the Rust private methods around intent, e.g. `emit_dstep_case_body` and `emit_dstep_sequence`, and centralize/comment the marker strings as `EXIT_LABEL`, `ELEMENT_LABEL`, `OPTION_CONT_LABEL`.
- Activation: not a current byte issue; this matters because most remaining latent bugs are in the boundary between the entry preamble, recursive body, and exit-label logic.

### 11. The merge-chain walkers are now correct but still duplicate traversal control

- Tag: Elegance
- Classification: LATENT maintainability risk
- Rust: `crates/spin-pangen/src/pant.rs:655`, `crates/spin-pangen/src/pant.rs:795`, `crates/spin-pangen/src/pant.rs:879`, `crates/spin-pangen/src/pant.rs:863`
- C oracle: `Src/pangen2.c:1492`, `Src/pangen2.c:1622`, `Src/pangen2.c:1796`
- Before: `put_el`'s merge loop, `lastfirst`, and `nrhops` now share `next_el(g, eid, stopat)`, but each still reimplements the stop-at/bad-hop loop rules.
- After: introduce one iterator, for example `merge_chain(g, merge, start, stopat) -> Iterator<Item = ElId>`, with a reverse collection path for `lastfirst`. That would put the `huntele`/`stopat` rule in exactly one place and make future Batch G dedup natural.
- Activation: not a current byte issue; it reduces the chance of the next merge-fold adjustment fixing one walker but not the other two.

## Checked claims that I do not classify as findings

- `extent` freeze: I found `extent` reads only in the d_step emitter and unless attachment path on the Rust side (`crates/spin-pangen/src/dstep.rs:93`, `crates/spin-pangen/src/dstep.rs:207`, `crates/spin-flow/src/build.rs:725`), matching the claim that the branch-option freeze is codegen-only for current sim/merge behavior. The C boundary is `h->this->extent` in `Src/dstep.c:403`.
- `next_el` merge-fold: the new Rust helper at `crates/spin-pangen/src/pant.rs:863` matches C's goto-target-then-`huntele(..., stopat)` logic in `Src/pangen2.c:1492`, `Src/pangen2.c:1622`, and `Src/pangen2.c:1796`.
- `Bailout` line suffix: C's general non-guard `Bailout` text is exactly `Uerror("block in d_step seq")` at `Src/pangen2.c:2360`, matching Rust at `crates/spin-pangen/src/putstmnt.rs:221`. The line-suffixed string at `Src/dstep.c:291` is `NextLab[0]`; it becomes relevant only if Rust wires a Level-0 guard bailout path.
