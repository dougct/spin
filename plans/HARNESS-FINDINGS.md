# Harness findings — real bugs surfaced by the differential test framework

Bugs in the Rust `spin -a` port found by running the C oracle (Spin 6.5.2) as the
source of truth against real-world / fuzzed models. These are **not** the no-corpus
§3.14–3.17 corners (those are in `REMAINING-WORK-PLAN.md`); they are genuine
divergences on valid input, each reproducible with a real model. None is fixed yet
— this is the prioritized backlog. The 78-model corpus is byte-exact, so every bug
here is a *shape the corpus does not cover*.

## Source: third-party HSF-SPIN corpus (`tests/thirdparty/albl`)

Baseline (`manifest.tsv`, vs the frozen 6.5.2 oracle): **27 MATCH, 0 MISMATCH,
0 RUST-BAIL, 8 ORACLE-REJECT** (the 8 ORACLE-REJECTs are genuinely invalid vanilla
Spin 6.5.2 input — uncommented prose headers, `atomic` inside `atomic`, `var in
multiple msg fields`, HSF-SPIN-specific syntax — so they are excluded, not bugs).
Every runnable albl model now MATCHes: bug classes A–F below are all FIXED (the
original baseline was 18 MATCH / 8 MISMATCH / 1 RUST-BAIL). Reproduce any one with
`tools/oracle/thirdparty_diff.sh <model> [-DN=.. -DM=..]`; the ratchet gate is
`THIRDPARTY_GEN=1 cargo test -p spin-pangen --test thirdparty_gen`.

### Bug A — `merge_in` (FSM incoming-edge count) wrong on a receive
- **Status:** FIXED 2026-07-13 (`crates/spin-pangen/src/fsm.rs` — the post-merger
  start-state override now resolves the body's first element with `huntele` (follows
  gotos), matching pangen5.c:737, so a body that opens with `goto S` forces S's real
  step's `merge_in = 1` instead of the goto's). Byte-exact on 2 probes
  (`stagek_oracle.rs::start_state_merge_in_matches_oracle`); `assertion.barlett.prm`
  now MATCHes.
- **Model:** `assertion.barlett.prm` (`-DN=2`), artifact **pan.m**.
- **Symptom:** the STATE comment `(merge_start:merge:nrbups - merge_in)` for
  `in?mr,ar` reads `(0:0:2 - 1)` in the oracle but `(0:0:2 - 5)` in Rust.
- **Root cause:** `merge_in = f->in` = the incoming-edge count of the state the step
  *departs from* (C `pangen5.c:270`; Rust `fsm.rs:729` `= st.incoming`). The Rust
  FSM over-counts incoming edges for that state (a do-loop/back-edge FSM-construction
  divergence). `merge_in` also feeds functional merge decisions (`pangen2.c:1690`,
  `:1820` `merge_mark`), so this is a latent functional bug, not just a comment.
- **C refs:** `Src/pangen5.c:266-270`, `Src/pangen2.c:1734-1736`. **Rust:** `fsm.rs`
  incoming-count construction + `fsm_merger`.

### Bug B — struct argument not expanded in a channel POLL `?[...]`
- **Status:** FIXED 2026-07-13 (`crates/spin-pangen/src/structexp.rs` — the struct
  expansion pass now recurses through expressions (`expand_expr`) and leaf-expands a
  poll `Expr::Recv`'s struct args like a recv, at any nesting depth). Byte-exact on 3
  probes (`stagek_oracle.rs::poll_struct_arg_expand_matches_oracle`); the giop trio
  now MATCHes.
- **Models:** `deadlock.giop.prm`, `ltl.giop.prm`, `assertion.giop.prm`
  (`-DN=2 -DM=3`), artifacts **pan.t + pan.m**.
- **Symptom:** oracle expands a struct poll arg into its scalar leaves —
  `savedmsg?[...,msg.mhdr.request_id,msg.mhdr.object_key,msg.mhdr.reply_status,
  msg.mhdr.forward_port]` — while Rust emits the bare struct name
  `savedmsg?[...,msg]`. (Send/recv struct-arg expansion is already ported; the
  *poll* `?[...]` path is not.)
- **Root cause:** C's `Expand_Ok`/`mk_explicit` struct-message expansion
  (`spin.y`, `structs.c:576`) is not applied to the poll-expression arg list.
- **Rust:** the poll `?[...]`/`??[...]` arg lowering in `structexp` / `putstmnt` recv-poll.

### Bug C — merge rendering diverges on large boolean expressions
- **Status:** FIXED 2026-07-13 (`crates/spin-pangen/src/comment.rs`). Root cause was
  NOT merge-chain grouping but the ternary conditional inside an ARRAY INDEX: C
  renders an index via `putstmnt` (putname's `cat3`), which spells the ternary `?`,
  while `comwork` spells it `->` (pangen3.c:432). The `postcon = … && px[procnr(i)]`
  line's `procnr(i)` ternary is an index → `?`. A per-thread `INDEX_DEPTH` flag (like
  C's global `terse`/`in_settr` renderer state) switches the ternary to `?` inside an
  index. Byte-exact on 3 probes
  (`stagek_oracle.rs::ternary_in_array_index_matches_oracle`); `deadlock.plc.prm` now
  MATCHes.
- **Model:** `deadlock.plc.prm`, artifacts **pan.t + pan.m**.
- **Symptom:** a merged transition's `postcon`/`precon` (huge `&&`/`||` trees over
  `i,j,B1,B3,…`) renders differently between oracle and Rust (diff deep inside the
  expression string). Needs a minimal reduction to pin whether it is
  parenthesization/precedence or a merge-chain grouping difference.
- **Rust:** merge chain (`fsm.rs`/`pant.rs`) + expr rendering (`putstmnt`/`comment`).

### Bug D — `logval` field-name leading-`_` not stripped for struct fields
- **Status:** FIXED 2026-07-13 (`crates/spin-pangen/src/pang.rs` — `strip_ptr_leaf`
  strips the leading `_`/digit run from the field LEAF of the LOGV display path only;
  the reference keeps `sp->name`). Byte-exact on 2 probes
  (`stagek_oracle.rs::logval_struct_field_strip_matches_oracle`); the pots trio's
  pan.c now MATCHes.
- **Models:** `ltl.invariant.pots2.prm`, `ltl.invariant.pots-connect.prm`,
  `ltl.invariant.pots-error.prm`, artifact **pan.c**.
- **Symptom:** oracle logs `logval("PhoneHandler:UserToSwitch_msg.id", …)`; Rust
  logs `"...UserToSwitch_msg._id"` — the leading `_` on the *field* display name is
  not stripped. C `do_var` LOGV strips a leading `_`/digit run from the printed name
  (`pangen1.c` `while (*ptr=='_'||isdigit(*ptr)) ptr++`, non-`old_scope_rules`); Rust
  applies the strip to the base var but not to struct-field leaf names.
- **Rust:** `pang.rs` `walk_struct_logv` / `do_var_logv` field-name emission.

### Bug E — `#if 0 /* dead link: */ #endif` blocks not emitted
- **Status:** FIXED 2026-07-13 (`crates/spin-pangen/src/pant.rs` `put_branch` —
  wraps an option settr in `#if 0 / * dead link: */ … #endif` when the option's
  `huntstart` start is a constant-false `'c'` guard with no `unless` escape,
  pangen2.c:2040-2068). Byte-exact on 3 probes
  (`stagek_oracle.rs::dead_link_option_matches_oracle`); the pots trio's pan.t now
  MATCHes (with Bug D, all three flip MISMATCH → MATCH).
- **Models:** the same `ltl.invariant.pots*` trio, artifact **pan.t**.
- **Symptom:** oracle emits `#if 0\n\t/* dead link: */\n#endif` placeholder blocks
  for dead transitions in the transition table; Rust omits them.
- **C refs:** the `settr` dead-link path in `Src/pangen2.c`. **Rust:** `pant.rs` settr emission.

### Bug F (RUST-BAIL) — `panic` on `fi;;` empty statement inside `d_step`
- **Status:** FIXED 2026-07-13. `needham.prm` now MATCHes (RUST-BAIL → MATCH).
  Two distinct fixes were needed (the second was masked by the parse panic):
  1. **Parser ASI** (`crates/spin-parser/src/lib.rs`): ported C's `yylex` same-line
     implied-semi rules — insert a SEMI after `else` (unless `;`/`->`/`fi` follows)
     and after `}` (unless a specific abut-list follows), matching spinlex.c:1919/1928.
     The doubled `;;` already collapsed via the existing multi-semi separator. This
     cleared the panic (`else k3(..)` and `k(x); k(x)` → `fi; ; if`).
  2. **d_step epilogue** (`crates/spin-pangen/src/dstep.rs`): `dested` now sets
     `LastGoto` only for a NEWLY-recorded goto target (dstep.c:40-48); two d_steps
     sharing a do-loop join both keep the `_m = …; goto P999` epilogue.
  Byte-exact on 5 probes (`stagek_oracle.rs::implied_semi_matches_oracle` +
  `dstep_shared_join_epilogue_matches_oracle`); corpus 78/78 gen + sim.
- **Model:** `needham.prm` (no defines).

## Notes
- Bugs B and D/E cluster by model family (GIOP, POTS), so a single fix each likely
  clears three MISMATCH rows.
- When a bug is fixed, its manifest row flips MISMATCH→MATCH; update
  `tests/thirdparty/albl/manifest.tsv` in a SEPARATE signed-off commit (ratchet).

## Source: §6.B generator fuzzer + hand-written differential probes

Found by `tools/oracle/genmodel_gen.py` + `gen_fuzz.sh` (random valid Promela
over the closed feature set) and metamorphic/hand-written probes. Repros live
under `tools/oracle/findings/<id>/`. Same charter: real 7-artifact mismatches on
VALID models; not fixed here.

## 001 — `for (x in ARRAY)` fails to auto-hide the iterated global array

- **Found:** 2026-07-10, by the §6.B generator-fuzzer bring-up probes.
- **Status:** FIXED 2026-07-13 (`crates/spin-pangen/src/globals.rs` — the read
  collector records the `for (x in src)` source only when `src` is a channel,
  matching C's two lowerings; an array source is not accessed). Byte-exact on 3
  probes incl. a read-in-body control (`stagek_oracle.rs::for_in_array_hide`).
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
- **Status:** FIXED 2026-07-13 (`crates/spin-pangen/src/pant.rs` — `Walk.has_code`
  gates the dead-reset loop, mirroring `deadvar && !has_code`; skipping cascades to
  pan.b via the bup counter). Byte-exact on 4 probes incl. special-1 backup + a
  no-code control (`stagek_oracle.rs::deadvar_has_code_gate_matches_oracle`).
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
- **Status:** FIXED 2026-07-13 (`crates/spin-pangen/src/dstep.rs` —
  `default_arm_token` maps each default-arm statement kind to its real bison token;
  tokens pinned to `y.tab.h`). Byte-exact on 5 probes covering
  printf/assert/printm/c_code/set_priority
  (`stagek_oracle.rs::dstep_default_token_matches_oracle`).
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
- **Status:** FIXED 2026-07-13 (`crates/spin-flow/src/build.rs` — a non-active
  proctype's `ProcEntry.priority` is now 1, not the header value; active proctypes
  keep the header via their parse-time auto-start `runnable`). Byte-exact on 5
  probes (`stagek_oracle.rs::nonactive_proctype_priority_matches_oracle`); also
  removes a latent sim divergence for run-started non-active proctypes.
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
- **Status:** ALL FIXED (2026-07-13). Classes #1 (atomic_remotevar_settr) and #4
  (goto_merge) via the nested-atomic flow port; #3 (unless_badhop) via the `nrhops`
  bad-hop note; #5 (priority active+run) via the finding-004 priority fix; **#2
  (panc_srcln_table) FIXED in Phase 3** via the for-increment `opt_marker` (see below).
- **Repro dir:** `tools/oracle/findings/005-additional-classes/` (`<class>.pml` +
  `<class>.diff`).

After steering the generator around findings 001-004, ~24% of valid generated
models still diverge, in several further classes. Each is a genuine
oracle-accepted (complete `pan.*`) model with wrong Rust bytes:

1. **`atomic` sub-sequence settr type (`atomic_remotevar_settr`).** FIXED
   2026-07-13. Root cause was NOT `has_remvar` per se but a NESTED `atomic` inside
   another atomic: C's `walk_atomic` converts it to NON_ATOMIC ("sub-sequence",
   atom 0, flow.c:1103) and `make_atomic` marks the DEEPEST last step as the
   boundary; the Rust flow kept it ATOMIC and left the deepest nested last's
   successor dangling. Fixed by porting `walk_atomic`'s conversion + reversing
   `loose_ends` iteration (outer-first) + recursing a nested NON_ATOMIC in the
   d_step `putCode`. Byte-exact on 4 probes
   (`stagek_oracle.rs::nested_atomic_matches_oracle`).

2. **`src_ln` table (`panc_srcln_table`).** FIXED 2026-07-13 (Phase 3,
   `crates/spin-flow/src/build.rs`). It was the `src_ln{tn}` entry for a for-loop's DO
   **loop-back `.(goto)` join**, diverging ONLY when the for-BODY contains a nested
   `do`/`if`: the nested loop's loop-back join took its `next_line` (the for's
   INCREMENT = for-head line) but the oracle stamps the for-body CLOSE `}` line.
   ROOT CAUSE (found by tracing, not the earlier "putsrc walk-order" hypothesis —
   seqno is unique, so it's the ELEMENT's line, not a keep-first race): C's `for_body`
   (flow.c:1053) appends the `var++` increment only AFTER the for-body sequence is
   CLOSED, so the last body statement was numbered against the for-body close line, not
   the increment. FIX: mark the synthesized increment with `opt_marker = end_line` and
   have `build_seq` honour `opt_marker` for the within-option next-line lookahead (the
   same mechanism `build_branch` already uses at option boundaries); the increment
   element itself keeps the for-head line. The earlier naive `next_line = end_line`
   regressed `for_select_example` because it also moved the FOR's OWN join; the
   `opt_marker` fix touches only the nested-body join. **Cleared 21 of the 22 remaining
   §6.B fuzzer mismatches (sweep 22→1; the 1 is δ).** Probe
   `for_nested_srcln_matches_oracle` (nested_do/nested_if/stmt_then_do/simple)
   byte-exact; corpus 78/78 (gen+sim), stagek 41/41.

   **2b. Two more `src_ln` line-stamping residuals (futexes mutexes) FIXED 2026-07-14**
   (commit b0dce93), both faithful ports of C's `nn` first-arg line-selection
   (main.c:1344, `if (s && s->fn) n->ln = s->ln`):
   - **printf line (drepper_mutex2).** `nn($3=STRING, PRINT, $5, ZN)` (spin.y:682) sets
     the print node's line from the format STRING, not the `printf` keyword — they differ
     for a printf whose `(` and string sit on different source lines. The port stamped the
     statement head line. FIX (`crates/spin-parser/src/stmt.rs`): `print_stmt` captures
     the STRING's line and publishes it via `nn_line` AFTER the args parse (the arg
     `expr()` calls overwrite `nn_line`), and `step()` treats `Print` as nn-headed
     alongside expr/assert guards. Probe `print_multiline_line_matches_oracle`.
   - **inline call-site join line (gustedt_mutex2).** C's `pickup_inline` splices an
     inline's opening `{` at the DEFINITION (`prep_inline` `#line dln`), but the if/do
     join PRECEDING the call is stamped by C's lookahead BEFORE `pickup_inline` switches
     `lineno`/`Fname` — so that join takes the CALL-SITE line/file while the block-wrapper
     element takes the def. The port's expanded-inline wrapper Step advertised the def as
     its `head_line`/`head_file` (what a preceding join reads via `build_seq`'s next-line
     lookahead), mis-attributing the join to the inline definition file+line. FIX: added
     `Step::head_file` (the file paired with `head_line`; `= file` for every step except
     an inline wrapper), gave the expanded wrapper a call-site `head_line`/`head_file`
     with def `line`/`file`, and made the flow join lookahead read `head_file`. The
     LABELLED inline case (`L: name(...)`, diskhead) goes through a separate
     `expand_stmt` path and is unaffected. Probe `inline_call_site_line_matches_oracle`.
   - Both verified byte-exact: corpus 78/78 (7 artifacts) + Stage J 78/78 + LTL fuzz
     1498/1500 + multi-seed sim 546/546. **Flip drepper_mutex2 + gustedt_mutex2 → MATCH;
     ALL 10 runnable futexes now MATCH (0 MISMATCH).** Manifest ratcheted (commit
     a03f614).

3. **`unless` "bad hop" merge annotation (`unless_badhop`).** FIXED 2026-07-13.
   `nrhops` now emits the inline `// bad hop … <unless> looking for N -- merge …`
   note (pangen2.c:1503-1509) when the merge chain hops onto an off-chain element;
   `MergeChain::bad_hop` now carries the ElId (was seqno) so the note can render the
   element's file/line/comment, and `comment_node` renders an `unless` element as
   "unless" (pangen3.c:528). Byte-exact on a probe
   (`stagek_oracle.rs::merge_bad_hop_note_matches_oracle`).

4. **`goto` / merge / reached counts (`goto_merge`).** FIXED 2026-07-13 by the same
   nested-atomic flow port (the `goto S_015_0` was the dangling deepest-last of a
   nested block inside an atomic, now wired by the outer-first `loose_ends`). All
   `pan.*` artifacts MATCH; only the gen.txt parse-warning echo remains (the
   documented Rust-captures-no-parse-warnings gap, not this bug).

5. **`priority` active+run ordering (knob `GENFUZZ_PRIORITY=1`).** RESOLVED
   2026-07-13 by the finding-004 priority fix. Re-checked directly (an active proctype
   with a header priority ALSO `run` explicitly, mixed with `active[2]` and a
   non-active proctype, each with its own run weight): the genaddproc `/* was: */`
   values and the Addproc case order all MATCH. Probe
   `stagek_oracle.rs::nonactive_proctype_priority_matches_oracle` (`active_and_run`
   case). The residual pan.c diffs still seen when the generator runs with priority
   ON are the OTHER open classes (#2 src_ln / merge on generated models), not #5.

### Harness handling

The §6.B generator gates the highest-noise open features behind opt-in knobs
(`GENFUZZ_EMBEDDED_C`, `GENFUZZ_FORIN_ARRAY`, `GENFUZZ_PRIORITY`,
`GENFUZZ_UNLESS`, all default OFF). Even with them off the remaining classes
above keep the default fuzzer from being a green gate, so `gen_fuzz.sh` /
`GEN_FUZZ_N` is wired as an **opt-in bug-finding lane** (default 0 in
`run-tests.sh`), not a blocking corpus gate — it becomes a green gate once
findings 001-005 are fixed in `crates/*/src` by the owning process.

## 006 — simulator diverges from `spin -n2` on `priorities.pml` (seed 2)

- **Found:** 2026-07-10, by the §6.E multi-seed sim gate (`SIM_SEEDS=2 cargo test
  -p spin-sim --test multi_seed_sim -- --ignored`).
- **Status:** FIXED 2026-07-13 (`crates/spin-sim/src/sim.rs`). ROOT CAUSE: under the
  new priority rules the sim disabled the atomic-stickiness continuation (gated on
  `!has_priority`) and re-picked after every step, so `init`'s startup `atomic { run
  A() priority 1; run A() priority 2; … }` was broken after the FIRST `run` — letting
  the priority-1 child run once before the priority-2 child pre-empted. C keeps the
  atomic continuation UNCONDITIONAL (sched.c:733) and instead applies a per-step
  `x_can_run()`/`pc_highest` PRE-CHECK (sched.c:695): a process that is no longer the
  highest-priority runnable one stops executing mid-atomic and the scheduler re-picks.
  Ported both: the continuation is no longer `has_priority`-gated, and a `prio_blocked`
  pre-check (`has_priority && !d_step && !x_can_run`) yields `None` so the None arm
  re-picks. Fixes priorities.pml at seed 2 AND seed 4; corpus_sim (seed 1) stays 78/78;
  full 7-seed sweep 541→543/546 (no regressions).
- **Repro (now MATCH):** `SIM_SEEDS=1,2,3,4,5,17,99 cargo test -p spin-sim --test
  multi_seed_sim -- --ignored --nocapture`.
- **REMAINING (separate, pre-existing):** `App.F.pftp.pml@seed3/4` and
  `p347.pftp.ses5.pml@seed5` still diverge — these models use NO `priority`, so this
  is a DIFFERENT sim-scheduling divergence (rendezvous/pftp path), not finding 006.
- **Phase 2 — FIXED 2026-07-13** (`crates/spin-sim/src/sim.rs`). ROOT CAUSE (found by
  the codex/gpt-5.5 instrumentation methodology — an instrumented copy of the C sources
  built OUTSIDE `Src/` logging every `Rand()` call, diffed against a matching port log):
  the RNG value stream was **byte-identical** for all 2657 oracle calls — NOT an
  extra/missing/reordered `Rand()`. The divergence was that `eval_sub` drew a **spurious
  `Rand()` for a do-loop break-target** (`ElNode::Break`) when it appeared as a candidate
  in a `complete_rendez` scan. C parses `break` as a `GOTO` (spin.y:625) but the break
  *target* is a distinct `BREAK`-ntyp element (flow.c:447); C's `eval_sub` has a `case
  '.'` that recurses during a rendezvous (run.c:233-235) but **no** `case BREAK`, so a
  break-target falls to the default statement path, is offered to `eval_sync` (accepts
  only a synchronous receive `'r'`), and returns `ZE` — **no recursion, no `Rand()`**
  (run.c:301-303). The port wrongly grouped `Break` with `Nop` (`.`) and recursed for
  both, drawing one extra `Rand()` per break-target rendez candidate and desyncing the
  scheduler's RNG position deep in the pftp run. FIX: split `ElNode::Break` from
  `ElNode::Nop` in `eval_sub` — `Break` during a rendezvous returns `None` (matching C),
  outside one passes through to `nxt` unchanged. Also moved `self.rvous = true` to the
  top of `complete_rendez` (before the start-point `Rand()`), matching C's `Rvous = 1`
  at sched.c:797. **Verified: `SIM_SEEDS=1,2,3,4,5,17,99` → 546/546 (was 543/546), zero
  regressions, corpus_sim seed-1 golden held.** The §6.E lane is now a **hard gate**
  (run-tests.sh step 7 `bad` on mismatch). Faithful port of C's mechanism (NO-HACKS);
  proven with the byte-identical Rand-stream diff, not corpus-fit.

### Phase-2 adversarial review (codex/gpt-5.5, 2026-07-13)

The review CONFIRMED the core `eval_sub` `Break`/`Nop` split is faithful (correct C
reading, non-rendez behaviour correct, the `self.rvous` move behaviour-neutral, no
corpus-fit). It raised three ADJACENT latent concerns — that the `Nop | Break` grouping in
`silent_moves`/`enabled_el` (and a poll-in-rendez recv-path claim) might diverge from C.
**All three were empirically NON-REPRODUCED** — 7 synthetic oracle probes (poll receive on
a rendezvous channel ×2, a `.` join with a blocked successor, a `break`-target as a live pc
+ `enabled()`, a rendezvous receiver that `break`s ×3 seeds) were **byte-identical** between
the port and the frozen oracle. Root reason: the port's `Nop`/`Break` variants are defined
over the PORT's own flow graph (spin-flow), where `huntele`/`silent_moves` collapse a
`.`/break-target before it can linger as a between-steps pc in the divergent way; the only
place a break-target lingers as a live candidate is the rendezvous scan, where the
`eval_sub` fix (this commit) is exactly what governs. The grouping is a behaviourally
equivalent simplification for all reachable states (byte-exact 78-model corpus + 546/546
seven-seed sweep + the probes), so it was NOT changed (correctness-first; no speculative
edit to shared functions without a reproducing case). Finding 4 (a stale `model.rs` comment
claiming `Break` is "identical to `Nop` in the simulator") was corrected.

## Source: §6.B generator-fuzzer CAMPAIGN (2026-07-13)

After findings 001-006, a scaled fuzzer sweep (`gen_fuzz.sh 25 1..6`, knobs OFF)
still showed **34/135 MISMATCH**. Triage found the bulk (~21) were the known
005 #2 `src_ln` debug-table class (deferred to the `putsrc` walk-order port) plus
**four NEW structural classes** (γ/α/β/δ below). γ/α/β are FIXED (byte-exact probes
+ corpus 78/78 held); the sweep dropped to 22 MISMATCH, of which 21 are 005 #2
`src_ln` and 1 is the open δ. Reproduce: `GEN_FUZZ_KEEP=1 bash
tools/oracle/gen_fuzz.sh 25 1 2 3 4 5 6`.

### 007 (γ) — remote-ref (CHECK2) step wrongly merged

- **Status:** FIXED 2026-07-13 (`crates/spin-pangen/src/fsm.rs`, commit 011c4b5).
  A `RLn: skip;` (`(1)` guard) that is the target of a remote `P[i]@RLn` ref was
  over-merged: the port opened a `merge_start` chain onto the successor, moving the
  seqno the `@label` comparison resolves to. C's `fix_dest` sets `CHECK2`
  ("treat as if global", flow.c:768) and `eligible`/`canfill_in` (pangen5.c:133/169)
  refuse to merge a CHECK2 step; the Rust merge analysis never received the set.
  Threaded pant's `collect_check2` into `MergeFacts::analyze`. Probe
  `remote_ref_merge_boundary_matches_oracle`.

### 008 (α) — nested atomic/block leaked its inner op's type into TPE

- **Status:** FIXED 2026-07-13 (`crates/spin-pangen/src/pant.rs`, commit b332d75).
  A nested `atomic { { c0 ?? _, _ } }` emitted the recv's `valTpe` (503) as the
  atomic's transition type-pair; the oracle keeps the default `2`. C's `cnt_seq`
  (pangen2.c:1055) recurses only into `f->sub` (branch options), NEVER into a nested
  atomic/d_step/block body. `cnt_seq` used `child_seqs` (descends into `Seq`);
  switched to `sub_seqs`. Probe `nested_atomic_tpe_matches_oracle`.

### 009 (β) — copy-poll receive statement missing its backup case

- **Status:** FIXED 2026-07-13 (`crates/spin-pangen/src/{pant,putstmnt}.rs`, commit
  44bcb9f). A copy-poll `ch?<…>`/`ch??<…>` with only const/eval fields got no pan.b
  case (settr 5th arg 0); the oracle emits an empty case (C's `any_undo` returns 1
  for any receive; the empty body comes from `undostmnt`'s `j==0 && val>=2` break,
  pangen4.c:68). Moved the condition from `any_undo` (dropped the whole case) to
  `undostmnt` (empty body, case kept). Probe `copy_poll_backup_case_matches_oracle`.

### 010 (δ) — d_step as an atomic-`if` option over-merges the convergence join — FULLY RESOLVED (M1+M2)

- **UPDATE 2026-07-14 (commit 3146b8c):** the documented minimal repro below (and the
  shapes around it) are now **FIXED** — 4 byte-exact probes
  (`stagek_oracle::dstep_atomic_if_merge_matches_oracle`), corpus 78/78, sim 7-seed
  546/546. ROOT CAUSE (pinned by instrumenting BOTH the C oracle and the port and
  diffing the merge-decision streams + `huntele` status bits — NOT the earlier
  "same edge, merge-chain decision" hypothesis, which was correct that the edge is
  shared but did not identify the driver): the port's flat `els[start..]` status-OR in
  `build_wrapper` set the outer `ATOM` bit on a nested `d_step`'s inner steps. C's
  `walk_atomic` does NOT (`case D_STEP: if (added) goto mknonat; break;`,
  flow.c:1108-1111 — a d_step inside a plain atomic is not descended), so its inner
  steps keep `D_ATOM|L_ATOM` (no ATOM). Because `huntele` stops only on `o & ATOM`
  (pangen1.c:1266), a d_step-inner step (no ATOM) collapses the if-convergence past the
  atomic boundary to the loop head, so C leaves that `.(goto)` a `merge_single`. With
  ATOM wrongly set the port's `huntele` stopped at the convergence, which was then
  eligible and got `build_step`-merged. FIX: fold the status-OR into a single-pass
  `walk_atomic` so the non-descent applies to the status bits too.
- **CORRECTION 2026-07-14:** an earlier revision of this note claimed the residual on
  `drepper_mutex3`/`3b` was still the `.(goto)` element-15 merge. That was a
  **stale-binary artifact** — `tools/oracle/thirdparty_diff.sh` reuses
  `target/debug/examples/dump_def` and only rebuilds it if MISSING, so ad-hoc script
  runs were comparing against a `dump_def` built BEFORE commit 3146b8c. With a freshly
  built `dump_def`, the `.(goto)` element-15 merge (pan.h/t/b) **is fixed** on
  drepper_mutex3/3b — they now differ **only on pan.m** (verified via the fresh cargo
  path). **FOOTGUN:** always `cargo build -p spin-pangen --example dump_def` (or use the
  `thirdparty_gen` cargo test, which rebuilds) before trusting `thirdparty_diff.sh`.
- **REAL RESIDUAL — RESOLVED 2026-07-14 (finding 011 family):** the pan.m
  goto-in-`d_step` divergence was diagnosed to the wrapper-body `extent` gap (see
  finding 011). Root cause: the port left `extent = None` on `atomic`/`d_step`/`{…}`
  wrapper bodies (C's `close_seq` freezes `extent = last` for every sequence), so the
  d_step emitter's `e == last` boundary never fired and it DROPPED the `goto <succ>;`
  before the successor label inside `unlock()`'s `d_step { fetch_dec(...); printf }`
  (drepper_mutex3's `goto S_056_0;`) — the SAME class as gustedt_mutex1/2's pan.m.
  M1's drepper_mutex3/3b closer and M2's gustedt closer had converged on finding 011;
  the single `build_wrapper` extent fix (commit bc8465b) closes both. **drepper_mutex3,
  drepper_mutex3b, gustedt_mutex1 → MATCH; gustedt_mutex2's pan.m cleared** (only its
  pan.c src_ln remains = finding 005 #2). Verdict-equivalent throughout (drepper_mutex3:
  351 states, 581 transitions, errors:0 on both). Manifest ratcheted in commit e3f43bf.

The original minimal repro (now fixed) and its pinning:

- **Status:** minimal repro FIXED (see UPDATE above); residual open. Original pinning:
  ```promela
  chan c1 = [0] of { int };
  active proctype P() {
    byte l2; bool l1;
    do
    :: (l2 <= 5) ->
      atomic {
        if
        :: (l2 > 1) -> skip;
        :: nempty(c1) -> d_step { l1 = 1 }
        :: else -> skip;
        fi
      }
    :: else -> break
    od
  }
  ```
- **Symptom:** the if-convergence `.(goto)` join is emitted GENERIC (casenr 1) by the
  oracle but the port sets `merge` on it (non-generic case) → NTRANS off by one,
  and (with an enclosing `for`) the for-increment `p1++` is wrongly dropped as dead.
  Affects **pan.t/m/b/h** on a model with a `d_step` option inside an `atomic`'s `if`.
- **Root cause (pinned, not yet fixed):** the d_step's inner-last element (`l1 = 1`,
  seqno 5) has an FSM edge to the outer if-convergence join (state 10), and the merge
  1st scan finds it eligible with an eligible target, so `build_step` recurses through
  the join and stamps `merge` on it (traced via `DBG_MERGE`). C ends up leaving the
  join generic (`merge_single`, not `merge`). The exact eligibility/edge difference
  vs C's `ana_seq`/`build_step` for a d_step-inner element needs C-side instrumentation
  to nail (both sides build the same `t->last->nxt = e->nxt` edge, so the divergence is
  in the merge-chain decision, not the raw FSM edges).
- **Severity:** **verdict-equivalent** — the generated verifier compiles, runs, and
  matches the oracle's verdict/state/transition/atomic-step counts (Stage-J checked on
  the minimal repro); the divergence is a redundant-vs-collapsed merge-table entry, not
  a semantic change. Deferred rather than hacked (NO-HACKS).
- **Trigger scope:** requires a `d_step` (NOT a plain block — a 2-stmt `{…}` option is
  byte-exact) as an option of an `if` INSIDE an `atomic`. The enclosing `for`/`do` is
  incidental. 1 of 135 fuzzer models.

## Source: Phase-3 adversarial review (2026-07-13, opus + codex/gpt-5.5)

Both reviewers independently confirmed the Phase-1/Phase-3 fixes (005 #2 `opt_marker`,
011, 012-label, harness) are FAITHFUL and could not break the main `opt_marker` fix.
Two additional findings surfaced (both PRE-EXISTING, not regressions):

### 012b — remote-VARIABLE referrer VAR_RANGES block (completion of 012)

- **Status:** FIXED 2026-07-13 (commit c330d9e). `body_refs_remote` (renamed) now also
  matches `Expr::RemoteVar`: a proctype/init whose only k-bumper is a remote-VARIABLE
  ref (`proc:var`) gets the empty `#ifdef VAR_RANGES` block, just like a remote label.
  C: `rem_var` (main.c:1444) interns the referenced var name in the referrer's scope.
  Verdict-equivalent (empty debug block). Probe cases `var`/`var_array`.

### 015 — `goto <label-on-a-for-loop>` targeted the for-init (VERDICT-FLIPPING)

- **Status:** FIXED 2026-07-13. **HIGH severity** — a missed-bug (false-negative) class,
  caught by the opus reviewer. `L: for (v : lo..hi) { … goto L }` resolved `goto L` to
  the for's `v = lo` INIT in the port, so the loop re-initialised every iteration and
  never terminated; the oracle resolves it to the do-loop HEAD (guard), so the loop can
  terminate. Concrete impact: `L: for(i:0..3){ i=7; goto L } assert(false)` — oracle
  reports the assertion (errors:1), the port explored an infinite loop and reported
  errors:0 (the bug was MISSED).
- **Root cause:** C's `for_index` `add_seq`s the `v=lo` init into the CURRENT sequence as
  a side effect, so the `for` STATEMENT is the DO node and a label/goto on the for targets
  the loop head. The port's `build_for_range` returned the init element as the for's entry,
  so `Stmt::Label` attached the label to the init. FIX (`crates/spin-flow/src/build.rs`):
  return the do-loop head (`build_branch`'s guard) instead of the init; the init is still
  appended first so fall-through runs it once.
- **Verified:** byte-exact on all 7 artifacts + verdict-equivalent (compile+run: errors:1
  both sides) + sim matches (both hit the assertion); corpus 78/78 (gen+sim); probe
  `goto_for_label_matches_oracle` (inside/after/no_goto). This is a genuine correctness
  fix to the compiled verifier, not just bytes.

## Source: Phase-1 adversarial review (2026-07-13)

The Phase-1 review confirmed γ/α/β faithful and unbreakable (~35 synthetic models,
each verified to fail when reverse-applied) and surfaced two PRE-EXISTING adjacent
byte-divergences (not caused by the γ/α/β commits):

### 011 — d_step with a nested-block first statement

- **Status:** FIXED 2026-07-13 (`crates/spin-pangen/src/{dstep,pant}.rs`, commit
  6338208). A `d_step { {…} }` whose FIRST statement is a nested `{…}` block emitted
  neither the inner statement's `IfNotBlocked`/guard nor a second `reached[]` block,
  and wrongly emitted `if (TstOnly) return 1` for the wrapper. C's `putcode` handles a
  `NON_ATOMIC` first statement by recursing `putcode(inner, justguards=1)` then falling
  through to a SECOND (outer) reached block, skipping TstOnly (dstep.c:216-219/285).
  Ported `just_guards` + a `Seq{Block}` guard-switch arm. Probe
  `dstep_nested_block_matches_oracle` (single/double/multi).
- **Sub-issue FIXED 2026-07-14** (`crates/spin-flow/src/build.rs`, commit bc8465b). The
  narrower shape `d_step { {…} stmt }` (a nested block FOLLOWED by another in-d_step
  statement) DROPPED the `goto S_00N_0;` C emits before the `S_00N_0:` label — the
  earlier framing ("redundant no-op goto") was BACKWARDS: C keeps it and the port was
  the one dropping it. Root cause: C's `close_seq` (flow.c:222) freezes `extent = last`
  for EVERY sequence, but the port set `extent` only for proctype bodies, branch
  options, and unless operands — never for `atomic`/`d_step`/`{…}` wrapper bodies built
  in `build_wrapper`. The d_step emitter reads a wrapper body's `extent` as the
  `put_code` recursion boundary (the `e == last` element after which it emits
  `goto <successor>`, dstep.c:344/416-421). Left `None`, that check never fired, so the
  recursion fell straight through to the successor (marking it done2, no goto). FIX:
  `build_wrapper` sets `body_seq.extent = body_seq.last`. `extent` is read only by the
  d_step emitter and the unless escape-attach path (workspace-wide), never by the sim or
  merge analysis — codegen-only. Probe `dstep_block_then_stmt_matches_oracle`
  (`dstep_block_tail`: block_then_stmt, two_blocks_then_stmt, stmt_block_stmt,
  nested_block_then_stmt, block_then_if). Flips futexes drepper_mutex3, drepper_mutex3b,
  gustedt_mutex1 → MATCH and clears gustedt_mutex2's pan.m (see below).

### 016 — d_step whose first statement is a bare `do` loop (empty guard)

- **Status:** FIXED 2026-07-14 (`crates/spin-pangen/src/dstep.rs`, commit 6aff851). A
  `d_step { do … od; … }` (a bare `do` as the FIRST statement) emitted an EMPTY guard
  prefix, so the blocking do-headed d_step was generated as always-enabled
  (verdict-affecting). C's `putcode` guard switch has a `case '.'` (dstep.c:227-235):
  when the first element is the loop-back `.` join and its successor is a `DO`, C emits
  the loop-entry executability guard `if (!(<CollectGuards on the DO branch>)) continue;`
  — exactly the IF-first case, but collected off `s->frst->nxt` (the DO after the join).
  The port's guard-prefix `match` handled `Branch{If}` but had no `Nop`→`Branch{Do}`
  arm, falling to the `_ => {}` catch-all. FIX: added the `Nop` arm guarded on
  `nxt == Branch{Do}`, calling `collect_guards` on the DO branch. A `.` NOT followed by
  a `DO` still emits nothing (matches C). `for`/`select` as the first d_step statement do
  NOT trip this (their synthesized `var = lo` init precedes the do-loop, so `frst` is an
  ASGN). **Pre-existing, independent of finding 011** — found by BOTH finding-011
  adversarial reviewers (confirmed `current == parent` for the do-first shape). Latent
  (no corpus model uses it). Probe `dstep_do_first_guard_matches_oracle`
  (`dstep_do_first`: do_then_stmt, do_only, do_multi_guard, for_first_control).
- **Note (deferred, low severity):** reviewer 2 flagged that the port's `/* ';' */`
  fall-through check sits AFTER the match arm (runs for branch elements too) vs C's
  inside `if (!e->sub)` (leaf only); neither reviewer could construct a divergence — left
  as-is with this note. Also latent: `L: d_step {…} unless {…}` (C `close_seq` nottop=7)
  currently bails to empty output, so it is not yet a live `extent` gap.

### 017 — write-only global passed as an inline ARG is over-hidden

- **Status:** FIXED 2026-07-15 (M5, commit d7c50f7). C marks the actual accessed at the
  call site via `trapwonly` (`hidden|=128`, main.c:1306) — even when the body ignores the
  parameter — and EVERY variable in the actual expression counts (`foo(g+h)` → both).
  Ported by capturing the inline-actual variable names during expansion (`spin-parser`,
  stored in a new `Program.1` set + a reusable `spin_ast::visit_expr_vars`) and seeding
  `hidden_globals`' read set with them (both the engine and `ProcMeta` `now.`-prefix
  paths); `.1` is preserved through `claims`/`forsel` lowering. Probe
  `inline_actual_read_matches_oracle` (6 shapes incl. nested inline). Corpus 78/78
  gen+sim. (A const actual WRITTEN by the body — `foo(3){a=1}` → `3=1` — is an oracle
  syntax error; the port's leniency there is a documented invalid-input corner.)
- **Was:** OPEN (documented 2026-07-14), **latent, verdict-equivalent** — a distinct
  dead-var / auto-hide mechanism, NOT line-stamping. Surfaced by BOTH M3 adversarial
  reviewers as an out-of-scope observation while testing the inline-line fixes.
- **Symptom:** a global that is WRITTEN only through an inline body (passed as the inline
  ARGUMENT) and never read elsewhere is kept in the state vector by the oracle
  (`now.g`, with `logval`/`c_globals` dump) but the port AUTO-HIDES it (bare `g`, dropped
  logval + c_globals line). Diverges on pan.c (iniglobals/c_globals), pan.h (state
  vector), pan.m. Reproduces single-file (not #include-specific).
- **Characterized (2026-07-14):** `inline foo(a){d_step{a=1;a=2}} byte g; active
  proctype P(){ foo(g); skip }` → oracle `now.g`, port `g` (MISMATCH). Controls that
  MATCH: a DIRECT write-only global `d_step{g=1;g=2}` is hidden by BOTH; a global also
  READ (`assert(g==2)`) is kept by BOTH. So the trigger is specifically **passing the
  global as an inline actual parameter** — C counts that as an access (its `IArg`/
  `setaccess` handling marks the actual accessed at capture/expansion), the port's
  read-collector does not.
- **Severity:** verdict-equivalent (a genuinely-dead var's value never affects behavior,
  so hiding vs keeping is behaviour-neutral) but wrong bytes; the port hides MORE than C,
  shrinking the state vector. Faithful fix = count an inline actual parameter varref as
  an access in the port's dead-var analysis (mirror C's `setaccess` on the captured
  actual). Deferred to a dead-var slot (M5 no-corpus corners) — a separate mechanism
  from the finding-005 #2 line-stamping M3 closed.

### 019 — struct FIELD scalar/array default init dropped

- **Status:** FIXED 2026-07-15 (M5, commit 0acb7e7). Surfaced while probing M5.1c.
- **Symptom:** a typedef FIELD with a scalar/array default (`typedef T { byte x = 3 }`,
  `byte a[2] = 5`) had its default dropped by the port's struct startup init — `foo.x = 0`
  where the oracle emits `foo.x = 3` (a scalar) / a `for (l_in…) foo.a[l_in] = 5` broadcast.
  Both generator (`walk_struct_iniv`) AND simulator (lazy field cells) affected. Fails at
  top level too (unrelated to inline/no-code); a distinct pre-existing bug.
- **Root cause:** `spin-sym` `lower_fields` (structs.rs) discarded every non-chan field
  init ("layout-irrelevant"); C's `ini_struct` copies the field's `Symbol.ini` per instance.
- **Fix:** capture a non-chan field's `scalar_init` on `Field`; forward it in
  `walk_struct_iniv` (`do_var_iniv`); carry it to the leaf via `RefInfo.scalar_init` so the
  sim's `ensure_field_cell` initializes the cell (scalar broadcast; `{list}` per element).
  Field defaults are const-exprs (a global-referencing default fatals), rendered verbatim
  (`(2+3)`). Probe `struct_field_default_matches_oracle` (7) gen + sim seeds 1-3. Corpus
  78/78.

### Invalid-input lenience corners (documented; DoC item 4 is VALID input only)

The port ACCEPTS several shapes the oracle REJECTS. Classified as invalid-input lenience
(not byte gaps); the §6.B fuzzer never emits them. **M7.5c CLOSED the labelled ones
below (the port now REJECTS them faithfully); the remainder stay documented lenience.**

CLOSED by M7.5c (2026-07-17):
- **§3.10 undefined-label `goto`:** `goto NOWHERE` → oracle `Error: undefined label`.
  Now surfaced from `FlowGraph::fatal` (shared flow, C `get_lab(n,1)`, flow.c:688), so
  BOTH `spin -a` (→ `Err(Error::Fatal)`) and `spin -n` (→ the same stderr fatal) reject.
  A valid FORWARD `goto L; L: skip` still matches (labels resolve before the check).
- **§3.10 remote `proc@BADLABEL`:** oracle `Error: unknown labelname` (remotelab,
  sched.c:1133). Now rejected in `generate` via `ProcMeta::remote_label_defined`
  (`find_lab`'s deferral, unblocked once `generate` grew an error path).
- **§3.16 empty block `{ }`:** oracle `syntax error saw ''}' = 125'`. Now rejected in
  the parser (`body_end_loc`) — the grammar has no empty-`sequence` production, so every
  brace body (proctype/init/never/block/atomic/d_step/for) needs ≥1 step.
- **hidden channel / non-global:** `hidden chan c` → oracle `cannot hide channels`;
  `hidden` local → `cannot hide non-globals` (dohidden, pangen1.c:864). Now rejected in
  `generate` (`pang::check_fatals`).
- **array / struct-with-array proctype parameter:** `proctype Q(byte a[2])` → `array in
  parameter list`; `proctype Q(T x)` with an array field in `T` → `hidden array in
  parameter` (genaddproc, pangen1.c:1170). Now rejected in `generate`
  (`pang::check_fatals`), matching C's LIFO `ready`-list order for multi-bad models.

Probe: `stagek_oracle::invalid_input_fatals_match_oracle` (14 shapes) +
`sim_integration::undefined_label_goto_fatal`.

STILL documented lenience (out of M7.5c's named scope — distinct mechanisms):
- **§3.15 nested array `= {list}`:** `{ byte a[N] = {c0,c1} }` at non-init_ok →
  oracle `non_fatal` "cannot use an array list initializer here" (pangen2.c:3170). Port
  accepts. (At the top level, `= {list}` is valid and byte-exact.)
- **inline actual written by the body via a const:** `inline foo(a){a=1}; foo(3)` → `3=1`
  → oracle `syntax error saw 'operator: ='`. Port accepts.
- **jump into a d_step sequence** (`goto` into a d_step; flow.c:94), **no runable
  process** (a model with no active proc / `run`), **`else` combined with i/o** (D4,
  → M7.5d), **`cannot use var in multiple msg fields`**, **label placed incorrectly**
  (a label inside an atomic/block referenced from outside; flow), **`break` outside a
  loop** (`misplaced break statement`, break_dest, flow.c:830 — a distinct flow-time
  fatal; closing it conflicts with the goto-LIFO overwrite, so left as a follow-up) —
  surfaced by the §6.B fuzzer's oracle-rejected models / the M7.5c reviews; each is a
  distinct invalid-input corner, not one of M7.5c's four named cases.

> **These are tracked as Tier-1 work items W1–W8 in
> [`PENDING-WORK.md`](PENDING-WORK.md)**. **CLOSED (2026-07-20):** W1 `break`
> outside a loop (`break_dest`, flow.c:830 — `spin-flow` `break_fatal`, rejects `-a`
> + `-n` byte-exact), W3 no-runable (`pang::no_runable_fatal`, pangen2.c:675), W4
> recv double-scalar-store (`pang::recv_dup_fatal`, pangen2.c:2923), W7 remote LABEL
> ref inside a d_step (`pang::remote_in_dstep_fatal`, `filterbad` dstep.c:130 — also
> **closes the §3.9 residual** and the whole for/select/assert/print family). W8 is
> NOT a gap (the oracle accepts array-of-struct messages). Still OPEN: W2 const
> inline-actual, W5/W6 "label placed incorrectly". The single-occurrence array
> `={list}` warning is byte-exact (M7.5a/M7.5d); only the multi-occurrence
> count/order remains (W16).

### 018 — `unless` escape-clause I_GLOB via walk-time `mark` instead of persistent `mark_seq`

- **Status:** FIXED 2026-07-14 (`crates/spin-pangen/src/{pant,putstmnt}.rs`, commit
  5fba06b). Surfaced by the M4 knobs-ON §6.B campaign (`GENFUZZ_UNLESS=1`): the sole
  pan.t-only MISMATCH class (6 of 17), independent of the d_step×unless bail.
- **Symptom:** an `unless` escape clause whose NORMAL body is a global-referencing
  `atomic` emitted its escape leaves' `settr` `Global_ref` (I_GLOB) as 1 where the oracle
  emits 0 — e.g. an escape guard reading only a LOCAL (`{ (l1>=11) -> skip }`), and the
  collapsed `(1)` / `.(goto)` join. Minimal repro:
  `short g0; active proctype P(){ short l1; { atomic { g0=1; g0=2 } } unless { (l1>=11) -> skip } skip }`.
- **Root cause:** the port modelled C's `I_GLOB` as a walk-time boolean (`PutCtx::mark`,
  set true while emitting a global-referencing atomic body). `put_escp` walks the escape
  via `put_seq` *during* the enclosing atomic-body walk, so the escape leaves inherited the
  still-set `mark`. A naive reset (set `mark` false in `put_escp`) then FLIPPED the mirror
  case (drepper/gustedt shapes): a genuine marked atomic-body element (`(1)`/`.(goto)` do-loop
  join) swept into the escape's `put_seq` walk via nxt-chain sharing lost its mark → glob 0
  where the oracle has 1. The walk-time flag is fundamentally emission-order-dependent.
- **C mechanism:** `I_GLOB` is a PERSISTENT status bit set by `mark_seq` (pangen2.c:2121),
  called from `put_sub` (pangen2.c:1199-1202) for every ATOMIC/D_STEP body that `scan_seq`s
  true. `mark_seq` recurses into nested atomic/d_step/non-atomic bodies and `f->sub` (branch
  options / `unless` operands) but NEVER `f->esc`. So an escape whose `unless` sits at top
  level keeps I_GLOB 0 (never reached by `mark_seq`), while an `unless` nested inside a marked
  atomic inherits I_GLOB 1 via `f->sub` — matching the oracle in BOTH directions.
- **Fix:** port C's persistent `mark_seq` bit as a `Walk::iglob` set and read it for the
  settr `g` flag at every I_GLOB site (leaf, branch head/option, atomic/d_step head) instead
  of the walk-time `ctx.mark()`. Corpus 78/78 on all 7 artifacts; probe
  `unless_escape_iglob_matches_oracle` (4 shapes, both directions: escape glob 0 at top
  level, glob 1 nested in a marked atomic via `f->sub`). Knobs-ON campaign (40×8): 17 → 11
  MISMATCH (the remaining 11 = the d_step×unless bail, steered in the generator, commit
  5fde48e); after steering, 299/299, 0 MISMATCH.
- **Review follow-up (2026-07-15, commit 611acb9):** the codex adversarial review flagged
  two faithfulness gaps in the first cut (both latent): (1) `scan_seq` stayed walk-mark-
  dependent (C's `has_global`, pangen2.c:2267, is a pure node predicate) so a nested atomic
  inside a marked one could skip the goto-escape mark-down; (2) the `mark_seq` set was
  PRECOMPUTED, and its `scan_seq` mutated the persistent `check3` (via `seq_has_el`) before
  real codegen, perturbing later goto-escape decisions. Both fixed at the root by REMOVING
  the precompute and marking INLINE during the walk (`put_sub`/`put_dstep` call
  `mark_seq_into` on each `scan_seq`-true body as they reach it — exactly C's `put_sub`
  timing, pangen2.c:1199-1202) and making `scan_seq` mark-free (`has_global_nomark`). The
  now-dead walk-mark machinery (`PutCtx::mark`/`set_mark`/mark-carrying `has_global`,
  `mark_iglob`/`drive_mark`) is deleted (net −107/+48). Re-review verdict: FAITHFUL.

### 012 — remote-ref referrer VAR_RANGES block

- **Status:** FIXED 2026-07-13 (`crates/spin-pangen/src/pang.rs`, commit b94bbac). A
  proctype/init referencing a remote label (`proc@label`) with no other k-bumper omitted
  the empty `#ifdef VAR_RANGES\n#endif` block in its proc-init. C's `rem_lab` interns
  `_p` in the referrer's context (bumps `dolocal`'s `k`); added `body_refs_remote_label`
  to the k disjunction. Semantically inert (empty debug block). Probe
  `remote_ref_referrer_var_ranges_matches_oracle`.

## Phase-1 campaign summary (2026-07-13)

Scaled `gen_fuzz.sh 25 1..6` (knobs OFF): **34 → 22 MISMATCH** (Phase 1), then **22 →
1 MISMATCH** (Phase 3). Fixed: γ (007), α (008), β (009), 011, 012 (Phase 1) + 005 #2
`src_ln` for-increment `opt_marker` (Phase 3, cleared 21 of the 22) — each byte-exact
with a synthetic-oracle probe, corpus 78/78 (gen+sim) + Stage-J 78/78 + third-party
27 MATCH held throughout. The Phase-1/3 sweep reached 134/135 (sole remaining = 010δ).
**UPDATE (M4, 2026-07-14):** 010δ closed (M1) → default-knobs sweep = **135/135**; the
knobs-ON campaign (all `GENFUZZ_*` on) then surfaced + closed finding 018 (unless-escape
I_GLOB) and steered the generator around the d_step×unless documented bail → **299/299,
0 MISMATCH** over 8 seeds. The §6.B lane is now a **HARD GATE** in `run-tests.sh` step 6
(WARN→bad), knobs-ON by default; a deliberate perturbation is caught.

## Source: third-party futexes corpus (`tests/thirdparty/futexes`, added 2026-07-13)

`~/modelcheckingfutexes` — Promela models of futex-based synchronisation primitives
(Drepper/Gustedt mutexes, condition variables, a shared `futex.pml` spec). Copied to
`tests/thirdparty/futexes/` (all `#include` fragments co-located so cpp resolves them
relative to the model dir) and wired into the same ratchet (`thirdparty_gen` now
auto-discovers every `tests/thirdparty/<corpus>/manifest.tsv`). Current
(`-DNUM_THREADS=2`): **10 MATCH, 0 MISMATCH, 0 RUST-BAIL, 6 ORACLE-REJECT** (the 6
ORACLE-REJECTs are the `#include` fragments — no proctype/init, so no pan.c standalone).
Every runnable futex model now MATCHes (original baseline was 6 MISMATCH / 4 RUST-BAIL:
findings 013/013c/014 + the 005#2 residual all FIXED, M1–M3). Repro:
`tools/oracle/thirdparty_diff.sh tests/thirdparty/futexes/<model>.pml -DNUM_THREADS=2`.

### 013 — inline `#line` compaction + missing `ELSE_IN_GUARD` (MISMATCH)

- **Status:** c1 + c2 FIXED 2026-07-13 (commits c2b99fa, b4f1f25). The framing in
  cause 1 below was BACKWARDS — the port's larger line was the true one; C COMPACTS.
  1. **c1 — inline `#line` compaction** (`crates/spin-lexer/src/lib.rs`). When a large
     `#if`-elided region sits INSIDE an inline body, cpp emits a `# <n> "file"` resync
     marker (not blank lines). C's `prep_inline` raw-captures the body and STRIPS every
     such marker (spinlex.c:1274 `p--; do_directive`), so at re-lex the body's line
     numbers count CONTINUOUSLY across the elided gap (COMPACTED, `-35` = the elided
     line count for futex_wake's `#if NUM_THREADS > 2`), while the main `lineno` (call
     site, outside the body) keeps resyncing to the true line. The port honoured the
     marker everywhere, so the body's post-elision statements got the true (larger)
     line. FIX: a `marker_jump` offset scoped to the inline body (a dual counter) —
     `self.line` stays true; a token inside a body carries `self.line - marker_jump`.
     Probe `inline_line_compaction_matches_oracle`.
  2. **c2 — `ELSE_IN_GUARD` pan.h define** (dstep.c:262-270). A `d_step` whose guard is
     an `else` makes C emit `#ifndef ELSE_IN_GUARD …`. Detected as a pre-pass
     (`dstep::model_has_else_in_guard`), emitted in `panh::states`. Probe
     `else_in_guard_matches_oracle`.
- **Result:** c1 + c2 flip **drepper_mutex1 → MATCH**. `drepper_mutex2` and
  `gustedt_mutex1/2` still MISMATCH on SEPARATE residual sub-findings (a mutex2 off-by-one
  `src_ln` that is PRE-EXISTING — the c1 hunk shrank around it but did not touch it; and
  the gustedt goto-to-next-line, which was finding 011's `d_step { {…} stmt }` sub-issue).
  UPDATE 2026-07-14: finding 011's extent fix (commit bc8465b) flips **gustedt_mutex1 →
  MATCH** and clears **gustedt_mutex2's pan.m** (its pan.c src_ln = finding 005 #2
  remains); `drepper_mutex3/3b` (finding 013c below) are now **MATCH**.

### 013c — merged `.(goto)` backup-id on drepper_mutex3/3b (== finding 010 δ)

- **Status:** CLOSED 2026-07-14 — `drepper_mutex3/3b` are now byte-exact on all 7
  artifacts (MATCH). This was a COMPOUND divergence: the pan.h/t/b `.(goto)` backup-id
  shift was finding 010 (δ), fixed by the `walk_atomic` status-bit fix (commit 3146b8c);
  the residual pan.m goto-to-tail was finding 011, fixed by the wrapper-body `extent`
  fix (commit bc8465b). The historical root-cause note below (a hypothesised FSM
  build_step-recursion change) was NOT the actual fix — kept for the record. Manifest
  ratcheted in commit e3f43bf.
- **Historical (pre-fix) analysis, verdict-equivalent throughout.** Affected
  `drepper_mutex3/3b` (the `atomic { if :: old_value==2 :: else -> assert; xchg fi }`,
  where `xchg` expands to a d_step). The if-convergence `.(goto)` join is emitted GENERIC
  (`settr(…,1,0,…)`, casenr 1) by the oracle but the port sets `merge` on it
  (`settr(…,8,8,…)`, a real backup-id), shifting `_T5/_T2/NTRANS` by 1 across pan.h/t/m/b.
- **Root cause (PINNED via C `MERGELOG` instrumentation, 2026-07-13):** C's FSM_MERGER
  1st scan makes the `.(goto)` a `merge_single` — `SCAN1 seqno=16 -> merge_single to=42
  (target not eligible)` — because its target (state 42) is a `DO`, which `eligible()`
  vetoes (pangen5.c:142). `merge_single` uses `put_el`'s GENERIC case (pangen2.c:1897
  only checks `merge`/`merge_start`), i.e. the `1,0` placeholder. The PORT instead
  reaches the `.(goto)` via `build_step` RECURSION from the d_step's inner-last element
  (`BUILD_STEP st=12 seqno=12 to=16` → `build_step(16)` → merge=42): the port's FSM
  exposes a d_step's inner elements as chainable states with an edge into the outer
  convergence join, while C treats the d_step as one atomic transition whose inner
  element has no such chainable edge — so C never `build_step`s into the join and it
  stays `merge_single`.
- **Severity:** **verdict-equivalent** — the generated verifier compiles, runs, and
  MATCHES the oracle's verdict/state/transition counts (`drepper_mutex3`: 351 states,
  581 transitions, errors:0 on BOTH). The divergence is a redundant-vs-collapsed merge
  entry, not a semantic change.
- **Deferred (NO-HACKS):** the faithful fix is an FSM-construction change so a d_step's
  inner-last element does not present a chainable edge into the outer convergence join
  (or the merge analysis treats d_step-inner elements as C's single-transition d_step
  does). That is shared by every model with a d_step, so it must not regress the
  byte-exact 78-model corpus; it needs its own careful port + probe rather than a
  corpus-fit patch. Same class and fix as finding 010 (δ).

### 014 — condvar forward inline refs (RUST-BAIL) — FIXED

- **Status:** FIXED 2026-07-13 (commit 5db7e0e). `condvar1/2/3/4` RUST-BAILed because
  the Rust parser panicked (`expected '}', found Char('(')`) on a FORWARD inline
  reference: `cv_wait` calls `mutex_unlock`/`mutex_lock` defined in a LATER
  `#include "condvar_harness.pml"`. C stores inline BODIES as raw text and re-lexes at
  CALL sites, by which time every inline exists; the port parses bodies eagerly. FIX:
  `prescan_inline_names` lexes the source once and pre-declares every `inline <NAME>`
  before parsing, mirroring C's call-time visibility. With c1+c2 (condvars also
  `#include futex.pml`) this flips **condvar1..4 → MATCH**. Probe
  `forward_inline_ref_matches_oracle`.

## M6 — simulator findings (2026-07-15)

M6 targeted the `spin -n` simulator (not the generator), so its findings live with
the sim docs; recorded here for a complete backlog. All FIXED or DOCUMENTED; gates
green (corpus_sim 78/78, multi-seed 546/546 + 780/780, sim_fuzz 1200/1200 widened).

- **enabled()/pc_value() outside a never claim** (FOUND_DIVERGENCES2) — FIXED
  (M6.1): live value + one-time parse-time warning. See that file / `REMAINING-WORK`.
- **§3.17 nested initialized chan decl warning** — FIXED (M6.2, ported byte-exact).
- **§3.11 remotelab wrong-proctype** — DOCUMENTED (error/invalid input; REMAINING-WORK §3.11).
- **D1 `%c`>=128 raw byte + `%c` zero-low-byte drop; D2 `%x`/`%o` 32-bit** — FIXED
  (M6.x). **D3** already-fixed (verified). **D4 `else`+i/o diagnostic** — DOCUMENTED
  (needs the parser lookahead `saw '<tok>'` suffix). See `FOUND_DIVERGENCES.md`.
- **M6 adversarial review** (opus + codex/gpt-5.5) found + fixed 3 byte-divergences:
  `%c` zero-low-byte (C sprintf/strcat NUL terminator, run.c:556/575); declaration
  SCALAR-initializer warning scan (spin.y:460); initial-process local-initializer
  `run_lst`/`nproc` timing (C `setlocals` before `run_lst` link, sched.c:74).

## M7.5b — nested struct-array field findings (2026-07-17)

- **Two-phase struct-field Nid** — FIXED (M7.5b). `struct_field_chan_nids` was
  single-pass; C's `ini_struct`/`cpnn` (structs.c:313) assigns Nids to all DIRECT
  chan fields FIRST, then recurses. Latent for the corpus (no model mixes a direct
  chan after a nested-struct chan); the un-bail exposed it. qid path stays walk-order.
- **Sim struct chan-field dump** — FIXED (M7.5b). A struct's chan field is dumped as
  its queue (`doq`, mesg.c:738), not a scalar; queues materialize eagerly on first
  touch of ANY field (C `ini_struct`) and at dump time for never-touched globals
  (C `dump_struct`→`ini_struct`, structs.c:489). Both pre-existing latent sim gaps.
- **M7.5b adversarial review** (opus-4.8 + codex): both independently found the
  never-touched-global-struct queue omission → FIXED (commit "M7.5b review (codex)").
  Opus also flagged a stray committed `rerr.txt` (removed via amend) and the item below.
- **Send-arity lenience (sim, invalid input) — DOCUMENTED, DEFER to M7.5c/d.** For
  `chan m2 = [2] of {int}` (ONE field), `m2!3,4` sends too many params: C's generator
  rejects it (`too many pars in send`) and C's *simulator* truncates the queued
  message to `[3]`, while the port keeps `[3,4]`. Pre-existing, unrelated to structs
  (send/recv arity vs the declared message signature). Faithful fix = validate send
  arity against `q_flds` and truncate/reject like C. Surfaced during the M7.5b review.

## M7.5c — faithful fatals for the invalid-input corners (2026-07-17)

The port used to emit a plausible-but-wrong pan.c (or bail to partial artifacts) on
several inputs the oracle `fatal()`s on. M7.5c makes the port REJECT them, matching the
oracle (which writes NO artifacts). New `Error::Fatal(msg)` variant carries the bare
oracle `Error:` text; a `FlowGraph::fatal` field carries the shared-flow fatal.

Five corners closed (all vs `Src/spin`, probe `invalid_input_fatals_match_oracle`, 14
shapes; corpus 78/78×7 + sim + gen_fuzz 0 MISMATCH held):

1. **Undefined-label `goto`** (`goto nowhere`) — `get_lab(n, 1)` fatal `undefined label`
   (flow.c:688). Detected in shared flow `resolve_gotos`: after resolution, a `Goto`
   with `target: None` and a non-empty, non-`:b<n>` label is a user goto to a missing
   label. Stored in `FlowGraph::fatal = (line, msg)`. Honored by BOTH `generate`
   (→ `Err(Error::Fatal)`) and the simulator (→ `spin: <file>:<line>, Error: undefined
   label X` + stop before scheduling), because C's `get_lab` fatals in both `spin -a`
   (pangen) and `spin -n` (run.c:74 / sched.c:395). Sim probe: `undefined_label_goto_fatal`.
2. **Remote `proc@BADLABEL`** — `remotelab` fatal `unknown labelname` (sched.c:1133).
   `ProcMeta::remote_label_defined` + `remote::first_unknown_label` scan the lowered
   program's `RemoteLabelNum` nodes; `generate` rejects the first unresolved one. This
   closes `find_lab`'s long-standing deferral (globals.rs), unblocked by the new
   `generate` error path. `-a`-only (the sim's remotelab path is separate).
3. **Empty brace body `{ }`** — grammar has no empty-`sequence` production; the oracle
   aborts `syntax error saw ''}' = 125'`. Rejected in the parser `body_end_loc` (the
   single choke point for proctype/init/never/block/atomic/d_step/for bodies). Shared,
   so both `spin -a` and `spin -n` reject. Boundary verified: a decl-only body
   (`{ byte x; }`) is a step and stays valid.
4. **Hidden channel / non-global** — `dohidden` (pangen1.c:864). A hidden CHANNEL
   `cannot hide channels`; a hidden LOCAL (any type) `cannot hide non-globals` (the
   non-global rule checked first). `pang::check_fatals::hidden_fatal`, iterating C's
   `Types[]` (major) then declaration order. `-a`-only (the sim accepts a hidden chan).
5. **Array / struct-with-array proctype parameter** — `genaddproc` (pangen1.c:1170). A
   direct array param `array in parameter list`; a struct param with a (nested) array
   field `hidden array in parameter` (C `full_name` != 0 = our `struct_leaf_names` ==
   None). Fires at proctype-DECL time (no `run` needed). `pang::check_fatals::param_fatal`,
   iterating proctypes in REVERSE source order (C walks the LIFO `ready` list, sched.c:98)
   and params left-to-right. `-a`-only. Replaces the former `run_struct_array_field_bails`
   (a partial bail) with a faithful reject.

**Scope discipline:** M7.5c closes exactly its named corners. OTHER invalid-input
lenience (jump-into-d_step, no-runable-process, multiple-msg-fields, label-placed-
incorrectly, §3.15 nested `={list}`, const inline-actual write) remain documented
lenience — distinct mechanisms, out of scope. (`else`+i/o is a DIAGNOSTIC, not a
reject — ported in M7.5d; too-many-pars-in-send is an M7.5d-documented residual.) The §6.B fuzzer skips ALL
oracle-rejects (checks only the oracle's pan.c), so it does not gate port-lenience; the
stagek probe is the targeted regression net for the closed corners.

**M7.5c adversarial review (codex, 2026-07-17)** — found + FIXED five findings (probes
`hidden_field` / `two_bad_procs_lifo` / `two_bad_gotos_lifo` / `two_bad_remotes_lifo` /
`goto_before_hidden` added):
- **F1 (High): hidden typedef FIELD accepted.** `typedef T { hidden byte x }` → oracle
  `cannot hide non-globals (x)` (fields carry `owner` in all_names, sym.c:128); the port
  didn't see fields (not in `syms.syms`). FIXED: `Field` gained a `vis` field
  (structs.rs), and `hidden_fatal` scans `syms.structs[].fields` within the `Types[]`
  loop. Fires from the typedef DEF alone (no instance needed — verified).
- **F2 / F3 (Medium): goto & remote fatals used source order, not C's LIFO.** For
  multiple bad bodies the oracle reports the LAST-declared first (codegen walks the
  `ready` list, LIFO per `mk_rdy` sched.c:98). FIXED: `resolve_gotos` now OVERWRITES
  `FlowGraph::fatal` (last-built body with a bad goto wins); `first_unknown_label`
  iterates units in reverse. (Within a body: first bad ref, matching C.) Consistent with
  `param_fatal`'s already-LIFO iteration.
- **F4 (Medium): precedence goto vs hidden.** `hidden chan` + undefined `goto` → oracle
  reports the goto (FSM `get_lab` runs before codegen `dohidden`); the port reported the
  hidden chan. FIXED: `generate` now checks `flow.fatal` (goto) BEFORE `check_fatals`
  (hidden → param); remote-label last. Mirrors C's pipeline order.
- **F5 (Low, ACCEPTED): `Error::Fatal` Display omits `file:line`.** The oracle prints
  `spin: <file>:<line>, Error: <msg>`; the port's `Display` is `spin: Error: <msg>`. The
  reject (no artifacts) and the bare `<msg>` payload are faithful, and the generator's
  stderr is not part of the artifact comparison; the codegen fatals (dohidden/genaddproc)
  use an end-of-file `lineno` anyway, so a precise line is not meaningful. Left as-is.
  (The sim's undefined-label fatal DOES carry the exact `file:line` via `FlowGraph::fatal`.)

**M7.5c adversarial review (Opus-4.8, 2026-07-17)** — independently verified the milestone
verdict-correct on every corner probed (rejects exactly what the oracle rejects, accepts
all valid input: forward/back/if/do/atomic/block/unless gotos, `accept:`/`end:`/`progress:`
gotos, decl-only bodies, auto-hidden write-only globals/chans, hidden global arrays; the
`:`-prefix break-label heuristic sound; the sim's eager pre-run fatal matches `spin -n`,
which aborts on an undefined-label goto before any output even behind a never-taken guard).
Confirmed all five codex fixes correct. Found ONE substantive new finding + minor items:
- **O1 (Med, FIXED): remote-label fatal ran AFTER `check_fatals` but C fires it BEFORE.**
  The symmetric twin of F4: `gensrc` runs `putproc`→`remotelab` (pangen2.c:602/3246) BEFORE
  `genheader`→`dohidden` (:657) and `genaddproc`→`put_pinit` (:669). So a bad remote ref
  beats a hidden-chan / array-param error. FIXED: `generate` now checks remote-label BEFORE
  `check_fatals`; final precedence goto → remote → hidden → param. Probes
  `remote_before_hidden` / `remote_before_param`.
- **O2 (cosmetic, ACCEPTED): remote fatal omits the two `fix_dest` diagnostic lines**
  (`label 'X' (proctype Q)` + `unknown label 'X' near 'X'`); the port emits only the abort
  line. Stderr isn't byte-contracted.
- **O3 (FIXED): empty-block message used a SPACE, oracle uses a TAB** (`syntax error\tsaw
  ''}' = 125'`, `cat -A`-confirmed). Now a TAB.
- **O4 (residual, DOCUMENTED): `break` outside a loop is accepted** — oracle `misplaced
  break statement` (`break_dest`, flow.c:830). A DISTINCT flow-time fatal (not a label/goto
  case); closing it would conflict with the F2 goto-LIFO overwrite (break fires before goto
  in C, but the port's `resolve_gotos` overwrite would report the goto). Added to the
  residual-lenience list; a clean follow-up if the break/goto precedence is threaded.
- **O5 (doc, FIXED): the param loop is in `put_pinit` (called by `genaddproc`)**, not
  `genaddproc` directly (line range 1170-1185 correct). Comment corrected.

## M7.5d — missing diagnostics (2026-07-17)

The gen.txt/stderr diagnostics `spin -a` (and `spin -n`) print while pan.* already
match. New `spin_ast::Diagnostic` + `Program.2` parse-diagnostic side-table (filled by
the parser, rendered into gen.txt by `generate`; the sim emits the parse ones too).
Five ported byte-exact (probe `missing_diagnostics_match_oracle`, 22 shapes):

1. **D4 `else` combined with i/o** (`if_seq` non_fatal, flow.c:433). Detected in the
   parser's `if_do` via the shared `spin_ast::has_chanref` (now the single impl —
   `walk::stmt_has_chanref` delegates to it, so the diagnostic and the `has_badelse`
   `n->val=1` pan.* effect key off ONE predicate). The trailing suffix is a port of
   `explain` (main.c:1469) + `non_fatal`'s yychar/yytext logic (`diag::nn_suffix`):
   yychar (parser lookahead) drives ` statement separator`/`\tsaw '…'`, yytext (the
   token the lexer scanned) drives ` near '…'`. When a `;` separates the if/do from the
   next statement, yychar=SEMI but yytext/lineno come from the token AFTER it (the lexer
   read ahead to reduce) — handled by looking past a `Semi` lookahead. Byte-exact for
   `}`/`;`/`od`/`break`. **Residual:** a `;`-separated `::`/`for`/`skip` diverges — C's
   yacc reduction lookahead there differs from the port's recursive-descent `peek`.
2. **empty inline definition** (spinlex.c:1267). Inline bodies now parse empty-tolerant
   (`inline_body_end_loc`, since C captures them as raw text) — UNUSED warns, USED
   rejects (`expand_inlines` made fallible: the spliced `{ }` re-parses to a syntax
   error). **Fixes a prior PANIC** on the valid unused case (M7.5c's empty-block reject
   wrongly fired on inline bodies).
3. **c_state array-init** (spinlex.c:484). `cstate::array_init_diags` mirrors globinit's
   iteration exactly — Global+Hidden, `ival.is_some()`, reverse declaration order; a
   no-ival array is skipped (never warned), matching C.
4. **c_expr side-effects** (spinlex.c:1056). `diag::c_expr_has_side_effects` ports
   `no_side_effects`/`side_scan` (fct call / `;` / `++` / `--` / plain `=`); the suffix
   is the fixed ` near 'c_expr'` (C's yytext there).
5. **array `= {list}` at non-init_ok** (`cannot use an array list initializer here`,
   pangen2.c:3170 — the M7.5a-deferred non_fatal). Recorded by the flow builder
   (`FlowGraph::warnings`) when it emits the `,`-node inline element. Single-occurrence
   byte-exact. **Residual:** multi-occurrence COUNT (the element re-emitted across
   pan.m/pan.b — the non_fatal fires per `putstmnt`) and LIFO walk ORDER are codegen-
   emission artifacts; faithfully matching them needs a diagnostic collector threaded
   through the codegen walk, out of scope for diagnostic-only output.

**§6.B fuzzer:** the blanket diagnostic strip is REPLACED by a 2-message strip
(`cannot use an array list initializer here`, `dubious use of 'else' combined with
i/o`) — the two documented residuals — so gen.txt is now compared IN FULL otherwise
(empty-inline/c_expr/c_state diagnostics are gated). 275/275 0 MISMATCH; corpus
78/78×7 + sim 78/78 unchanged.

**empty-inline detection — `firstchar` vs parsed-sequence-emptiness (review lead).**
C's warning fires on `firstchar` (the body had NO non-whitespace char). The port keys
the warning on the PARSED body being an empty `Sequence`, which matches `firstchar` for
every body that PARSES: `{ }` / `{ /* comment */ }` / `{ whitespace }` warn (empty seq
= firstchar), `{ skip; }` does not (non-empty seq = firstchar=0) — all verified byte-
exact. The ONE divergence is a bare-separator body `{ ; }`: C captures it as raw non-
empty text (`firstchar=0`, accepts silently), but the port parses inline bodies eagerly
so `sequence()` rejects the leading `;` — a PRE-EXISTING over-rejection (the port always
rejected `{ ; }`; M7.5d only newly ACCEPTS the truly-empty `{ }`), degenerate, zero
corpus/fuzzer exposure. Fixing it would need `sequence` to accept leading separators AND
the warning to switch to `firstchar` semantics — out of scope.

**Documented residuals (no corpus/fuzzer exposure):** the else+i/o `;`-separated
`::`/`for`/`skip` suffix; array-list cross-proctype multi-occurrence count/order (LIFO
walk); a **Local c_state array-init** (warns via C's `c_add_locinit`, but a Local
c_state with a bad array init also diverges in pan.* — a pre-existing embedded-C gap
outside the "pan.* already match" premise, so its gen.txt diagnostic is moot); **`unless` in
d_step** (flow.c:1128 walk_atomic + dstep.c:214 put_dstep — pan.* already byte-exact
via M7.5f, but the put_dstep message's line is C's gensrc EOF `lineno`, a lexer-
position artifact not carried by the AST); **too-many-pars-in-send** (`too many pars in
send`, pangen2.c:2648 — an invalid-input reject, M7.5c family; per-channel arity
resolution across arrays/struct-fields/locals carries a false-reject risk that would
threaten the corpus for a zero-exposure invalid case).
