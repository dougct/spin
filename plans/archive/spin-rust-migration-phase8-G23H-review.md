# Review: Phase 8 G.2/G.3/Hidden Globals

Scope reviewed: `git diff 4efbe39..f77f3d2`.

## Findings

### 1. High / LATENT: `Dstep::mopup` preserves exit labels with `Special=1`, so a later d_step can re-emit a label C suppresses

The persistent `Dstep` is the right lifetime model, but `Mopup` is not byte-faithful. C keeps only exit labels and rewrites every survivor to `Special=2`:

- C oracle: `Src/dstep.c:79-88` compacts `Tojump[]` and assigns `Special[i] = 2`.
- C oracle: `Src/dstep.c:92-98` makes `FirstTime(n)` return false for survivors because `Special==2`.
- Rust: `crates/spin-pangen/src/dstep.rs:338-343` only does `retain(|&(_, s)| s != 0)` and leaves `s == 1`.
- Rust: `crates/spin-pangen/src/dstep.rs:99-104` then treats that survivor as first-time again (`s <= 1`).
- Rust emission site: `crates/spin-pangen/src/dstep.rs:167-172`.

Triggering model:

```promela
byte x;

init {
	if
	:: d_step { x = 1 }
	:: d_step { x = 2 }
	fi;
	x = 3
}
```

Oracle command:

```sh
cd /tmp/spin-review-harness
/home/dougct/Spin/Src/spin -a two-dstep-same-next.pml
```

Oracle `pan.m` emits `S_005_0: /* 1 */` once, after the first d_step:

```c
		goto S_005_0;
S_005_0: /* 1 */
...
		goto S_005_0; /* ';' */

#if defined(C_States) && (HAS_TRACK==1)
```

Rust `spin_pangen::generate` emits the same exit label again after the second d_step:

```c
		goto S_005_0;
S_005_0: /* 1 */
...
		goto S_005_0; /* ';' */
S_005_0: /* 1 */

#if defined(C_States) && (HAS_TRACK==1)
```

Concrete faithful fix: make Rust `mopup` rewrite retained entries to `Special=2`, not just retain them:

```rust
self.tojump = self
    .tojump
    .iter()
    .filter_map(|&(n, s)| (s != 0).then_some((n, 2)))
    .collect();
self.jumpto.clear();
```

That matches `Src/dstep.c:79-89`; `first_time` can then stay as-is.

### 2. Medium / LATENT: `Stmt::Printm(_) => {}` misses index reads; C marks `printm(arr[g])`'s index `g` as read

The hidden-global read analysis skips all of `printm`, but C only skips the base varref. For `printm(arr[g])`, the base `arr` is not passed to `trapwonly`, but the index expression `g` is parsed as `expr` inside `pfld '[' expr ']'`, so `expr : varref` calls `trapwonly(g)`.

- C oracle: `Src/spin.y:548` parses a varref index as `expr`.
- C oracle: `Src/spin.y:683-684` parses `PRINTM '(' varref ')'` without setting `realread = 0` (unlike `PRINT` at `Src/spin.y:681-682`).
- C oracle: `Src/spin.y:852` calls `trapwonly` for `expr : varref`.
- C oracle: `Src/main.c:1306-1314` sets hidden bit 128 for scalar real reads.
- Rust: `crates/spin-pangen/src/globals.rs:501-503` treats `Stmt::Printm(_)` as reading nothing.
- Rust rendering decision affected: `crates/spin-pangen/src/putstmnt.rs:421-427`.

Triggering model:

```promela
mtype = { A, B };
mtype arr[2];
byte g;

init {
	printm(arr[g])
}
```

Oracle output proves `g` is not hidden: `pan.m` renders the index as `now.g`, while `arr` itself is hidden/bare:

```c
case 3: // STATE 1 - /tmp/spin-review-harness/printm-index.pml:6 - [printm(arr[g], 0)] (0:0:0 - 1)
	IfNotBlocked
	reached[0][1] = 1;
	/* YY */ printm(arr[ Index(((int)now.g), 2) ], 0);
	_m = 3; goto P999; /* 0 */
```

Oracle `pan.h` correspondingly keeps `g` in `now` and demotes only `arr`:

```c
	uchar g;
...
/* hidden variable: */	uchar arr[2];
```

Current Rust does not yet emit `printm` transitions (`crates/spin-pangen/src/pant.rs:1437-1441` rejects it), so this is latent rather than an active corpus divergence. Once `printm` is supported, the reviewed read analysis would wrongly classify `g` as write-only and render the index as bare `g`.

Concrete faithful fix: for `Stmt::Printm(e)`, read only varref indices, not the base:

```rust
Stmt::Printm(e) => {
    if let Expr::Var(v) = e.as_ref() {
        reads_varref_indices(syms, ctx, v, reads);
    }
}
```

Keep `Stmt::Print { .. } => {}` unchanged; C suppresses `printf` argument reads by setting `realread=0` before `prargs`.

## Notes Checked

- The hidden scalar filter matches `chanaccess`: C covers `MTYPE/BIT/BYTE/SHORT/INT/UNSIGNED` at `Src/sym.c:667-672`; Rust matches those at `crates/spin-pangen/src/globals.rs:339-342`.
- `syms.globals()` excludes mtype constants and keeps mtype variables (`crates/spin-sym/src/lib.rs:262-281`), matching C's `ismtype` exclusion in the globals dump path.
- Explicit `hidden` and auto-hide are cleanly separated in the model but correctly joined at render time: C sets bit 1 for explicit hide at `Src/sym.c:281-284` and auto-hide at `Src/sym.c:676-680`; Rust joins `Vis::Hidden || meta.is_hidden(...)` at `crates/spin-pangen/src/putstmnt.rs:421-427`.
- G.3 marker constants are byte-identical to the C label comments: C emits `S_%.3d_0: /* 1 */\n`, `S_%.3d_0: /* 2 */\n`, and `%s: /* 3 */\n` at `Src/dstep.c:301`, `Src/dstep.c:334`, `Src/dstep.c:406`; Rust constants at `crates/spin-pangen/src/dstep.rs:37-41` preserve the exact marker strings and the existing format strings preserve spacing.
- The omitted `separate` / `has_code` / `deadvar` preconditions are acceptable for the current crate surface because there is no supported `separate` mode, no deadvar option, and embedded C is not represented in the generator. This should become an explicit guard when C code support lands, because C gates auto-hide on all three at `Src/sym.c:676-680`.

## Verdicts

- G.2: bug. Persistent lifetime is right, but `Mopup` must rewrite surviving `Special` values to 2.
- G.3: faithful.
- Hidden-variable auto-hide: bug in `printm` index read analysis; otherwise the core model is faithful for the reviewed supported statement classes.
