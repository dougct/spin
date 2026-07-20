# Remediation plan — Phase 8 G.2 / G.3 / hidden-variable auto-hide review

Reviewer: Opus-4.8 orchestration + codex/gpt-5.5 deep review
(`plans/spin-rust-migration-phase8-G23H-review.md`). Every finding below was
independently re-verified against the C oracle (`./Src/spin -a`) by the
orchestrator; both bug findings reproduce.

Priority order applied to every item: (1) catch bugs/byte-divergences,
(2) NO HACKS, (3) simplicity & elegance.

---

## Verified baseline (do not regress)

- `cargo test -p spin-pangen --test corpus_gen` → PASS. Corpus floors
  `pan.t/m/b = 32/30/32`, `pan.p = 78`, `pan.c/h = 0`. Never lower a floor.
- Full gate: `./run-tests.sh` must stay ALL CHECKS PASSED (fmt + clippy
  `-D warnings` + workspace tests + fuzz).
- No source file was modified during this review (clean tree; only the two
  `plans/…review*.md` files are new).

## Cross-verified oracle facts (load-bearing)

- `printm(arr[g])` on the oracle renders the index as `now.g` and hides only
  `arr` (`/* hidden variable: */ uchar arr[…]`). Proven with `./Src/spin -a`:
  `g` is read via its index → NOT auto-hidden. The Rust read analysis reports
  `is_hidden("g") == true` for the same model (wrong).
- Two d_steps as `if` options sharing a successor element emit the shared exit
  label `S_005_0: /* 1 */` **once** in the oracle; the Rust port emits it
  **twice** (a duplicate C label). Proven with `./Src/spin -a` vs
  `spin_pangen::generate` on codex's `two-dstep-same-next.pml`.

---

## ACCEPTED — apply now (faithful, byte-neutral or regression-fixing)

### A1. G.2 `mopup` must rewrite surviving `Special` to 2 (HIGH, LATENT)

- C oracle: `Src/dstep.c:79-88` — `Mopup` keeps only `Special[j]` entries,
  assigns `Special[i] = 2`, compacts (`Tj = i`), `Jt = 0`.
- C oracle: `Src/dstep.c:92-98` — `FirstTime(n)` returns `Special[i] <= 1`;
  with the survivor at `Special == 2` it returns false (label not re-emitted).
- Rust today: `crates/spin-pangen/src/dstep.rs:338-344` does
  `self.tojump.retain(|&(_, s)| s != 0); self.jumpto.clear()` — keeps the
  survivor at `s == 1`, so `first_time` (dstep.rs:99-104) returns `1 <= 1` =
  true and the exit label (emitted at dstep.rs:167-172) is re-emitted in a
  later d_step that shares the successor.
- Fix (mirror C exactly):
  ```rust
  // Mopup: keep only the global exit-labels, rewriting Special to 2 so a later
  // d_step's FirstTime() sees them as already-emitted (dstep.c:79-89).
  self.tojump.retain_mut(|e| {
      let keep = e.1 != 0;
      e.1 = 2;
      keep
  });
  self.jumpto.clear();
  ```
  (Or codex's `filter_map(|&(n, s)| (s != 0).then_some((n, 2)))` form — either
  is faithful; `retain_mut` avoids a reallocation. Keep `first_time` unchanged.)
- Byte-exactness risk: NONE for the current corpus (single d_step → `mopup`
  trims nothing observable; the 2-d_step unit test `dstep_bno_continues…` is
  byte-identical with or without the fix). The fix removes a duplicate-label
  divergence on a simple, valid PROMELA shape that is merely not in the corpus.
- Recommended: add a regression unit test on the shared-successor model
  (two `if`-option d_steps, common successor) asserting the exit label appears
  exactly once — this is the case the existing `dstep_bno_continues…` test does
  NOT cover.
- Verify: `cargo test -p spin-pangen` (the new + existing dstep tests),
  `./run-tests.sh`; corpus stays 32/30/32.

### A2. hidden-var: `Stmt::Printm` must read its varref *index* (MEDIUM, LATENT)

- C oracle: `Src/spin.y:683-684` — `PRINTM '(' varref ')'` does NOT set
  `realread = 0` (contrast `PRINT` at `Src/spin.y:681-682`).
- C oracle: `Src/spin.y:548` — a varref index `'[' expr ']'` is an `expr`, so
  it reduces through `expr : varref` (`Src/spin.y:852`) → `trapwonly` marks the
  index var read; `Src/main.c:1306-1314` sets bit 128 for a scalar real read.
  The printm *base* is the bare `varref` non-terminal → NOT trapwonly'd.
- Rust today: `crates/spin-pangen/src/globals.rs:503` has
  `Stmt::Print { .. } | Stmt::Printm(_) => {}` — reads nothing, so a global used
  only as a printm index is wrongly auto-hidden.
- Fix (read only the index, never the base — matching the `varref` vs
  `expr:varref` distinction already used for ASGN/INCR/DECR/SEND/RECV targets):
  ```rust
  // PRINT (realread=0, spin.y:681) reads nothing. PRINTM (spin.y:683, no
  // realread=0) reads its varref's INDEX exprs (expr:varref, spin.y:548/852)
  // but NOT its base (a bare varref non-terminal — not trapwonly'd).
  Stmt::Print { .. } => {}
  Stmt::Printm(e) => {
      if let Expr::Var(v) = e.as_ref() {
          reads_varref_indices(syms, ctx, v, reads);
      }
  }
  ```
  Reuses the existing `reads_varref_indices` helper (globals.rs:400-412), so it
  is consistent with the assignment-target treatment — elegant, no new code path.
- Byte-exactness risk: NONE today. `node_supported` rejects `Printm`
  (`crates/spin-pangen/src/pant.rs:1437-1441`); any printm-containing model
  makes `emit_tables` return early with EMPTY pan.t/m/b
  (`crates/spin-pangen/src/pant.rs:48-50`), so the auto-hide decision for such a
  model never reaches emitted bytes. The miss becomes live only when printm
  rendering lands. Apply now (preemptive, byte-neutral) or bundle with printm
  support — either is acceptable; applying now keeps the read analysis honest.
- Verify: extend the `pathfinder_auto_hides…` test with a `printm(arr[g])` case
  asserting `!is_hidden("g")`; `./run-tests.sh`.

---

## DEFERRED — not a hack / currently-correct (no change needed)

### D1. Omitted `!separate && !has_code && deadvar` precondition

- C oracle: `Src/sym.c:676-680` gates auto-hide on
  `!separate && !context && !has_code && deadvar`.
- Rust omits `separate`/`has_code`/`deadvar`. Verified faithful for the current
  crate surface: the parser REJECTS `c_code`/`c_state`
  (`crates/spin-parser/src/tests.rs:716`, parse error → `has_code` impossible),
  `separate` is always 0 (`crates/spin-pangen/src/panc.rs:13`), and `deadvar`
  default is 1 (`Src/main.c:55`, flipped only by `-o3`, not a generator input).
- Status: faithful simplification, NOT a hack — every input the generator can
  process meets all three preconditions. Action: NONE required now; when
  embedded-C / `-o3` / `-S` support lands, restore the explicit gate (the
  `hidden_globals` doc comment already notes this assumption).

### D2. Probe/Len/recv-poll varref *base* over-marked (correct outcome)

- C oracle: `Src/spin.y:840` (LEN), `908-911` (Probe), `843-851` (recv poll)
  pass the channel `varref` directly (not `expr:varref`), so the channel BASE is
  not trapwonly'd; the index `expr` still is.
- Rust marks the full varref base + index for `Len`/`Probe`/recv `chan`
  (globals.rs:436-442, 437-442, 495-500).
- Status: over-marks the channel base, but channels are non-scalar
  (`is_scalar`, globals.rs:341-342) and never hide candidates, so the extra mark
  is inert — never changes a hide decision. Action: NONE. (Could be tightened
  for purity, but it is documented and harmless; tightening risks no byte
  change and adds code — leave as-is per simplicity.)

### D3. `Vis::Hidden || meta.is_hidden(name)` union

- C oracle: explicit `hidden` keyword sets `hidden |= 1` (`Src/sym.c:283`);
  auto-hide sets `hidden |= 1` (`Src/sym.c:680`); the render checks `hidden & 1`
  (`Src/pangen1.c:845/855`).
- Rust: `s.vis == Vis::Hidden || self.meta.is_hidden(&s.name)`
  (`crates/spin-pangen/src/putstmnt.rs:425`). Faithful union of the two bit-1
  sources. `is_hidden` is consulted only on the global branch
  (`s.context.is_none()`; the local branch returns earlier at putstmnt.rs:416),
  so a local shadowing a hidden global is never affected. No other code keys on
  `Vis::Hidden`/`Vis::Show` (grep `Vis::` → only putstmnt.rs:425 and the
  `Vis::None` default in spin-sym). Status: clean, no change.

---

## Out of scope

- printm transition *rendering* (gated out today — A2 only fixes the read
  analysis, not the missing renderer).
- `separate`/`-S`, `-o3`/`deadvar` flag plumbing, embedded-C (`c_code`) support
  (Phase 0.6 D8 deferrals).
- The `collect_guards` stub (dstep.rs:349-351) — IF/DO-headed d_step is not in
  the corpus; unchanged by this batch.

---

## Verdicts (codex, cross-verified)

- **G.2 (persist bno/exit-labels):** lifetime model is correct, but the `mopup`
  `Special`-rewrite omission is a real bug → see A1 (HIGH, LATENT, byte-neutral
  fix).
- **G.3 (named markers):** FAITHFUL — `MARK_EXIT/BODY/OPTION` are byte-identical
  to the C literals incl. the single space after the colon. No change.
- **hidden-variable auto-hide:** core model FAITHFUL (scalar filter, mtype
  exclusion, per-context resolution, Vis union, ASGN/INCR/DECR/SEND/RECV target
  vs index split, for/select/provided reads all match C). One missed read
  position: the printm index → A2 (MEDIUM, LATENT, byte-neutral fix).
