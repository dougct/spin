# Phase 5 Remediation Plan — `spin-sym` (symbol table & type system)

**Scope:** `crates/spin-sym/{lib.rs, structs.rs, types.rs}`, ports of `Src/sym.c`,
`Src/vars.c`, `Src/structs.c`, `Src/spin.h`.
**Gates (must stay green):** `cargo test -p spin-sym` (incl. `--test corpus_sym`),
`cargo test -p spin-pp --test corpus_pp`, `cargo test -p spin-sim --test corpus_sim`
(78/78). All three are **green at baseline** (verified).

**Method:** every review finding was independently re-derived against the actual
Rust and the C oracle, and against the real corpus. Where the review's *mechanism*
is wrong but a *real* defect lurks, I say so explicitly. The C oracle binary
(`/home/dougct/Spin/Src/spin`) was run on synthetic models to capture exact
expected bytes; those captures are embedded below so fixes are TDD-able.

**Corpus reality check (drives all severities):**
- **Zero** `unsigned` declarations anywhere in `Examples/` → bug #1 is *latent*.
- Only **3** typedef models in the manifest (`for_example.pml`,
  `for_select_example.pml`, `LTL/ltl_gen.pml`); **none** use arrays of struct
  fields, non-literal struct-field array bounds, or *global* structs. The single
  exercised struct (`for_example.pml`'s `m foo`) is a **local** sent over a chan.
- `test_mtype.pml` (in manifest) uses named lists `mtype:fruit`/`mtype:sizes` +
  bare `mtype`, but with **no overlapping names** → bugs #4/#6 are *latent*.
- No mtype list has duplicate names or >255 elements → bug #4 is *latent*.

Net: every "BUG" in the review is real-or-partially-real but **currently
unexercised**. None of the fixes can change gate output unless I make a mistake;
the risk is regression, not behavior change. That makes them all **safe to fix +
unit-test** and lets us add oracle-anchored tests for the unexercised paths.

---

## BUGS

### B1 — bare `unsigned` keeps width 0 → `cast_val` panics (review BUG #1)
**Verdict: REAL bug (latent). Classify: bug. Severity: HIGH (panics in debug).**

**Verification.**
- `crates/spin-sym/src/lib.rs:274` — `sym.nbits = v.width.unwrap_or(0) as i32;`
  (bare `unsigned x;` → `nbits = 0`).
- `crates/spin-sym/src/structs.rs:58` — same for fields: `nbits: v.width.unwrap_or(0)`.
- `crates/spin-sim/src/state.rs:256` — globals: `let nbits = v.width.unwrap_or(0)`.
  (Locals: `crates/spin-sim/src/sim.rs:350` builds a `Cell` from `info.nbits`,
  which flows from the symbol table — so it inherits the 0.)
- `crates/spin-sym/src/types.rs:51-55` — `cast_val(UNSIGNED, v, 0)` computes
  `u32::MAX >> (32 - 0)` = `>> 32`. **Verified**: `u32::MAX >> 32` *panics* in
  debug (`attempt to shift right with overflow`); in release it wraps to `>> 0`
  (returns `u32::MAX`), neither matches C.
- C `Src/sym.c:269-275` (`setptype`): for `t == UNSIGNED`, if `nbits < 0 || >= 32`
  → `fatal("invalid width-field")`; **if `nbits == 0` → set `nbits = 16` and
  emit `non_fatal("unsigned without width-field")`.** C then masks with
  `~0u >> (32 - 16)` (`Src/vars.c:183-188`). C `cast_val(UNSIGNED, v, 0)` itself
  is `fatal("cannot happen, cast_val")` — i.e. C *never* reaches cast_val with
  w==0 because `setptype` already rewrote it to 16.

**Oracle capture** (`/home/dougct/Spin/Src/spin -n1 -u200`, model
`unsigned x:3; unsigned y; init{ x=10; y=70000; printf(...); assert(false) }`):
```
spin: u_test.pml:3, Error: unsigned without width-field statement separator near 'init'
spin: u_test.pml:4, Error: value (10->2 (5)) truncated in assignment
spin: u_test.pml:5, Error: value (70000->4464 (5)) truncated in assignment
      x=2 y=4464
...
		x = 2
		y = 4464
```
Confirms: bare `unsigned` → 16-bit (`70000 & 0xFFFF = 4464`); `(5)` is the
UNSIGNED type code; the parse-time "unsigned without width-field" warning prints
to stdout and is part of byte-for-byte output.

**Fix approach (in-scope = masking correctness).**
1. Normalize width in the one place that owns the fact. Add a crate-private
   `fn norm_nbits(type_code: i32, width: Option<i64>) -> i32` in `lib.rs`:
   `UNSIGNED` + `None`/`Some(0)` → `16`; otherwise `width.unwrap_or(0) as i32`.
   Call it at `lib.rs:274` (symbols) and `structs.rs:58` (fields). This is the
   right layer because the *static fact* (width) is owned by spin-sym and flows
   into both the sim's symbol-derived `Cell` and the channel/struct lowering.
2. Harden `cast_val` (`types.rs:51`): keep the `UNSIGNED` arm correct for
   `1..=32`, but add `debug_assert!((1..=32).contains(&w), "cast_val unsigned w={w}")`
   and a defensive `if w == 0 { return (0, v != 0); }`-style fallback is **not**
   C-faithful (C fatals); prefer the debug_assert plus relying on B1's
   normalization so w is never 0. Document the C `fatal("cannot happen")`
   contract in the comment. Do **not** change the `1..=31`→`32` shift math: C uses
   `~0u >> (8*sizeof(unsigned)-w)` = `u32::MAX >> (32-w)`, which the Rust already
   mirrors and is valid for `w==32` (`>>0`).
   - Note the existing comment at `types.rs:52-53` ("setptype guarantees
     0<w<32") is now the *enforced* invariant; update wording to "1..=32".

**Out-of-scope gap (document, do not fix here):** the parse-time
`"unsigned without width-field"` warning is a `non_fatal` printed during
declaration (`sym.c:274`). The Rust sim emits the *truncation* warnings
(`sim.rs:258-260`) but not this declaration-time one, and spin-sym has no
diagnostic sink / line numbers. Full byte-fidelity for a bare-unsigned model
would also need this line. Record as a known limitation in the plan; not
required because no corpus model uses it and we may not modify the corpus.

**Test strategy (TDD red→green).**
- Unit (red first): in `types::tests`, add
  `unsigned_width_zero_does_not_panic` — but the *real* contract is that
  spin-sym never produces a 0-width unsigned symbol. So:
- Unit (lib.rs tests): `bare_unsigned_gets_width_16`:
  ```
  let t = table_for("unsigned y;\ninit { skip }\n");
  assert_eq!(t.lookup(None, "y").unwrap().nbits, 16);
  ```
  And a field variant in `structs`-aware test:
  `typedef T { unsigned u; }` → field `u` has `nbits == 16`.
- Unit (types.rs): extend `unsigned_keeps_low_w_bits` with
  `assert_eq!(cast_val(UNSIGNED, 70000, 16), (4464, true));` (matches oracle).
- Regression guard for the panic: `cast_val(UNSIGNED, 5, 16)` etc. (already
  covered once width is normalized).

**Risk & validation:** `[gate-safe]` — no corpus model has `unsigned`, so output
cannot change. Re-run all three gates + `cargo test -p spin-sym` + (since the
sim cell width derives from spin-sym) confirm `corpus_sim` still 78/78.

---

### B2 — struct field array sizes ignore `fold_const` (review BUG #2)
**Verdict: REAL bug (latent). Classify: bug (correctness, simplification).
Severity: MEDIUM.**

**Verification.**
- `crates/spin-sym/src/lib.rs:278-283` (symbols): uses
  `spin_ast::fold_const(arr)` → `byte a[N*N]` sizes correctly.
- `crates/spin-sym/src/structs.rs:43-47` (fields): only matches
  `Expr::Const(n)`; any non-literal (`N*N`, `2*K`) leaves `nel = 1`.
- `crates/spin-ast/src/expr.rs:137-159` (`fold_const`): folds `Bin` of constants
  (cpp has already substituted `#define`s), so `N*N` arrives as
  `Bin(Mul, Const, Const)` and folds fine for symbols but is dropped for fields.
- C evaluates the bound (`eval`) before layout in `setutype`/`Width_set`/
  `ini_struct`; the field nel must be the folded value. Divergence is real:
  identical source bound produces different `nel` for a top-level `byte a[N*N]`
  vs a struct field `byte a[N*N]`.

**Fix approach.** Replace the literal match in `structs.rs:43-47` with the same
`fold_const` path. Best done as part of S1 (shared lowering helper) so symbol and
field array-folding are literally the same code. Minimal standalone version:
```rust
if let Some(arr) = &v.array {
    is_array = true;
    if let Some(n) = spin_ast::fold_const(arr) { nel = n; }
}
```
Also fix the now-stale field comment to mention `fold_const` (mirrors R3).

**Test strategy.**
- Unit (structs lowering, via `lib.rs` `table_for`): add
  `typedef_field_array_size_folds`:
  ```
  let t = table_for("typedef T { byte a[2*3]; }\nT v;\ninit { skip }\n");
  assert_eq!(t.struct_def("T").unwrap().fields[0].nel, 6);
  ```
  (Confirms parity with the existing top-level `array_length_recorded` test.)

**Risk & validation:** `[gate-safe]` — no corpus typedef uses a non-literal field
bound (`for_example`/`for_select_example`/`ltl_gen` all use scalars). Re-run all
three gates.

---

### B3 — arrays of struct fields not multiplied when flattened (review BUG #3)
**Verdict: PARTIALLY WRONG as stated; the underlying concern is REAL but in a
DIFFERENT code path. Classify: bug (missing feature) for the dump path; the
channel path is actually correct. Severity: LOW (latent; struct globals aren't
even dumped yet — see M1).**

**Verification — the review's cited functions are channel-flattening, and there
Rust MATCHES C:**
- `crates/spin-sim/src/sim.rs:800-809` (`field_leaf_count`): for a `STRUCT`
  field returns `struct_leaf_count(u)` *without* `* f.nel`; for non-struct
  returns `f.nel.max(1)`.
- `crates/spin-sim/src/sim.rs:821-834` (`push_field_refs`): descends a struct
  field once, never emits `items[0].*`, `items[1].*`.
- **But C's channel-width path agrees**: `Src/structs.c:287-301` (`Width_set`):
  `if (tl->sym->type == STRUCT) j = Width_set(wdth, j, tl->sym->Slst);` —
  recurses **once, ignoring `tl->sym->nel`**. And `Src/structs.c:237-268`
  (`Cnt_flds`): an array-of-struct field **fatals**
  (`"array of structures in param list"`, lines 260-262); a non-array struct
  field adds `Cnt_flds` of *one* instance. So for the send/recv channel-flatten
  path the Rust behavior (ignore nel for struct fields) is *correct*, and the
  illegal case (array-of-struct as a chan message subfield) C rejects outright.
  → The review's prescription ("multiply leaf count by `f.nel`" in
  `field_leaf_count`/`push_field_refs`) would actually make the channel path
  **diverge from C**. **Do not apply it to those functions.**

**The real defect is the DUMP path** (`Src/structs.c:483-529`, `dump_struct`),
which the review gestures at (`ini_struct`/`dumps iterate z->nel`) but mis-maps
onto the channel functions. `dump_struct` iterates `z->nel` instances and, for a
non-struct field, iterates `tl->sym->nel`; for a nested STRUCT field it recurses
into `dump_struct(tl->sym,…)` which re-enters its own `nel` loop. So per-element
expansion is real for dumps.

**Oracle capture** (global `O o;` with `typedef O { I items[2]; byte tag };`,
`typedef I { byte a; byte b };`):
```
		o.items[0].a = 1
		o.items[0].b = 0
		o.items[1].a = 0
		o.items[1].b = 9
		o.tag = 5
```
So a faithful struct-*dump* must expand `items[0]/items[1]` per element — i.e.
multiply by `nel` **in the dump path**, not the channel path.

**Fix approach.** This finding's correct fix belongs to **M1** (implement struct
global dumping). Within that:
- Add a dedicated dump walker (`dump_struct` analog) that, for a STRUCT field,
  loops `0..f.nel.max(1)` emitting `name[ix].…` and recursing; for a leaf field
  loops `0..f.nel.max(1)` emitting `name[jx]`. **Do not** reuse
  `field_leaf_count`/`push_field_refs` for the dump — keep the channel-flatten
  semantics (no nel multiply) separate from the dump semantics (nel multiply),
  because C keeps them separate (`Width_set`/`Cnt_flds` vs `dump_struct`).
- Optional consolidation noted in review ("expose a spin-sym layout iterator"):
  resist it here — the two iterators have *different* C semantics; one source of
  truth would re-introduce a bug.

**Test strategy.**
- Oracle-anchored integration test under M1 (see M1). Capture expected with
  `Src/spin -n1 -u200` on the global nested-struct-array model above; the bytes
  are reproduced verbatim in this plan.
- Unit (sim): a `dump_struct`-level test asserting the 5 lines above.
- Keep an explicit **negative** unit comment/test documenting that
  `field_leaf_count`/`push_field_refs` intentionally do *not* multiply by nel
  (matching `Width_set`/`Cnt_flds`), so a future "fix" doesn't reintroduce it.

**Risk & validation:** `[gate-safe]` for the channel functions (leave them).
`[gate-safe]` for the new dump code (no global struct in corpus). Re-run all
gates; this is part of M1 and should be sequenced with it.

---

### B4 — mtype duplicate / >255 cases diverge from C (review BUG #4)
**Verdict: REAL but latent + the review slightly mis-states the duplicate case.
Classify: bug (robustness / correctness on illegal input). Severity: LOW.**

**Verification.**
- `crates/spin-sym/src/lib.rs:90-103` (`add`): appends every member (reversed),
  no dedup, no length check.
- `crates/spin-sym/src/lib.rs:107-114` (`value_of`): `position()` returns the
  **first** match → duplicate name's *value* is the first occurrence's index,
  which actually **matches C `ismtype`** (`Src/sym.c:485-492`, returns first
  `cnt`). So `value_of` for a duplicate is fine.
- The genuine divergence is `name_of` (`lib.rs:118-121`):
  `members.get((v-1))`. A duplicate name occupies a *second* slot, so
  `name_of(list, that_index)` returns the duplicate name at a value C never
  assigns. In C, the duplicate Lextok node **shares the original Symbol**
  (`Src/sym.c:436-444`: only first occurrence sets `type=MTYPE` and
  `ini->val=cnt`; the second keeps the first's `ini->val`), so
  `which_mtype_val` (`Src/sym.c:466-477`) never yields the later position as a
  new printable value.
- >255: `Src/sym.c:447-449` fatals when `cnt > 256` (i.e. ≥256 members). Rust
  has no check; `MTYPE` storage is byte-sized (`cast_val BYTE|MTYPE`), so a 256th
  value silently wraps.

**Fix approach.** spin-sym has no diagnostic sink, so mirror policy structurally:
- In `MtypeTable::add`, when appending, **skip a member whose name already
  exists in the list** (so the value table never gains a duplicate slot). This
  makes `name_of`/`value_of` C-consistent without needing the warning text.
  (Keep it minimal: dedup within the merged list, preserving first value.)
- Add a `debug_assert!(list.members.len() <= 255)` after extend, documenting the
  C fatal. A non-debug hard cap is risky (C *fatals*, i.e. aborts compilation);
  emitting that fatal is out of spin-sym's scope, so document the gap.

**Test strategy.**
- Unit (lib.rs `MtypeTable` tests): `duplicate_mtype_name_keeps_first_value`:
  ```
  let mut mt = MtypeTable::default();
  mt.add(None, &["a".into(), "b".into(), "a".into()]); // reversed -> a,b,a
  // 'a' must have a single value; name_of must never return "a" at two indices
  assert_eq!(mt.value_of("a"), Some(/* first-occurrence index+1 */));
  // after dedup, members = [a, b]; name_of for an out-of-range value -> None
  ```
  Cross-check the exact expected value/order by running the oracle on
  `mtype = { a, b, a }` if precision is needed (note C does *not* reverse — its
  numbering comes from list position; the Rust reverse-per-group convention is
  the oracle-validated invariant for *non-duplicate* groups, so design the test
  against `value_of`/`name_of` round-trips rather than hard-coding both).
- Document (not unit-test) the >255 fatal via a comment + debug_assert.

**Risk & validation:** `[gate-safe]` — corpus has no duplicate/oversized lists
(verified by scan). Re-run all gates. **Caution:** the reverse-per-group
numbering is oracle-validated; the dedup must not perturb the *value* of the
first occurrence of any name in the corpus. Add a focused assertion that the
existing `mtype_numbering_reverse_1based` test is unchanged.

---

### B5 — block scope flattened to proctype scope (review BUG #5)
**Verdict: REAL (latent) + docs overstate fidelity. Classify: simplification
masquerading as a bug; documented-unsupported subset. Severity: LOW.**

**Verification.**
- `crates/spin-sym/src/lib.rs:167-180` (`lookup`): two passes — same `context`,
  then global. No `bscp`/`CurScope`/`owner`.
- `crates/spin-sym/src/lib.rs:291-323` (`collect_locals`/`collect_stmt_locals`):
  every nested decl is flattened to one proctype context; `lookup` returns the
  first by declaration order.
- C `Src/sym.c:84-145` (`lookup`): default (`old_scope_rules == 0`, the default —
  `Src/main.c:50` leaves it 0) also matches on `bscp` vs `CurScope`
  (lines 99-113). Block locals are renamed via `disambiguate` (`sym.c:49-82`,
  prefix `_N_`) using a `{`/`}`-driven `CurScope` (`Src/spinlex.c:1320-1716`).
- Divergence: same name in disjoint blocks, or a block local shadowing a
  proctype-level local, resolves to the wrong symbol in Rust.

**Fix approach (choose the *honest* option, not the heavy one):**
- **Preferred for Phase 5:** treat block shadowing as an explicitly unsupported
  subset. Do **not** build a scope engine now (it's invasive, touches lexer/
  parser/sim, and is unexercised). Instead fix the *docs* (R1) and the
  `collect_locals` comment to say so, and add a test that *documents* current
  behavior (so a future scope implementation has a red anchor).
- If/when needed (separate phase): add a lexical-scope id to `Symbol`/`VarRef`
  populated from a `{`/`}` counter in the parser, and make `lookup` choose the
  nearest enclosing scope. Out of scope here.

**Test strategy.**
- Unit (lib.rs) `block_scope_is_flattened_documented`: a model with the same
  name declared in two disjoint `if` options; assert the *current* (flattened)
  resolution with a comment noting it diverges from C and is a known limitation.
  This converts an invisible assumption into a tracked one.

**Risk & validation:** `[gate-safe]` (docs/test only). Re-run gates to confirm
the documenting test compiles and passes. No corpus model uses block shadowing
(the only nested local in tests, `deep` in `nested_block_locals_collected`, is
unique).

---

### B6 — named mtype list search order differs (review BUG #6)
**Verdict: REAL but latent. Classify: bug (order-of-search on overlapping
names). Severity: LOW.**

**Verification.**
- C `Src/sym.c:388-403` (`find_mtype_list`): new list **prepended at head**
  (`lst->nxt = Mtypes; Mtypes = lst`) → `Mtypes` is newest-first.
- C `which_mtype`/`which_mtype_val`/`ismtype` (`sym.c:452-495`) all walk
  `Mtypes` from the head → **newest list wins** on name overlap.
- Rust `crates/spin-sym/src/lib.rs:81` stores `lists: Vec` in **declaration
  order** (oldest-first); `value_of`/`list_of`/`name_of` (lib.rs:107-129) search
  front-to-back → **oldest list wins**. Opposite of C when names overlap across
  *different* lists.
- `test_mtype.pml` has three lists with **disjoint** names, so no divergence
  today (gates green).

**Fix approach.** Make search order match C without changing the
externally-validated `members` value order:
- Either iterate `self.lists.iter().rev()` in `value_of`, `list_of`, `name_of`
  (search newest-first), **or** insert new lists at the front of the Vec in
  `add` and keep forward iteration. Prefer `rev()` in the search methods: it is
  local, leaves declaration order intact for any consumer that relies on it
  (e.g. the mtype-constant registration loop at `lib.rs:351-357`, which must keep
  *declaration* order for the globals dump), and is the smallest change.
  - Verify the constant-registration loop and `globals()` are unaffected: they
    iterate `lists`/`syms` directly, not via these search methods.

**Test strategy.**
- Unit (lib.rs) `overlapping_named_mtype_lists_pick_newest`:
  ```
  let mut mt = MtypeTable::default();
  mt.add(Some("a"), &["x".into()]);   // older
  mt.add(Some("b"), &["x".into()]);   // newer
  assert_eq!(mt.list_of("x"), Some("b")); // C: newest-first
  ```
  Confirm exact C expectation by an oracle probe if desired: a model with two
  named lists sharing a name and a `printm`/`%e` of that constant; capture with
  `Src/spin -n1 -u200`. (Caveat: C may also emit a type-error diagnostic on
  cross-list overlap; if so, document that the diagnostic is out of scope and
  test only the resolution order.)

**Risk & validation:** `[gate-safe]` — no overlapping names in corpus. Re-run all
three gates and the full `spin-sym` suite; double-check
`mtype_numbering_reverse_1based`, `named_mtype_lists_are_independent`, and the
constant registration order are unchanged.

---

## SIMPLICITY

### S1 — symbol & field lowering duplicate the same facts (review SIMPLICITY)
**Verdict: REAL. Classify: simplification. Severity: MEDIUM (it's the *root
cause* of B1+B2 drift). `[gate-safe]`.**

`add_decl` (`lib.rs:264-286`) and `lower_fields` (`structs.rs:36-71`) both derive
`type_code`, `user_type`, `mtype_name`, `nbits`, `nel`, `is_array` — and already
disagree on array folding (B2) and would both need the unsigned fix (B1).
**Fix:** introduce a crate-private `fn lower_var(ts: &TypeSpec, v: &VarDecl) ->
VarFacts` returning `{ type_code, user_type, mtype_name, nbits (normalized),
nel (folded), is_array }`, then build `Symbol` and `Field` from it. This is the
single best lever: it *implements* B1 and B2 once and prevents future drift.
**Test:** covered by B1/B2 unit tests + existing `typedef_fields_laid_out`,
`array_length_recorded`. Re-run all gates.

### S2 — avoid cloning the whole mtype table to register symbols (review)
**Verdict: REAL (minor). Classify: simplification/efficiency. Severity: NIT.
`[gate-safe]`.**
`lib.rs:351` `let lists = table.mtypes.lists.clone()` deep-clones every list+member
just to dodge a borrow. **Fix:** build a `Vec<Symbol>` from
`table.mtypes.lists.iter()` (still cloning the member *strings* the symbols own),
drop the borrow, then `table.insert` them. Behavior identical; declaration order
preserved (important for B6's caution). **Test:** existing
`mtype_typed_variable_records_list` + globals tests; re-run gates.

### S3 — `resolve_chain` passes loose scalar fields recursively (review)
**Verdict: REAL (minor). Classify: readability/maintainability. Severity: NIT.
`[gate-safe]`.**
`lib.rs:204-231` carries `type_code/user_type/nbits/mtype_name` as 4 parallel
args; easy to forget one as `RefInfo` grows, and the `STRUCT` precondition is
implicit via `user_type?`. **Fix:** add a tiny `TypeFacts {type_code, user_type,
nbits, mtype_name}` with `From<&Symbol>`/`From<&Field>`, and walk iteratively.
Pure refactor. **Test:** `dotted_field_reference_resolves` already covers it; add
one nested `a.b.c` case for safety. Re-run gates.

### S4 — crate-wide `#![allow(dead_code)]` hides cleanup (review)
**Verdict: REAL. Classify: readability/hygiene. Severity: NIT. `[gate-safe]`.**
`lib.rs:15`. **Fix:** remove the crate-level allow; add narrow
`#[allow(dead_code)]` only where private items are intentionally staged. **Risk:**
removing it may surface warnings that, under a `-D warnings` CI, could fail the
build — check `cargo build -p spin-sym` for new warnings and either use or
annotate each. **Validation:** `cargo test -p spin-sym` + a clean `cargo build`.

---

## READABILITY

### R1 — lookup docs overstate C fidelity (review). REAL. `[gate-safe]`.
`lib.rs:10-13` says "exactly the two-pass lookup the C does"; Rust omits
`owner`/`bscp` (confirmed vs `sym.c:84-145`). **Fix:** reword to "same proctype
context, then global fallback; `owner`/block-scope (`bscp`) lookup is not yet
modeled." Pair with B5. **Test:** none (doc). Re-run gates (compile).

### R2 — mtype comments mix storage order and parser quirks (review). REAL.
`[gate-safe]`. `lib.rs:67-79`: comment says C "prepends" a declaration group's
names, but `setmtype` (`sym.c:405-428`) *concatenates* the parser's Lextok list;
the per-group **reverse** numbering is the validated invariant. **Fix:** document
only the Rust invariant (`members[0]` value 1; each parsed group appended in
reverse source order; later groups continue numbering) and reference
`setmtype`/`ismtype`, not a guessed list op. **Test:** none. Re-run gates.

### R3 — array-size comment is stale (review). REAL. `[gate-safe]`.
`lib.rs:275-277` says "fold the common literal form," but the code uses
`fold_const` and handles `N*N`. **Fix:** update to "array bounds use
`spin_ast::fold_const`; non-foldable bounds remain `nel = 1` until runtime
support exists." Do the same for the field comment when B2 lands. **Test:** none.

### R4 — `mtype_subtype` duplicates `mtype_list_of` (review). REAL. `[gate-safe]`.
`structs.rs:73-79` `mtype_subtype` returns the raw subtype; `lib.rs:255-262`
`mtype_list_of` applies `_unnamed_`. **Fix:** expose a single crate-private
helper (e.g. `mtype_list_name(ts) -> Option<String>`) returning the resolved
list name (`_unnamed_` default) and use it in both `add_decl`/`lower_fields`. This
also folds naturally into S1's shared `lower_var`. **Test:**
`mtype_typed_variable_records_list` + a struct-field mtype test (add
`typedef T { mtype:fruit f; }` parity). Re-run gates.

---

## NITS

### N1 — `_unnamed_` repeated as string literals (review). REAL. `[gate-safe]`.
`MtypeTable::UNNAMED` exists (`lib.rs:85`) but the literal recurs in
`mtype_list_of` (lib.rs:258), `structs.rs:51`, and tests. **Fix:** promote to
`pub(crate) const UNNAMED_MTYPE: &str = "_unnamed_";` (or reuse
`MtypeTable::UNNAMED` cross-module) and use everywhere. Folds into R4/S1.

### N2 — `name_of` relies on huge-index `None` for `v <= 0` (review). REAL.
`[gate-safe]`. `lib.rs:120` `members.get((v-1) as usize)`: for `v <= 0` the
`(v-1) as usize` wraps to a huge index → `None` by accident. **Fix:** prepend
`if v <= 0 { return None; }`. **Test:** unit `name_of(list, 0) == None`,
`name_of(list, -1) == None`. (Note: C `which_mtype_val` matches by stored value;
`v<=0` is never a valid mtype value, so `None` is correct.)

### N3 — `globals()` re-searches all mtypes per symbol (review). REAL (clarity).
`[gate-safe]`. `lib.rs:235-242`: O(symbols × mtypes) `value_of` per symbol, and
also filters `type_code != PREDEF` though **no PREDEF symbol is ever inserted**
(verified: `_pid`/`_nr_pr` handled inline in `sim.rs:230-236`, never added to the
table). Also note the C filter is `type == MTYPE && ismtype(name)`
(`Src/vars.c:255-259`) — i.e. C excludes mtype *constants* specifically, not all
mtype-valued names. **Fix:** give mtype-constant `Symbol`s a marker (e.g.
`type_code == MTYPE && mtype_name.is_some()` is already true for both constants
*and* mtype variables — so the value-based check is actually load-bearing to
distinguish a `mtype x;` *variable* from a constant). Safer fix: precompute a
`HashSet<&str>` of constant names once. Keep the `PREDEF` clause (harmless,
matches intent) or drop it with a comment. **Test:** existing
`globals`-dependent corpus_sim coverage + a unit asserting an mtype *variable* is
in `globals()` while an mtype *constant* is not.

### N4 — `type_name` not oracle-spelled (review). REAL (clarity). `[gate-safe]`.
`types.rs:20-35` trims C's padded `sputtype` strings (`sym.c:497-514` pads, e.g.
`"bit   "`). Fine for diagnostics, dangerous if mistaken for byte-for-byte
output. **Fix:** rename to `diagnostic_type_name` or add a doc line "intentionally
*not* the padded `sputtype` output (`sym.c:498`); do not use for oracle
formatting." **Test:** none.

---

## Things the review MISSED (verified against C + oracle)

### M1 — struct *globals* are never dumped (`dumpglobals`) — REAL GAP, HIGH value
**Classify: missing feature (correctness). Severity: MEDIUM. `[gate-safe]`
(latent).**
- C `Src/vars.c:261-269`: for a STRUCT global, `dumpglobals` calls
  `dump_struct(sp, sp->name, 0)` (`Src/structs.c:483-529`), emitting each leaf
  as `o.field = v` (and `o[ix].…`/`o.field[jx]` for arrays).
- Rust `crates/spin-sim/src/sim.rs:1648-1700` (`dumpglobals`) has **no STRUCT
  branch**. `globals()` (lib.rs:235) *yields* STRUCT symbols, so a struct global
  falls into the scalar branch and `self.rt.globals.get(&name)` will not have a
  flat cell for it → wrong/empty output.
- **Oracle capture** (`I o; byte g=7; init{ o.a=1; o.b=9; assert(false) }`, with
  `typedef I { byte a; byte b }`):
  ```
  		o.a = 1
  		o.b = 9
  		g = 7
  ```
  And the nested-array case (B3 capture) shows `o.items[0].a … o.tag`.
- Why unexercised: `for_example.pml`'s only struct (`m foo`) is a **local**
  (locals are not in `dumpglobals`), so the corpus never triggers this.
- **Fix:** implement a struct-dump walker in the sim's `dumpglobals` that mirrors
  `dump_struct`: iterate the struct's `nel` instances; per field, STRUCT →
  recurse with `name[ix].field` prefix and per-element nel loop; leaf → emit
  `prefix.field[jx]` for `jx in 0..nel`. **This is where B3's "multiply by nel"
  correctly belongs** (the dump path, not channel flatten). Requires struct
  globals to actually have runtime storage — check `state.rs:add_decl_globals`
  (`state.rs:252`) handles STRUCT globals; if not, that storage is a prerequisite.
- **Test:** oracle-anchored integration test using the two captures above
  (scalar-field struct global; nested-struct-array global). TDD red→green.
- **Risk/validation:** `[gate-safe]`; re-run all gates (especially `corpus_sim`).

### M2 — `cast_val(STRUCT, …)` semantics differ — REAL but unreachable
**Classify: latent correctness/nit. Severity: NIT. `[gate-safe]`.**
- C `Src/vars.c:176-195`: for `t == STRUCT` (and any unhandled type) no branch
  matches, so `i+s+u == 0` → returns **0** (and warns "truncated" if `v != 0`).
- Rust `types.rs:57-58` `_ => v` returns `v` for STRUCT/unknown.
- Unreachable in practice: struct r/l-values go through
  `Rval_struct`/`Lval_struct` (`structs.c:185-235`), never `cast_val(STRUCT,…)`.
  But the divergence is real if ever hit.
- **Fix:** either leave with a comment ("cast_val is never called with STRUCT;
  C would return 0") or, to be faithful, make the catch-all return `(0, v != 0)`
  for `STRUCT`. Prefer a comment + `debug_assert!(code != STRUCT)` — changing the
  fallback could surprise other callers. **Test:** a unit documenting the chosen
  behavior. Low priority.

### M3 — bit-field mask uses different formula in struct l-values (subtle, OK)
**Classify: observation (no bug). `[gate-safe]`.**
- `Src/structs.c:227-228` (`Lval_struct`): masks with `a & ((1<<nbits)-1)` (no
  sign/`cast_val`), whereas scalar set uses `cast_val` (`vars.c:206`). For
  `nbits == 32` this is the very UB C avoided elsewhere, but struct unsigned
  bit-fields with width 32 are illegal anyway. The Rust send path
  (`sim.rs:553-554`) uses `cast_val` with the field `nbits` — consistent with
  scalar, *not* with C's `Lval_struct` shortcut. No corpus exercise; flag only.
  No action recommended beyond a note; revisit if a struct-unsigned model
  appears.

### M4 — `nel <= 0` / redeclaration diagnostics absent — REAL gaps, out of scope
**Classify: missing diagnostics. Severity: LOW. `[gate-safe]`.**
- C `setptype` (`sym.c:237-239` redeclaration fatal; `307-311` "bad array size"
  non_fatal) and `setutype` (`structs.c:104-130`) emit diagnostics spin-sym does
  not. spin-sym's `insert` explicitly "does not deduplicate" (lib.rs:157-158).
- These need a diagnostic sink + line numbers spin-sym lacks; emitting them is a
  cross-crate concern. **Document** as known gaps; not Phase 5 work. No corpus
  model relies on these errors being printed in `-n1 -u200` runs we gate on
  (verified by green sim gate).

---

## Recommended EXECUTION ORDER (lowest-risk → highest-value)

1. **R1, R2, R3, R4, N1, N4** — doc/comment/const cleanups + helper unification.
   Zero behavior risk; clear the ground and remove the `_unnamed_`/`type_name`
   confusion before touching logic. (`[gate-safe]`)
2. **N2** (`name_of` guard) + **N3** (globals clarity) — tiny, well-tested,
   harmless. (`[gate-safe]`)
3. **S1** (shared `lower_var`) — the keystone refactor; **fold in B1 (unsigned
   →16 + cast_val hardening) and B2 (struct-field `fold_const`) here** so both
   correctness fixes land once and can't drift again. Add the B1/B2 unit tests
   red-first. (`[gate-safe]`)
4. **S3** (`TypeFacts`/iterative `resolve_chain`) + **S2** (no table clone) —
   localized refactors with existing coverage. (`[gate-safe]`)
5. **B6** (mtype search order via `rev()`) + **B4** (dedup-in-`add` +
   debug_assert 255) — latent correctness on illegal/overlapping input; carefully
   preserve reverse-numbering and constant-registration order. (`[gate-safe]`)
6. **B5 → R1 pairing** (document block-scope as unsupported + a behavior-pinning
   test). No engine. (`[gate-safe]`)
7. **S4** (drop crate-wide `allow(dead_code)`) — do last so the refactors above
   have already removed/justified dead items; resolve any new warnings. May be
   `[gate-risk]` only if CI treats warnings as errors — check first.
8. **M1** (struct global dump) **with B3's nel-multiply applied to the dump path
   only** + M2 doc — highest value (real missing feature) but largest surface;
   do last, fully oracle-anchored. Confirm `state.rs` provides struct-global
   storage first. (`[gate-safe]`, but most code → most regression surface.)

After **every** step: `cargo test -p spin-sym` then the three gates
(`corpus_sym`, `corpus_pp`, `corpus_sim` must stay 78/78).

## Findings NOT worth doing (with rationale)
- **B3 as written** (multiply nel in `field_leaf_count`/`push_field_refs`):
  **do not** — it would make the channel-flatten path diverge from C
  (`Width_set`/`Cnt_flds` deliberately ignore/forbid struct-array nel). The valid
  part is rerouted into M1's dump path.
- **B5 full scope engine** and **M4 redeclaration/array diagnostics**: deferred —
  invasive, cross-crate (lexer/parser/diagnostic sink), entirely unexercised by
  the corpus; documenting the limitation is the correct Phase-5 action.
- **M2 changing the cast_val STRUCT fallback to 0**: unreachable; a comment +
  `debug_assert` is sufficient and safer than altering a hot helper.
- The **`unsigned without width-field` parse warning** (B1's other half) and the
  **>255 fatal** (B4): can't be emitted faithfully without spin-sym diagnostics/
  line numbers; document as gaps. The masking/dedup correctness (the part that
  affects values) *is* fixed.

## Cross-cutting validation checklist
- Baseline confirmed green: `spin-sym` 17 unit + `corpus_sym`; `corpus_pp`;
  `corpus_sim` 78/78.
- Reverse-per-group mtype numbering is **oracle-validated** — guard
  `mtype_numbering_reverse_1based`, `mtype_declarations_concatenate`,
  `named_mtype_lists_are_independent` after B4/B6/S2.
- Oracle for all new tests: `/home/dougct/Spin/Src/spin -n1 -u200 <model>`;
  goldens live at `tests/golden/<basename>/sim.txt`. **Do not** add models to the
  corpus manifest or modify goldens/oracle — keep new oracle-anchored cases as
  in-crate `#[test]`s with the captured bytes embedded (captures for the unsigned,
  scalar-struct-global, and nested-struct-array-global cases are reproduced
  verbatim in this plan).
