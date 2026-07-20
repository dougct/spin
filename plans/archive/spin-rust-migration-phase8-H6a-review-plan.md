# Phase 8 H6a review — action plan

Companion to `spin-rust-migration-phase8-H6a-review.md`.

## Bottom line

**The H6a batch (`ac8b935`) and the never-claim de-hack (`45c0216`) are clean and
ACCEPTED as-is.** No accepted finding blocks either commit. There is **nothing to
change in the two commits under review.** Both reproduce C's mechanism and pass
the gate (H1-H4 68 / H1-H5 63 / H1-H6a 36) with build green and all unit/parser
tests passing.

The items below are NOT required for this batch. They are either pre-existing
latent gaps (tracked for a later sub-plan) or optional polish. None changes
generated output for any current corpus model. Listed in priority order.

## 1. (LATER sub-plan, NOT this batch) Scope remote-label `Unique` counting by (proctype, label) — F1, MED

- **Why deferred:** pre-existing (untouched by both diffs); fully masked for H6a
  because every remote-ref model bails the walker. Fix it when remote refs become
  walkable, before relying on `flow.els.len()` as globally exact.
- **Where:** `crates/spin-flow/src/build.rs`
  - `collect_remote_labels` (lines 164-187, 311-312) records only label NAMES in a
    `HashSet<String>`.
  - `build_stmt`'s `Stmt::Label` arm (lines 546-552) inserts the synthetic skip for
    any `goto`-bearing label whose name is in that set.
- **What to change:** key the remote-label set by `(proctype_name, label_name)` (or
  carry the targeted proctype through the `P@L` collection) so the synthetic skip
  is inserted only for the exact proctype C's `fix_dest(c, a)` matches
  (`Src/flow.c:737-738`). Mirror C: match BOTH `c->name == l->s->name` AND
  `a->name == l->c->name`.
- **Also consider** (count-neutral, lower priority): C numbers the inserted skip
  with the highest `Seqno` (`flow.c:759`), Rust numbers it before the goto. This
  only matters once remote-ref models are byte-compared (it shifts `Seqno` values,
  not the total). Revisit alongside the fix above.
- **How to verify:** add a flow unit test with `P@L` plus an unrelated `L:` goto in
  proctype Q; assert `flow.els.len()` equals C's `Unique` (cross-check against
  `spin -a` on the same model). Then re-run the full differential harness; expect
  no regression and the REM_REFS divergers to advance once remote refs are walked.

## 2. (OPTIONAL polish, NOT this batch) Replace `Option<i32>` with a typed walk result — F2, LOW

- **Where:** `crates/spin-pangen/src/pant.rs:48` (`emit_tables -> Option<i32>`) and
  the call site `crates/spin-pangen/src/lib.rs:120-133`.
- **What:** introduce a small `struct WalkStats { uniq: i32 }` (room to grow) or a
  `Result<WalkStats, UnsupportedWalk>` so the bail cannot be confused with a
  "0 transitions" no-op. Keep the guarded-emit semantics identical.
- **How to verify:** `cargo build -p spin-pangen`; gate unchanged (36 at H1-H6a).
- **Note:** purely ergonomic; the current `Option` is documented and used at a
  single call site. Skip unless touching this code for another reason.

## 3. (OPTIONAL cleanup, NOT this batch) Retire the dead `:never:` fallbacks — F4, LOW

- **Where:** `crates/spin-sim/src/state.rs:411`,
  `crates/spin-flow/src/build.rs:72`, and (per gpt-5.5)
  `crates/spin-sym/src/lib.rs:~473`, `crates/spin-pangen/src/globals.rs:~366`.
- **What:** since the parser now always names every claim, replace
  `unwrap_or(":never:")` / `unwrap_or_default()` on `n.name` with an
  `.expect("parser names every claim")` (or make `Never.name` non-optional) to
  encode the invariant the de-hack established.
- **How to verify:** `cargo test` across the workspace (run `./run-tests.sh` per
  the milestone-testing memory note); behavior must be unchanged (these branches
  are already unreachable for parsed input).
- **Caution:** if `Never.name` is made non-optional, audit every `Never`
  construction site (incl. tests) — larger blast radius than it looks. Lowest
  priority.

## 4. (OPTIONAL hardening, NOT this batch) Assert gate-marker uniqueness — F5, LOW

- **Where:** `crates/spin-pangen/tests/panh_section.rs`.
- **What:** optionally assert that `H5_END` and `H6_MARK` each occur at most once in
  the emitted `pan.h`, so a future section reusing those byte strings can't silently
  shift the truncation point.
- **How to verify:** run `panh_prefix_ratchet`; counts unchanged (68/63/36).

---

## Required action for THIS batch

None. Both commits are accepted without modification. Do not change source,
goldens, or floors. The four items above are backlog/polish, not blockers.
