# Phase 8 Sub-Plan — Verifier Generator (`spin-pangen`)

> Generated per the master plan's instruction (`plans/spin-rust-migration.md`,
> Phase 8: "Generate a sub-plan first … inventory every emitted code fragment by
> section"). Differential target: `spin -a model.pml` emits **six files**
> (`pan.c`, `pan.h`, `pan.m`, `pan.t`, `pan.b`, `pan.p`) plus `gen.txt`
> (stdout/stderr), every one **byte-for-byte identical** to
> `tests/golden/<model>/{pan.c,pan.h,pan.m,pan.t,pan.b,pan.p,gen.txt}` over all
> 78 corpus models. Stronger gate (Step 8.7): the emitted `pan.c` must compile
> with `cc -O2` and produce the same verification verdict + state/transition
> counts as the oracle's `pan.c`.
>
> This is the largest, hardest phase: ~26 KLOC of C across `pangen1-7.c/.h`. Read
> §0 before touching anything.

---

## 0. Scope reality (read first)

### 0.1 What `spin -a` actually does (the pipeline)

`spin -a model.pml` runs (`Src/main.c:1180-1196`):

```
parse (spin.y)  →  loose_ends()  →  chanaccess()
  →  ana_src(dataflow, merger)   [Src/pangen5.c:713 — FSM analysis & statement merging]
  →  sched()                     [Src/sched.c:619]
       └─ if (analyze) gensrc();  [Src/sched.c:651 → Src/pangen2.c:208]
          multi_claims();         [Src/sched.c:602 — the only stdout from -a besides ltl lines]
```

So Phase 8's core entry point is **`gensrc()`** (`Src/pangen2.c:208`), preceded by
**`ana_src()`** (`Src/pangen5.c:713`), which annotates the flow graph with
data-flow (`dead`/`use`) info and performs **statement merging** that materially
changes the emitted transition tables. Both run over the `spin-flow`
`Element`/`Sequence` graph built in Phase 7.

### 0.2 The output surface — six files + gen.txt

`gensrc()` opens five file descriptors at once (`Src/pangen2.c:214-218`):

| fd | file | role | distinct across 78 goldens |
|---|---|---|---|
| `fd_tc` | `pan.c` | main routines, banner, src tables, gen* sections | 78 |
| `fd_th` | `pan.h` | `#define`s, P-structs, State struct, macros | 78 |
| `fd_tt` | `pan.t` | `settable()` / `settr()` transition topology | 77 |
| `fd_tm` | `pan.m` | forward-move `switch(t->forw)` (the executable C) | 78 |
| `fd_tb` | `pan.b` | backward-move `switch(t->back)` (undo) | 73 |

A sixth file `pan.p` (`Src/pangen2.c:756`) is the **BFS_PAR boilerplate**, emitted
by `ntimes(fd_th, 0, 1, pan_par)` from `Src/pangen7.h`. **CRITICAL FREEBIE:
`pan.p` is byte-identical across all 78 models** (verified: `md5sum
tests/golden/*/pan.p | sort -u` → 1 hash). It is pure template, parameterized by
nothing model-specific.

`gen.txt` = stdout+stderr of `spin -a` (61/78 are **empty**; 17 carry content).
The non-empty ones are entirely:
- `ltl <name>: <formula>` lines, printed by the parser (`Src/spin.y:1114`), and
- the multi-never-claim block (`Src/sched.c:606-619`, `multi_claims`), e.g.
  `tests/golden/leader.pml/gen.txt`:
  ```
  ltl p0: <> ((nr_leaders>0))
  ... (4 lines)
    the model contains 4 never claims: p3, p2, p1, p0
    only one claim is used in a verification run
    choose which one with ./pan -a -N name (defaults to -N p0)
    or use e.g.: spin -search -ltl p0 /home/dougct/Spin/Examples/LTL/leader.pml
  ```
  These reuse `spin-ltl` (formula→string) + `spin-parser`'s ltl handling already
  built in Phases 2/4. `gen.txt` is therefore the *easiest* target and a good
  first ratchet rung.

### 0.3 The templating engine — `ntimes` + `static const char *X[]`

The `.h` files (`pangen1.h`..`pangen7.h`, 17,971 lines total) are **not headers** —
they are arrays of C source-text lines:

```c
static const char *Code2a[] = { /* pangen1.h:9 */
  "	if (state_tables)",
  "	{ if (dodot) exit(0);",
  ...
  0
};
```

emitted verbatim by `ntimes` (`Src/pangen1.c:486`):

```c
ntimes(FILE *fd, int n, int m, const char *c[]) {
  for (j=0; c[j]; j++)
    for (i=n; i<m; i++) { fprintf(fd, c[j], i,i,i,i,i,i); fprintf(fd, "\n"); }
}
```

So each template line is a `printf` format string whose `%d`s are filled with the
loop counter `i` (passed up to **6 times** — lines may contain up to six `%d`).
Most calls are `ntimes(fd, 0, 1, X)` (emit once, `i==0`); some iterate per
proctype (`ntimes(fd_tc, 0, nrRdy+1, R0)`, `Src/pangen1.c:363`).

**Template inventory** (array → defining file → emit site):

| Array | Defined in | Emitted at | Target |
|---|---|---|---|
| `Pre0` | pangen2.h | pangen2.c:464 | pan.c |
| `Preamble` | pangen2.h | pangen2.c:499 | pan.c |
| `Separate` | pangen2.h | pangen2.c:500 | pan.c |
| `Head0` | pangen3.h | pangen1.c:194 | pan.h |
| `Header` | pangen3.h | pangen1.c:198 | pan.h |
| `Header0` | pangen3.h | pangen1.c:204 | pan.h |
| `Head1` | pangen3.h | pangen1.c:208 | pan.h |
| `Tail` | pangen2.h | pangen2.c:656 | pan.t |
| `Dfa` | pangen4.h | pangen2.c:686 | pan.c |
| `Xpt` | pangen5.h | pangen2.c:687 | pan.c |
| `SvMap` | pangen3.h | pangen1.c:430 (`gensvmap`) | pan.c |
| `Proto` | pangen3.h | pangen1.c:1592 (`ntimes(fd_th,…)`) | pan.h |
| `Code0,1,3,2a,2c,2d,2e` | pangen3.h/pangen1.h/pangen6.h | pangen1.c:337 (`genother`) | pan.c |
| `R0,R00,R0a,R2,R3,R4,R5,R6,R7a,R7b,R8a,R8b,R12` | pangen3.h | genother/genaddproc/genaddqueue | pan.c |
| `Addp0,Addp1` | pangen3.h | pangen1.c:278,287 (`genaddproc`) | pan.c |
| `Addq0..Addq5,Addq11` | pangen3.h | pangen1.c:1370+ (`genaddqueue`) | pan.c |
| `pan_par` | pangen7.h | pangen2.c:761 | pan.p |
| `bfs_lname,bfs_sname` | pangen7.h | (BFS_PAR helpers) | pan.p |

The strategy this dictates: **port each template array as a Rust `const &[&str]`
slice verbatim** (mechanical, byte-exact), and port `ntimes` once. The *hard*
work is the interleaved `fprintf` glue and the model-specific data (transition
tables, structs, src tables) between the template blocks.

### 0.4 Two distinct AST→C string renderers

Codegen uses **two** independent statement/expression renderers — do not conflate
them, and neither is `spin-pp`:

1. **`putstmnt(fd, now, m)`** (`Src/pangen2.c:2389`) — emits **executable C** into
   pan.m (e.g. `now.ncrit = (((int)now.ncrit)+1);`). Resolves names to
   `now.<g>` / `((Pn *)_this)-><l>`, inserts `Index(...)` bound checks, masks,
   `Boundcheck`, etc. Giant switch over `ntyp`.
2. **`comment(fd, now, m)` / `comwork(...)`** (`Src/pangen3.c:539,286`) — emits the
   **human-readable source text** of the statement (the `tp` string in `settr`,
   and the `// STATE N - file:line - [text]` comment in pan.m). E.g.
   `"ncrit = (ncrit+1)"`. Closer to pretty-print but renders the *transformed*
   AST and has its own spacing/paren rules; `in_settr` (`Src/pangen3.c`) tweaks
   escaping for string-literal context.

Both must be byte-exact. They share structure but differ in output (resolved C
vs. symbolic source).

### 0.5 Prerequisites already built

- `spin-flow` (`crates/spin-flow`) — `Element`/`Sequence`, `seqno`/`Seqno`,
  status bits (ATOM/L_ATOM/D_ATOM/ENDSTATE/DONE/I_GLOB/CHECK2), if/do `sub`,
  goto/break fixups. Phase 8 needs the **same** numbering used in Phase 7 (state
  numbers in pan.m comments `// STATE N` match the sim's `(state N)`).
- `spin-sym` (`crates/spin-sym`) — typed/sized/scoped symbols, mtype numbering,
  channel typing, struct layout. Codegen reads widths, `hidden` flags,
  `context`, `Nid` (channel id) from here.
- `spin-ast`, `spin-parser`, `spin-ltl` — AST + ltl strings for `gen.txt`.

**Gaps to close in `spin-flow`/`spin-sym` during Phase 8** (surfaced by diffs,
not assumed up front): `ana_src` data-flow (`dead`/`use` per element →
`FSM_use`), statement merging (`merge`/`merge_start`/`merge_single`/`merge_mark`
/`merge_in`), and the per-element global/local classification (`I_GLOB`,
`AllGlobal`, `Tpe`/`EPT` operation-class tags used by `settr`'s tpe0/tpe1 args).
These live in `pangen5.c` (`FSM_ANA`, `FSM_MERGER`, `ana_stmnt`, `ana_var`) and
`pangen2.c` (`Tpe`, `cnt_seq`, `typ_seq`). They are **codegen-only** analyses, so
they belong in `spin-pangen` (or a shared `spin-flow::ana` module), not retro-fit
into the simulator.

### 0.6 Decisions

- **D8.1 — Mirror C's multi-file interleaved write order exactly.** Use **five
  in-memory buffers** (`String`s for tc/th/tt/tm/tb), written in the **same
  statement order** as `gensrc()` (the fds are interleaved: a single logical step
  often writes to two or three files). Flush to disk at the end. `pan.p` is a
  sixth buffer filled once by the `pan_par` template. Do NOT reorder emits to
  "tidy" — byte-identity depends on C's exact sequencing.
- **D8.2 — Template arrays ported verbatim as Rust slices.** One Rust module
  `templates.rs` holding every `static const char *X[]` as `pub const X: &[&str]`,
  transcribed character-for-character (including embedded `\t`, `%d`, `%%`). Port
  `ntimes` once. A generator/transcription check (see Step 8.1c) guards against
  typos.
- **D8.3 — `oFname->name` is the absolute source path, supplied by the caller.**
  It appears in pan.c banner (`pangen2.c:462`), `src_file0` array, pan.h
  `PanSource` (`pangen2.c:227-235`), and pan.m `// STATE` comments
  (`Src/pangen3.c` via `newsrc`/`putsrc`). The goldens embed
  `/home/dougct/Spin/Examples/...`. Like Phase 7, the diff harness invokes with
  the same absolute path, so this matches naturally. Document that relocating the
  repo requires regenerating goldens.
- **D8.4 — `SpinVersion` is a fixed compile-time constant**
  (`Src/version.h:9` = `"Spin Version 6.5.2 -- 18 September 2025"`), not runtime.
  Hard-code it as a `const`. There is **no `__DATE__`/`__TIME__`/hostname/cwd**
  text anywhere in pan.* (verified by grepping the goldens). The only varying
  text is the absolute path (D8.3) and the version constant.
- **D8.5 — Ratcheting per-file corpus gate** (as every prior phase). A
  `tests/corpus_gen.rs` test compares each emitted file to its golden, with a
  per-file FLOOR raised as coverage grows. Start tiny (gen.txt + pan.p + the
  simplest pan.h), never regress.
- **D8.6 — `-o3`/merger default is ON.** The corpus goldens were captured with
  default flags, so `merger=1` (statement merging) and `dataflow=1` are active.
  We must reproduce merging to match pan.m/.t/.b. (`-o3` disables it; goldens are
  the merged form, shown by `#define MERGED 1` in some pan.h.)
- **D8.7 — `separate` is 0** for the corpus (no `-S`). The `separate==1/2` and
  `eventmap`/`EVENT_TRACE` branches throughout `gensrc`/`putstmnt`/`putproc` are
  NOT exercised by the corpus and are **deferred** — but the Rust code must still
  branch on a `separate` field so the structure stays 1:1 with C and the dead
  branches are obvious. Same for `c_code`/`c_expr` (0 corpus models) and `unless`
  (0 corpus models): port stubs, defer bodies.

---

## 1. Output inventory — section-by-section map

Each artifact below lists its sections in **emission order**, with the producing
C code (`Src/file:line`) and which template feeds it. Citations verified against
`tests/golden/peterson.pml/*` and `tests/golden/hello.pml/*`.

### 1.1 `pan.h` (header — `#define`s, structs, macros)

| # | Section (golden marker) | C source | Template |
|---|---|---|---|
| H1 | `#ifndef PAN_H` / `SpinVersion` / `PanSource` | pangen2.c:223-235 | — |
| H2 | `G_long/G_int/ulong/ushort/ONE_L` | pangen2.c:237-247 | — |
| H3 | `#ifdef BFS_PAR` block (`NRUNS`, locks, …) | pangen2.c:249-309 | — |
| H4 | `uchar/uint` fallbacks | pangen2.c:311-316 | — |
| H5 | `DELTA`, `MA`, `W_XPT`, `NFAIR` | pangen2.c:340-358 | — |
| H6 | feature `#define`s (`HAS_*`, `NTIM`, `REM_*`, `M_LOSS`, `MERGED`, …) — **model-specific, conditional on `has_*` flags** | pangen2.c:359-416 | — |
| H7 | `doless:` BCS/NP/NOCLAIM block | pangen2.c:417-439 | — |
| H8 | claim/eventmap `#define`s (`NCLAIMS`, `VERI`, `EVENT_TRACE`) | pangen2.c:440-455 | — |
| H9 | `S_F_MAP` typedef | pangen2.c:457-459 | — |
| H10 | `#define WS/SYNC/ASYNC/NCORE` (in `genheader`) | pangen1.c:84-96 | — |
| H11 | `putunames` (proctype-name `#define`s) | pangen1.c:98 / putunames | — |
| H12 | `Pclaim`/`NCLAIMS`/multi-claim P-struct | pangen1.c:133-192 | — |
| H13 | `Head0` template (uchar typedefs, etc.) | pangen1.c:194 | `Head0` |
| H14 | `Header` template (Trans struct decl region) | pangen1.c:198 | `Header` |
| H15 | per-proctype P-structs `typedef struct Pn {…}` + `Air n` | pangen1.c:128-131 (`put_ptype`) | — |
| H16 | `StackSize` / `Header0` / state-vector `struct State` | pangen1.c:199-… | `Header0` |
| H17 | `_nstatesN/minseqN/maxseqN/_endstateN` (per proctype) | pangen2.c:996-1007 (`putproc`) | — |
| H18 | `extern src_lnN[]` / `extern src_fileN[]` | pangen2.c:606-612 | — |
| H19 | `T_ID` width | pangen2.c:637-643 | — |
| H20 | `FORWARD_MOVES/BACKWARD_MOVES/TRANSITIONS` defines | pangen2.c:665-668 | — |
| H21 | `NTRANS` | pangen2.c:689 | — |
| H22 | `Head1` template + closing `/* end of PAN_H */` | pangen1.c:208 / pangen2.c:750 | `Head1` |

### 1.2 `pan.c` (main routines)

| # | Section | C source | Template |
|---|---|---|---|
| C1 | banner `/*** Generated … ***/` + `/*** From source: … ***/` | pangen2.c:461-462 | — |
| C2 | `Pre0` (includes, `Offsetof`, `#include "pan.h"`) | pangen2.c:464 | `Pre0` |
| C3 | `plunk_c_decls` (c_code typedefs — empty for corpus) | pangen2.c:466 | — |
| C4 | `TrailFile`, `A_Root`, `now`, `q_flds`, `q_claim`/`q_name`/`p_name` | pangen2.c:475-494 | — |
| C5 | `plunk_c_fcts` (c_update/c_revert stubs) | pangen2.c:496 | — |
| C6 | `Preamble`, `Separate` templates | pangen2.c:499-500 | `Preamble`,`Separate` |
| C7 | `Index(x,y)` macro | pangen2.c:506-510 | — |
| C8 | `Air[]`, `procname[]`, `Btypes[]` | pangen1.c:100-125 (`genheader`) | — |
| C9 | `reachedN[3]` np_, `src_all[]`, `flref[]` | pangen2.c:614-630 | — |
| C10 | `gencodetable` (do_transit dispatch) | spinlex.c:237 (called pangen2.c:635) | — |
| C11 | **per-proctype `src_lnN[]`, `src_fileN[]`, `reachedN[]`** | pangen3.c:200 (`dumpsrc`, called from putproc:1030) | — |
| C12 | `active_procs` (`Addproc` calls, reverse/forward) | pangen2.c:676-685 | — |
| C13 | `Dfa`, `Xpt` templates | pangen2.c:686-687 | `Dfa`,`Xpt` |
| C14 | `genaddproc` (Addp0/Addp1, switch over proctypes, `iniglobals` calls) | pangen1.c:253 | `Addp0`,`Addp1` |
| C15 | `genother` (Code0/1/3/2*, `do_reach`, **`iniglobals`** body, R0/R00/R3/R4) | pangen1.c:337 | `Code*`,`R*` |
| C16 | `genaddqueue` (Addq*) | pangen1.c:1365 | `Addq*` |
| C17 | `genunio` (`unsend`/`unrecv`/`Q_has`/`do_dump` conditionals) | pangen4.c:248 | — |
| C18 | `genconditionals` (`Docase`/`Done_case` PO-reduction) | pangen2.c:897 | — |
| C19 | `gensvmap` (`SvMap` template + state-vector map) | pangen1.c:428 | `SvMap` |
| C20 | `c_wrapper` (`c_globals`/`c_locals` — **model-specific**) | pangen1.c:779 | — |
| C21 | `c_chandump` | pangen1.c:620 | — |
| C22 | `t_id_lkup[globmax+1]`, `#include "pan.p"` guard | pangen2.c:764-767 | — |
| C23 | `/* end of pan.c */` | pangen2.c:769 | — |

### 1.3 `pan.t` (transition topology — `settable`/`settr`)

| # | Section | C source |
|---|---|---|
| T1 | `#ifdef PEG` T_SRC/tr_2_src/putpeg block | pangen2.c:518-535 |
| T2 | `void settable(void) {` + `trans = emalloc(...)` | pangen2.c:536-540 |
| T3 | **per-proctype** `/* proctype N: name */`, `trans[N]=emalloc(...)`, then per-element `trans[N][seqno] = settr(...)` | pangen2.c:1017-1019 (`putproc`) → `put_seq`/`put_el`/`case_cache` → `settr` text at pangen2.c:2021-2068, 1694-1701 |
| T4 | `np_` demon transitions (`tt_predef_np`) | pangen2.c:184 |
| T5 | closing `}` + `Tail` template (`settr`/`cpytr` defns) | pangen2.c:649,656 |

The `settr(t_id, atom, st, forw, back, "txt", glob, tpe0, tpe1)` argument
derivation is the topological core: `t_id`=`e->Seqno`, `st`=next-state seqno,
`forw`/`back`=`uniq` case numbers, `txt`=`comment()` output, `glob`=`I_GLOB`,
`tpe0/tpe1` from `typ_seq`/`Tpe`.

### 1.4 `pan.m` (forward moves — executable C)

| # | Section | C source |
|---|---|---|
| M1 | `#define rand pan_rand` / `pthread_equal` / VERBOSE block | pangen2.c:551-559 |
| M2 | `switch (t->forw) {` + default/case 0/1/2 (if-empty / goto-skip / else) | pangen2.c:560-592 |
| M3 | **per-proctype** `/* PROC name */` then per-element `case K: // STATE n - file:line - [text] (tpe) ` + `IfNotBlocked` + `reached[..]=1;` + `putstmnt(...)` + `_m=3; goto P999;` | pangen2.c:1014, 1527-1576 (`doforward`→`putstmnt`:2389) |
| M4 | `np_` predef (`tm_predef_np`) | pangen2.c:165 |
| M5 | `#undef rand` + closing `}` | pangen2.c:651-652 |

### 1.5 `pan.b` (backward moves — undo)

| # | Section | C source |
|---|---|---|
| B1 | `switch (t->back) {` + default + `case 0: goto R999;` | pangen2.c:598-600 |
| B2 | **per-proctype** `/* PROC name */`, per-element `case K: // STATE n` + undo via `undostmnt` (restores `trpt->bup.oval`) | pangen2.c:1011-1015, 1582-1616 (`dobackward`→`undostmnt` at pangen4.c:22) |
| B3 | closing `}` | pangen2.c:653 |

### 1.6 `pan.p` (BFS_PAR boilerplate) — **fully invariant**

Single `ntimes(fd_th, 0, 1, pan_par)` (`pangen2.c:761`, template `pangen7.h`).
Byte-identical across all 78 models. Port `pan_par` verbatim; done in one step.

### 1.7 `gen.txt` (stdout/stderr of `spin -a`)

- `ltl <name>: <formula>` per ltl claim (`spin.y:1114`; formula string from
  `spin-ltl`'s pretty-form already validated in Phase 2).
- `multi_claims` block when `nclaims > 1` (`sched.c:606-619`).
- (Edge) warnings like `never claim has side-effect` (`main.c:1375`) — none in
  the corpus, deferred.

---

## 2. Step sequence (bite-sized TDD)

Each step: **(a)** write failing test, **(b)** run it red, **(c)** implement,
**(d)** run green, **(e)** commit. Byte-exact diff vs the named golden file is the
passing criterion throughout. Commit messages prefixed `[spin-rs] Step 8.k:`.

### Stage 0 — crate wiring & deps

**Step 8.0** — `crates/spin-pangen/Cargo.toml`: add deps `spin-ast`, `spin-sym`,
`spin-flow`, `spin-parser`, `spin-ltl` (+ dev-deps for tests). `lib.rs`:
`pub fn generate(prog, sym, flow, abs_path: &str) -> GenOutput` where
`GenOutput { pan_c, pan_h, pan_m, pan_t, pan_b, pan_p, gen_txt: String }`.
- Test: `cargo build -p spin-pangen` green; smoke test constructs `GenOutput`.
- Commit: `Step 8.0: spin-pangen crate wiring + GenOutput skeleton`.

### Stage A — Emit infrastructure (Step 8.1, master plan)

**Step 8.1a** — `emit.rs`: a `Buffers { tc, th, tt, tm, tb, tp: String }` with
`ntimes(buf, n, m, tmpl: &[&str])` reproducing `Src/pangen1.c:486` exactly,
including the up-to-6 `%d` fill semantics. Since Rust has no `printf`, implement a
tiny formatter that handles only the format specs actually present in the template
arrays (`%d`, `%%`, literal text — audit the arrays first; they use only these).
- Test: `ntimes` on a hand-built `&["a%d", "b%%c"]`, n=0,m=2 → exact bytes
  `a0\na1\nb%c\nb%c\n`.
- Commit: `Step 8.1a: ntimes templating engine`.

**Step 8.1b** — `templates.rs`: transcribe `pan_par` (pangen7.h) verbatim as
`pub const PAN_PAR: &[&str]`. Smallest fully-invariant template = ideal first
byte-exact check.
- Test: `corpus_gen.rs::pan_p_matches` — emit `pan.p` via `ntimes(&mut buf,0,1,
  PAN_PAR)`, assert `== fs::read("tests/golden/hello.pml/pan.p")` (and assert all
  78 goldens' pan.p are identical to each other, documenting the invariant).
- Commit: `Step 8.1b: pan.p (BFS_PAR template) byte-exact, 78/78`.

**Step 8.1c** — transcription guard: a `build.rs` or unit test that, given the
embedded Rust template `const`s, re-derives them from `Src/pangen*.h` (parse the
`static const char *X[]` arrays) and asserts equality, OR a one-shot transcription
script committed under `tools/` so re-porting is mechanical and auditable. (This
de-risks the bulk template transcription in §3.)
- Commit: `Step 8.1c: template transcription guard`.

### Stage B — gen.txt (cheapest end-to-end win)

**Step 8.2** — produce `gen.txt`. Most models: empty string. For ltl models, emit
`ltl <name>: <formula>\n` per claim (formula from `spin-ltl` canonical form, order
= declaration order from `spin.y:1114`). For `nclaims>1`, append the
`multi_claims` block (`sched.c:606-619`) — note ` ` vs `, ` separator and the
final `spin -search -ltl <name> <abs_path>` line.
- Test: `corpus_gen.rs::gen_txt_matches` ratchet — start asserting the 61 empty +
  the single-ltl ones, then multi-claim (leader/leader_pre). FLOOR raised toward
  78. Byte-exact vs `tests/golden/<m>/gen.txt`.
- Commit: `Step 8.2: gen.txt (ltl lines + multi_claims) byte-exact`.

### Stage C — pan.h preamble & feature flags

**Step 8.3** — pan.h sections **H1-H9** (the `gensrc` prologue, pangen2.c:223-459):
the fixed `#ifndef PAN_H` … `S_F_MAP` block plus the **conditional `#define`s**
driven by model flags (`has_sorted`, `has_random`, `has_ltl`, `has_unless`,
`has_priority`, `Ntimeouts`, `m_loss`, `merger`, …). Each flag must be computed
from the parsed model + flow analysis (mostly already in `spin-sym`/`spin-flow`;
add the few codegen-only ones).
- Test: diff emitted pan.h **lines 1..N** (up to `S_F_MAP`) vs golden for hello,
  ex_4, peterson (no-feature, do-loop, multi-flag). Ratchet on full-pan.h later.
- Commit: `Step 8.3: pan.h preamble + feature #defines`.

**Step 8.4** — pan.h sections **H10-H16** via `genheader` + `Head0`/`Header`/
`Header0`/`Head1` templates and `put_ptype` (P-structs with `blog()`-sized
bitfields `_pid:8/_t:N/_p:M`, `Air n`). `blog` ported at pangen1.c:68.
- Test: diff full pan.h for hello + peterson (2 proctypes ⇒ P0+P1).
- Commit: `Step 8.4: pan.h structs + Head/Header templates`.

> H17-H22 are interleaved with putproc/gensrc tail — finished in Stage E/F.

### Stage D — pan.c skeleton (templates + structural tables)

**Step 8.5** — pan.c **C1-C7**: banner, `Pre0`, decls, `Preamble`/`Separate`,
`Index` macro. (`plunk_c_decls`/`plunk_c_fcts` are c_code — emit the empty/stub
forms the corpus produces, e.g. the `c_update`/`c_revert` `#undef C_States` block
seen in `hello.pml/pan.c:48-75`.)
- Test: diff pan.c **lines 1..~480** vs hello golden (these are model-invariant
  except banner path).
- Commit: `Step 8.5: pan.c head (Pre0 + Preamble templates)`.

**Step 8.6** — pan.c **C8** (`genheader` part: `Air[]`, `procname[]`, `Btypes[]`
via `reverse_names`/`reverse_types`, pangen1.c:100-125).
- Test: diff that block for hello (`:init:`) and peterson (`user`).
- Commit: `Step 8.6: Air/procname/Btypes tables`.

**Step 8.7** — pan.c **C11** src tables: `dumpsrc` (`Src/pangen3.c:200`) emitting
`src_lnN[]`, `src_fileN[]` (the `S_F_MAP` with `{ "abs/path", from, upto }`), and
`reachedN[]`. This is where the abs path + per-element line numbers land (the diff
that distinguished hello vs peterson). Depends on `flow` element line-number order
and `newsrc`/`putsrc` (`pangen3.c:69,…`).
- Test: diff src tables for hello, ex_4, peterson.
- Commit: `Step 8.7: src_ln/src_file/reached tables`.

### Stage E — Transition tables (the core: pangen2 `put_seq`/`putstmnt`)

> This is the hardest stage. Build the per-element walker once, then add **one
> statement kind per step**, each diffing the relevant fragment of pan.t **and**
> pan.m **and** pan.b against the golden. Use the smallest model exercising each
> kind. The walker is `putproc`→`put_seq`→{`put_el`,`put_sub`}; emission of one
> element fans out to all three files.

**Step 8.E0 — walker scaffold.** Port `putproc` (pangen2.c:967), `put_seq`
(:1994), `put_el`/`case_cache`/`doforward`/`dobackward` (:1527-1700), the
`/* PROC name */` headers, `settable`/forward/backward switch open+close
(pangen2.c:536-600,649-653), and the `uniq` case counter. Emit only the *frame*
(no statement bodies yet) for a single trivial proctype.
- Test: for `hello.pml` (one `init`, one `printf`, one `-end-`), diff the full
  pan.t skeleton (`trans[0]=emalloc; trans[0][1]=settr(...); trans[0][N]=settr(...,
  "-end-",…)`) and the pan.m/pan.b case frames.
- Commit: `Step 8.E0: transition-table walker frame (hello pan.t/.m/.b)`.

Then, **one TDD step per statement/expression kind** (the `putstmnt` switch,
pangen2.c:2389, mirrored by `comwork`/`comment` for the source text and
`undostmnt`/`pangen4.c:22` for the undo). Recommended order = simplest-first,
each with the named smallest corpus exemplar:

| Step | Kind(s) | C anchor | Smallest model |
|---|---|---|---|
| 8.E1 | CONST, NAME (`getval`/`now.x`/`((Pn*)_this)->x`, `Index`) | putstmnt:2398, NAME case ~3231 | ex_1a (`i++` → NAME) |
| 8.E2 | unary `!`/`~`/UMIN + binary arith/rel/logic ops (`cat1`/`cat3`) | putstmnt:2399-2420 | ex_4 (guards) |
| 8.E3 | ASGN (with bup `(trpt+1)->bup.oval`, width mask, `logval`) | putstmnt:~3139 + doforward bup + undostmnt | peterson (`flag[_pid]=1`) |
| 8.E4 | `'c'` condition / guard (`if(!(..)) continue;`) + ELSE | putstmnt:~3111,3117 | peterson (`(flag…||turn…)`) |
| 8.E5 | ASSERT (`spin_assert(expr,"txt",II,tt,t)`) | putstmnt:~3278 | peterson (`assert(...)`) |
| 8.E6 | PRINT / PRINTM (interprint→C `Printf`) | putstmnt:~3194,3205 | hello (`printf`) |
| 8.E7 | `.`/BREAK/GOTO/`@` (skip/goto/stop; case 0/1 dispatch) | putstmnt:~3288-3296 | loops (goto/do) |
| 8.E8 | if/do options: `put_sub`, `T->nxt = settr(...)`, dead-link `#if 0` | put_seq:2018-2071, put_sub:1187 | ex_4 (do with 6 opts) |
| 8.E9 | RUN (`addproc(II, prio, fproc, args)`, param padding) | putstmnt:2433-2471 | any active-proctype model with `run` |
| 8.E10 | send `'s'` (`qsend`, `Bailout`, m_loss, sync) | putstmnt:2567-2669 | a chan model (e.g. for_example) |
| 8.E11 | recv `'r'` + poll `'R'` (`qrecv`, `Q_has`, sorted/random) | putstmnt:2671-… | a chan model |
| 8.E12 | LEN/FULL/EMPTY/NFULL/NEMPTY (+`q_R/S_check` when `has_xu`) | putstmnt:2508-2565 | ltl_example (`len(q)`) |
| 8.E13 | remote ref `'p'`/`'q'`, PC_VAL, ENABLED, NONPROGRESS, GET_P/SET_P, TIMEOUT | putstmnt:2422-2506, 'p'/'q' ~3238 | bakery / diskhead (ltl `@CS`) |
| 8.E14 | atomic / d_step element-status handling (`ATOM`/`L_ATOM`/`D_ATOM`, `IfNotBlocked` suppression, `patch_atomic`) | put_sub/put_seq + pangen2.c:2091 | atomic-using model (33 in corpus) |

Each step: pick the smallest model exercising the kind, diff the emitted **pan.t
+ pan.m + pan.b** against the golden (the fragment will match once the kind is
right). Where a kind needs `comment`/`comwork` (the `"txt"` field), port the
matching case there in the **same step** (so pan.t's settr text matches too).

**Steps 8.E15 — `comment`/`comwork` parity sweep.** Port the full `comwork`
switch (pangen3.c:286-538) and `sr_mesg`/`symbolic` (mtype names) so the `"txt"`
strings and `// STATE … - [text]` comments are byte-exact for every kind. Several
sub-steps mirror the E1-E14 list.
- Commit per group: `Step 8.E15.x: comment renderer for <kind>`.

**Step 8.E16 — `settr` tpe0/tpe1 + I_GLOB.** Port `Tpe`/`EPT`, `cnt_seq`,
`typ_seq`, `addTpe` (pangen2.c:1033-1095) and the `I_GLOB`/`CHECK2` global-ref
classification so the trailing `settr(…, glob, tpe0, tpe1)` args match. These
affect partial-order reduction metadata, visible in pan.t.
- Test: pan.t full-match for a multi-type model.
- Commit: `Step 8.E16: settr tpe/glob classification`.

### Stage F — Data-flow & statement merging (ana_src)

**Step 8.F1** — port `ana_src` (pangen5.c:713): `ana_seq`/`ana_stmnt`/`ana_var`
(:572-712) populating per-element `use`/`dead` (`FSM_use`) — drives the
`/* dead N: var */` lines and the `bup` undo in pan.m/pan.b (`doforward`:1537).
- Test: a model where a var is dead after write (diff pan.m bup region).
- Commit: `Step 8.F1: data-flow (dead/use) analysis`.

**Step 8.F2** — port statement merging `FSM_MERGER`/`FSM_ANA`/`build_step`
(pangen5.c:261-418) and the merge flags consumed by `case_cache`/`put_el`
(`merge`/`merge_start`/`merge_single`/`merge_mark`/`merge_in`, pangen2.c:1679-1701).
This is what produces the merged transition shape in the default goldens and the
`#define MERGED 1`.
- Test: a model whose golden pan.m shows merged states (look for non-contiguous
  STATE numbers / `MERGED`); diff full pan.m/.t.
- Commit: `Step 8.F2: statement merging (merger=1) parity`.

> 8.F1/8.F2 may need to land *before* parts of Stage E for those models to match;
> if a Stage E diff fails only on merged models, defer that model to the ratchet
> and revisit after Stage F. (Mark the simplest models — hello, p95.1, ex_1a,
> ex_4 — they have trivial/no merging, so Stage E can reach them without F.)

### Stage G — pan.c gen* sections (structural emitters)

These can be **parallelized** (independent functions, each writing a contiguous
pan.c region). Each is one TDD step diffing the region.

| Step | Section | C source | Template |
|---|---|---|---|
| 8.G1 | `gencodetable` (do_transit dispatch) | spinlex.c:237 (called pangen2.c:635) | — |
| 8.G2 | `active_procs` (`Addproc` reverse/forward) | pangen2.c:676-685 | — |
| 8.G3 | `Dfa` + `Xpt` templates | pangen2.c:686-687 | `Dfa`,`Xpt` |
| 8.G4 | `genaddproc` (proctype switch, `iniglobals` calls, Addp0/1) | pangen1.c:253-336 | `Addp0`,`Addp1` |
| 8.G5 | `genother` part 1: Code0/1/3/2*, R0/R00 | pangen1.c:337-410 | `Code*`,`R0*` |
| 8.G6 | `genother` part 2: `do_reach` (R4), **`iniglobals`** body (the `now.x=0` + `logval` init — model-specific, pangen1.c:418-426 via `doglobal`/`dohidden`) | pangen1.c:411-427 | `R4` |
| 8.G7 | `gensvmap` (`SvMap` + state-vector map) | pangen1.c:428-485 | `SvMap` |
| 8.G8 | `genaddqueue` (Addq*) | pangen1.c:1365-… | `Addq*` |
| 8.G9 | `genunio` (`unsend`/`unrecv`/`Q_has`/`do_dump`) | pangen4.c:248-326 | — |
| 8.G10 | `genconditionals` (`Docase`/`Done_case`) | pangen2.c:842-965 | — |
| 8.G11 | `c_wrapper` (`c_globals`/`c_locals` — model-specific, the global/local var dumps) | pangen1.c:779-… | — |
| 8.G12 | `c_chandump` | pangen1.c:620-… | — |
| 8.G13 | `t_id_lkup[globmax+1]`, pan.p include guard, `/* end of pan.c */` | pangen2.c:764-769 | — |

- Commit per step: `Step 8.Gk: <section>`.

### Stage H — pan.h tail finalization

**Step 8.H1** — H17-H22 (per-proctype `_nstatesN`/`minseqN`/`maxseqN`/`_endstateN`
from `putproc`, `extern src_lnN`, `T_ID`, `FORWARD_MOVES`/`TRANSITIONS` defines,
`NTRANS`, `Head1`, `/* end of PAN_H */`). Most are wired during Stage E; this step
closes the remaining gaps so **full pan.h** matches.
- Test: full pan.h byte-match for hello, peterson, a chan model, an ltl model.
- Commit: `Step 8.H1: pan.h tail + full-file parity`.

### Stage I — CLI wiring + corpus gate

**Step 8.I1** — wire `spin-cli`: `spin -a model.pml` → preprocess (gcc -E, reuse
`spin_lexer::preprocess`) → parse → sym → flow → `ana_src` → `spin_pangen::
generate(...)` → write the 6 files into cwd + print `gen_txt`. Mirror the oracle's
cwd/stdin/timeout exactly so `diff_run.sh gen` works.
- Test: `assert_cmd` round-trip on hello.
- Commit: `Step 8.I1: spin -a CLI path`.

**Step 8.I2** — `tests/corpus_gen.rs` ratchet: for each model, compare all 6
emitted files to goldens; report `gen corpus: K/78` per file; FLOOR raised as
coverage grows. Wire into `run-tests.sh` (see §4).
- Commit: `Step 8.I2: per-file corpus_gen gate (ratchet)`.

### Stage J — Verdict-equivalence gate (Step 8.7, strongest)

**Step 8.J1** — `tools/oracle/diff_gen_compile.sh` (new): for each model,
generate the 6 files with spin-rs, `cc -O2 -o pan pan.c`, `./pan`, capture the
deterministic core of the report (verdict + State-vector/states/transitions/errors
lines — strip the memory-usage + `elapsed time` lines, which can vary by host);
do the same with the oracle's pan.c; diff. Verified: `./pan` is run-to-run
deterministic (two runs of hello produce identical output).
- Commit: `Step 8.J1: generated-verifier verdict-equivalence gate`.

---

## 3. Template transcription (bulk, mechanical)

The ~18 KLOC of `pangen*.h` template arrays are ported as Rust `const` slices.
**This is bulk but low-risk** if guarded (Step 8.1c). Do it incrementally,
**only as each template is needed by a step** (e.g. `Pre0`/`Preamble` in 8.5,
`Dfa`/`Xpt` in 8.G3) so a transcription typo surfaces immediately at that step's
byte-diff rather than en masse. Audit the format specs first: confirm the arrays
use only `%d`/`%%`/literal (the `ntimes` formatter need not be a full printf).
Recommended: a small committed script (`tools/transcribe_templates.py`) that reads
`Src/pangen*.h`, extracts each `static const char *X[]`, and emits the Rust
`const`, so re-porting after any upstream change is mechanical and diffable.

---

## 4. Differential gates & `run-tests.sh` wiring

Two new gates, added **without** editing the frozen oracle, goldens, or MANIFEST:

1. **Per-file byte gate** — `crates/spin-pangen/tests/corpus_gen.rs`, modeled on
   `crates/spin-sim/tests/corpus_sim.rs` (read MANIFEST, for each model
   preprocess→parse→sym→flow→`generate`, compare each of the 6 files to
   `tests/golden/<base>/<file>`). Per-file `FLOOR` consts (`FLOOR_GEN_TXT`,
   `FLOOR_PAN_P`, `FLOOR_PAN_H`, `FLOOR_PAN_C`, `FLOOR_PAN_T`, `FLOOR_PAN_M`,
   `FLOOR_PAN_B`), each `assert!(ok >= FLOOR_…)`, raised as coverage grows, never
   regressed. Report `gen corpus pan.X: K/78 match` via `eprintln!`.
2. **Compile-and-run verdict gate** — `tools/oracle/diff_gen_compile.sh`
   (Stage J), invoked from a new `#[ignore]`-by-default integration test
   (`crates/spin-cli/tests/gen_verdict.rs`) wired like the existing
   `differential.rs` hook (master plan Step 1.3), runnable via
   `cargo test -- --ignored`.

**`run-tests.sh` changes** (append, don't disturb existing steps): under the
"headline corpus gates" section (currently lines 55-59), add:
```sh
cargo test -p spin-pangen --test corpus_gen -- --nocapture 2>&1 \
    | grep -oE "gen corpus pan\.[a-z]: [0-9]+/[0-9]+ match" | sed 's/^/    /'
```
The verdict gate stays behind `--ignored` (slow: compiles 78 C files) and runs in
CI separately, like the master plan's Step 8.7/10.2.

**Starting subset & ratchet path** (use feature distribution: chan 42, mtype 26,
atomic 33, ltl 18, typedef 3, d_step 1, unless 0, c_code 0):
1. `gen.txt` (all 78) + `pan.p` (all 78) — Stage B/8.1b.
2. `pan.h`/`pan.c`/`pan.t`/`pan.m`/`pan.b` for the **4 trivial models** (hello,
   p95.1, ex_1a, ex_4 — no proctype/chan/mtype/atomic) — Stages C-E (no merging).
3. + single-proctype no-chan models (bakery, ex_3a/b/c, life, loops, …) — adds
   ASGN/assert/guard/goto/do (Stage E + F merging).
4. + chan models (42) — adds send/recv/poll/len-full (8.E10-E12).
5. + mtype (26), atomic (33), ltl/never (18) — adds remaining kinds + claims.
6. Last: typedef (3: e.g. for_example) and d_step (1).
Target: 78/78 on all 6 files, then the verdict gate.

---

## 5. Hazards & de-risking

**The single hardest sub-area: Stage E + F — the transition tables under
statement merging** (`putstmnt`/`put_seq` × `FSM_MERGER`/`ana_src`). pan.m/.t/.b
are the most model-specific files (78/77/73 distinct), and merging makes the
emitted case numbers, STATE comments, and `#if 0` dead links non-obvious.
**First-attack strategy:** force the trivial-merge models first (hello, p95.1,
ex_1a, ex_4 have ~no merge chains), nail `putstmnt`+`comment` for their kinds
**before** porting merging, then introduce `ana_src`/`FSM_MERGER` (Stage F) and
re-attack the do-loop/atomic models. Keep merging gated behind the `merger` flag
so a regression on simple models is impossible. Cross-check `// STATE N` numbers
against Phase 7's already-correct `(state N)` — they share `seqno`.

Other hazards:
- **Ordering-sensitive emission (D8.1).** The five fds are written interleaved
  inside `gensrc`/`putproc`/`put_el`. A single logical step writes to 2-3 files;
  the **relative order** of `fprintf(fd_tt,…)`/`fprintf(fd_tm,…)`/`fprintf(fd_tb,
  …)` is irrelevant *across* files (separate buffers) but the order *within* each
  file is load-bearing. Port statement-by-statement, never batch-reorder.
- **printf-width pitfalls (FOUND_DIVERGENCES D1/D2).** D1 (`%c`≥128 raw byte) and
  D2 (`%x`/`%o` 32-bit width) bit the **simulator's** runtime printf. In pangen,
  the analogous risk is in (a) `comment`/`interprint`-derived strings embedded in
  pan.m, and (b) any numeric `fprintf` width. C `%d` on `int` is 32-bit; emit via
  `i32`/`i64` deliberately. Audit every numeric emit (`val`, `seqno`, `Seqno`,
  case numbers) for signedness/width. The `src_ln0[]` array is printed `%4d`-ish
  with specific spacing (`  0,   2,   3,   0,`) — reproduce the exact field width
  and the `\n\t` wrapping every ~8 entries (`dumpsrc`/`pangen3.c`).
- **Absolute path & version (D8.3/D8.4).** Only host-dependent text. Caller passes
  the same abs path the diff harness uses; version is a constant. No
  `__DATE__`/timestamp anywhere (verified). A relocated repo must regenerate
  goldens (document in the crate README / test comment).
- **`pan.t`/`pan.b` collisions (77/73 distinct).** Some models share pan.t/pan.b
  bytes — useful for catching false matches but means a passing pan.t does not
  imply a passing pan.m. Gate each file independently.
- **No hash/seed dependence in codegen.** Unlike the simulator (Park-Miller RNG),
  `spin -a` is deterministic and seed-free — no RNG to port for generation. (The
  *generated* pan.c has its own runtime hashing, but that's compiled C, not our
  output text.)
- **`pan.b` undo correctness for the verdict gate.** Even if pan.b bytes match,
  the verdict gate exercises the undo logic at runtime; a subtle `undostmnt`
  (pangen4.c) bug compiles but corrupts state restoration. The verdict gate (8.J1)
  is the backstop.
- **Deferred / out-of-corpus features (D8.7).** `separate` (`-S`), `eventmap`/
  `EVENT_TRACE`, `unless` (0 models), `c_code`/`c_expr` (0 models), `-DSAFETY/BFS/
  BITSTATE` variants (master plan 10.2). Port branch stubs (so structure stays
  1:1) but defer bodies; they are NOT on the 78-model gate.

---

## 6. Effort / risk estimate

| Group | Steps | Effort | Risk |
|---|---|---|---|
| Stage 0+A (wiring, ntimes, pan.p) | 8.0-8.1 | S | Low (mechanical) |
| Stage B (gen.txt) | 8.2 | S | Low (reuses ltl) |
| Stage C+D (pan.h/.c preamble+tables) | 8.3-8.7 | M | Med (feature-flag matrix, dumpsrc spacing) |
| **Stage E (putstmnt/walker)** | 8.E0-8.E16 | **XL** | **High** (the core; ~15 kinds × 3 files) |
| **Stage F (ana_src/merging)** | 8.F1-8.F2 | **L** | **High** (subtle, interacts with E) |
| Stage G (gen* sections) | 8.G1-8.G13 | L | Med (parallelizable, template-heavy) |
| Stage H (pan.h tail) | 8.H1 | S | Low |
| Stage I (CLI + corpus gate) | 8.I1-8.I2 | S | Low |
| Stage J (verdict gate) | 8.J1 | M | Med (C compile harness, output normalization) |
| Template transcription (§3) | ongoing | L (volume) | Low-if-guarded |

**Recommended execution order:** 8.0 → 8.1 → 8.2 (cheap morale win) → 8.3-8.7
(pan.h/.c frame) → **8.E0 then E1-E7 on the 4 trivial models** → 8.F1/8.F2 →
finish E8-E16 on do-loop/chan/atomic models → Stage G (parallel) → 8.H1 → 8.I →
8.J. Ratchet the corpus_gen FLOOR up at every step.

**Parallelizable:** Stage G steps (8.G1-8.G13) are independent contiguous regions.
Template transcription is independent of logic. Stages E and F are **not**
parallelizable with each other (tight coupling).

**Explicitly deferred:** `separate`/`-S`; `eventmap`/trace assertions;
`unless`/`c_code`/`c_expr` bodies (stubs only); `-DSAFETY`/`-DBFS`/`-DBITSTATE`
verdict variants (master plan Step 10.2); pan_s.*/pan_t.* separate-compilation
outputs. Guided-trail replay (`guided.c`, Phase 7 Stage K) becomes unblockable
once 8.J1 emits trails, but remains out of Phase 8 scope.
