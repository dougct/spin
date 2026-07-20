# Phase 8 Plan — Adversarial Validation Report

**Target plan:** `plans/spin-rust-migration-phase8.md` (consolidated `spin-pangen` sub-plan)
**Method:** read-only verification against ground truth — `Src/pangen*.c/.h`, `Src/{main,sched,dstep,spin.y,version.h}`, `tests/golden/*/`, existing crates and oracle tooling. Every claim below carries the command/file:line that produced it.

---

## Verdict

**SOUND WITH NOTED FIXES.** The plan is unusually well-grounded: every empirical anchor re-verified exactly, the entire §2 template-array table is byte-accurate, and the load-bearing C citations are overwhelmingly correct. It is safe to execute *after* applying the fixes for the handful of Major items below — chiefly the **`has_provided → merger=0` special case (pathfinder.pml)** and the **mis-framed "trivial-merge" de-risk sequencing**, both of which touch the plan's central risk-management strategy. No Critical (execution-blocking) defects were found.

Findings: **0 Critical · 3 Major · 7 Minor · 4 Nit.**

---

## Citation audit (representative load-bearing sample)

| Citation (plan) | Claim | Verdict | Evidence |
|---|---|---|---|
| `main.c:1180-1196` | parse→loose_ends→chanaccess→ana_src→sched pipeline | **CONFIRMED** | `sed -n '1185,1196p' Src/main.c` shows exactly this sequence |
| `version.h:9` | `SpinVersion "...6.5.2 -- 18 September 2025"` | **CONFIRMED** | line 9 verbatim |
| `pangen5.c:713` `ana_src` | entry | **CONFIRMED** | `grep -n '^ana_src(int' Src/pangen5.c` → 713 |
| `sched.c:619` `sched()` | entry | **WRONG (622)** | `sched(void)` body name at line **622** (`void` at 619/620). Cosmetic. |
| `sched.c:651` `gensrc()` call | in `if (analyze)` | **CONFIRMED** | `gensrc();` at 651, `multi_claims();` at 652 |
| `sched.c:602-619` `multi_claims` | definition/body | **CONFIRMED** | `multi_claims(void)` at 602, body 602-619 |
| `pangen2.c:207` `gensrc()` | entry | **CONFIRMED (entry)** | `void`@207, `gensrc(void)`@208 (plan's appendix already flags 207/208) |
| `pangen2.c:214-218` five `fopen` | fd_tc..fd_tb | **CONFIRMED** | lines 214-218 are the five `fopen(Cfile[i].nm...)` |
| `pangen1.c:486-493` `ntimes` | 6×`%d` fill double-loop | **CONFIRMED** | verbatim; pseudo-code in §0.3 accurate |
| `pangen1.c:85` `WS` | `sizeof(void*)` | **CONFIRMED** | `#define WS ... (int) sizeof(void *)` at 85 |
| `pangen1.c:68` `blog` | log2 sizing | **CONFIRMED** | `static int blog(int n)` at 68 |
| `pangen2.c:2389-3315` `putstmnt` | switch on `ntyp` | **CONFIRMED** | def@2389, `switch`@2396, `case CONST`@2398, fn ends ~3316 |
| `pangen3.c:286-545` `comment`/`comwork` | two-renderer | **CONFIRMED** | `comwork`@286, `comment`@539 |
| `pangen2.c:756-762` pan.p create | `fopen("pan.p")`+`ntimes(pan_par)` | **CONFIRMED** | `fopen("pan.p"...)`@756, `ntimes(...pan_par)`@761 |
| `pangen2.c:461-462` banner | Generated/From source | **CONFIRMED** | verbatim at 461-462 |
| `pangen2.c:764-770` `t_id_lkup`+end | tail of pan.c | **CONFIRMED** | `t_id_lkup`@764, `#include "pan.p"`@768, end marker@770 |
| `pangen2.c:506-510` `Index` macro | Boundcheck | **CONFIRMED** | `#ifndef NOBOUNDCHECK`@507, `Index`@508 |
| `pangen2.c:675-685` `active_procs` | reverse/forward | **CONFIRMED** | `active_procs(void)`@677, reverse@679/forward@681 |
| `pangen2.c:686-687` `Dfa`/`Xpt` | ntimes | **CONFIRMED** | both at 686/687 |
| `pangen2.c:165-181` `tm_predef_np` | `_T5`/`_T2` | **CONFIRMED** | `_T5`@167,`_T2`@168, cases@170/179 |
| `pangen2.c:184` `tt_predef_np` | np_ settr | **CONFIRMED** | `tt_predef_np`@184 |
| `pangen2.c:466`/`496` plunk_c_decls/fcts | c_code stubs | **CONFIRMED** | 466 / 496 |
| `pangen1.c:{77,253,337,428,1365}` gen* fns | genheader/genaddproc/genother/gensvmap/genaddqueue | **CONFIRMED** | 77 / 253 / 337 / 428 / 1365 |
| `pangen1.c:409-412` Code2* | Code2a/2e/2c/2d ntimes | **CONFIRMED** | 409/410/411/412 |
| `pangen1.c:320` `do_locinits` | local inits | **CONFIRMED** | 320 |
| `pangen1.c:1075` `multi_init` | claim init | **CONFIRMED** | 1075 |
| `pangen1.c:990` `put_ptype` | P-struct emit | **CONFIRMED (pangen1.c)** | `put_ptype`@990, `typedef struct P%d`@999 — but plan cell is **file-ambiguous** (see Minor M6) |
| `pangen1.c:1278-1339` `typ2c` | bitfield C types | **CONFIRMED** | `typ2c(Symbol*)`@1278 |
| `pangen2.c:996-1007` H5 emits | `_nstates/minseq/maxseq/_endstate` | **CONFIRMED** | `_nstates`@996, `minseq`@999, `maxseq`@1000, `_endstate`@1006 |
| `pangen2.c:897` `genconditionals` (842-964 region) | Docase/Done_case | **CONFIRMED (region)** | `Done_case`@843, `Docase`@872, `genconditionals`@897 |
| `pangen3.c:163-257` `dumpsrc`/`dumpskip` | src tables | **CONFIRMED (pair)** | `dumpskip`@163, `dumpsrc`@200 (range spans both) |
| `pangen4.c:{22,248}` undostmnt/genunio | undo / unsend-unrecv | **CONFIRMED** | `undostmnt`@22, `genunio`@248 |
| `pangen2.c:1877`/`1994` `put_el`/`put_seq` | element/sequence walker | **CONFIRMED** | exact |
| `pangen2.c:967` `putproc` | per-proctype | **CONFIRMED** | 967 (plan's "2967→967" notation is a typo; 967 is right) |
| `spin.y:1114` ltl emit | `printf("ltl %s: %s\n", ...)` | **CONFIRMED** | verbatim at 1114 |
| **`dstep.c:262-402` `putcode`** | d_step code | **WRONG (205-312)** | `putcode(...)`@**205**, fn ends @**312**; line 262 is a `case ELSE:` *inside* it, 402 is in a later function. See M2. |

### §2 template-array table — full audit (all 41 arrays opened)

| File | Arrays cited | Verdict |
|---|---|---|
| `pangen1.h` | Code2a@9, Code2d@1873 | **ALL CONFIRMED** |
| `pangen2.h` | Pre0@9, Separate@41, Preamble@89, Tail@512 | **ALL CONFIRMED** |
| `pangen3.h` | Head0@9 … SvMap@1412 (34 arrays incl. R13_@1023/R14_@1052/R15_@1082) | **ALL CONFIRMED** (R13_/R14_/R15_ are `const` not `static const` — `extern`-linked into pangen4.c; plan still cites them correctly) |
| `pangen4.h` | Dfa@16 | **CONFIRMED** |
| `pangen5.h` | Xpt@9 | **CONFIRMED** |
| `pangen6.h` | Code2e@9, Code2c@95 | **CONFIRMED** |
| `pangen7.h` | pan_par@9 | **CONFIRMED** (the in-template `bfs_sname@189`/`bfs_lname@196` are content of `pan_par`, correctly omitted) |

Command used: `grep -nE "const char \*[A-Za-z0-9_]+\[\]" Src/pangen{1..7}.h` cross-checked against the §2 table line-by-line. **Every `name@line` matches.**

---

## Empirical re-verification

| Anchor (plan) | Command | Result | Verdict |
|---|---|---|---|
| distinct pan.c 78/78 | `md5sum` over `tests/golden/*/pan.c \| sort -u \| wc -l` | 78 / 78 | **CONFIRMED** |
| distinct pan.h 78/78 | idem | 78 / 78 | **CONFIRMED** |
| distinct pan.m 78/78 | idem | 78 / 78 | **CONFIRMED** |
| distinct pan.t 77/78 | idem | **77** / 78 | **CONFIRMED** |
| distinct pan.b 73/78 | idem | **73** / 78 | **CONFIRMED** |
| pan.p 1 distinct / 78 | idem | **1** / 78 | **CONFIRMED** |
| pan.p = 2391 lines | `wc -l tests/golden/hello.pml/pan.p` | 2391 | **CONFIRMED** |
| gen.txt 61 empty / 17 non-empty | loop `[ -s ]` over `*/gen.txt` | empty=61 nonempty=17 missing=0 | **CONFIRMED** |
| banner line 1 single-distinct, no timestamp | `head -1 */pan.c \| sort -u` | 1 line: `/*** Generated by Spin Version 6.5.2 -- 18 September 2025 ***/` | **CONFIRMED** |
| no `__DATE__`/`__TIME__` | `grep -rl '__DATE__\|__TIME__' */pan.*` | none | **CONFIRMED** |
| host width 8/8/4 | `grep G_long/G_int/WS hello/pan.h` | G_long=8 (l.7), G_int=4 (l.8), WS=8 (l.146) | **CONFIRMED** (exactly the cited `pan.h:7-8,146`) |
| abs path baked in | `grep PanSource */pan.h` | all `"/home/dougct/Spin/Examples/..."` | **CONFIRMED** |
| `./pan` determinism / no codegen RNG (D9) | `grep srand/rand/getpid/hash hello/pan.c` | all hits are **template-constant** runtime-engine bytes (hash table `0x100d4e63…` identical across goldens; `rand()`/`getpid()` only under `#ifdef RANDSTOR`/multicore) | **CONFIRMED** (generator is seed-free; copy hash consts) |
| feature counts (chan 42, mtype 26, atomic 33, d_step 1, typedef 3, unless 0, c_code 0) | per-feature `grep -qw` loop over MANIFEST | chan 42, mtype 26, atomic 33, d_step 1, typedef 3, unless 0, c_code 0 | **ALL CONFIRMED** |
| ltl 18 | 16 `ltl{}` blocks + 2 `never` claims | 16+2 = 18 | **CONFIRMED** |
| eventmap / separate absent | `grep -qw eventmap`; `grep pan_s\.` | 0 / 0 | **CONFIRMED** |
| **`#define MERGED` count** | `grep -l '#define MERGED' */pan.h \| wc -l` | **77/78** (only pathfinder lacks it) | **REFUTES plan's implicit framing** — see Major #1 |
| **`%c`/non-UTF-8 bytes in goldens (D1 basis)** | `iconv -f UTF-8` + `grep -P '[\x80-\xff]'` over all pan.* | **0 non-UTF-8, 0 bytes ≥0x80, 0 `%c` in pan.m** | **REFUTES D1's stated justification** — see Minor M1 |

---

## Findings (by severity)

### Major

**MAJOR-1 — The "trivial-merge models" de-risk strategy rests on a false premise; you cannot "gate merging behind a flag" to keep simple models green.**
The plan's central de-risk (§3 Stage F note, §5, ratchet step 2) is: hello/p95.1/ex_1a/ex_4 "have ~no merge chains, so Stage E reaches them **without** F"; "**gate merging behind the `merger` flag** so simple models can't regress." Evidence:
- `#define MERGED 1` is emitted **unconditionally whenever `merger` is on** (`Src/pangen2.c:414-415`: `if (merger) fprintf(...,"#define MERGED 1\n")`), independent of whether any statement actually merged. **77 of 78 goldens carry `#define MERGED 1`, including all four "trivial" models** (`grep -l '#define MERGED' tests/golden/*/pan.h | wc -l` → 77).
- Therefore turning `merger` off for the simple models would *delete* the `#define MERGED 1` line and break pan.h byte-identity. The flag controls **both** the `#define` **and** the transition shape; they cannot be decoupled by a flag.
- Worse, two of the four "trivial" models are *not* structurally merge-free: ex_1a's pan.m jumps `STATE 1 → STATE 5` (states 2-4 consumed) and ex_4 jumps `…22 → 26`. Only hello and p95.1 have contiguous `STATE 1,2`.
**Fix:** Reframe the sequencing. The merger/flow lowering (which produces the renumbered, possibly-merged element stream **and** the `#define MERGED 1` line) must be implemented as a no-op-capable pass that is *always on* (merger=1 default). Land the merge *logic* early enough that it is exercised (as a no-op) by hello/p95.1 and as light renumbering by ex_1a/ex_4. Do **not** promise that Stage E reaches any model "without F." Re-order so a minimal merge/flow-lowering lands in or before Stage E, not after it. (`Src/main.c:55` confirms `merger = 1` default.)

**MAJOR-2 — `has_provided → merger = 0` special case (pathfinder.pml) is unaddressed.**
`Src/main.c:1188-1190`: `if (has_provided && merger) { merger = 0; /* cannot use statement merging */ }`. This fires for the single corpus model that uses a `provided` clause — **pathfinder.pml** — which is **the only model with `merger=0`** and therefore **the only `pan.h` without `#define MERGED`** (the one outlier in the 77/78 count above; `grep provided Examples/pathfinder.pml` → real clause at line with `active proctype low() provided (...)`). The plan mentions `provided` only in §8.E9 ("RUN/SET_P/GET_P/provided/priority") and never the merger-disabling interaction, the `#define MERGED` suppression, or pathfinder as a distinct codegen path.
**Fix:** Add an explicit decision/step: compute `has_provided`, set `merger=0` when set, suppress `#define MERGED`, and skip statement merging — and call out pathfinder.pml as the dedicated test for this path. (`rtos1.pml` matches `provided` only in a *comment* — `grep -n provided Examples/rtos1.pml` shows line ~5 prose — so it is **not** a second provided model; genuine count is 1.)

**MAJOR-3 — `putcode` (d_step) citation is wrong: `dstep.c:205-312`, not `:262-402`.**
Plan §1.4 M3 and §3 8.E14 cite `putcode Src/dstep.c:262-402`. Actual: `putcode(FILE *fd, Sequence *s, …)` is at **dstep.c:205**, function closing brace at **312**. Line 262 is a `case ELSE:` *inside* putcode's switch; line 402 sits in a *different* function entirely. d_step is 1 model and deferred-with-stub, so impact is bounded, but the anchor for the single hardest deferred feature is simply incorrect.
**Fix:** Correct to `Src/dstep.c:205-312`.

### Minor

**M1 — D1's justification for `Vec<u8>` is empirically unsupported for this corpus.** D1 claims pan.m "embeds printf strings (and `%c`/escape/path bytes) that are not guaranteed UTF-8." Verified: **every** golden pan.* is pure ASCII — `iconv -f UTF-8` passes on all, `grep -P '[\x80-\xff]'` finds nothing, and `%c` appears in **zero** pan.m files. The `%c`-byte issue in `FOUND_DIVERGENCES.md` D1 is a **`spin_sim` runtime** bug, not a pangen-codegen byte that lands in a golden. The decision (`Vec<u8>`) is still *defensible* (C does `fprintf("%c", oFname->name[i])` over raw path bytes at `pangen2.c:226-234`), but the stated rationale overclaims. **Fix:** keep `Vec<u8>`, but re-justify it as "defensive against raw path bytes / future non-ASCII model literals," not "the corpus needs it."

**M2 — gen.txt has two *different* claim orderings the plan doesn't distinguish.** In multi-claim goldens (leader, patterns, pftp, train, leader_pre — `grep -l 'the model contains' */gen.txt`), the `ltl <name>:` lines are in **ascending declaration order** (a1…cc5; `spin.y:1114` fires per-parse), but the `the model contains N never claims: …` list is in **reverse `ready`-list order** (cc5…a1, default `-N a1` = last) — `Src/sched.c:604-616`. The plan (§1.7, §3 8.2) cites both sources but never flags that the two orderings differ within one file. **Fix:** call out the reverse `ready` order for the multi_claims block explicitly.

**M3 — multi_claims separator nuance is real and load-bearing.** Confirmed `Src/sched.c:606` `printf("%s%s", q?", ":" ", p->n->name)` → first name prefixed with a single space, rest with `, `. leader/gen.txt shows `: p3, p2, p1, p0`. The plan mentions "` ` vs `, ` separators" but should pin it: the **leading** separator before the first name is a space, not empty.

**M4 — `run-tests.sh` snippet regex misses gen.txt.** The proposed grep `gen corpus pan\.[a-z]: [0-9]+/[0-9]+ match` (§4) will not match the `gen.txt` per-file line (which the gate also reports and gates). **Fix:** broaden to `gen corpus (pan\.[a-z]|gen\.txt):`.

**M5 — `diff_run.sh gen` mode currently discards stdout; `gen-all` must capture it for gen.txt.** Verified `diff_run.sh:28`: `spin -a "$MDL" >/dev/null 2>&1 … mv -f pan.c out`. The new `gen-all` mode must instead capture stdout/stderr to compare against `gen.txt` (mirroring `capture_golden.sh:34` `> gen.txt 2>&1`) and must `rm -f pan.pre _spin_nvr.tmp` (capture script removes both at line 35) so transient files don't pollute the diff. The plan describes `gen-all` at a high level but omits these two mechanics.

**M6 — §1.1 H7 cites `put_ptype:990-1048` with an ambiguous file.** The row reads "genheader pangen1.c:127-131; put_ptype:990-1048". `put_ptype` is **pangen1.c:990** (P-struct emit at `typedef struct P%d`@999), *not* pangen2.c (where 990-1048 is `putproc`/`cnt_seq`). Resolvable from §3 8.5 (which says pangen1.c), but the §1.1 cell should carry the `pangen1.c:` prefix to avoid a wrong-file lookup.

**M7 — §1.1 H9 line anchor is too narrow / slightly mis-ordered.** H9 claims "core Trans/state-vector/trace types … hello/pan.h:193-240." Verified in hello/pan.h: `Trans`@193-211 is in range, but `State`@340-377 (and `_Stack`@293, `Svtack`@323) fall **outside** 193-240, with queue structs (`Q0`@434) even later. The section *order* (H7 structs → H9 Trans/State → H10 queues) is right, but the H9 line range doesn't contain `State`. Tighten or widen the anchor. (Plan's own "re-open each C block before porting" caveat covers this, but it could misdirect.)

### Nit

**N1 — `sched()` entry is line 622, not 619** (cosmetic; 619/620 is the `void` line). 

**N2 — `putproc:2967→967`** notation (§3 8.E0) — the `2967` is spurious; entry is **967**.

**N3 — Step file-order vs TDD order for channel ops.** E12 (LEN/FULL/EMPTY @2508-2566) precedes send `'s'`@2567 and recv `'r'`@2671 in the source, yet is numbered after E10/E11. Harmless for TDD, but the per-kind table's "C anchor" column should reflect that `'s'`@2567 / `'r'`@2671 / `'R'`@3039 (the spans the plan flagged "*reconfirm*" are indeed off: send is not "~2510-2608", recv is not "~2609-").

**N4 — `typ2c` and `put_ptype` both depend on `sizeof(long)*8`** (`pangen1.c:1279`) — another host-width input beyond the D6 trio (WS/G_long/G_int). Worth folding into the D6 "host width is explicit" note so cross-arch regeneration is fully scoped.

---

## Gaps & missing risks

1. **(Major-1/2 above) The merger flag/`#define MERGED`/pathfinder triangle** is the single biggest planning gap: the de-risk story and the `provided` path both hinge on facts the plan states inversely or omits.
2. **`ana_src` is conditionally called** (`main.c:1188-1196`): only when `!s_trail && (dataflow || merger) && (!replay || has_code)`, and `dataflow=1`/`merger=1` by default. Since `generate()` always runs the analysis pipeline, this is fine for the corpus, but the plan's §0.1 pipeline box should note the guard so the structure stays 1:1 with C (matters if `-S`/replay are ever added).
3. **`spin-flow` model is read-only to `spin-pangen`.** Verified: `crates/spin-flow/src/lib.rs` exports `build` + `model::*`; `FlowGraph`/`Element` fields are `pub`, but `add_el`/`add_seq` are `pub(crate)` and there are **no** `dead`/`use`/merge fields on `Element`. The plan's §0.5 "shared `spin-flow::ana` module" is viable but **requires editing `spin-flow`** (to add per-element data-flow/merge state) or maintaining a side-table keyed by `ElId` in `spin-pangen`. The plan should state which, since "not retrofit into the simulator" understates the spin-flow surgery needed.
4. **D3 receive risk is lower than implied, and should say so.** Since `sim corpus` is **78/78** byte-exact (recent commit `1bab238`), the shared `seqno` numbering is correct for *every corpus model*; the `FOUND_DIVERGENCES.md` D3 case is an out-of-corpus minimal repro of sim **step-accounting**, not a flow-graph numbering bug. pan.m `// STATE N` reuses `seqno` and will be correct for the corpus. Keep the D3 section tests (cheap insurance) but the plan over-weights this as "High" risk for pangen specifically.
5. **`_spin_nvr.tmp` cleanup** (`capture_golden.sh:35`) — if `spin-rs` emits a never-claim temp file during `-a`, the CLI/harness must remove it (M5) or `gen-all` will diff against a polluted CWD.
6. **D4 (dubious-else diagnostic) is currently un-ported** but **does not affect any corpus gen.txt** (`grep -l dubious */gen.txt` → none). The plan is right to merely "capture it if it appears"; no corpus model triggers it, so it's not a gate risk today. Worth a one-line "verified absent in corpus" so a future model addition doesn't silently break gen.txt.

---

## What the plan got right (trust these)

- **Every empirical anchor** in the "Verified empirical anchors" box and §0.2 reproduced **exactly** (78/78/78/77/73, pan.p 1/78 @2391, gen.txt 61/17, single banner, no timestamp, host 8/8/4, abs path) — the plan's self-verification was honest.
- **The entire §2 template-array table (41 arrays)** is byte-accurate to the line. Porting them verbatim with a transcription guard (8.1c) is the right call; no array is mis-cited.
- **The two-renderer split** (`putstmnt`@2389 for executable C in pan.m vs `comwork`@286/`comment`@539 for the `"txt"`/`// STATE` strings) is correctly identified and located, including the `in_settr` escaping tweak (`pangen2.c:2025`).
- **The pan.c/pan.h head section maps** (C1-C6, H1-H5) match the goldens top-to-bottom in order with accurate anchors (verified against hello/calculator/peterson/test_mtype/patterns).
- **D9 (no codegen RNG; copy hash constants)** is correct: hash table and `rand`/`getpid` are template-constant runtime-engine bytes, identical across goldens; the generator is deterministic.
- **The gate design mirrors the existing idiom**: `corpus_gen.rs` is consistent with `crates/spin-sim/tests/corpus_sim.rs` (MANIFEST → preprocess → parse → run → canonicalized path → `assert!(ok >= FLOOR)` → `eprintln!`); the `diff_run.sh gen-all` + `diff_all.sh` extension is consistent with the existing scripts (a new `case` in `diff_run.sh` flows straight through `diff_all.sh`); the `run-tests.sh` append point (~lines 55-59, the "headline corpus gates" block) is real and the snippet structure matches the sim line.
- **Feature scoping (D7/D8)**: chan 42 / mtype 26 / atomic 33 / d_step 1 / typedef 3 / unless 0 / c_code 0 / eventmap 0 / separate 0 all confirmed; deferring unless/c_code/eventmap/separate with branch stubs is justified by the corpus.
- **The ordering-sensitivity discipline (D3)** — interleaved 5-fd writes and shared counters (`uniq`/`Unique`/`Pid_nr`/`multi_oval`, `pangen2.c:63-64`) — is correctly identified as load-bearing; "port statement-by-statement, never batch-reorder" is the right rule.
- **gen.txt as a cheap early win** is real: the 17 non-empty files are pure `ltl <name>: <formula>` (+ multi_claims block for 5), reusing Phase-2 LTL translation; `spin.y:1114` and `sched.c:602-619` are the correct sources.
