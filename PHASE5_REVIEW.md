# Phase 5 Review: `spin-sym`

## BUGS

### `crates/spin-sym/src/lib.rs:274`, `crates/spin-sym/src/structs.rs:58`, `crates/spin-sym/src/types.rs:51` - bare `unsigned` keeps width 0 [gate-risk]

C Spin normalizes `unsigned x;` to a 16-bit field in `setptype` (`Src/sym.c:269-275`) and only then calls `cast_val`. The Rust builder records `nbits = 0` for `unsigned` declarations without an explicit `:N`, and `cast_val(UNSIGNED, _, 0)` then shifts by `32 - 0`. In debug builds this can panic; in any build it does not match the C default-width behavior. The same applies to unsigned struct fields lowered through `lower_fields`.

Suggested change: centralize declaration type normalization in `spin-sym` (for symbols and fields): for `UNSIGNED`, set missing width to `16`, reject/diagnose widths `< 0` or `>= 32` in the layer that owns validation, and keep `cast_val` guarded with `debug_assert!((1..32).contains(&nbits))` or an explicit fallback. Re-run all three gates because this changes masking and truncation behavior.

### `crates/spin-sym/src/structs.rs:43` - struct field array sizes do not use `fold_const` [gate-risk]

Top-level declarations use `spin_ast::fold_const` for array bounds (`lib.rs:278-281`), so `byte a[N * N]` after preprocessing is sized correctly. Struct fields only accept literal `Expr::Const`, leaving `typedef T { byte a[N * N]; }` as `nel = 1`. C evaluates the bound before `setptype`/struct layout checks, so nested struct storage, dumps, and channel flattening can all get the wrong width.

Suggested change: use the same `array_len` helper for `Symbol` and `Field` lowering, backed by `fold_const`, and add a small unit test for a typedef field with a non-literal constant expression.

### `crates/spin-sim/src/sim.rs:792` via `crates/spin-sym/src/structs.rs:19` - arrays of struct fields are not multiplied when flattened [gate-risk]

`Field` correctly records `nel` for a struct field, but consumers that flatten struct layouts treat nested struct fields as one nested instance. `field_leaf_count` returns `struct_leaf_count(user)` and ignores `f.nel`; `push_field_refs` descends once and never emits indexed refs for each element. C recurses through each struct instance (`ini_struct` allocates per element at `Src/structs.c:311-318`, and dumps iterate `z->nel` at `Src/structs.c:491-506`). A typedef like `typedef O { I xs[2]; }` will be under-counted in channel width/layout and send/receive flattening.

Suggested change: when `f.type_code == STRUCT`, multiply leaf count by `f.nel.max(1)`, and make `struct_leaf_refs` expand `xs[0].*`, `xs[1].*` when `f.is_array || f.nel > 1`. Keep this in the simulator if flattening remains there, but consider exposing a `spin-sym` layout iterator so there is only one source of truth.

### `crates/spin-sym/src/lib.rs:90` - `mtype` duplicate and over-limit cases diverge from C [gate-risk]

C `setmtype` rejects lists longer than 255 values (`Src/sym.c:447-448`) and treats duplicate names specially: the duplicate list node shares the original `Symbol`, so `ismtype` returns the first position and `which_mtype_val` does not make the later duplicate position a new printable value (`Src/sym.c:430-443`). Rust stores every member string in value order with no 255-element check, so a duplicate can become printable at multiple values and an oversized list silently becomes possible even though `MTYPE` storage is byte-sized.

Suggested change: while building each list, track first position per name and mirror the C non-fatal/fatal policy as closely as the crate's diagnostics model allows. At minimum, reject or flag `members.len() > 255` and ensure `name_of` does not give duplicate occurrences independent values.

### `crates/spin-sym/src/lib.rs:167` and `crates/spin-sym/src/lib.rs:292` - block scope is flattened to proctype scope [gate-risk]

The comment acknowledges that per-block shadowing is not implemented, but the public docs say this is "exactly the two-pass lookup the C does." Since Spin 6, C lookup also checks `bscp` against `CurScope` before falling back to globals (`Src/sym.c:98-120`). Rust collects every nested declaration into the proctype context and `lookup` returns the first matching local by declaration order, so nested redeclarations or same-name locals in disjoint blocks resolve to the wrong symbol.

Suggested change: either model a lightweight lexical scope id on `Symbol`/`VarRef` and make lookup choose the nearest active scope, or explicitly gate this as an unsupported parser/simulator subset and add a corpus test that documents the current limitation. This is observable once a model uses block shadowing.

### `crates/spin-sym/src/lib.rs:108` - named `mtype` list search order differs when names overlap [gate-risk]

C stores newly-created `Mtypes_t` lists at the head (`Src/sym.c:397-401`), and `which_mtype`/`ismtype` search that linked list order (`Src/sym.c:457-489`). Rust keeps lists in source order and searches from the front. For overlapping names across named lists, `%e`/`printm` list detection and constant value lookup can choose the older list where C would choose the newer one.

Suggested change: if overlapping mtype names are allowed to continue after diagnostics, search lists in C order (`rev()` over the Rust vector, or insert new list names at the front). If the parser should reject this earlier, make that policy explicit and test it.

## SIMPLICITY

### `crates/spin-sym/src/lib.rs:264` and `crates/spin-sym/src/structs.rs:36` - symbol and field lowering duplicate the same facts [gate-safe]

`add_decl` and `lower_fields` both derive `type_code`, `user_type`, `mtype_name`, `nbits`, `nel`, and `is_array`, but they already disagree on array folding and would both need the unsigned-width fix. This is accidental complexity.

Suggested change: introduce a small internal `DeclFacts`/`VarFacts` helper that lowers `(TypeSpec, VarDecl)` once, then convert it into either `Symbol` or `Field`. That keeps oracle-sensitive width, array, and mtype behavior in one place.

### `crates/spin-sym/src/lib.rs:351` - avoid cloning the entire `mtype` table to register symbols [gate-safe]

`let lists = table.mtypes.lists.clone()` copies every list and member just to avoid an immutable borrow while inserting. The code only needs to create `Symbol`s from the members.

Suggested change: build a temporary `Vec<Symbol>` from `table.mtypes.lists.iter()` and then `extend`/`insert` those symbols after the iteration. This still clones the member strings that must be owned by symbols, but avoids cloning the structural table.

### `crates/spin-sym/src/lib.rs:204` - `resolve_chain` passes loose scalar fields recursively [gate-safe]

The recursive signature carries `type_code`, `user_type`, `nbits`, and `mtype_name` as parallel values. That makes it easy to forget a fact as `RefInfo` grows and makes the `STRUCT` precondition implicit through `user_type?`.

Suggested change: add a tiny internal `TypeFacts` struct or make `RefInfo` include `user_type`; implement `From<&Symbol>` and `From<&Field>`, then walk the field chain iteratively. The behavior stays the same, but the code reads as "current facts -> next field facts."

### `crates/spin-sym/src/lib.rs:15` - crate-wide `allow(dead_code)` hides cleanup opportunities [gate-safe]

The crate is small and most exported items are intentionally public API, so a crate-wide dead-code allowance is broader than needed.

Suggested change: remove the crate-level allow and add narrow `#[allow(dead_code)]` only where a private item is deliberately staged for later phases. This makes unused helpers and stale ports visible again without changing runtime behavior.

## READABILITY

### `crates/spin-sym/src/lib.rs:10` - lookup docs overstate C fidelity [gate-safe]

The top-level docs say lookup is "exactly" C's two-pass lookup, but Rust currently omits `owner` and `bscp`. That wording makes the block-scope limitation harder to spot during later simulator work.

Suggested change: rephrase the docs to "same proctype context, then global fallback; owner/block-scope lookup is not yet modeled" until the missing pieces are implemented.

### `crates/spin-sym/src/lib.rs:67` - `mtype` comments mix storage order and parser quirks [gate-safe]

The important invariant is that `members` is stored in value order. The comments also say C "prepends" a declaration group's names, while `setmtype` concatenates the parser's linked list. That detail is easy to misread when debugging the reverse numbering rule.

Suggested change: document only the Rust invariant and the externally validated examples: `members[0]` has value 1; a parsed declaration group is appended in reverse source order; later groups continue numbering. Keep the C reference on `setmtype`/`ismtype`, not on a guessed list operation.

### `crates/spin-sym/src/lib.rs:275` - array-size comment is stale [gate-safe]

The comment says `add_decl` folds the "common literal form," but the code uses shared `fold_const` and handles `N * N`-style expressions after preprocessing.

Suggested change: update the comment to say array bounds use `spin_ast::fold_const`; non-foldable bounds remain `nel = 1` until runtime support exists.

### `crates/spin-sym/src/structs.rs:73` - `mtype_subtype` duplicates `mtype_list_of` with different naming [gate-safe]

`lib.rs` and `structs.rs` both decode the `mtype` subtype/default-list convention, but one returns only the raw subtype and the other applies `_unnamed_`.

Suggested change: expose a crate-private `mtype_list_of` helper and use it in both places. This also makes named mtype behavior easier to audit.

## NITS

### `crates/spin-sym/src/lib.rs:85` - `_unnamed_` is repeated as string literals [gate-safe]

`MtypeTable::UNNAMED` exists but the same string is repeated in `mtype_list_of`, tests, and `structs.rs`.

Suggested change: expose `pub(crate) const UNNAMED_MTYPE: &str = "_unnamed_";` or a crate-private helper and use it everywhere.

### `crates/spin-sym/src/lib.rs:118` - `name_of` relies on huge-index `None` for `v <= 0` [gate-safe]

`list.members.get((v - 1) as usize)` happens to return `None` for zero or negative values after integer wrap/cast, but the intent is not obvious.

Suggested change: add `if v <= 0 { return None; }` before indexing.

### `crates/spin-sym/src/lib.rs:233` - `globals()` re-searches all mtypes for every symbol [gate-safe]

The current table is small, so this is not a performance issue, but the filter's intent is "exclude mtype constants" and the implementation is an O(symbols * mtypes) lookup.

Suggested change: either give mtype constant `Symbol`s a marker that `globals()` can check directly, or precompute a `HashSet<&str>` inside the iterator method if this grows. This is mostly clarity.

### `crates/spin-sym/src/types.rs:20` - `type_name` is useful but not oracle-spelled [gate-safe]

`type_name` trims C's padded `sputtype` strings, which is fine for diagnostics but easy to confuse with byte-for-byte oracle formatting.

Suggested change: rename to `diagnostic_type_name` or document that it is intentionally not the padded `sputtype` output.

