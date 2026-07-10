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

---

## 002 — dead-variable resets not suppressed when embedded C is present (`has_code`)

- **Found:** 2026-07-10, by the §6.B generator fuzzer (`gen_fuzz.sh`).
- **Status:** OPEN (real bug; corpus-fit assumption baked into the port).
- **Repro dir:** `tools/oracle/findings/002-deadvar-reset-has-code/`.
- **Severity:** wrong bytes in `pan.m` (and `pan.t` `settr` fields / `pan.b` in
  larger models) for **any** model that mixes embedded C with a dead variable.

### Minimal model (valid; oracle emits a complete verifier)

```promela
proctype P(byte p) {
	byte l;
	c_expr { 1 };   /* sets has_code model-wide */
	l = 7;
	p = l           /* p is dead-after-write */
}
init { run P(0) }
```

### Symptom

The Rust `pan.m` emits a dead-variable reset for `p` that the oracle omits:

```
+		if (TstOnly) return 1; /* TT */
+		/* dead 2: p */
+#ifdef HAS_CODE
+		if (!readtrail)
+#endif
+			((P *)_this)->p = 0;
```

Isolation: **without** the `c_expr` line both sides match (the reset is correct);
**with** any `c_code`/`c_expr`/`c_state` (i.e. `has_code`) the oracle emits **no**
dead resets anywhere in the model, but the Rust side still emits them.

### Root cause (read-only analysis; do NOT fix here)

The frozen oracle gates the entire dead-reset loop on `!has_code`:

```
Src/pangen2.c:1537    if (deadvar && !has_code)
                      for (u = e->dead; u; u = u->nxt) { ... /* dead */ ... }
```

`has_code` is set model-wide by any `c_code`/`c_expr`/`c_state`
(`Src/pangen2.c:58`); when set, SPIN cannot prove a variable is dead (embedded C
may read it), so it disables the dead-variable dataflow optimization entirely.

The Rust emission site does **not** gate on `has_code`:

```
crates/spin-pangen/src/pant.rs:1359
    // deadvar is on, has_code is off for the corpus: emit the dead-var resets.
    let dead = &self.merge.get(eid).dead;
    for u in dead { ... /* dead */ ... }
```

The comment ("has_code is off *for the corpus*") is the exact corpus-fit
assumption the fuzzer is built to catch: the 78-model corpus has no embedded C,
so `has_code` is always false there and the missing gate never showed. Suggested
fix (owning process): skip the dead-reset loop when `facts.has_code`
(`ProcMeta`/`pant` already thread `has_code`), mirroring `pangen2.c:1537`. The
`dead` sets computed in `fsm.rs` can stay; only the *emission* must be gated (and
correspondingly the `settr`/backup accounting that assumes a reset was emitted).

### Notes

- Embedded C on its own (no dead var) is byte-exact — `stagek_oracle.rs`'s
  embedded-C probes have no dead-after-write locals, which is why they pass.
- The §6.B generator gates embedded-C generation behind `GENFUZZ_EMBEDDED_C=1`
  (default OFF) so the default fuzzer stays a clean zero-diff gate; turning it on
  reproduces this finding (a built-in non-vacuity lever).

---

## 003 — d_step first-statement `/* default <ntyp> */` only emitted for c_code

- **Found:** 2026-07-10, by the §6.B generator fuzzer.
- **Status:** OPEN (real bug; corpus-fit assumption).
- **Repro dir:** `tools/oracle/findings/003-dstep-putcode-default-token/`.
- **Severity:** a missing `pan.m` line for any `d_step` whose FIRST statement is
  a `printf`/`assert`/... (a type `putcode` handles via its `default` arm).

### Minimal model

```promela
init {
	d_step { printf("x\n"); skip }
}
```

### Symptom

Oracle `pan.m` emits `/* default 258 */` (258 = PRINT) for the d_step entry; the
Rust side omits the line entirely. `assert`-first d_steps show the same with
`/* default 257 */` (ASSERT). d_steps whose first statement is an assignment or
`skip` (which `putcode` cases explicitly) match on both sides.

### Root cause (read-only)

`Src/dstep.c:275-276` — `putcode`'s catch-all arm:

```c
default:
    fprintf(fd, "/* default %d */\n\t\t", s->frst->n->ntyp);
```

prints the first statement's **actual** bison token for every type it does not
special-case (PRINT, ASSERT, …). The Rust port hardcodes only the `C_CODE` token:

```
crates/spin-pangen/src/dstep.rs:189-193
    // default (dstep.c:275): ... A c_code first statement is the reachable case;
    // its token is `C_CODE`.
    write!(tm, "/* default {C_CODE_TOKEN} */\n\t\t").unwrap();
```

The comment ("A c_code first statement is the reachable case") is again a
corpus-fit assumption (embedded C was the only default-arm case the Stage-K
probes exercised). Suggested fix: emit `/* default {n} */` with the first
statement's real token (map each AST node kind to its bison token), for every
statement that reaches the default arm — not just `C_CODE`.

### Notes

- The §6.B generator therefore leads every `d_step` with a putcode-handled
  statement (assignment / skip / send / recv) so the default-arm path is not hit;
  a probe for `printf`/`assert`-first d_steps belongs in `stagek_oracle.rs`.

---

## 004 — non-active proctype uses header `priority N` instead of the run weight

- **Found:** 2026-07-10, by the §6.B generator fuzzer (24 of ~59 mismatches).
- **Status:** OPEN (real bug).
- **Repro dir:** `tools/oracle/findings/004-nonactive-proctype-priority/`.
- **Severity:** wrong `_priority` init (`/* was: N */`) in `pan.c` for any model
  where a **non-active** proctype carries a header `priority N` and is `run`.

### Minimal model

```promela
proctype P() priority 2 { skip }
init { run P() }
```

### Symptom

Oracle: `((P0 *)pptr(h))->_priority = priority; /* was: 1 */`
Rust:   `((P0 *)pptr(h))->_priority = priority; /* was: 2 */`

Only affects **non-active** proctypes with a header priority. `active proctype P()
priority 2` matches (header honored); a header-less non-active proctype matches
(both default to 1). Triggers regardless of `run` context (bare, in `atomic`,
with args, or repeated).

### Root cause (read-only)

The oracle sets `P->priority` on **every** `runnable()` call to that call's
weight — the last one wins (`Src/sched.c:47` `p->priority = weight`). A header
`priority N` is applied ONLY to an **active** proctype's auto-start
(`Src/spin.y:149` `runnable(rl, $9?$9->val:1, 1)`); a non-active proctype's
`P->priority` therefore comes from its `run` statement's weight (default 1 —
`run P()` with no `priority` clause), and the header value is dead. genaddproc
prints `(P->priority<1)?1:P->priority` (`Src/pangen1.c:1148`).

The Rust flow builder stores the header priority unconditionally:

```
crates/spin-flow/src/build.rs:48
    priority: if p.priority == 0 { 1 } else { p.priority },   // p.priority = header Opt_priority
```

so `pang.rs:245` (`/* was: {prio} */`) prints the header value even for a
non-active proctype. Suggested fix: for a non-active proctype, the emitted
priority must be the weight of its (last) `run`, defaulting to 1 — not the header
Opt_priority (which is only meaningful for `active` auto-start).

### Notes

- The §6.B generator therefore attaches a header `priority N` only to **active**
  proctypes (where it is honored); it still exercises `run P() priority N` for
  run-weight coverage. A dedicated probe belongs in `stagek_oracle.rs`.

---

## 005 — additional divergence classes surfaced by the generator fuzzer

- **Found:** 2026-07-10, by `gen_fuzz.sh` (embedded-C / for-in-array / priority /
  unless knobs OFF; findings 001-004 already steered around).
- **Status:** OPEN. These are **generator-output repros, not hand-minimized**
  (unlike 001-004) — saved as leads for the owning process.
- **Repro dir:** `tools/oracle/findings/005-additional-classes/` (`<class>.pml` +
  `<class>.diff`).

After steering the generator around findings 001-004, ~24% of valid generated
models still diverge, in several further classes. Each is a genuine
oracle-accepted (complete `pan.*`) model with wrong Rust bytes:

1. **`atomic` sub-sequence settr type (`atomic_remotevar_settr`).** A live
   proctype that reads a **remote variable** (`P0[1]:l1` in a `do` guard —
   distinct from §3.3's remote var in an `ltl {}`) sets `has_remvar` →
   `merger=0`/`dataflow=0` model-wide, which reshapes atomic handling. The oracle
   emits `settr(…,0,…,"sub-sequence"…)`; the Rust side emits
   `settr(…,2,…,"ATOMIC"…)` (wrong type field + label) for the atomic's
   sub-sequence transitions.

2. **`src_ln` / `reached` tables (`panc_srcln_table`).** Per-state source-line and
   reached-state tables in `pan.c` differ for some nested control-flow shapes
   (the state structure — pan.t/m/b — can still match, so only the debug/error-
   trail tables are affected). Includes the nested for/select degenerate case
   where the SAME control variable is reused (steered around in the generator).

3. **`unless` "bad hop" merge annotation (`unless_badhop`).** For some
   `unless`-with-goto/merge shapes the oracle emits a `// bad hop … <unless>
   looking for N -- merge …` note in the `pan.m` `//STATE` comment that the Rust
   side omits (the reachability/merge bookkeeping around an unless escape differs).

4. **`goto` / merge / reached counts (`goto_merge`).** Some models differ on a
   `goto S_NNN_0` target and the trailing `[-end-]` reached count (e.g. `- 7` vs
   `- 6`) — a control-flow merge/reachability divergence.

5. **`priority` active+run ordering (knob `GENFUZZ_PRIORITY=1`).** Beyond #004,
   when an **active** proctype is ALSO `run` explicitly, the `addproc` case order
   / `/* was: */` values can differ (the runnable-list ordering interaction).

### Harness handling

The §6.B generator gates the highest-noise open features behind opt-in knobs
(`GENFUZZ_EMBEDDED_C`, `GENFUZZ_FORIN_ARRAY`, `GENFUZZ_PRIORITY`,
`GENFUZZ_UNLESS`, all default OFF). Even with them off the remaining classes
above keep the default fuzzer from being a green gate, so `gen_fuzz.sh` /
`GEN_FUZZ_N` is wired as an **opt-in bug-finding lane** (default 0 in
`run-tests.sh`), not a blocking corpus gate — it becomes a green gate once
findings 001-005 are fixed in `crates/*/src` by the owning process.
