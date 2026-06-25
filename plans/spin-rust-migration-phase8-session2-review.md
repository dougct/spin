# Deep Review: `crates/spin-pangen` Session 2

Scope reviewed: uncommitted changes in `crates/spin-pangen/src/comment.rs`, `fsm.rs`,
`pant.rs`, and `putstmnt.rs`, checked against `Src/pangen2.c:1680-1874`,
`Src/pangen2.c:2389-2560`, `Src/pangen2.c:2960-2980`,
`Src/pangen2.c:3160-3190`, and `Src/pangen2.c:3320-3458`.

Verification run:

- `cargo test -p spin-pangen` passed.
- `cargo test -p spin-pangen --test corpus_gen -- --nocapture` passed and reported
  `pan.t/m/b = 29/26/27`.

## Findings

### Medium: `logval` index expressions still use the pangen3 comment renderer, not C's pangen2 `putstmnt`

Location: `crates/spin-pangen/src/putstmnt.rs:742`, via
`crates/spin-pangen/src/comment.rs:35-126`

Problem:

The new `withprocname` hook fixes ordinary arithmetic names in a `logval(...)` array
index, but the renderer remains `comment::comwork_styled`. The C oracle does not use
`comment()`/`comwork()` here. For both ASGN and recv logval labels it sets
`withprocname = terse = nocast = 1` and calls `putstmnt`:

- `Src/pangen2.c:2973-2976`
- `Src/pangen2.c:3179-3182`

For common arithmetic, `comwork` and terse `putstmnt` are close enough, which is why
the `life.pml` witness is fixed. But they are not identical:

- Unary operators: pangen2 emits a leading space (`" !("`, `" -("`, `" ~("`) at
  `Src/pangen2.c:2399-2401`; `comment.rs:47-55` emits `"!("`, `"-("`, `"~("`.
- Conditional expressions: pangen2 emits C ternary syntax with `?` at
  `Src/pangen2.c:3131-3135`; `comment.rs:97-105` emits ProMeLa `->`.
- Special expressions differ too: pangen2 `TIMEOUT`, `ENABLED`, `PC_VAL`, and
  `NONPROGRESS` render executable-C forms at `Src/pangen2.c:2422-2505`; `comwork`
  renders source/comment forms at `comment.rs:121-125`.

Before/after risk example:

- C logval label for an array index containing unary negation follows pangen2's
  `cat3("[", n->lft, "]")` plus `putstmnt` unary spacing, so the label contains
  `[ -(...) ]`-style spacing.
- Rust currently emits the same index through `comwork_styled`, so it drops that
  pangen2 spacing and uses pangen3/source spellings for other special nodes.

Concrete fix:

Add a dedicated `logval_expr`/`logval_varref` renderer in `putstmnt.rs` that mirrors
pangen2 terse `putstmnt` for expression labels while using the same withprocname
name rule. Use that from `logval_name` for `vr.index` instead of
`comment::comwork_styled`.

Byte-exactness risk of the fix:

Medium. It is a label-only change, but it affects emitted `pan.m` bytes for any
array-indexed assignment/recv whose index contains unary, ternary, timeout, enabled,
pc_value, nonprogress, or other pangen2-vs-pangen3 spelling differences. Guard with
targeted unit tests plus the corpus gate.

### Medium: `WithProcname` can incorrectly prefix struct field names inside styled index expressions

Location: `crates/spin-pangen/src/comment.rs:138-148`,
`crates/spin-pangen/src/putstmnt.rs:786-800`

Problem:

C's `putname` suppresses `withprocname` on field recursion because the field is
rendered by `putname(fd, ".", ...)`; the prefix branch explicitly requires
`strcmp(pre, ".")`:

- `Src/pangen2.c:3388-3391`
- `Src/pangen2.c:3453-3455`

Rust's generic `put_varref` applies the same `NameStyle` to the base and every
field:

```rust
if let Some(f) = &v.field {
    b.push(b'.');
    put_varref(b, f, style);
}
```

When `style` is `WithProcname`, a field name is looked up as if it were an ordinary
name in the current proctype. If a struct field name collides with a local, Rust can
render `s.P:x` where C renders `s.x`. If the field is absent from the symbol table,
Rust emits it verbatim; C still applies terse simplification for non-PREDEF fields.

Concrete fix:

Do not use a single bare-name styler for both base names and field names. Split the
renderer into base and field paths, or pass an `is_field` flag. For field names:

- never emit the `ctx:` prefix;
- still apply `simplify_name` in terse/withprocname mode for non-PREDEF field
  symbols;
- render any field index expression with the logval expression renderer from the
  previous finding, because C's recursive `putname(".", field, ...)` still uses
  `putstmnt` for the field's `[index]`.

Byte-exactness risk of the fix:

Medium for models with struct fields inside logval index labels or array-valued
fields in logval labels. Low for the current corpus if it does not exercise this
shape, but the C rule is explicit.

### Low: PREDEF correctness depends on `_pid`-style names staying absent from `SymbolTable`

Location: `crates/spin-pangen/src/putstmnt.rs:729-735`,
`crates/spin-pangen/src/putstmnt.rs:786-800`

Problem:

C gates simplification/prefixing on `s->type != PREDEF` at `Src/pangen2.c:3386-3388`.
Rust instead treats a symbol-table miss as PREDEF/unknown and emits verbatim:

```rust
None => b.extend_from_slice(name.as_bytes())
```

That matches the current implementation because `spin_sym` does not register the
predefined names (`_pid`, `_p`, `_priority`, `_last`, `_nr_pr`, `_`). I verified
`spin_sym::lookup` only searches declared symbols (`crates/spin-sym/src/lib.rs:223-236`)
and PREDEF is only a type constant/filter, not registered during build. But if the
symbol layer is later made closer to C `main.c:1154-1159` and registers these names
as PREDEF symbols, both `logval_name` and `WithProcname::put` will take the `Some`
branch and incorrectly simplify `_pid` to `pid`.

Concrete fix:

Use an explicit PREDEF check in the logval label path. The local `predef_kind`
helper already exists at `crates/spin-pangen/src/putstmnt.rs:825-832`; either reuse
that or check `sym.type_code == spin_sym::PREDEF` before simplification/prefixing.
This also lets `logval_name` reuse `WithProcname::put` safely.

Byte-exactness risk of the fix:

Low if implemented as a no-op for the current symbol table; it becomes protective if
PREDEF registration changes later. Add a direct `_pid` logval-label unit test so the
contract is pinned.

### Low: `logval_name` and `WithProcname::put` duplicate the same base-name rule

Location: `crates/spin-pangen/src/putstmnt.rs:728-758`,
`crates/spin-pangen/src/putstmnt.rs:786-800`

Problem:

The base-var rendering in `logval_name` and the new `WithProcname` implementation
are intended to be byte-identical, but they are copied in two places. That makes the
PREDEF fix above easy to apply in one branch and miss in the other.

Concrete dedup:

Construct the styler once in `logval_name` and use it for the base name:

```rust
let styler = WithProcname { syms: self.syms, ctx: self.ctx };
styler.put(b, &vr.name);
```

Then handle `vr.index` and fields separately, using the field-aware/logval
expression path from the Medium findings. This keeps one source of truth for local
vs global vs PREDEF names.

Byte-exactness risk of the fix:

Low if done after adding tests for local, global, `_pid`, and struct-field labels.

## Checked Correct

- `pant.rs:527-537` matches the C `case_cache` nominally-unreachable branch at
  `Src/pangen2.c:1689-1705` for `.` and GOTO: it emits a real `settr`, uses case
  number `1`, uses `j = a`, and returns to the common `put_el` tail instead of
  emitting the unreachable stub.
- `BREAK` is correctly excluded from the special branch. C tests only
  `ntyp != '.' && ntyp != GOTO` at `Src/pangen2.c:1692-1693`; Rust only matches
  `ElNode::Nop | ElNode::Goto` at `pant.rs:534`. A merge-chain BREAK therefore
  routes to the `settr(0,0,0,0,0,...)` stub, as in C.
- The `merge_mark` interaction is faithful. Rust increments `marks[f]` only when a
  folded hop has `merge_in == 1` at `pant.rs:619-620`, matching C's
  `if (f->merge_in == 1) f->merge_mark++` at `Src/pangen2.c:1820`. Later
  `case_cache` tests that mark before the same `.`/GOTO special-case branch.
- Generic routing is equivalent for the reviewed cases. Rust skips generic routing
  when `merge_start != 0 || merge != 0` at `pant.rs:466-473`, matching C's
  `if (e->merge_start || e->merge) goto non_generic` at `Src/pangen2.c:1896-1898`.
  A non-merged `.`, GOTO, or BREAK still uses generic case `1`, matching
  `Src/pangen2.c:1907-1914`.
- `e.global` is the correct Rust field for C `e->Seqno`. `spin-flow` documents
  `Element.global` as the global unique `Seqno` (`crates/spin-flow/src/model.rs:94-97`),
  and the normal settr path uses the same field at `pant.rs:672-674`.
- The default `comwork` path remains byte-identical to the old implementation for
  existing callers. `comwork` now calls `comwork_styled(..., &Plain)` at
  `comment.rs:28-31`, and `Plain::put` emits the bare name bytes exactly as the old
  `put_varref` did. Every recursive arm threads the same style through names,
  indices, `wrap`, and `rarg`.
- The B.0 characterization test shape is reasonable. Hand-derived merge tuples are
  better than directly parsing the golden file here because the test is scoped to
  `MergeFacts::analyze`, not pan.t formatting. The `collect` helper is sound for
  this purpose: it walks sequence elements, recursively includes branch/seq/unless
  children, and uses `seen` to avoid duplicate visits. The extra `#[cfg(test)]` on a
  helper already inside `mod tests` is redundant but harmless.

## Design Notes

- I would keep the `NameStyle` trait rather than replace it with a boolean. A bool
  would push symbol-table-dependent branching into `comment.rs` or require many
  local conditionals. The trait is slightly abstract for one alternate style, but it
  keeps `comment.rs` decoupled from `spin_sym` and lets the recursive renderer remain
  uniform. The bigger simplicity issue is not the trait itself; it is that logval
  needs pangen2 terse `putstmnt` semantics, so the abstraction should not be reused
  where the oracle renderer is materially different.
- Naming is mostly clear. The one comment to fix is `putstmnt.rs:778-780`: it says
  unresolved names render as plain simplified, but the code intentionally emits
  unresolved/PREDEF names verbatim.
