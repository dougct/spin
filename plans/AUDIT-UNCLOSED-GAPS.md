# AUDIT — Unclosed gaps in the spin-rs port (empirically verified)

**Date:** 2026-08-03 · **Tree:** branch `spin-rs-migration`, HEAD `d5e18d0`, plus an
**in-flight uncommitted WIP wiring `spin -I`** (touching `spin-ast/stmt.rs`,
`spin-cli/{src/main.rs,tests/cli.rs}`, `spin-flow/{build,model}.rs`,
`spin-lexer/{lib,tests,token}.rs`, `spin-pangen/{src/lib.rs,src/reprosrc.rs(new)}`,
`spin-parser/{stmt,unit}.rs`, `run-tests.sh`). The tree changed *during* this audit:
`-I` moved from "gated/unsupported" to "wired and byte-exact on my probe" mid-session.
Every finding below is stated against the tree as observed; `-I` is flagged IN-FLIGHT.

**Binary under test:** `./target/release/spin` built from that tree.
**Oracle:** `tools/oracle/spin-oracle` (SPIN 6.5.2). **Corpus:** `tests/corpus/MANIFEST.txt` (78 models).
All commands were run from `/tmp/gapaudit` (scratch); the repo was not modified except this file.

---

## 0. Executive summary — the 10 most important unclosed gaps

Ranked by user-visible impact on "is this a drop-in `spin`?".

| # | ID | Gap | Severity | Verified |
|---|----|-----|----------|----------|
| 1 | **G01** | `-run` / `-search` / `-replay` / `-simulate` are **silently misparsed as `-r`/`-s`**. C matches these multi-char options with `strcmp` (`main.c:947,988,1015,1002`); the port switches on `argv[i][1]` only. `spin -run m.pml` should generate+compile+run `pan`; the port runs a random simulation with receive-events on. | **blocks-drop-in + silently-wrong** | YES |
| 2 | **G02** | `-Z` (preprocess only) is **completely wrong**: C writes `pan.pre` to the CWD and prints **nothing**; the port prints the preprocessed text to stdout and writes no file. `xspin` depends on `-Z`. | **blocks-drop-in** | YES |
| 3 | **G03** | **Any relative model path produces different `pan.c`/`pan.m` bytes.** The lexer deliberately `fs::canonicalize`s `#line` filenames (`spin-lexer/src/lib.rs:1017-1026`); C stores cpp's verbatim string. The 78/78 gate is blind to this because `diff_run.sh:26` rewrites every model to an absolute path. | **wrong-bytes, everyday usage** | YES |
| 4 | **G04** | **Non-UTF-8 model input is a hard failure.** `preprocess_with` ends in `String::from_utf8(...)` (`spin-lexer/src/preprocess.rs:53`); C is byte-based and accepts e.g. a Latin-1 byte in a `printf` string. | **blocks-drop-in** | YES |
| 5 | **G05** | **`spin -a` on a model C `fatal()`s writes six plausible-but-wrong `pan.*` files and exits 0**, where C exits 1 and writes none. Two sub-causes: (a) the port has no undeclared-variable fatal (W21); (b) the port never `unlink`s pre-existing `pan.*` on its own fatal (C's `fatal()`, `main.c:1240-1250`, unlinks them). | **wrong-bytes / hazard** | YES |
| 6 | **G06** | **Parse errors go to the wrong stream with the wrong text.** C's `non_fatal` (`main.c:1210`) `printf`s `spin: <file>:<line>, Error: <msg>\tsaw '<tok>' near '<txt>'` to **stdout** and the yacc `error` production **recovers** (so a second diagnostic follows). The port `eprintln!`s a Rust-shaped message (`spin: expected an expression, found Asgn`) to **stderr** and stops at the first error. | **wrong-bytes, all modes** | YES |
| 7 | **G07** | **Three whole C subsystems have zero Rust counterpart** (0 citations anywhere in `crates/`): `pangen6.c` (2 355 lines, AST slicing = `-A`), `pangen7.c` (923 lines, `sync_product` = `-e`/`-L`), `msc_tcl.c` (380 lines, `-c`/`-M` MSC/column output; `crates/spin-msc/src/lib.rs` is a 7-line stub). All three are honestly gated, so no wrong bytes — but they are the bulk of the remaining feature surface. | **blocks-drop-in (gated)** | YES |
| 8 | **G08** | **`-qN` (suppress io for queue N) is a silent no-op.** C's `qhide`/`qishidden` (`mesg.c:628/636/648`) suppresses the `Send`/`Recv` trace lines; the port accepts `-q` and ignores it, so `-q1 -s -r` prints lines C suppresses. | **wrong-bytes, silent** | YES |
| 9 | **G09** | **`for (i in structvar.arrayfield)` is lowered as a channel rotation** instead of an array range (`spin-flow/src/build.rs:1719-1726`, C `for_index` `flow.c:1023`). Valid Promela → structurally wrong `pan.m` (`q_len(now.t.arr[0])`), not a bail. | **wrong-bytes, silent** | YES |
| 10 | **G10** | **`_spin_nvr.tmp` is never written to disk.** C's `ltl_list` (`main.c:1205-1219`) materializes it for every model with an `ltl {}` claim under `-a`/`-d`/`-t` and leaves it behind; 16 of the 78 corpus models produce it. The port models it purely in memory (`spin-pangen/src/claims.rs:60-105`). Also `pan.pre` is left behind by C under `-C` and `-I` and never written by the port. | **blocks-drop-in (artifact)** | YES |

Runners-up (all verified): **`-a -S2` diverges on 6 of the 78 corpus models** — the B8
"also polls channel '<c>'" warning, deliberately unported and documented as low-exposure, is
actually hit by 8 % of the corpus (**G29**); `run X() priority 0` loses
`HAS_PRIORITY`/`HAS_ENABLED`/`NOREDUCE` (**G11**); stacked special labels on a `goto` mark the
wrong `progstate` (**G12**); integer literals beyond `i64` read as `0` instead of C's `-1` +
a stderr warning (**G13**); `-P<cpp>` silently ignored (**G14**); bare `-` treated as a
filename (**G15**).

**What the existing gate does and does not cover.** Re-running the whole corpus against the
oracle for 17 flag combinations (§3, bottom) reproduces the project's claimed byte-exactness
on `-a`, `-n`, `-C`, `-C -g`, `-d`, `-g`, `-b`, `-B`, `-m`, `-a -m`, `-a -o1..o4`, `-a -S1`
(**0/78 each**) — the core port really is solid. Everything in this audit lives in the space
the gate cannot see: **flags it does not run** (`-Z` 78/78, `-q`, `-P`, `-run`), **invocation
shapes it normalizes away** (relative paths, non-UTF-8 input), **artifacts it does not compare**
(`pan.pre`, `_spin_nvr.tmp`, stale-file cleanup), **models it skips** (`for_example.pml`), and
**constructs absent from the corpus** (`for (i in struct.arrayfield)`, `priority 0`, stacked
special labels).

---

## 1. Per-subsystem inventory: C file → Rust file → status

Mapping derived from `grep -rl '<cfile>' crates --include='*.rs'` (excluding
`spin-pangen/src/templates.rs`, which is verbatim C template payload) plus reading.

| C source (lines) | Rust counterpart | Status | Unclosed gaps |
|---|---|---|---|
| `main.c` (1 579) | `crates/spin-cli/src/main.rs` (598) | **PARTIAL** | Option loop is char-only → **G01** (`-run`/`-search`/`-replay`/`-simulate`), **G15** (bare `-`). `-Z` semantics inverted (**G02**). `qhide` unported (**G08**). `PreProc`/`-P` unported (**G14**). `preprocess()` writes no `pan.pre` (**G10**). `alldone()` (`main.c:262-350`) unported: no `pan.pre`/`TMP_FILE*` unlink, no `seedy` seed print, no xspin `Exit-Status 0`, no `-replay` re-exec. `fatal()`'s `unlink` of stale `pan.*` unported (**G05b**). `non_fatal` text/stream (**G06**). `sim_and_verify` (`main.c:130-260`, the `-run` compile+run driver) unported. |
| `spin.y` (1 165) | `crates/spin-parser/*` | **PORTED** (byte-exact on corpus) | No yacc `error`-production recovery (**G06**). No general `undeclared variable` fatal, `spin.y:561` (**G05a**, doc'd W21). |
| `spinlex.c` (2 020) | `crates/spin-lexer/*` | **PORTED** | `strtol` overflow diagnostic `spinlex.c:1579-1587` unported (**G13**, the tree's only literal `TODO`, `spin-lexer/src/lib.rs:1133`). `yytext[2048]` overflow behaviour not reproduced (invalid-input). Path canonicalization (**G03**). |
| `sym.c` (694) | `crates/spin-sym/*`, `spin-pangen/src/{dumptab,chanaccess}.rs` | **PORTED** | `-C -v` (`verbose&32`) "never used" warnings `sym.c:682` unreachable (`-v` gated). |
| `flow.c` (1 158) | `crates/spin-flow/*` | **PORTED** | **G09** for-in over struct array field (`build.rs:1719`). **G12** stacked special labels on `goto` (`build.rs:2105`). W14 `unless`-in-`d_step` warning `flow.c:1128` unemitted. W15 `else`+i/o `saw`/`near` suffix `flow.c:433`. |
| `dstep.c` (424) | `crates/spin-pangen/src/dstep.rs` | **PORTED** | W14 second half `dstep.c:214`. `cross_dsteps`/`Rjumpslocal` jump-into-d_step fatal not ported (C3; a port was attempted and **reverted** for false-rejecting valid Promela — `fsm.rs:237-245`). |
| `mesg.c` (990) | `crates/spin-sim/src/sim.rs`, `spin-pangen/src/chanaccess.rs` | **PARTIAL** | `qhide`/`qishidden` `mesg.c:628-648` (**G08**). `difcolumns`/`docolumns` `mesg.c:574-655` unported (part of **G07**/`-c`,`-M`). Out-of-range send-arg warning interleaving under `-s` (`sim.rs:1114`). |
| `vars.c` (412) | `crates/spin-sim/src/{state,sim}.rs`, `spin-sym` | **PORTED** | `columns==2` branches `vars.c:300-393` unported (part of **G07**). |
| `run.c` (775) | `crates/spin-sim/src/{sim,rng}.rs` | **PORTED** | — |
| `sched.c` (1 217) | `crates/spin-sim/src/lib.rs`, `spin-pangen/src/lib.rs` | **PARTIAL** | `sched.c:646-648` `if (product) sync_product()` unported (**G07**). `columns` hooks `sched.c:191/298/344` unported. `-i` interactive select loop unported. `verbose&32`/`&2`/`&64` display paths unported. |
| `structs.c` (681) | `crates/spin-sym/src/structs.rs`, `spin-pangen/src/structexp.rs` | **PORTED** | `trace` bodies with struct chan args left unexpanded → walker bails to empty `pan.t/m/b` (`structexp.rs:38-41`). |
| `guided.c` (430) | `crates/spin-sim/src/trail.rs` (559) | **PARTIAL** | `-2 start_claim` never-claim trails and `-1` acceptance-cycle trails emit an honest "not yet supported" note (`trail.rs:114-133`) — **E4**. Verbose `-v` per-step trail trace unported. |
| `pangen1.c` (1 604) | `spin-pangen/src/{pang,panh,globals,putstmnt,facts}.rs` | **PORTED** | `run … priority 0` undercount (**G11**, `facts.rs:777-783`). Shadowed-label `visstate` (`pang.rs:1436`). `depth>32` goto-cycle fatal not ported (`pant.rs:1211`). |
| `pangen2.c` (3 561) | `spin-pangen/src/{pang,pant,putstmnt,panc,comment,srcmap}.rs` | **PORTED** | `-o5` ccache emitter (`pangen2.c:1712`) permanently scoped out. Array `={list}` multi-occurrence count (W16, `pangen2.c:3170`). usertype `eval((a,b))` multi-field advance (`putstmnt.rs:1864`). |
| `pangen3.c` (545) | `spin-pangen/src/comment.rs` (+ `pant::comment_node`) | **PORTED** | `-o6` old priority (`pangen3.c:399,406`) permanently scoped out. **Note:** `comment()` IS fully ported — the E3-`-v`/E4-claim-trail scope-out rationale ("needs `comment()`") is now **stale**. |
| `pangen4.c` (368) | `spin-pangen/src/{pang,pant,putstmnt,globals}.rs` | **PORTED** | — |
| `pangen5.c` (884) | `spin-pangen/src/fsm.rs`, `spin-flow/src/{model,build}.rs` | **PARTIAL** | The `export_ast` hooks (`pangen5.c:384,514,742-743,757-758` → `AST_store`/`AST_slice`) are **not** ported → **G07**/`-A`. |
| **`pangen6.c` (2 355) + `pangen6.h` (2 877)** | **NONE** (0 citations) | **UNPORTED** | The entire AST/slicing subsystem: `AST_track`, `AST_slice`, `AST_dump`, `AST_suggestions`, `def_use`, `AST_relevant`, … Drives `spin -A` (**G07**). |
| **`pangen7.c` (923) + `pangen7.h` (2 413)** | **NONE** (0 citations) | **UNPORTED** | `sync_product`, `gen_product`, `explore_product`, `print_product`, `prune_accept`, `mk_accepting`. Drives `spin -e` / `-e -L` (**G07**). |
| **`msc_tcl.c` (380)** | **`crates/spin-msc/src/lib.rs` = 7-line stub** | **UNPORTED** | `putprelude`/`putpages`/`putbox`/`putarrow`/`psline`/`colbox`/`spitbox`/`dotag`. Drives `spin -c` (columnated) and `spin -M` (tcl/tk MSC + a `<model>.tcl` file + `wish` exec) (**G07**). |
| `reprosrc.c` (388) | `crates/spin-pp/src/lib.rs` (`-pp`) + `spin-pangen/src/reprosrc.rs` (`-I`) | **PORTED** (`-I` IN-FLIGHT, uncommitted) | — |
| `tl_*.c` (≈3 000 total) | `crates/spin-ltl/src/{tl,lexer}.rs` (3 312) | **PORTED** | Non-ASCII formula bytes diverge (`tl.rs:2565-2573`); non-UTF-8 `argv` panics in `std::env::args()`. |

---

## 2. Full CLI flag table

Columns: **C meaning** (`usage()` / `main.c` case) · **Port status** · **Evidence**.
Port statuses: `WIRED` (verified equal), `GATED` (rejected up front with a clear message —
never wrong bytes), `NO-OP` (**accepted and silently ignored — hazard**), `MISPARSED`
(**consumed as a different flag — hazard**), `WRONG` (wired but diverges).

| Flag | C meaning (`main.c` case) | Port status | Evidence |
|---|---|---|---|
| `-A` | apply slicing algorithm (`:902` `export_ast`; `pangen5.c:757`→`pangen6.c` `AST_slice`) | **GATED** | `main.rs:123-125`. Oracle prints slice criteria + source/sink advice; port: `spin: -A (slicing / AST export) [E5] is not yet supported`, exit 1. |
| `-a` | generate verifier (`:903`) | **WIRED** | corpus `-a` 78/78 (this audit, absolute paths). |
| `-B` | no final state details (`:904`) | **WIRED** | per-flag probe SAME. |
| `-b` | don't execute printfs (`:905`) | **WIRED** | per-flag probe SAME. |
| `-C` | channel-access info (`:906`) | **WIRED** | corpus `-C` **0/78 DIFFER**, `-C -g` **0/78 DIFFER** (this audit). *But* C leaves `pan.pre` behind, port does not (**G10**). |
| `-c` | columnated `-s -r` output (`:907`, `msc_tcl.c`) | **GATED** | `main.rs:94-96`. Oracle emits the full `q\p` column chart. |
| `-D…` | pass `-Dyyy` to cpp (`:908`) | **WIRED** | `-DNVAL=7` probe: all 7 artifacts match. |
| `-d` | symbol-table dump (`:910`) | **WIRED** | corpus `-d` **0/78 DIFFER**. |
| `-E…` | pass `yyy` to cpp (`:911`) | **WIRED** (by construction) | `main.rs:219`. |
| `-e` | synchronous product of claims (`:913`, `sched.c:646`→`pangen7.c`) | **GATED** | `main.rs:126-128`. |
| `-F file` | LTL formula from a 1-line file (`:915`) | **WIRED** | E5-a/b probes; standalone + injection. |
| `-f "…"` | LTL → never claim (`:917`) | **WIRED** | ditto. Residual: undeclared proposition (C fatals, port emits). |
| `-g` | print all globals (`:919`, `verbose+=1`) | **WIRED** | per-flag probe SAME; corpus `-p -g` lane in `run-tests.sh`. |
| `-h` | print seed at end (`:920`, `alldone` `:277-280`) | **GATED** | `main.rs:116-118`. Oracle prints `seed used: 1`. |
| `-i` | interactive simulation (`:921`) | **GATED** | `main.rs:104-106`. Oracle runs the `Select [1-2]:` loop. |
| `-I` | show inlining/preprocessing result (`:922`, `main.c:1182` `repro_src`) | **WIRED (IN-FLIGHT, uncommitted)** | Probe: oracle and port byte-identical on my model. *But* C leaves `pan.pre` behind (**G10**). |
| `-J` | reverse nested-`unless` eval order (`:923`) | **GATED** | `main.rs:107-109`. |
| `-jN` | skip first N trail steps (`:924`) | **WIRED** on the random path; **GATED** when combined with `-t` | `main.rs:113-115`. |
| `-k f` | explicit trail file, implies `-t` (`:925`) | **WIRED** | `main.rs:239-244`; T5.6 probes. |
| `-L` | strict intersection, modifies `-e` (`:927`) | **GATED** | `main.rs:126-128`. |
| `-l` | print all locals (`:928`, `verbose+=2`) | **GATED** | `main.rs:101-103`. |
| `-M` | msc-flow in tcl/tk (`:929`, `msc_tcl.c`) | **GATED** | `main.rs:94-96`. Oracle writes `<model>.tcl` and execs `wish`. |
| `-m` | lose msgs on full queues (`:930`) | **WIRED** | T5.2; corpus lane in progress this audit. |
| `-N f` | never claim from file (`:931`) | **WIRED** | probe: all 7 artifacts match. |
| `-nN` | RNG seed (`:933`; also sets `tl_terse`) | **WIRED** | The `tl_terse` side effect is **dead** in C — `tl_main` resets it at `tl_main.c:116`. No gap. |
| `-O` | old scope rules pre-5.3.0 (`:934`) | **GATED** | `main.rs:129-131`. |
| `-o1..-o4` | dataflow / deadvar / merger / rvopt (`:935`, `optimizations()` `:711-745`) | **WIRED** | T5.3/T5.4a/b; corpus lanes in progress this audit. |
| `-o5` | case caching (`:744`) | **GATED (permanent)** | `opts.rs:88-90`. C's ON path is a different emitter (`pangen2.c:1712`). |
| `-o6` | pre-6.2 priority tags (`:750`) | **GATED (permanent)** | `opts.rs:91-93`. |
| `-o7` | pre-6.3 semicolon rules (`:755`) | **GATED (permanent)** | `opts.rs:94-96`. |
| `-P xxx` | use `xxx` as the preprocessor (`:936`, `strcpy(PreProc,…)`) | **NO-OP (hazard)** | `main.rs:260` is an empty arm. Probe: `spin -Pgcc t1.pml` → oracle exit 1 (bad cpp), port exit 0 with normal output. **G14** |
| `-p` | print all statements (`:938`, `verbose+=4`) | **WIRED** (1 residual) | corpus `-p` **1/78 DIFFER** — `Examples/for_example.pml` (documented, skipped via `SPIN_DIFF_SKIP` in `run-tests.sh:334`). |
| `-pp` | pretty-print stdin (`:939-942`) | **WIRED** | corpus `pp` lane 78/78. |
| `-qN` | suppress io for queue N (`:943-946`, `qhide`) | **NO-OP (hazard)** | Verified: `-q1 -s -r -n1` — oracle suppresses both trace lines, port prints them. **G08** |
| `-r` | print receive events (`:948`, `verbose+=8`) | **WIRED** | `-s -r` lane. |
| **`-replay`** | replay an error trail via `./pan` or `spin -t` (`:1015`, `strcmp`) | **MISPARSED (hazard)** | Verified: port consumes it as `-r`. **G01** |
| **`-run`** | generate + compile + run the verifier (`:947`, `strcmp`) | **MISPARSED (hazard)** | Verified: oracle prints a full `pan` search report; port prints a random simulation. **G01** |
| `-S1`/`-S2` | separate pan source for claim/model (`:1019`) | **WIRED** | T5.1; corpus lanes in progress this audit. |
| `-s` | print send events (`:1023`, `verbose+=16`) | **WIRED** | `-s -r` lane. |
| **`-search`** | alias of `-run` (`:1027`, `strcmp`) | **MISPARSED (hazard)** | Verified: port consumes it as `-s`. **G01** |
| **`-simulate`** | ignored by C (`:1024`, `strcmp`) | **MISPARSED (hazard)** | Verified: port consumes it as `-s` and adds `Send`/`Recv` lines. **G01** |
| `-T` | do not indent printf output (`:1031`) | **GATED** | `main.rs:119-121`. Oracle: `got 1` unindented. |
| `-t[N]` | follow [Nth] trail (`:1032`) | **WIRED** (default/non-claim); **honest refusal** for `-2` claim trails and `-1` acceptance cycles | Verified: claim trail → `spin: -t replay of never-claim trails is not yet supported`; oracle replays it. **E4** |
| `-U…` | pass `-Uyyy` to cpp (`:1036`) | **WIRED** | `main.rs:218`. |
| `-uN` | stop after N steps (`:1038`) | **WIRED** | corpus sim `-u200`. |
| `-v` | verbose, more warnings (`:1039`, `verbose+=32`) | **GATED** | `main.rs:101-103`. Oracle prints the `(state N)\t[stmt]` per-step trace. |
| `-V` | print version, exit (`:1040`) | **WIRED** | byte-identical. |
| `-w` | very verbose (`:1042`, `verbose+=64`) | **GATED** | `main.rs:101-103`. |
| `-W` | norecompile, for swarm/biterate (`:1043`) | **NO-OP** (harmless: only meaningful with `-run`) | `main.rs:291`. |
| `-x` | internal: implies `-a -o3`, `pan_runtime="-d"` (`:1044-1051`) | **GATED** | `main.rs:132-134`. |
| `-X` | xspin: `xspin = notabs = 1` (`:1052`) | **GATED** | `main.rs:132-134`. |
| `-Y` | `limited_vis` for xspin (`:1058`) | **GATED** | `main.rs:132-134`. |
| `-Z` | preprocess only (`:1059`) | **WRONG** | Verified: oracle → `pan.pre` on disk, 0 bytes on stdout; port → 266 bytes on stdout, no file. **G02** |
| *(unknown)* | `usage(); alldone(1)` (`:1061`) | **WIRED** | `spin -Q`: usage byte-identical, exit 1. |
| *(bare `-`)* | `argv[1][1]=='\0'` → `default:` → usage | **WRONG** | Port's loop requires `len>=2`, so `-` becomes the filename. **G15** |

---

## 3. Full gap table

Severity legend: **B** = blocks-drop-in · **W** = wrong-bytes on valid input · **I** =
invalid-input-only · **C** = cosmetic. "Doc'd" = where it is already recorded (blank = **new
in this audit**).

| ID | Area | Description | C source | Repro | Verified? | Sev | Doc'd |
|----|------|-------------|----------|-------|-----------|-----|-------|
| **G01** | CLI | `-run` / `-search` / `-replay` / `-simulate` are matched by `strcmp(&argv[1][1], …)` in C; the port's option loop dispatches on `argv[i][1]` alone (`main.rs:210`), so they are consumed as `-r`/`-s`. `-run`/`-search` should generate+compile+run `pan` (`main.c:947-1013`, `sim_and_verify` `:130-260`); `-replay` should re-exec (`alldone` `:290-341`); `-simulate` is a no-op in C. | `main.c:947,988,1002,1015` | `spin -run t1.pml` | **YES**: oracle prints a full `pan` search report (`6 states, stored`); port prints `2 processes created`. `spin -simulate -n1 -u5 t1.pml`: port adds a `Send 1 -> queue 1` line the oracle does not print. | **B/W** | — |
| **G02** | CLI | `-Z` writes `pan.pre` to CWD and prints nothing in C; the port prints the preprocessed text to stdout and writes nothing. C's `alldone` skips the `unlink(out1)` exactly when `preprocessonly`. | `main.c:1059`, `1101-1103`, `alldone` `:270-272` | `spin -Z t1.pml` | **YES**: oracle `stdout_bytes=0, files: pan.pre`; port `stdout_bytes=266, files: (none)`. | **B** | — |
| **G03** | lexer/path | `skip_hash_line` calls `std::fs::canonicalize` on every `#line` filename; C stores cpp's verbatim string. Every relative invocation diverges in `pan.c` `src_file*[]` and every `pan.m` `// STATE` comment. The gate cannot see it: `diff_run.sh:26` absolutizes the model. | `spinlex.c` `do_directive`; port `spin-lexer/src/lib.rs:1017-1026` | `cd /tmp/x && spin -a t1.pml` | **YES**: oracle `{ "t1.pml", 1, 3 }`, port `{ "/tmp/gapaudit/s2/t1.pml", 1, 3 }`; also visible in `-n1` state lines. | **W** | `main.rs:533-537` (only for the `.nvr` case) |
| **G04** | lexer | `String::from_utf8` on cpp output rejects any non-UTF-8 byte; C is byte-based. | `spin-lexer/src/preprocess.rs:53` | `printf 'active proctype P(){printf("caf\xe9\\n")}\n' > m.pml; spin -a m.pml` | **YES**: oracle writes `pan.c`; port: `spin: cannot preprocess …: preprocessor output not UTF-8`. | **B** | — |
| **G05a** | parser | No general `undeclared variable` fatal (`spin.y:561`). C rejects and writes nothing; the port generates a complete, wrong verifier. | `spin.y:561` | `chan c=[1] of {byte}; init { if :: c?x :: else -> skip fi }` + `spin -a` | **YES**: oracle → `Error: undeclared variable: x saw 'token: ::'`, exit **1**, **no files**; port → a *different* diagnostic (`dubious use of 'else' combined with i/o`), exit **0**, **6 pan.\* written**. | **W/B** | W21 (PENDING-WORK:153) |
| **G05b** | CLI | On its own fatal the port does not `unlink` **pre-existing** `pan.*` in the CWD; C's `fatal()` unlinks `pan.{b,c,h,m,t,p}` + `pan.pre` (+ `_spin_nvr.tmp` unless `verbose&32`). A stale verifier survives a failed run. | `main.c:1240-1252` | run `spin -a good.pml`, then `spin -a bad.pml` (undefined label) in the same dir | **YES**: oracle dir after = `o.txt` only; port dir after = `o.txt pan.b pan.c pan.h pan.m pan.p pan.t`. | **W** | — |
| **G06** | diagnostics | Parse errors: wrong **stream** (port `eprintln!` → stderr; C `printf` → stdout), wrong **text** (no `spin: <file>:<line>, Error: ` prefix, no `saw '…'`/`near '…'` suffix), and **no yacc `error`-production recovery** (C emits a follow-on diagnostic and keeps parsing). | `main.c:1204-1232` (`non_fatal`), `spin.y` `error` productions; port `main.rs:386` | `x = = 1;` in a proctype, `spin -a` | **YES**: oracle stdout = 2 lines (`…:3, Error: syntax error\tsaw 'operator: ='` + `…:7, Error: aborting (ana_stmnt)`), stderr empty; port stdout empty, stderr = `spin: expected an expression, found Asgn`. Empty file: oracle 2 lines, port 1 line without the `file:line` prefix. | **W** | B6 / TIER4 codex#4 (prefix only; the **stream** and the **recovery** halves are new here) |
| **G07a** | `-A` | `pangen6.c` (2 355) + `pangen6.h` (2 877) + the `export_ast` hooks in `pangen5.c` are entirely unported. | `pangen5.c:384,514,742,757`; `pangen6.c` | `spin -A t1.pml` | **YES**: oracle prints slice criteria + source/sink advice; port exits 1 with the gate message. 0 citations of `pangen6.c` in `crates/`. | **B** | E5 (`-A`) |
| **G07b** | `-e`/`-L` | `pangen7.c` (923) + `pangen7.h` (2 413) `sync_product` unported; `sched.c:646-648` dispatch absent. | `sched.c:646`; `pangen7.c:582` | `spin -e m.pml` | **YES**: 0 citations of `pangen7.c`; port gate-rejects. | **B** | E5 (`-e`/`-L`) |
| **G07c** | `-c`/`-M` | `msc_tcl.c` (380) unported; `crates/spin-msc/src/lib.rs` is a 7-line stub. Also the `columns` branches in `mesg.c:574-655`, `sched.c:191/298/344`, `vars.c:300-393`, and `main.c:1049` (`columns==2 && !cutoff → cutoff=1024`), `main.c:1138-1149` (the `-c precludes all flags except -t` check and the `verbose += 8+16` / `+= 1+4` forcing). | `msc_tcl.c`; `main.c:907,929,1049,1138-1149` | `spin -c -n1 -u10 t1.pml` | **YES**: oracle prints the `q\p` column chart; port gate-rejects. | **B** | E2 |
| **G08** | `-q` | `qhide`/`qishidden` unported; `-qN` accepted and ignored. | `main.c:943-946`; `mesg.c:628,636,648` | `spin -q1 -s -r -n1 -u20 t1.pml` | **YES**: oracle prints only `got 1` + `2 processes created`; port additionally prints the `Send 1` / `Recv 1` lines. | **W** | — |
| **G09** | flow | `for (i in structvar.arrayfield)` is classified as a channel rotation because only the *base* name is looked up in `array_lens`; C's `for_index` descends the `.field` chain and tests `leaf->sym->isarray`. | `flow.c:1023`; port `spin-flow/src/build.rs:1719-1726` | `typedef T{byte arr[4];}; T t; active proctype P(){byte i; for (i in t.arr) {printf("%d\n",t.arr[i])}}` + `spin -a` | **YES**: 5 of 7 artifacts differ; port emits `_f0r_t3mp0 < q_len(now.t.arr[0])` and loses the source line (`-:0`), oracle emits `((i<=3))`. | **W** | `build.rs:1719` comment ("ZERO-CORPUS GAP") |
| **G10** | artifacts | `_spin_nvr.tmp` (C `ltl_list`, `main.c:1205-1219`) is modelled only in memory and never written; `pan.pre` (C `preprocess`, `main.c:606`) is never written and therefore never left behind under `-C`/`-I`, where C's `main` returns without `alldone`. | `main.c:1205`, `main.c:606`, `main.c:1183/1195` | `spin -a Examples/LTL/bakery.pml`; `spin -C t1.pml` | **YES**: corpus `-a` sweep → 16/78 models where the oracle leaves `_spin_nvr.tmp` and the port does not. `-C`/`-I`: oracle leaves `pan.pre`, port leaves nothing. | **B** | — |
| **G11** | pangen | `run X() priority 0` is indistinguishable from "no priority clause" because the AST stores `0` for both, so `has_priority` undercounts; this cascades into `HAS_PRIORITY`, `HAS_ENABLED`, `NOREDUCE` and the `TstOnly` guards. | `main.c` `has_priority`; port `spin-pangen/src/facts.rs:777-783` | `proctype Q(){skip} init{ run Q() priority 0 }` + `spin -a` | **YES**: `pan.h` loses `#define HAS_PRIORITY 1`, `#define HAS_ENABLED 1`, `NOREDUCE`; `pan.m` loses two `if (TstOnly) return (II+1 == now._nr_pr);` guards. | **W** | `facts.rs:779` comment |
| **G12** | flow | Stacked special labels on a `goto` (`accept: progress: goto L`): C's `mov_lab` moves exactly ONE label to the skip; the port resolves both to the skip. | `flow.c` `mov_lab`; port `spin-flow/src/build.rs:2105-2110` | `active proctype P(){byte x; L: x=1; accept: progress: goto L}` + `spin -a` | **YES**: `pan.c` — oracle `progstate[0][2]=1`, port `progstate[0][3]=1`. Marks the wrong state for non-progress-cycle detection. | **W** (verdict-affecting) | `build.rs:2105` comment |
| **G13** | lexer | An integer literal beyond `i64` range: C's `strtol` saturates (`errno`→`LONG_MAX`→`(int)` = `-1`) and warns on **stderr**; the port's `parse::<i64>().unwrap_or(0)` yields `0` and warns not at all. Values within `i64` (incl. `2147483648`, `3000000000`, `4294967296`) match. | `spinlex.c:1579-1587`; port `spin-lexer/src/lib.rs:1131-1136` | `active proctype P(){int x; x = 99999999999999999999}` + `spin -a` | **YES**: oracle `spin: value out of range: '999…' read as '-1'` + `pan.m` `[x = -1]`; port silent + `[x = 0]`. | **W**/**C** | the tree's only `TODO`, `spin-lexer/src/lib.rs:1133` |
| **G14** | CLI | `-Pxxx` (alternate preprocessor) is accepted and ignored; C `strcpy(PreProc, &argv[1][2])` and then uses it. | `main.c:936`, `preprocess()` `:596-606`; port `main.rs:260` | `spin -Pgcc t1.pml` | **YES**: oracle exit 1 (its `PreProc` becomes just `gcc`, which fails); port exit 0 with normal output. | **W** | — |
| **G15** | CLI | A bare `-` argument: C's loop enters (`argv[1][0]=='-'`) and `argv[1][1]=='\0'` hits `default: usage()`. The port requires `len >= 2`, so `-` falls through as the filename. | `main.c:899-1062` | `spin -` | **YES**: oracle prints `usage()`; port prints `0 processes created`. | **C** | — |
| **G16** | CLI/streams | `spin: cannot preprocess …` text and stream: C `fprintf(stdout, "spin: preprocessing failed %s\n", cmd)` (the full cpp command line, on **stdout**, after cc1's own stderr); the port writes a differently-worded message to **stderr**. | `main.c:606-609` | `spin -a /tmp/nosuch.pml` | **YES**: oracle stdout = `spin: preprocessing failed gcc -std=gnu99 … "/tmp/nosuch.pml" > "pan.pre"`; port stdout empty. | **W** | — |
| **G17** | CLI/streams | "no filename specified": C `printf(version)` then `fprintf(stderr, …)` then `fflush(stdout)`, so under a pipe stderr appears **first**; the port's `println!` flushes per line, so the version appears first in a `2>&1` capture. | `main.c:1126-1136` | `spin 2>&1` | **YES** (ordering observed). Content identical; only interleaving differs. | **C** | — |
| **G18** | `-p`, `-p -g`, `-s -r` | `Examples/for_example.pml`: the **simulator's** for-lowering emits `_f0r_t3mpN` + **line 0** where the oracle emits `_f0r_t3mp<scope>` + the source line. Visible in `-p` state lines AND in `-s`/`-r` `Send`/`Recv` `file:line` fields. Actively excluded from three gate lanes. | port `spin-flow` for-lowering vs `spin-pangen::forsel` | `spin -p -n1 -u200 Examples/for_example.pml`; `spin -s -r -n1 -u200 …` | **YES**: corpus `-p` sweep **1/78 DIFFER** and corpus `-s -r` sweep **1/78 DIFFER**, both exactly this model (`…for_example.pml:0 Recv 1,12,1` vs `…:23 Recv 1,12,1`). | **W** | `run-tests.sh:328-334` (`-p`), `:365-368` (`-s -r`), `spin-cli/tests/differential.rs:59` |
| **G19** | `-t` | Never-claim (`-2 start_claim`) and acceptance-cycle (`-1`) trails: honest refusal instead of replay. Note the stated blocker ("needs `comment()`") is **stale** — `comment()` is fully ported (`spin-pangen/src/comment.rs`, used by `-p` and by the in-flight `-I`). | `guided.c` `match_trail`; port `spin-sim/src/trail.rs:114-133` | build `pan` from a claim model, `./pan -a`, then `spin -t model.pml` | **YES**: oracle replays (`Never claim moves to line 3 [assert((x==0))]`, `assertion violated`, `trail ends after 3 steps`); port: `spin: -t replay of never-claim trails is not yet supported`. | **B** | E4 / T5.6 |
| **G20** | pangen | usertype `eval((a,b))` in an async receive: only a single operand is advanced. **Not** gated by `expr_supported`, so it emits wrong bytes rather than bailing. | `pangen2.c` recv-arg advance; port `spin-pangen/src/putstmnt.rs:1864-1869` (+ the "gate would need extending" note at `:1240`) | a usertype `eval((a,b))` async recv | **NO** — not reproduced (needs a usertype-eval model; flagged from the code comment). | **W** (if real) | `putstmnt.rs:1867` comment |
| **G21** | pangen | An untranslatable-but-valid LTL formula silently **drops** the claim, shifting later claims' line numbers and desynchronising `NCLAIMS`. | port `spin-pangen/src/claims.rs:78-90`, `panh.rs:425-430` | an LTL formula the port's `tl` cannot translate but C can | **NO** — no such formula found in the time available (LTL fuzz is 2 498 cases clean). | **W** (latent) | `claims.rs:80`, `panh.rs:427` |
| **G22** | pangen | `trace` bodies containing struct channel args are never `expand`ed → the walker bails and emits **empty** `pan.t/m/b`. | `spin.y:399` `expand`; port `spin-pangen/src/structexp.rs:38-41` | a `trace {}` with a struct chan arg | **NO** — not constructed. | **W** (detectable) | `structexp.rs:40` |
| **G23** | flow/pangen | `cross_dsteps` / `Rjumpslocal` ("jump into d_step sequence" / "non_local jump") fatals not ported — the port accepts. A port was attempted and **reverted** because a blanket `D_ATOM` rule false-rejected valid Promela; a guard probe locks the current lenience. | `dstep.c` `cross_dsteps`; port `spin-pangen/src/fsm.rs:237-245`, `pant.rs:365-371` | `goto` into the middle of a `d_step` | **NO** — inherited from the docs; not re-run. | **I** | C3 (SPIN-RS-REMAINING-GAPS §2.C) |
| **G24** | pangen | `depth > 32` "cycle of goto jumps" fatal not ported (returns `None`). | `pangen1.c:1240-1272` `huntele`; port `pant.rs:1211-1218` | a goto cycle deeper than 32 | **NO** | **I** | C1 (contradicted — §1 says DONE, §2.C says DEFERRED) |
| **G25** | diagnostics | W14: the two `unless` inside `d_step - ignored` warnings are never emitted. The `dstep.c:214` half fires at a codegen-walk `lineno` that has no AST equivalent. | `flow.c:1128` + `dstep.c:214`; port `spin-pangen/src/dstep.rs:196-203,536-541` | any `unless` inside a `d_step` | **NO** — inherited. | **C** | B1/W14 |
| **G26** | diagnostics | W15: `else` + i/o `saw '…'` / `near '…'` suffix diverges when a `;` separates the `if`/`do` from a following `::`/`for`/`skip` (bison reduction-point lookahead vs recursive-descent peek). | `flow.c:433` | see `FOUND_DIVERGENCES.md:38-79` | **NO** — inherited (the file's single live entry). | **C** | B2/W15, FOUND_DIVERGENCES |
| **G27** | diagnostics | W16: array `={list}` at a non-`init_ok` position — multi-occurrence re-emit **count** (order was fixed). | `pangen2.c:3170` | two or more `byte a[N]={…}` at non-`init_ok` positions | **NO** — inherited; docs contradict each other on whether it is closed. | **C** | B3/W16 (contradictory) |
| **G28** | embedded C | W17: a **Local** `c_state` with a malformed array init diverges in `pan.*` itself, not just the warning. Sub-item: `-S2` global `c_state` extern block unmodelled. | `spinlex.c:484`; port `spin-pangen/src/cstate.rs:283-296,350-357` | a Local `c_state` with a bad array init | **NO** — inherited. | **W** | B4/W17 |
| **G29** | `-S1`/`-S2` | **B8** (verified, high exposure): the `-S2` `spin: warning, make sure that the S1 model` / `also polls channel '<c>' in its claim` pair is deliberately unported. **B7** (inherited): the "incompatible with separate compilation" reject uses the core `Fatal` text, not C's exact 2-line stdout + the `Ntimeouts && Etimeouts` exception. **B10** (inherited): `provided(...)` + claim under `-S2` — C emits dangling `put_pinit` cases, port emits none. | `main.c:1386-1396` (B8), `main.c:1371-1408` (B7); port `spin-pangen/src/lib.rs:303-323`, `pant.rs:280-286` | `spin -a -S2 Examples/LTL/ltl_example.pml` | **YES for B8**: corpus `-a -S2` sweep = **6/78 DIFFER** (`p123`, `ltl_example`, `mobile1`, `mobile2`, `pftp`, `train`), **stdout only** — all `pan_t.*` match. The "no gate exercises it" framing is wrong: 8 % of the corpus does. B7/B10 not reproduced. | **W** (stdout) | B7/B8/B10 — but **the B8 exposure count is new here** |
| **G30** | gen.txt | B11: a parse-warning that precedes a `Program.2` diagnostic is emitted *after* it (needs a reduction-order diagnostic side-table). B9: the `-m` xs-tag warning's placement relative to the `parse_time_warnings` group can diverge. | `sym.c:354`; port `spin-pangen/src/lib.rs:514-537`, `spin-ast/src/parsewarn.rs:74-77` | gen.txt only | **NO** — inherited. | **C** | B11/B9 |
| **G31** | `-C` | Five `-C` residuals: `x = c + 1` (`invalid use of chan name`), `c = 5` / `c = mtypeconst` (`invalid asgn to chan`), `for (structvar in nonstruct_chan)` (`fatal("bad channel type…")`), the general "yacc `error` recovers and still prints the report" (= **G06**), and `-C -v` never-used warnings. | `sym.c:682`, `flow.c:990`; port `spin-pangen/src/chanaccess.rs:141-142,184-185` | see HANDOVER §4 | **NO** — inherited. | **I** | HANDOVER-OPUS5:121-132 (nowhere else) |
| **G32** | lexer | Identifier longer than C's `yytext[2048]`: C overruns the buffer and reports `syntax error saw '<garbage>'`, exit 1; the port accepts and generates a verifier, exit 0. | `spinlex.c:56` | a 5 000-char identifier | **YES**: oracle `syntax error saw '1987475062' near 'vvvv…'`, exit 1; port exit 0. | **I** | — |
| **G33** | LTL | A non-ASCII byte in an `-f` formula diverges (C sees a negative `char` → `Token(';')` = end-of-formula and counts **bytes**; the port sees a Unicode `char` and counts **chars**). Non-UTF-8 `argv` panics in `std::env::args()` before any flag is parsed. | `tl_lex.c`; port `spin-ltl/src/tl.rs:2565-2573` | `spin -f 'p ä'` | **NO** — not re-run (documented in the module doc). | **W**/**B** | `tl.rs:2565` |
| **G34** | harness | Coverage holes that hide gaps: `diff_run.sh:26` absolutizes model paths (hides **G03**); the corpus diff compares only the 6 `pan.*` + `gen.txt` (hides **G10**); `CLI_DIFF`/`VERIFY_PAN`/`THIRDPARTY_GEN`/`SIM_SEEDS`/variants are all opt-in (D3/D4/D10); `tests/thirdparty/report/` has no `manifest.tsv` so its 21 models never run (D12); `crates/spin-cli/tests/differential.rs` is `#[ignore]`d (D13); `gen_fuzz.sh` strips two diagnostics before diffing (D7); the generators never emit inlines, chan-fields-in-typedefs, remote-ref loop bounds (D8/D9). | — | — | **PARTIAL** (verified `diff_run.sh:26` and the 6-file comparison directly; the rest inherited) | **B** (process) | D3-D13 |
| **G35** | docs | `plans/SPIN-RS-REMAINING-GAPS.md` §1 (2026-07-29) marks B3/B5/B6/B12/C1/C5/C7 DONE while §2.B/§2.C still say SCOPED/DEFERRED; `plans/TIER5-PLAN.md:698-701` still names A5 as the top gap (disproven); `plans/FINISH-PORT-PLAN.md:102-107` "out of scope by design" is superseded by Tier 5; `FOUND_DIVERGENCES.md:66` contradicts its own Resolved entry. Nine in-code comments describe gaps that are demonstrably closed (see §4). | — | — | **YES** (contradictions confirmed by reading) | **C** (process) | — |
| **G36** | pangen | A duplicated/shadowed label can mark the wrong `visstate` entry. | port `spin-pangen/src/pang.rs:1436-1440` | shadowed label | **NO** | **W** (bounded) | `pang.rs:1440` |
| **G37** | flow | A forward remote-label self-reference: the port emits a transition where C errors. | port `spin-flow/src/build.rs:510-516` | forward `P[0]@L` self-ref | **NO** | **I/W** | `build.rs:512` |
| **G38** | sim | `-s` + an async send whose **later** field truncates: C interleaves the warning between the `Send` fields on one line; the port emits all warnings before the `Send` line. | port `spin-sim/src/sim.rs:1114-1117` | out-of-range send arg under `-s` | **NO** | **C** | `sim.rs:1116` |
| **G39** | sim | `enabled(_pid)` / `pc_value(_pid)` in a **local** process initializer: C's line-0 fatal is not reproduced. | port `spin-sim/src/sim.rs:265-269` | `enabled(_pid)` in a local init | **NO** | **I** | C6 |

### Confirmed NOT gaps (checked, no divergence)

`#include` of a second file (`src_file0[]` matches) · `-D`/`-U`/`-E` pass-through ·
`-N nvrfile` · CRLF line endings (the only diff was **G03**) · nested `/* /* */` and `//`
comments · string escapes (`\t`, `\\`, `\"`) · `c_code {}` blocks · integer literals up to
`i64` (`2147483648`, `3000000000`, `4294967296` all match) · 400-deep nested `if` and
2 000-deep nested arithmetic (no stack overflow, artifacts match) · `usage()` and `-V`
byte-identical with the right exit codes · `-o` with no parameter · `-f` with no formula ·
flags placed after the filename · `-t` with a missing trail file · **`-n` setting `tl_terse`**
(dead in C: `tl_main.c:116` resets it).

### Corpus × flag sweep (this audit, absolute paths, oracle vs port)

| Mode | Result |
|---|---|
| `-a` (7 artifacts) | **0/78 DIFFER** (the 17 initially reported were 16 × `_spin_nvr.tmp` = **G10**, and one 60 s-timeout artifact on `Examples/LTL/patterns.pml`, which matches at 120 s) |
| `-n1 -u200` | **0/78** |
| `-C` | **0/78** |
| `-C -g` | **0/78** |
| `-d` | **0/78** |
| `-p -n1 -u200` | **1/78** — `Examples/for_example.pml` (**G18**) |
| `-g -n1 -u200` | **0/78** |
| `-s -r -n1 -u200` | **1/78** — `Examples/for_example.pml`, same line-0 for-loop lowering (**G18**) |
| `-b -n1 -u200` | **0/78** |
| `-B -n1 -u200` | **0/78** |
| `-m -n1 -u200` | **0/78** |
| `-a -m` | **0/78** |
| `-a -o1` / `-a -o2` / `-a -o3` / `-a -o4` | **0/78** each |
| `-a -S1` | **0/78** |
| **`-a -S2`** | **6/78 DIFFER** — `Book_1991/p123.pml`, `LTL/{ltl_example,mobile1,mobile2,pftp,train}.pml`. All six differ **only on stdout**: the port omits C's `spin: warning, make sure that the S1 model` / `also polls channel '<c>' in its claim` pairs. All `pan_t.*` artifacts match. This is the **B8 deliberate scope-out** (`main.c:1386-1396`, `spin-pangen/src/lib.rs:303-316`) — but it is **not** a zero-exposure corner: **8 % of the corpus hits it** (**G29**). |
| **`-Z`** | **78/78 DIFFER** — every model, confirming **G02** corpus-wide. |

---

## 4. Stale in-code comments (no live gap, but misleading)

Reported by the marker sweep and spot-verified:

1. `spin-pangen/src/putstmnt.rs:1234-1236` — claims the rendezvous `boq` handshake diverges; it is implemented at `:1284-1320`.
2. `spin-pangen/src/putstmnt.rs:1521-1525` — claims probe/`len` guards make the walker bail; `pant.rs:551` admits them.
3. `spin-pangen/src/pant.rs:343-347` — claims `p123` is a known miss; all `FLOOR_*` are 78.
4. `spin-pangen/src/pant.rs:547-550` — claims `has_xu` models diverge in `pan.m`; closed.
5. `spin-pangen/src/pant.rs:1804-1854` — claims `run` with a STRUCT argument is unported; `structexp.rs:96-99` expands it (verified byte-exact by the marker-sweep agent).
6. `spin-pangen/src/forsel.rs:28-32` — the "inline captures `CurScope` at definition" premise died with the M0-M8 parse-time inline rework.
7. `spin-pangen/src/putstmnt.rs:1408-1411` — double-entry recv "not ported"; `pang::recv_dup_fatal` ports it.
8. `spin-pangen/tests/stagek_oracle.rs:4158-4160` — drepper_mutex3 residual; `tests/thirdparty/futexes/manifest.tsv` = 10 MATCH / 0 MISMATCH.
9. `spin-ast/src/unit.rs:89-94` — `active[undeclared]` "not reproduced"; C5 is now rejected.
10. **`spin-lexer/src/lib.rs:1133`** — "no corpus/cpp literal reaches even 7 digits" is true, but the deferral is now a **verified** divergence (**G13**).

---

## 5. Most valuable next work items

Ordered by (user-visible impact) ÷ (estimated effort).

1. **Fix the option loop (G01, G15) — hours, removes the worst hazard.**
   Port C's `strcmp(&argv[1][1], "run"/"search"/"replay"/"simulate")` arms and the
   `argv[1][1]=='\0'` → `usage()` fall-through. Even if `-run`/`-search`/`-replay` then
   *gate-reject* (`sim_and_verify` is a big subsystem), that converts four silent
   wrong-behaviour paths into honest refusals — exactly the project's stated policy.

2. **Fix `-Z` (G02) — under an hour.** Write `pan.pre` in the CWD, print nothing.
   `-Z` is xspin's entry point; today it is 100 % wrong.

3. **Fix `-qN` (G08) — under an hour.** Port `qhide`/`qishidden` (`mesg.c:628-648`) and
   thread a hidden-queue set into `SimOpts`; guard `sr_talk`. Removes another silent no-op.

4. **Decide the path question (G03) — small change, large blast radius.**
   Store cpp's verbatim `#line` string and canonicalize only where comparison needs it
   (i.e. fix `corpus_sim`, not the lexer). Then **de-absolutize `diff_run.sh:26`** so the
   gate actually covers relative invocations. This is the single biggest "the gate can't
   see it" hole.

5. **Non-UTF-8 input (G04) — medium.** Move the pipeline to `Vec<u8>` / `bstr` at the
   preprocess→lexer boundary, or at minimum fall back to a lossless byte-preserving
   encoding. C is byte-based; any Latin-1 comment or string breaks the port today.

6. **Emit the artifacts (G10, G05b) — small.** Write `_spin_nvr.tmp` where `ltl_list`
   does, write `pan.pre` where `preprocess` does, and port `alldone`'s / `fatal`'s
   `unlink` set. Then extend the corpus differ to compare the CWD file *set*, not just the
   6 `pan.*`.

7. **Close the three verified valid-input codegen bugs: G09, G11, G12.** Each is small,
   each is already localized to one function with a C citation, each is currently a silent
   wrong-bytes path on legal Promela. G12 changes a verification verdict.

8. **Re-scope E3 `-v` and E4 claim trails (G19).** Their documented blocker
   ("needs `comment()`") is **stale** — `comment()` is fully ported and already drives
   `-p` and the in-flight `-I`. These may now be much cheaper than the plans assume.

9. **Parse-error parity (G06).** The stream fix (`eprintln!`→`println!`) is one line and
   already makes the port closer. The text + `error`-production recovery is the real work
   and unlocks the whole B6 / `-C`-recovery / empty-file family at once.

10. **Reconcile the plan docs (G35) and the stale comments (§4).** Seven items are marked
    both DONE and SCOPED in the same file; three docs contain claims disproven weeks ago.
    A short pass turning §2.B/§2.C into pointers to §1 would stop the next session
    re-litigating closed work — which is exactly what the "verify every recalled memory
    claim empirically" standing directive exists to prevent.

**Also worth doing regardless:** make the harness see what it currently cannot — relative
paths (G03), the CWD artifact set (G10), the `for_example.pml` skip (G18), and the
`tests/thirdparty/report/` corpus that has no manifest (D12).

---

## Appendix — how to reproduce the sweep

```sh
mkdir -p /tmp/gapaudit && cd /tmp/gapaudit
# sweep.sh: oracle vs port over the whole corpus, ABSOLUTE model paths,
# comparing stdout + every pan.* artifact written to a per-run temp CWD.
TO=180 ./sweep.sh <label> <flags...>          # e.g. TO=180 ./sweep.sh gen-S1 -a -S1
```

Single-model pattern used throughout:

```sh
BIN=/home/dougct/Spin/target/release/spin
O=/home/dougct/Spin/tools/oracle/spin-oracle
rm -rf o r && mkdir o r
(cd o && $O   <FLAGS> /abs/path/model.pml >stdout.txt 2>&1; echo "exit=$?"; ls)
(cd r && $BIN <FLAGS> /abs/path/model.pml >stdout.txt 2>&1; echo "exit=$?"; ls)
diff -r o r
```

Note: the oracle writes `pan.pre` / `pan.*` / `_spin_nvr.tmp` into the CWD — always run it
from a scratch directory.
