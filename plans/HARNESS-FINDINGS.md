# Harness Findings

Real bugs found by the strengthened test framework (fuzzers / metamorphic /
multi-seed / hand-written differential probes). Each entry is a genuine
**7-artifact mismatch on a VALID model** (the frozen oracle `Src/spin -a`
accepts it and emits a complete `pan.*`; the Rust port emits *different* bytes,
not a clean bail).

Per the harness charter these are **NOT fixed here** — production logic under
`crates/*/src` is owned by a concurrent process. This file is the append-only
log; a saved minimal repro + per-artifact diffs live next to each entry under
`tools/oracle/findings/<id>/`.

---

## 001 — `for (x in ARRAY)` fails to auto-hide the iterated global array

- **Found:** 2026-07-10, by the §6.B generator-fuzzer bring-up probes.
- **Status:** OPEN (real bug; not a documented deferral).
- **Repro dir:** `tools/oracle/findings/001-forin-array-hide/`
  (`model.pml` + `diffs.txt`).
- **Severity:** produces WRONG bytes (not a clean bail) on 4 of 7 artifacts
  (`pan.c`, `pan.h`, `pan.m`, `pan.b`).

### Minimal model (valid; oracle emits a complete verifier)

```promela
byte a[3];
active proctype P() {
	byte x;
	for (x in a) {
		a[x] = x
	}
}
```

### Symptom

The oracle demotes the global array `a` **out of the state vector** — it is
emitted as `/* hidden variable: */ uchar a[3];` and referenced bare (`a[...]`,
no `logval`, no `c_globals` dump). The Rust port keeps it in the vector
(`now.a[...]`, with `logval` + `c_globals`). Representative `pan.h` diff:

```
-/* hidden variable: */	uchar a[3];        (oracle: hidden)
+	uchar a[3];                            (spin-rs: in state vector)
```

and every `a[...]` in `pan.c`/`pan.m`/`pan.b` gains a spurious `now.` prefix on
the Rust side. See `diffs.txt` for all four artifacts.

### Root cause (read-only analysis; do NOT fix here)

The divergence is **specific to the array-iteration form** `for (x in a)`
(`for_index`'s *else* branch, `Src/flow.c:1022-1042`). Isolation table (oracle
vs. spin-rs auto-hide decision on `a`):

| model                                             | oracle | spin-rs |
|---------------------------------------------------|--------|---------|
| `for (x : 0..2) { a[x] = x }` (plain range)       | HIDE   | HIDE ✓  |
| `x=0; do :: x<=2 -> a[x]=x; x++ :: else break od` | HIDE   | HIDE ✓  |
| `a[0]=1; a[1]=2` (const index)                    | HIDE   | HIDE ✓  |
| **`for (x in a) { a[x] = x }`**                   | HIDE   | keep ✗  |

The frozen oracle's `for_index` array branch lowers `for (x in a)` to
`for (x : 0 .. (nel-1))` using the **constant** `leaf->sym->nel - 1`
(`Src/flow.c:1039-1041`) — it never references the array `a` itself (only the
loop body does). By contrast the channel branch (`Src/flow.c:980-1021`) *does*
emit `r`/`s` (receive/send) ops on the channel, so for a *channel* source the
access is real (and channels aren't scalar-auto-hidden anyway, so it's
harmless).

The Rust dead-variable read-collector conflates the two cases:

```
crates/spin-pangen/src/globals.rs:760
    ForRange::In(arr, _) => reads_varref(syms, ctx, arr, reads),
```

It unconditionally records a **read** of the `In(arr, …)` source. For the
channel form this is harmless; for the **array** form it over-reports a read of
`a`, so the `chanaccess` auto-hide (`Src/sym.c:665-680`) never fires and the
array wrongly stays in the state vector. Suggested fix (for the owning process):
only count the `In` source as read when it is a **channel** (matching the
oracle's lowering, which references the array's `sizeof`/`nel` — a compile-time
constant — not the array).

### Notes

- `for (structvar in CHANNEL)` (the corpus `for_example.pml` form) is byte-exact
  and unaffected.
- This is distinct from §3.9 (remote refs in `for`/`select` bounds, a documented
  clean-bail deferral). Here nothing bails; the port emits wrong bytes.
- The §6.B generator therefore avoids `for (x in array)` (an open bug, not a
  closed feature); it exercises `for (i : lo..hi)`, `select`, and
  `for (var in chan)` instead. A regression probe for this exact case lives in
  `crates/spin-pangen/tests/harness_probes.rs` (asserts the *current* divergence
  so it is noticed if it changes).
