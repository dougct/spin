# spin-rs consolidated roadmap

One document for everything still open, in the order it should be done:

* **Stage F — enable the new fuzzer** (first, because it is what makes the rest verifiable)
* **Stage P — the Phase 0-8 gaps** from `AUDIT-RUST-QUALITY-2.md` §8, updated for what has
  landed since, and merged with the 13 new defects the fuzz-v2 validation found

Sources consolidated here: `AUDIT-RUST-QUALITY-2.md` §8 (the original 9 phases),
`FUZZ-V2-PLAN.md`, `FUZZ-V2-STATUS.md` (what was built),
`FUZZ-V2-VALIDATION.md` (the independent audit of it), the codex adversarial review of
`21d90ca..26a0cbd`, `AUDIT-UNCLOSED-GAPS.md` and `SPIN-RS-REMAINING-GAPS.md`.

## Ground rules (unchanged, they apply to every step below)

* The gate for every step is `CLI_DIFF=1 SIM_SEEDS=1,2,3,17,99 ./run-tests.sh`, which must end
  `ALL CHECKS PASSED`. Where a step needs more, its **Verify** cell says so.
* **One finding per commit.** Several steps move `pan.*` bytes; two together cannot be bisected.
* Every ported mechanism cites its `Src/*.c` line **in the code, before the branch is written**.
* Steps are **[MECH]** (cannot change emitted bytes — compile + gate suffices) or **[ORACLE]**
  (needs fresh differential probing from a scratch dir under `/tmp`).
* Effort: **XS** < 1 h · **S** 1-3 h · **M** ½-1 day · **L** 2-4 days · **XL** its own milestone.
* Never run the oracle inside the repo — `-a`/`-Z`/`-C`/`-I` write `pan.*`/`pan.pre`/
  `_spin_nvr.tmp` into the CWD and parallel runs corrupt each other.

---

## What has closed since AUDIT-2 was written

Recorded so nobody re-does it. All gated, all on `spin-rs-migration`.

| Commit | What |
|---|---|
| `21d90ca` | 4 drop-in defects: `close_seq` on the BUILT sequence (false reject), `-run`/`-search`/`-replay`/`-simulate` strcmp parsing, `dont_simplify`, `-Z` |
| `0c42aa0` | G13 `strtol` out-of-range literal (value + stderr warning) |
| `26a0cbd` | `mov_lab` (special label on a goto) + the simulation exit status (`nr_errs` as a COUNT) |
| `a1a1cb2`… `a1f4aa0` | codex #8 (`-t` with no trail exited 0), #9 (chan-init placement warning did not count) |
| `e0668b0` | the LTL fuzz lane now drives the shipped binary, not a library helper |
| `cab57e2` | codex #1 (`xr`+`else`+i/o is a FATAL), #10 (`-Z` swallowed cpp's stderr), #11 (the `unless` join-target line) |
| `77ab8e6` | codex #5 — `cross_dsteps` + `Rjumpslocal`, and the three points at which C raises each fatal relative to the `creates proc` block |
| `9512133` | codex #6 — one source-ordered diagnostic stream; the generation exit status; **the model path kept verbatim** (= AUDIT-2 step 2.4 / B3, and fuzz-v2's finding #1) |
| `5a4bea7` | codex #2/#3 — `for_index` over scope-resolved symbols (= most of AUDIT-2 step 3.4) |

Phase items this closes outright: **2.4**, **3.2**, **3.5**, most of **3.4**, and part of **0c**.
Codex findings still open: **#4** (ltl formula parsed 8×, translate failure silently dropped) and
**#7** (`-run` compile-and-run driver).

---

# Stage F — enable the new fuzzer

`tools/fuzz2/` (22 files, ~7 000 lines, Python 3.11 stdlib only) currently lives in the worktree
`.claude/worktrees/agent-a1a1cb250d8439c5f`. It has been independently validated
(`FUZZ-V2-VALIDATION.md`): the numbers reproduce, it genuinely diffs the whole CWD (9 of 9
sabotaged ports caught), and **not one of its reported divergences was a false positive**.

Do Stage F before Stage P. It is ~1 % of the gate's runtime and it makes three whole classes of
defect visible that the current gate structurally cannot see: whole-CWD filesets, exit codes,
and stderr-vs-stdout separation.

## F0 — land the tree · [MECH] · **XS**

Move `tools/fuzz2/` and `plans/FUZZ-V2-STATUS.md` from the build worktree into the main tree, and
`plans/FUZZ-V2-VALIDATION.md` from the validation worktree. Add nothing to `run-tests.sh` yet.
Drop the validation-only scripts (`dif.sh`, `matrix.sh`, `strict_accept.py`, `triage.py`) or keep
them under a `tools/fuzz2/validation/` subdir — they are not part of the harness.

**Verify** `tools/fuzz2/run.sh tests` and `run.sh selftest` pass from the main tree.
**Then** remove both worktrees.

## F1 — count the swallowed exceptions · **BLOCKING** · [MECH] · **XS**

`fz/campaign.py:236-238` is a bare `except Exception: continue`, and the `cases`/`invocations`
counters increment *after* it. Proven by fault injection (`OSError(ENOSPC)` every 3rd call):

```
clean:  compared 64 cases | matched 44 | MISMATCH 20 in 16 sigs
fault:  compared 43 cases | matched 29 | MISMATCH 14 in 12 sigs
```

21 of 64 cases (33 %) vanished with no counter, no warning and no exit-code change — and
`models: 30` was unchanged, so it is not even inferable from the footer. If the lost third had
held the only mismatches the run would exit 0.

**Change** count into `local.errors`, print `errored: N` in the footer, and make `errors > 0`
fail the run.
**Why blocking** without it a green campaign is not evidence of anything.

## F2 — make `--budget` actually bound the run · **BLOCKING for the README recipe** · **S**

`--budget 5` measured **60.3 s**; with `--no-shrink`, 5.7 s. The shrink phase sits outside the
deadline, so the README's `FUZZ2_BUDGET_S=90` recipe can cost several minutes.

**Change** either put shrinking inside the deadline, or delete the README's claim that `--budget`
bounds the run and rename the flag to what it does (`--compare-budget`).

## F3 — register the deliberate scope-outs, and cross-check them · **BLOCKING for greenability** · **S**

`-c`/`-M` and `-l`/`-v`/`-w` are deliberately unsupported (`spin-cli/src/main.rs:105,112`) but
absent from `data/scope.toml`, while `SIM_DISPLAY_COMBOS` drives them anyway: **12 signatures /
15 occurrences (~10 % of all mismatches) are by-design noise.**

**Change** add the entries, and add a **reverse** cross-check: an `unsupported()` arm in the CLI
with no `scope.toml` entry must fail `selftest`, not surface as 12 mismatches.

## F4 — freeze coverage under `--gate` so runs replay · **BLOCKING for a gate** · **S**

`campaign.py:198` biases generation on the live, shared, concurrently-mutated coverage counter.
Two identical invocations gave 39 vs 40 signatures with 2 findings unique to each, and `case_id`
does not replay (`run.py gen` passes no coverage). **A green re-run therefore does not prove a
fix.**

**Change** pass a frozen snapshot (or `bias=0`) when `--gate` is set. Keep the live bias for
nightly hunting, where non-determinism is a feature.

## F5 — report what is skipped · SHOULD · **XS**

Exactly **336** probe comparisons are silently dropped (21 `expect="reject"` probes × 8 non-gen
lanes × 2 path modes; 2 988 possible − 336 = the 2 652 reported). There is no `skipped:` line, and
the skip keys on the *declared* expect rather than observed behaviour.

**Change** print `skipped: N (expect=reject on non-gen lanes)`.

## F6 — make PROBE-STALE cover every cell · SHOULD · **S**

Staleness is only evaluated for the gen lane in absolute-path mode. Demonstrated by mislabelling
a probe `accept`→`reject`: `--lanes gen` reports `STALE: 1`; `--lanes inspect` makes the probe
**silently vanish** (`comparisons: 0, STALE: 0`); `--path-modes relative` reports `STALE: 0`.
So a probe *can* decay into a no-op — the exact failure mode the mechanism exists to prevent.

**Change** evaluate staleness on whatever cell the run actually contains.

## F7 — bundle hygiene and honest docs · SHOULD · **XS**

* `diff.txt` holds the **original** model's diff while `minimal.pml` is the shrunk one; for
  finding `d13e2ffc` they describe different root causes. Write the minimal model's diff.
* The findings dir is never cleared (240 bundles accumulated across two port builds).
* `shrunk 22 of 118 (95 skipped)` is off by one.
* README lists L12/L13/L14/L17 as lanes; `stage_j`, `CLI_SURFACE` and `ltl_lane` are never called
  by the campaign. Either schedule them or delete them from the list.
* README says each of the 40 injectors declares the message it must provoke; **25 have an empty
  `expect_substr`** and auto-pass the BROKEN check. Say "15 of 40".
* `accept`'s "100 % oracle-accepted" is measured as *"pan.c non-empty"* (`accept.py:68`), not
  exit 0. Strictly re-measured: **99.45 %** — 22 of 4 000 models draw a diagnostic, ~6 of them
  hard `Error:`s. Either tighten the check or state the threshold as 99.5 %.

## F8 — the swap-in · [MECH] · **S**

Add ONE serial step to `run-tests.sh`, before the existing fuzz steps:

```
tools/fuzz2/run.sh tests                                   # 0.7 s   HARD
tools/fuzz2/run.py selftest                                # 1.8 s   HARD (after F3)
tools/fuzz2/run.py accept --models 250 --seeds 1,2         # 2.8 s   HARD at the 99.5 % threshold
tools/fuzz2/run.py probes --lanes gen --report-only        # 2.2 s   REPORT-ONLY
```

**≈ 7.5 s total, ~1 % of the 13-minute budget.** `accept` is a *generator* test and independent
of the port, so it can be hard from day one. `probes --lanes gen` becomes hard once PD-A and PD-Q
(below) are either fixed or triaged into `known` entries — it is the cheapest high-value lane in
the harness (35 divergences / 14 signatures today).

## F9 — nightly lanes · **XS**

| lane | time | note |
|---|---|---|
| `probes` full matrix | 13.8 s | drop `--path-modes relative` → ~7 s; it adds **zero** signatures today |
| `accept --models 1000 --seeds 1,2,3,4` | 25.6 s | |
| `campaign --profile smoke --no-shrink --budget 30` | ~30 s | report-only, and only after F1/F2/F4 |

## F10 — do NOT retire the old fuzzers yet

`gen_fuzz.sh` / `sim_fuzz.sh` / `inline_fuzz.sh` stay until parity is **measured**. fuzz2's
generator is stronger on grammar breadth (153/164 catalogued features in a 180-model run, versus
a current gate whose 45 models per commit contain no goto, inline, `xr`/`xs`, poll, `timeout`,
`_pid`, `enabled`, `D_proctype`, named mtype, preprocessor directive, embedded C, `++` or ternary,
and no printf conversion but `%d`) — but it is currently non-reproducible (F4) while the old
lanes are seed-deterministic.

---

# Stage P — the phase gaps

Phase 0 first: **every confirmed finding sits in one of its four holes.** Note that Stage F
already closes two of them from a different direction (whole-CWD filesets and stream separation),
so F8 landing first shrinks Phase 0.

## Phase 0 — make the findings visible to the gate · **M** · [MECH]

Nothing here changes emitted bytes; it exists so Phases 1-6 are verifiable and cannot silently
regress.

| Step | Change | Verify | Effort |
|---|---|---|---|
| **0a** | **Reject-parity lane.** New `crates/spin-cli/tests/reject_parity.rs` + `tests/reject/MANIFEST.txt`, ~30 invalid models. Assert parity of **(exit code, the set of files written, the first stdout line, the first stderr line)**. Seed from PD-N/PD-O/PD-P/PD-Q/PD-R plus §1.1's B5/B18/B21b. Assert `total == manifest length`. | the lane must FAIL today for the known rows — land them `EXPECT_DIVERGE` and flip as Phase 3 lands | **M** |
| **0b** | **stdout/stderr separation** in the CLI differential. | must FAIL on N1/PD-Q today | **S** |
| **0c** | **Relative-path corpus lane** — run one existing corpus lane as `cd $(dirname m) && spin -a $(basename m)`. *(Partly done: `exitcode.rs::relative_model_path_is_kept_verbatim` covers one model; the corpus-wide lane is still missing.)* | now PASSES (2.4 landed) — it is a regression lock, not a bug finder | **S** |
| **0d** | **Cold-cache switch** — honour `SPIN_LTL_NO_CACHE=1` in `claims.rs`'s `/tmp` Büchi cache; set it in `run-tests.sh`. (B25.) | gate; `SPIN_LTL_NO_CACHE=1 cargo test -p spin-pangen`. LTL lanes get slower (~55 s/claim cold) — measure first | **S** |
| **0e** | **Un-vacuum the five weak corpus lanes** (T1-T5): give each a processed-count floor like `corpus_gen.rs:316`. Also `corpus_sym.rs:44`, whose assertion is structurally incapable of failing. | gate — a lane that was silently skipping will now fail, which is the point | **S** |
| **0f** | **Extend `compile_verifier` beyond the corpus** — compile the probe/fuzz models' `pan.c` too. | `VERIFY_PAN=1`; must FAIL on N4 today | **M** |

## Phase 1 — the drop-in killers · **M-L** · [ORACLE]

The ways the port is unusable as a `spin` replacement: it rejects valid input, or emits C that
does not compile. Nothing else before these.

| Step | Finding | Change | Verify | Effort |
|---|---|---|---|---|
| **1.0** | **PD-A — `byte a[k]` FALSE REJECT (NEW, fuzz-v2)** | An entirely unported grammar production: `Src/spin.y:520-535`, `vardcl : NAME '[' NAME ']'` — *"make an exception for an initialized scalar"* — with a `warning: '%s' in array bound evaluated as %d` (and `evaluated as 1 by default (to avoid zero)`) on stderr. Port it. | `byte k = 4; byte a[k]; active proctype P(){a[0]=1}` → oracle exit 0 + six pan.* + the warning; port today exit 1, **no artifacts**, `spin: expected a constant expression, found Name("k")`. Affects `-a`/`-d`/`-C`/`-I`/sim. | **M** |
| **1.1** | **B22 — implied-semicolon FALSE REJECT** | `follows_token` keys on the raw `Tok::Name(_)`. C's `specials[]` (`spinlex.c:1348-1353`) lists **`NAME` only**; `check_name` (`:1898-1902`) returns `UNAME`/`PNAME`/`INAME` for typedef/proctype/inline names, none of which are special. Thread the parser's `NameKind` into `Parser::ensure`. | 3 probes: newline after an **inline** name (`inline foo(){skip}` … `foo⏎();`), after a **typedef** name, after a **proctype** name in a remote ref (`y = Q⏎[0]@L;`). Each rc=1/no artifacts → rc=0 + six byte-identical pan.*. The ASI decision touches every model: re-gate `corpus_gen` 78/78 × 7 **and** `corpus_pp`. | **M** |
| **1.2** | **N4 — `q??eval(<struct>)` emits non-compiling `pan.m`** | Expand a struct-typed `eval` operand into one `, 1, <field>` pair per leaf field (`pangen2.c:2822-2829`); pad to `Mpars`. **If it cannot be done faithfully in this pass, make it `Error::Unsupported` — never emit the current bytes.** The comment at `putstmnt.rs:1344` calling a single `, 1, <e>` "the common case" is the forbidden hack pattern stated outright. | the §2 N4 probe + `gcc -c pan.c` must succeed (0f locks it in); under `-n1 -p` the port must stop taking `else` | **M** |
| **1.3** | **N1 / PD-Q — parse errors on the wrong stream, in the wrong shape** | Route parse/semantic errors to **stdout** (C's `printf`-based `non_fatal`/`yyerror`, `main.c:1256`), keeping `spin.y:475-479`'s array-init warning and `spinlex.c:1584`'s `value out of range` on stderr — those two really are `fprintf(stderr,…)`. fuzz-v2 shows this is 10 probes wide: the oracle prints `spin: <file>:<line>, Error: syntax error …` (+ often `aborting (ana_stmnt)`), the port prints e.g. `spin: expected an expression, found Semi` with no file:line. The stream half is XS; the **shape** half is step 8.4. | step 0b; `spin -a bad.pml 2>/dev/null` must show the message | **XS** (stream only) |

> **Why 1.0/1.1 first.** A false reject is the only failure mode with no user workaround.

## Phase 2 — cheap correctness, provably zero corpus surface · **S** · [ORACLE, low risk]

Each is 1-40 lines with a one-line C citation and no corpus surface. Land as one small series.

| Step | Finding | Change | Verify | Effort |
|---|---|---|---|---|
| **2.1** | **B2 — `NTIM` write-never** | add the missing `else`: a `timeout` inside a claim moves from `Etimeouts` to `Ntimeouts` (`main.c:1382-1385`). `facts.rs:883-885`. | `never{do :: timeout -> break :: else od}` → `#define NTIM 1`. The 4 corpus `timeout`s are all in proctype bodies. | **XS** |
| **2.2** | **B5 — `priority` range fatal** | port `mk_rdy`'s `if (weight < 1 \|\| weight > 255) fatal("bad process priority, valid range: 1..255")` (`sched.c:70-72`) into the `Error::Fatal` path. | `active proctype Q() priority 0 {skip}` (also 256, 300) → rc=1, no artifacts, exact text. Corpus priorities are 1..5. | **S** |
| **2.3** | **B4 — `priority 0` indistinguishable from no clause** | `priority: Option<i64>` on `Proctype`/`InitProc`/`Expr::Run`; count `has_priority` on `Some(_)` (`spin.y:875-876` bumps on the clause's PRESENCE). | `proctype Q(){skip} init{run Q() priority 0}` → `HAS_PRIORITY 1` + `HAS_ENABLED 1` + `NOREDUCE 1` + the two `if (TstOnly) return (II+1 == now._nr_pr);` blocks | **M** (wide, mechanical) |
| ~~2.4~~ | ~~B3 `#line` canonicalization~~ | **DONE `9512133`** | | |
| **2.5** | **B34 — dropped array-`= expr` warning** | push a `Diagnostic` for `spin.y:475-479`'s `warning: %s:%d initialization of %s[] could fail if placed here` — **to stderr**. `build.rs:828-831`. | `active proctype P(){byte y=2; y=3; byte a[3]=7; a[0]=a[1]}` → the stderr line; pan.* unchanged | **XS** |
| **2.6** | **N7 — uninitialized-channel messages** | port `mesg.c:142` and `:222`. C prints and continues, so the surrounding trace is unchanged. | `chan c; c!1` and `chan c; byte v; c?v` under `-n1` | **XS** |
| **2.7** | **N8 — poll never prints `[Recv]`** | call the existing `sr_talk` port on the poll path. C's gate is `(verbose&8) && !Rvous && depth >= jumpsteps`; `full` only selects the label (`mesg.c:435-438`, `:456-459`). | `q?[1,b]` and `q??[1,b]` under `-n1 -p -r -s` | **S** |
| **2.8** | **PD-J — `Starting P with pid N` loses ` priority N` (NEW)** | `proctype P() priority 3 {skip}`; `sched.c:52-56` prints the suffix when `has_priority`. | fuzz-v2 probe `u03_proctype_priority` | **XS** |
| **2.9** | **PD-G — `Escape taken <file>:<line>` never printed (NEW; = 5.4/B48)** | `run.c:276-282`. | `{g=1;g=2} unless {g>0->g=3}` under `-p -g` | **XS** |
| **2.10** | **PD-F — `printm()` default arm dropped (NEW)** | pan.c loses `if (strcmp(s,"_unnamed_")==0) switch(x){default: Printf("%d",x); return;}` when only NAMED mtype lists exist. | fuzz-v2 probe `d03_mtype_named` | **S** |
| **2.11** | **PD-E — `-d` prints the wrong proctype count (NEW)** | `byte n = 3; active [n] proctype P(){skip}` → oracle `proctype P 3`, port `proctype P 0`. Same for `D_proctype`. | probes `u01_active_name_count`, `u02_dproctype` | **S** |

## Phase 3 — accept/reject parity (the silent-accept cluster) · **M-XL** · [ORACLE]

The port writes six `pan.*` and exits 0 where the oracle rejects with nothing. **Order matters** —
C's precedence is pipeline order; land them in C's order and re-check the earlier ones each time.

| Step | Finding | Change | Verify | Effort |
|---|---|---|---|---|
| **3.1** | **B21b — duplicate `else`** | replace the `position(…Else…)` scan with C's full `z`/`prev_z`/`move_else` walk, fatal on the second (`flow.c:403-405`); C's loop also `continue`s over options with `!z->this->frst` when computing `prev_z`/`ref_chans`. `build.rs:1194-1204`. | 0a row; `if :: else->x=1 :: else->x=2 :: x>5->x=3 fi` | **S** |
| ~~3.2~~ | ~~B21a `xr`/`xs` + `else` + i/o~~ | **DONE `cab57e2`** | | |
| **3.3** | **B20 — `has_chanref` over-recursion** | restrict to the option's own first element node: C's `has_chanref` (`flow.c:304-323`) walks one Lextok's `lft`/`rgt`, and `ATOMIC`/`D_STEP`/`IF`/`DO` children hang off `n->sl`, which C never enters. **Also add the missing direction** — C *does* return 1 for a `Label{body: Send}` option head. | `if :: atomic{full(q)->skip} :: else->skip fi` → no `dubious use of 'else'`, no `HAS_BADELSE`/`NOREDUCE`. **CAN move a corpus model's pan.h** — re-gate 78/78 × 7 carefully | **M** |
| **3.4** | **N10/N5 — for-in fatals** | **Mostly DONE `5a4bea7`.** Residual: C's two remaining struct-index checks — `bad channel type %s in for` (the channel must carry exactly one STRUCT message field, `flow.c:986-991`) and `type of %s does not match chan` (`match_struct`, `:993`). Both need the channel's message-type list, which `SymbolTable` does not carry per-symbol. | `typedef T{byte a}; chan c=[2] of {byte}; T s; for (s in c)` → `bad channel type c in for` | **S** |
| ~~3.5~~ | ~~N9 `creates proc` before a flow fatal~~ | **DONE `77ab8e6`** (all three of C's fatal points now reproduced) | | |
| **3.6** | **B18 — non-struct `.field`** | make the `unwrap_or_default()` fallback an `Error::Fatal`: `structs.c:376-388 validref` (`no field '%s' defined in structure '%s'`) then `pangen1.c:1322` (`undeclared structure element %s`). `putstmnt.rs:824`, `:869`. | 0a row; `byte g; active proctype P(){g.f=1}` | **S** |
| **3.7** | **B21c / PD-N — undeclared variable, unknown `run` target, send arity** | `run` of an undefined proctype and send-arity are small. **The undeclared-variable check is not** — it needs a real name-resolution pass. fuzz-v2 rates this the worst of its Tier 4: the port ships a working verifier for `active proctype P(){ missing_name = 1 }`. | 0a rows; also `byte x; byte x;`, `chan q…; q++`, `STDIN?v` | **XL** — its own milestone; do the two small ones here |
| **3.8** | **PD-O — exit 0 where the oracle exits 1, artifacts on both sides (NEW)** | `active [300] proctype P()` → `Error: max nr of processes is 255` (`spin.y:174-175`, a `non_fatal`); late array-list initialiser; duplicate label under `-d` (where the port also prints the wrong line for the second `L`). | fuzz-v2 probes `r13`, `r19` | **S** |
| **3.9** | **PD-P — port ACCEPTS an LTL formula the oracle rejects (NEW)** | `ltl c { [] (len(q) <= 2) && <> empty(q) }` → oracle exit 1 `syntax error saw 'function-name: empty'`; port exit 0 with a full claim in pan.b/m/c. Related to codex #4 — the same "translate failure is silently dropped" seam. | fuzz-v2 probe `l07_ltl_chan_probe` | **S** |

## Phase 4 — the two large unported mechanisms · **L** · [ORACLE, highest regression surface]

Each gets its own commit and its own adversarial review. Do not combine; do not start before
Phase 0.

| Step | Finding | Change | Verify | Could break | Effort |
|---|---|---|---|---|---|
| **4.1** | **B19 — `prune_opts`/`check_sequence` not ported at all** (0 hits workspace-wide; the largest single unported C mechanism found) | port `check_sequence` (`flow.c:108-136`) and call it where C calls `prune_opts($$)` on **every** `IF`/`DO` reduction (`spin.y:616`, `:623`). It unlinks the 2nd+ consecutive **unlabelled** `skip` from each option (`e->status \|= DONE; le->nxt = e->nxt;`), guarded by `e != s->frst && e != s->last && e != s->extent` and `ntyp != PRINT/PRINTM`. `is_skip` and `has_lab(e,0)` both already exist in the port. | `byte x; active proctype P(){ if :: skip; skip; x=1 :: x=2 fi; x=3 }` → `src_ln0` must become `0,4,0,4,5,3,7,7,8,0` (today `0,4,4,4,…`), `src_file0` 3 ranges (today 1), `pan.t` 751 lines (today 752). Then full gate **+ `VERIFY_PAN=1`**. | changes **state numbering** for any model with consecutive unlabelled `skip`s in an option — a pan.m/pan.t/pan.c change across the board. The one step where a corpus regression is plausible. | **L** |
| **4.2** | **B1 — `ModelFacts` computed on the pre-lowering program** | generalise the single-flag retro-patch at `lib.rs:423-425` into `facts.rescan_claims(&lowered)` right after `lower_ltl`. C's counters (`Etimeouts`, `has_priority`, `has_np`, `has_pcvalue`, `has_enabled`, `has_last`) fire in `nn()`/the grammar, and C re-reads the generated claim through the same lexer/parser — so C's counters see the claim body; the port's post-parse walk never does. Delete `walk.rs:5-8`'s stale promise (D1) as part of THIS step. | 7 probes, one per flag: `ltl q { [] (timeout) }` → `NTIM 2` + `ETIM 1` + `q_cond` back to `(!(trpt->tau&1))`; `[] (_last==0)` → `HAS_LAST 3`; `[] (np_)` → `HAS_NP 3`; `[] (enabled(0))` → `HAS_ENABLED 1` + the pan.m `if (TstOnly) return 1;`; `[] (pc_value(0)==1)` → `HAS_PCVALUE 3`; `[] (_priority==1)` → `HAS_PRIORITY 3` + `HAS_ENABLED 1`; `REM_REFS` unchanged | **double-counting.** The corpus has ltl models (`pftp.pml` ×3, `ex_6.pml`); their formulas use only boolean atoms and channel polls so no flag should move — but a naive re-run over the whole lowered program counts proctype bodies twice. **Scan only the claims.** | **L** |
| **4.3** | **PD-B / PD-C — the generated verifier loses two `uerror`s (NEW, fuzz-v2)** | `D_proctype W(){skip} init{run W()}` — every transition is missing `if (trpt->o_pm&1) uerror("non-determinism in D_proctype")`. `xr g5; g5??v8,…` — missing `uerror("rand receive on xr channel violates po reduction")`. **These are verifier SEMANTICS, not cosmetics: the generated pan no longer detects the condition.** | probes `u02_dproctype`, `s11_xr_poll_sorted`; then `VERIFY_PAN=1` | **M** |
| **4.4** | **PD-D — `src_ln0` line map wrong (NEW, fuzz-v2)** | Two minimal shapes: a labelled empty statement (`end_L:;` → oracle `0,3,3,4,0`, port `0,2,3,4,0`) and a multi-line `{…} unless {…}` (oracle `…,8,9,0`, port `…,7,9,0`). Also in `pan_s.c` under `-S1`. 8 signatures / 30 occurrences. | probe `s23_unless_do` | **M** |

## Phase 5 — simulator default-path divergences · **M** · [ORACLE]

All reachable with no flags (`spin -n1 model.pml`). B42 changes `Priority_Sum`, which feeds
`Rand()%Priority_Sum` in `pickproc` — it shifts the **whole random trace**. B42 and B43 go in
**separate commits** so a trace shift is attributable.

| Step | Finding | Change | Verify | Effort |
|---|---|---|---|---|
| **5.1** | **B42** | `run` with no `priority` clause always weighs 1: `spin.y:837` (`$$->val = ($7) ? $7->val : 0;`) → `sched.c:233-235` (`if (m->val < 1) m->val = 1;`). | `active proctype Q() priority 5 {printf("prio=%d\n",_priority)} init{run Q()}` → `prio=5` then `prio=1`. **Re-gate `multi_seed_sim` across all seeds** — the trace can legitimately move | **S** |
| **5.2** | **B43** | evaluate `run` actuals **after** `nproc++`: `sched.c:243-246` is `runnable(...)` → `announce()` → `setparams(...)`. | `proctype P(byte k){printf("k=%d\n",k)} init{run P(_nr_pr)}` → `k=2` | **S** |
| **5.3** | **B44 + B47** | port `Enabled1`'s `TstOnly` rendezvous probe (`run.c:608-618`; `sched.c:812-815` is the early-out), and add the `has_enabled && u_sync > 0` error (`sched.c:641-645`). | the §1.1 probes (`en=0`, and `cannot use 'enabled()' in models with synchronous channels.`). The exit code already matches — assert the TEXT | **M** |
| ~~5.4~~ | ~~B48 `Escape taken`~~ | folded into **2.9** (fuzz-v2 PD-G) | | |
| **5.5** | **B45** | gate `try_escapes` on `!s_trail` — C's whole escape loop is inside `if (!s_trail)` (`run.c:259`). `Sim::s_trail` exists and is simply not consulted. | `VERIFY_TRAIL=1` + a timeout-guarded-escape trail probe | **S** |
| **5.6** | **B49** | drop the spurious `depth >= jumpsteps` at `sim.rs:2165` and `:1185`; `sched.c:698`/`:816` have no such term (it is correct only on the normal step trace, `:701`). | `-j3`: the depth-1/2 `<<Not Enabled>>` lines must appear | **XS** |
| **5.7** | **B46** | add the `s_trail` term to `announce`'s early return (`sched.c:206-211`), then either wire `talk_step` into `replay_stmt`/`replay_dstep` (`guided.c:358-377`) + the `terminates` line (`:254-265`), or reject `-t` + `verbose&(4\|32)` in `SimOpts::unsupported`. **The `spin-tier5-cli-flags` note claiming `-t -p` needs `comment()` is stale** — `Sim::talk_step` already uses `spin_pangen::render_comment`. | `VERIFY_TRAIL=1` | **M** |
| **5.8** | **B55** | **Do not "fix".** Matching `sched.c:769-775` exactly reproduces a C **hang** (with `-j2` on a model blocking at depth 1, C never sets `Tval`). Document with the C line. | — | **XS** |
| **5.9** | **PD-H / PD-I — remote refs in the sim (NEW)** | `(Q@L)` rendered instead of `(Q._p==L)`; and the value line after `g = Q:v` is missing (`[g = Q.v]` prints but not the following `g = 3`). | probes `e13_remote_label_noidx`, `e14_remote_var_noidx` | **S** |
| **5.10** | **PD-K — `#include` attribution at RUNTIME (NEW)** | `sub/dir/m.pml` includes `inc.pml`; an error inside the include is reported against the top-level model. The parse-time half was fixed in `9512133`; the runtime half was not. | campaign `0beb1e8b` | **S** |
| **5.11** | **PD-L — `value (…) truncated in assignment` (NEW)** | spurious, missing, and mis-lined truncation errors — 4 distinct findings, one of which changes the exit status 53→52. Not minimised by the validation; needs a port owner. | campaign `362dcc5d`, `79fb6f89`, `28d61af0`, `6c57aeae` | **M** |

## Phase 6 — the CLI argument parser · **S** · one commit · [ORACLE]

`crates/spin-cli/src/main.rs:14` promises *"never a silently-wrong run"*. These break it, and all
are in one function.

| Step | Finding | Change | Verify |
|---|---|---|---|
| **6.1** | **B53** | `tail.parse().unwrap_or(0)` → C's `atoi` leading-integer-prefix semantics. Sites: `main.rs:300` (`-j`), `:315` (`-n`), `:352` (`-S`), `:370` (`-u`). | `-n1 -u3x` must stop at `depth-limit (-u3 steps) reached`; today the limit is **silently discarded** |
| **6.2** | **B52** | `verbose \|=` → `verbose +=` at `main.rs:295/308/330/350/362/371/376`; C uses `+=` at every `case 'g'/'l'/'p'/'r'/'s'/'v'/'w'`, so a repeated flag carries into the adjacent bit. | `-r -r` → oracle `verbose == 16` (behaves as `-s`); port today `8`. Also `-p -p` |
| **6.3** | **B50** | port `qhide(atoi(&argv[1][2]))` (`main.c:943-945` → `mesg.c:628`) **or** add `-q` to `Cli::unsupported`. | **re-derive the repro first** — AUDIT-1's could not be reproduced. If no observable exists, prefer `unsupported()` |
| **6.4** | **B54** | port `strcpy(PreProc, &argv[1][2])` (`main.c:936-938`) **or** add `-P` to `unsupported()`. | `-P/bin/true`: oracle rc=1 + `syntax error` (it really runs the given preprocessor); port today rc=0 + `1 process created` |
| **6.5** | **N2 / PD-1 — `_spin_nvr.tmp` (NEW evidence)** | The oracle LEAVES it in the CWD after `-a`/`-d` on any model with an inline `ltl {}`; C only unlinks it in `fatal()` and on the `-run` path (`main.c:471,1271`). The port never writes it — yet its own pan.m emits `// STATE … _spin_nvr.tmp:N` comments referring to a file it never creates. 28 probe comparisons + 14 campaign signatures. | `ls` after `spin -a <ltl model>` |
| **6.6** | **PD-2 — `pan.pre` after `-C`/`-I` (NEW)** | Those modes `return 0` from `main()` **without** calling `alldone()`, which is what unlinks `out1 == "pan.pre"` (`main.c:270-272`, `1182-1199`). The port deletes/never writes it. 846 probe comparisons. | `ls` after `spin -C m.pml` and `spin -I m.pml` |
| **6.7** | **PD-S — cpp failure surface (NEW)** | `#if 1` with no `#endif`: oracle prints `spin: preprocessing failed gcc -std=gnu99 … > "pan.pre"` on **stdout**; port prints `spin: cannot preprocess <path>: preprocessing failed (exit status: 1)` on **stderr**. The largest single stdout family in the campaign (×20). | campaign `838a590f` |

> **6.5/6.6 are gap G10** and were catalogued but never observable: G34 notes that the corpus
> diff's fixed 6-file comparison hides them. Stage F is the first harness in the tree that sees
> them, which is a concrete argument for doing Stage F first.

## Phase 7 — de-duplication and API hardening · **M** · [MECH except where noted]

No output change intended. Land after Phases 1-6 so a bisect over a correctness fix is not
tangled with a rename.

| Step | Items | Change | Risk |
|---|---|---|---|
| **7.1** | I4/A2a/A2d/A6 | delete the duplicate `find_max`; make `spin_sym::type_code_of` `pub` and delete the `spin-sim` copy; hoist the doubled `hidden_globals` call. Pure deletions. | [MECH] |
| **7.2** | A2e/B16 | rename the sim's `mtype_list_of` → `runtime_mtype_list_of` (same name, **opposite** answer for a bare `mtype`); use `spin_ast::MtypeTable::UNNAMED` instead of re-spelling `"_unnamed_"`. | [MECH] |
| **7.3** | A2b | unify `sputtype` into one function returning C's `(text, printable)` pair (`sym.c:498`); fix the literal `mesg.c:?` non-citation. **The two current copies disagree.** | [ORACLE — verify `-d` + pan.h on the corpus] |
| **7.4** | I6/A3/B7 + I7/A7/B8 | `nottop: u8` → an exhaustive `enum LabelCtx` covering C's cases 1-7 plus `close_seq(8)`/`(9)` (`flow.c:1057`/`:1067`), **no `_` arm**; make `placed_incorrectly_text` infallible so `unwrap_or_default()` disappears. | [ORACLE — low] |
| **7.5** | A2c/D6 | move the shared `close_seq` first line into one function parameterised by the new enum; `spin-ast`'s `LabelOnOption` delegates. | [ORACLE — low] |
| **7.6** | I3/B35/B28 | consolidate the four `huntele` ports; decide `stopat` explicitly; either add C's `infinite goto loop` / `confusing control structure` fatals to all of them or point at `fsm.rs` as authoritative. Fix the UNLESS arm: C returns the **UNLESS element** (not the recursion target) when the resolved target is non-atomic in an atomic context. *(Note `77ab8e6` added a FIFTH partial huntele in `spin-sim` (`huntele_startup_fatal`) and a sixth in `spin-flow` (`huntele_hits`) — both deliberate ports of distinct C call sites, but they belong in this consolidation.)* | [ORACLE] |
| **7.7** | D1-D9 + A18/A19/A20/B31/B32 | the comment sweep — one commit, no code. **Do D1 as part of 4.2, not here** (deleting the promise without fixing the bug is worse than leaving it). | [MECH] |
| **7.8** | I8/I9 | replace the 5 crate-level `#![allow(dead_code)]` with targeted per-item allows (expect to find dead code); give each of the 20 `#[allow(clippy::too_many_arguments)]` a one-line justification citing the C signature. | [MECH] |
| **7.9** | §4.2 | make the `putstmnt` ↔ `node_supported` two-list invariant enforceable: a test walking every `Expr`/`Stmt` variant through both, or turn the two `unreachable!`s into `Err(Unsupported)`. | [MECH] |

## Phase 8 — ergonomics · **M-L** · [MECH]

Strictly behaviour-preserving. Do **not** start before Phase 4 has landed and been gated.

| Step | Items | Change |
|---|---|---|
| **8.1** | I1/A4 | `Program` tuple → named struct, via a three-step migration: (1) add `pub` accessors, (2) mechanically replace the 106 `.N` sites crate by crate, (3) flip to named fields and drop the accessors. Each step compiles independently, so byte-output is provably unchanged. |
| **8.2** | §5.1 "worth fixing" | one "no functional change" commit: `or_fun_call` (8), `assigning_clone` (12), `format_push_string` (31 → `write!` into the existing buffer), `map_unwrap_or`/`option_if_let_else` (83), `needless_for_each` (25), `unnested_or_patterns` (11). |
| **8.3** | A15 + B37 + B38 | replace the single-variant `_ =>` wildcards with named variants; that immediately exposes `spin-sym/src/lib.rs:434` (`Unit::Trace` never gets `collect_locals`, so trace-body decls never enter the symbol table and a trace `chan` consumes no `Nid`) and `spin-ast/src/query.rs:272-295` (`expr_scan` drops `Expr::Run` args and every remote-ref index). Fix both. |
| **8.4** | I2/A1/B6(a) + PD-Q | the parser error **type**: `ParseError { file, line, kind }` rendered as C's `spin: <f>:<l>, Error: syntax error\tsaw '<explain>'`. `explain`/`nn_suffix` already exist from M7.5d. **Its own milestone with its own adversarial review.** Do **not** attempt B6(b) (yacc `error`-production recovery) in the same change. |
| **8.5** | A14/A10/A9/A8 | boolean-parameter newtypes; decompose only `dstep.rs:383` and `build.rs:1058` (the two genuinely mixed functions) and add a doc line to the rest saying they are 1:1 C mirrors; map-key allocation. **A8 (symbol-table linear lookup) should NOT be done** — measured at parity with the oracle (29.7 ms vs 30.2 ms on the largest corpus model). |

---

## Explicitly DO NOT DO

Each of these has bitten someone before.

1. **Do not reorder emit statements in `spin-pangen`.** Byte identity depends on C's interleaving
   of `fd_tc`/`fd_th`/`fd_tt`/`fd_tm`/`fd_tb` writes.
2. **Do not convert the `BIT`/`BYTE`/`SHORT`/`INT` type codes to an enum.** Their numeric values
   **are** the bit widths — C's deliberate trick — and the port relies on the arithmetic.
3. **Do not "clean up" doc comments for `clippy::doc_markdown` (327 warnings).** They quote C
   identifiers and `Src` paths by design; backticking breaks the grep-ability that made the
   citation census possible.
4. **Do not "fix" the `cast_*` lints (≈256).** C's arithmetic is `int`; the truncation *is* the
   port.
5. **Do not "fix" B55.** Matching `sched.c:769-775` faithfully reproduces a C hang.
6. **Do not delete `walk.rs:5-8`'s stale comment (D1) without fixing B1.**
7. **Do not "fix" the oracle SIGABRT.** `active proctype P(){ typedef T { byte a }; skip }` aborts
   C at `spinlex.c:1714` (`scope_level > 0`), exit 134, core dumped. The port's clean exit 1 is
   correct — register it as a scope-out so the fuzzer stops reporting it.
8. **Do not retire the old fuzz lanes before F10's parity measurement.**
