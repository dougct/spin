# spin-rs consolidated roadmap

One document for everything still open, in the order it should be done:

* ~~**Stage F — enable the new fuzzer**~~ — **COMPLETE 2026-08-06** (F0-F10), and the five
  items it spawned (F11a-e) **closed 2026-08-07**. It went first because it is what makes
  the rest verifiable, and `probes` is now a hard gate — see the F11 note below before
  landing any Stage P step, because a fix will fail step 5d until its scope-out is retired.
* **Stage P — the Phase 0-8 gaps** from `AUDIT-RUST-QUALITY-2.md` §8, updated for what has
  landed since, and merged with the 13 new defects the fuzz-v2 validation found.
  **Phase 0 (harness), Phase 1.0/1.1/1.2/1.4, Phase 2, Phase 4.2 and Phase 6 are DONE** as of 2026-08-10.
  **← start here.** Wave 2 is IN FLIGHT as of 2026-08-11: the AST source-line widening with
  1.3/1.5 and the four Phase-2 residuals, `4.4` (`src_ln0`), and `4.3` (the two lost
  `uerror`s). Wave 3 is `4.1` (it needs `spin-flow/src/build.rs` to itself, so it waits for
  4.4), then Phase 3 in the pipeline order now recorded under that phase's heading.

> **What the three parallel streams changed about this document.** Landing them corrected
> the plan in five places, each measured before being written down:
>
> * **4.1's blast radius is ZERO**, not "the one step where a corpus regression is plausible" —
>   and its "changes state numbering across the board" is wrong too.
> * **1.4 was not a missing recursion guard.** It was classification order, and the fix adds
>   no guard at all. Its repro is two lines, not three.
> * **2.2 has a sibling, 2.2b**, a second priority range check with a different site, message
>   and range, which this document did not list.
> * **6.4/6.6/6.7 cannot be split** — they are one C function — and **6.1 has five sites, not
>   four**.
> * **6.2 was an over-refusal as well as a missing `+=`**: bounding the refusals to the
>   dispatches that read each bit fixed 12 combinations the port had been rejecting outright.

Sources consolidated here: `AUDIT-RUST-QUALITY-2.md` §8 (the original 9 phases),
`FUZZ-V2-PLAN.md`, `FUZZ-V2-STATUS.md` (what was built),
`FUZZ-V2-VALIDATION.md` (the independent audit of it), the codex adversarial review of
`21d90ca..26a0cbd`, `AUDIT-UNCLOSED-GAPS.md` and `SPIN-RS-REMAINING-GAPS.md`.

## WHAT IS STILL OPEN — the tracking table

**40 steps across 6 phases.** Everything not listed here is done; the per-phase tables below
carry the detail and the C citations. Last consolidated 2026-08-10, after Phases 0, 1.0/1.4,
2 and 6 landed (22 commits, gated with `VERIFY_PAN=1`).

| Phase | Open steps | Count | Gist | Blocked by |
|---|---|---|---|---|
| **1 — drop-in killers** | 1.3, 1.5 | 2 | both are diagnostic-shape defects now that the two false rejects are closed: parse errors go to the wrong STREAM (`1.3`) and `non_fatal` reports the separator rather than the token after it (`1.5`) | nothing — **in flight, wave 2** |
| **3 — accept/reject parity** | 3.1, 3.3, 3.4, 3.6, 3.7, 3.8, 3.9, 3.10, 3.11, 3.12, 3.13, 3.14 | 12 rows, **11 commits** | the silent-accept cluster: the port writes six `pan.*` and exits 0 where the oracle rejects | order is now WRITTEN DOWN — see "What C's pipeline order actually is" below. **`3.1`+`3.3` are one C loop and must be one commit**; `3.7` is XL and wants its own milestone |
| **4 — large unported mechanisms** | 4.1, 4.3, 4.4 | 3 | `prune_opts`/`check_sequence` never ported (`4.1`), two `uerror`s the generated verifier lost (`4.3`), the `src_ln0` line map (`4.4`) | Phase 0 (done). `4.3`/`4.4` **in flight, wave 2**; `4.1` waits for `build.rs`. **4.1's blast radius is measured at ZERO** |
| **5 — simulator default path** | 5.1, 5.2, 5.3, 5.5, 5.6, 5.7, 5.9, 5.10, 5.11 | 9 | divergences reachable with no flags at all. `5.1` shifts the whole random trace, so it and `5.2` are separate commits | `5.5` overlaps 2.9's `!s_trail` guard; `5.11` needs minimisation first |
| **7 — de-duplication** | 7.1 … 7.9 | 9 | no output change intended | **Phases 1-6** — do not tangle a rename with a correctness bisect |
| **8 — ergonomics** | 8.1 … 8.5 | 5 | behaviour-preserving. `8.4` owns the parse-error SHAPE that `1.3` splits with | **Phase 4**, explicitly |

Closed and not to be reopened: **0a-0f**, **1.0**, **1.4**, **2.1-2.13** (incl. the unlisted
**2.2b**), **2.4**, **3.2**, **3.5**, **5.4** (folded into 2.9), **6.1-6.7**. **5.8 is a
DO-NOT-FIX** — matching `sched.c:769-775` exactly reproduces a C hang.

### The three cross-cutting items worth pulling out of the table

* **One AST widening unblocks four residuals.** `Expr::Run` and
  `Expr::RemoteLabel`/`RemoteVar` carry no source line, which is why 2.2b mis-attributes a
  split `run`, 2.12 and 2.13 cannot print their `<file>:<line>` prefixes, and 2.13 cannot emit
  `fix_dest`'s middle `non_fatal` at all. One item, not four — and 1.3 wants it too.
* **`3.7` is really two things.** The `run`-of-an-undefined-proctype and send-arity halves are
  small; the undeclared-VARIABLE half needs a real name-resolution pass and is the single
  largest piece of work left in the document. It is also a Phase-1 symptom, not just Phase 3:
  the port ships a verifier that `gcc -c` rejects.
* **The reject lane is now a 5-tuple.** `0a`'s tuple compares whole streams and artifact
  CONTENTS, not first lines and file names. Eight rows changed shape when it was widened; a
  step landing in Phases 1/3/5 should expect to touch `tests/reject/MANIFEST.txt`.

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

# Stage F — enable the new fuzzer · **COMPLETE (F0-F10, 2026-08-06)**

`tools/fuzz/` (22 files, ~7 000 lines, Python 3.11 stdlib only) has been independently validated
(`FUZZ-V2-VALIDATION.md`): the numbers reproduce, it genuinely diffs the whole CWD (9 of 9
sabotaged ports caught), and **not one of its reported divergences was a false positive**.

It is now `run-tests.sh` **step 5d** (~10 s, ~1.5 % of the gate), plus three wider
lanes behind `FUZZ_NIGHTLY=1` (~52 s). It makes three whole classes of defect visible that the
rest of the gate structurally cannot see: whole-CWD filesets, exit codes, and stderr-vs-stdout
separation.

| item | commit | note |
|---|---|---|
| F0 land the tree | `59ee0c8` | |
| F1 count the swallowed exceptions | `6f24a5f` | + F1b relative `--oracle`/`--port` `8c1af28` |
| F2 `--budget` bounds the run | `d7d7ba5` | |
| F3 register the CLI scope-outs | `d3fc4e9` | both directions |
| F4 `--gate` makes a campaign replay | `fac7282` | |
| F5 report what is skipped | `115a0c6` | |
| F6 PROBE-STALE covers every cell | `610a5d7` | |
| F7 bundle hygiene, honest docs | `f2c1d57` | |
| **F8** the swap-in | `5061987` | step 5d, four lanes |
| **F9** nightly lanes | `5061987` | `FUZZ_NIGHTLY=1` |
| **F10** do NOT retire the old fuzzers | `5061987` | note written above step 6, not only here |

**Found while doing F8** — three ways a lane could go quiet, all in `run.sh`'s own preflight and
all now fixed in `5061987`: `run.sh tests` ran 0 of its 33 unit tests when the oracle was absent
(and said SKIP); an explicitly named `FUZZ_PORT`/`FUZZ_ORACLE` that did not exist was silently
replaced by `target/release/spin`; and a failed `cargo build` of the port reported `SKIP`.

## The adversarial review of Stage F

Two independent reviews (Opus 5 in a worktree, codex; same brief) found **21 findings**, 6 of
them BLOCKING, all fixed in `8b1ce44`. They barely overlapped — only 1 of 21 was reported by
both — and every one was established by fault injection rather than by reading. Four were
defects in the F8/F9 commit itself, the worst being that `run.sh`'s `campaign` arm was the one
branch of five that still dropped its arguments, so the new nightly lane's `--no-shrink` was
silently ignored (visible in its own output as `shrunk: 10 of 106`, and unnoticed).

The rest were pre-existing and mostly of one kind: **a check that cannot fail.** A 166→11 probe
collapse stayed green because every count was derived from `PROBES` itself; the self-test's
coverage assertion passed a literal `True`; a "port" that ran the real binary and deleted every
artifact passed the self-test; `--only <typo>` compared nothing and exited 0.

## F11a-e — CLOSED (2026-08-07)

Stage F's five inherited items, all landed. **`probes` is now a HARD gate.**

| id | Change | Commit |
|---|---|---|
| **F11a** | `known` entries are cross-checked in the **reverse** direction: the cited probe must still diverge, or the run fails — including under `--report-only`, because a registry hole is a harness defect. Every *covered* probe is checked, not just the citation. | `3ad8248` |
| **F11b** | `probes` consults `match_known`, absorbs by name and counts it. Exposed a second defect underneath: the lane keyed findings `probe/<lane>\|…` where the campaign keyed the identical divergence `<lane>\|…`, so a scope-out written from one could never absorb the other. Both go through `probes.finding_key` now. | `3ad8248` |
| **F11c** | 14 signatures / 35 divergences triaged into `known`, each naming the Stage P step that closes it; `probes` flipped to hard. Absorbing is bounded by **named probes**, not by the coarse signature. Turned up one divergence with no roadmap row — now **2.12 (PD-T)**. | `264e64e` |
| **F11d** | All 39 injectors declare an expectation, on **two** axes (message-or-signal, and outcome), both checked. `outcome` had been declared since the first commit and read by nothing; wiring it found 3 injectors claiming `fatal` while the oracle wrote a full artifact set. Deleted `chan.arity_under`, which injected no fault. Found a **second oracle crash** — "Explicitly DO NOT DO" #9. | `47d146a` |
| **F11e** | `CLI_SURFACE` + `ltl_lane` wired as the new `surface` lane (step 5d's fifth); `stage_j` **deleted** — byte-identical `pan.c` implies an identical verdict, so it could not reach a conclusion the existing comparison had not. | `9f86cd7` |

> **The one thing to know before touching Stage P:** landing a Phase 1-6 step will now
> **fail step 5d**. That is the mechanism working — the fixed probe stops diverging, its
> `known` entry goes stale, and the gate names it. Drop that probe from `match.probes` in
> `tools/fuzz/data/scope.toml` (and the whole entry once its last probe goes) in the same
> commit as the fix.

> The F0-F10 sections that used to stand here were step-by-step instructions for work that
> is now done. Each item's evidence — the fault-injection numbers, the measured before/after
> — lives in its commit message; the table above is the index. Deleted so this file keeps
> meaning what it says it means: everything still open.

---

# Stage P — the phase gaps

Phase 0 first: **every confirmed finding sits in one of its four holes.**

**Phase 0 is CLOSED except 0b** (2026-08-10): 0a `8fb164e`, 0c `834032b`, 0d `a554aea`,
0e `cee7807`, 0f `145e722`, plus `746160e` (per-run log/scratch roots, so two gates can run
concurrently — the prerequisite for working two phases in parallel at all).

What it bought, beyond the lanes themselves: **eight roadmap corrections**, every one found by
running the oracle rather than by reading. Four findings had no row at all (**1.4** — the port
*crashes*; **3.10**, **3.11**, **3.12**), one had no owner (**2.13**), and three existing rows
were wrong (**1.2** has a second emit site; **3.7** emits uncompilable C, not "a working
verifier"; **3.6**'s "no artifacts" does not generalise). The lesson is the standing one:
verify each audit entry empirically, because this document has been wrong before.

## Phase 0 — make the findings visible to the gate · **M** · [MECH]

Nothing here changes emitted bytes; it exists so Phases 1-6 are verifiable and cannot silently
regress.

| Step | Change | Verify | Effort |
|---|---|---|---|
| ~~0a~~ | ~~Reject-parity lane~~ | **DONE `8fb164e`** (+ `50ccc60` visibility) — **66 rows, 58 diverging.** By field: stdout 50, exit 35, fileset 26, stderr 16. `fields` is compared for EQUALITY both ways, so a row a fix closes FAILS as STALE (F11a's rule). Ten fault injections, ten red. The fileset field paid for itself at once: `mtype = { a, a }` has byte-identical diagnostics AND exit status, and differs only in that the oracle writes six `pan.*`. Four findings had no row → **1.4, 3.10, 3.11, 3.12** below, plus 2.13. | |
| ~~0b~~ | ~~stdout/stderr separation in the CLI differential~~ | **DONE `103d206`** (+ `66766be` review). Re-scoped honestly before landing: measured over 78 models x {pp, sim} x both binaries, **312/312 stdout non-empty and 0/312 stderr non-empty** — the corpus carries NO stderr signal, so this is a REGRESSION LOCK, not a bug finder, and the positive N1/PD-Q signal lives in 0a and the fuzz probes. Justified by measurement rather than assertion: a shim moving its last stdout line to stderr produces a byte-identical MERGED capture (the old `2>&1` harness is blind to a stream MOVE) while the separated comparison catches it. | | **S** |
| ~~0c~~ | ~~Relative-path corpus lane~~ | **DONE `834032b`** — 78/78, live-oracle, copies each model's whole directory so the `#include` family is measured not skipped; also asserts `S_F_MAP` holds no absolute path on BOTH sides. Asserts the LITERAL 78/78 (a manifest shrunk to two prints a perfect `2/2 match`). **Carries a counted allowance of exactly 17 models for `_spin_nvr.tmp`, which retires itself when 6.5 lands.** | |
| ~~0d~~ | ~~Cold-cache switch~~ | **DONE `a554aea`** — `SPIN_LTL_NO_CACHE=1` bypasses the Büchi cache in BOTH directions and is now the gate default. Measured: `cargo test -p spin-pangen` **13.3 s → 192.1 s** (14.4×); full gate 27m19s, inside run-to-run noise. The key is missed by reading: the cache is keyed on the translator's INPUT, not the translator, so a `spin_ltl` change without a `CLAIM_CACHE_VERSION` bump was served the previous build's answer. | |
| ~~0e~~ | ~~Un-vacuum the five weak corpus lanes~~ | **DONE `cee7807`** — and `corpus_gen`/`corpus_pp` with them: `tests/golden` missing silenced the two lanes the byte-identity claim rests on. Holes proved by fault injection, then re-proved closed. gcc is now a hard requirement (as `corpus_gen` always treated it), the tracked manifest/goldens must exist, `sym`/`flow` no longer `continue` past an unparseable model, and each lane asserts a processed count. | |
| ~~0f~~ | ~~Extend `compile_verifier` beyond the corpus~~ | **DONE `145e722`** — 166 probe models + 1 N4 fixture: **167 processed, 146 built, 4 scoped, 0 failures, 11 s.** RED on N4 the moment its scope-out goes. Found N4's **second emit site** (`pan.b`'s `unrecv`) and that **3.7 emits uncompilable C**, both now in their rows. Population is a LITERAL 167, because the historical failure here was a 166→11 collapse that stayed green. | |

## Phase 1 — the drop-in killers · **M-L** · [ORACLE]

The ways the port is unusable as a `spin` replacement: it rejects valid input, or emits C that
does not compile. Nothing else before these.

| Step | Finding | Change | Verify | Effort |
|---|---|---|---|---|
| ~~1.0~~ | ~~PD-A — `byte a[k]` FALSE REJECT~~ | **DONE `4577543`** — `spin.y:520-535` ported. The mechanism is narrower than "evaluate the bound": C reads `$3->sym->ini->val` AS IT STANDS at that reduction, and `nn()` never sets `val` (`main.c:1338`), so `byte k = 2+2` gives bound **1**, not 4; `chan q = [3] of {byte}` gives 3; a bound that is not a field of the enclosing `typedef` gives 1, because every arm of `lookup` requires `samename(sp->owner, owner)`. Meets 2.5 head-on — `spin.y:474-485` is ONE `if (!initialization_ok)` whose two arms are 2.5 and 1.0, so this reads 2.5's flag rather than porting it twice |
| ~~1.1~~ | ~~B22 — implied-semicolon FALSE REJECT~~ | **DONE `46c5779`**, with prerequisite **`6b3b7a1` (1.1a)**. `follows_token` keys on the CLASSIFIED name: C's `last_token` (`spinlex.c:1659`) is what `check_name` returned, and `UNAME`/`PNAME`/`INAME` are not in `specials[]`. 1.1a had to land first — `declare` overwrote a name's class on redeclaration where C's four lists resolve by PRIORITY, and with 1.1 applied that pre-existing clobber became a silent accept. Zero corpus bytes moved, measured over 78 models x 9 artifacts |
| ~~1.2~~ | ~~N4 — `q??eval(<struct>)` emits non-compiling `pan.m`~~ | **DONE `6fc4b8f`** + **`65faa33`** (simulator half). C expands at PARSE time (`spin.y:538`) and keeps the `,`-chain UNDER the `EVAL` node, so nine consumers each carry a chain walk. Five byte divergences, one mechanism — wider than this row recorded. Three C sites emit uncompilable/lossy C ON PURPOSE and are reproduced, not repaired; the non-random form is `Error::Unsupported` because C aborts mid-write (`pangen2.c:3310-3314`), pinned by `n4b.nonrandom_struct_eval`. The simulator half is separate: `a_rcv` runs two loops with INDEPENDENT field cursors (`mesg.c:365-410` vs `:432-451`) |
| **1.3** | **N1 / PD-Q — parse errors on the wrong stream, in the wrong shape** | Route parse/semantic errors to **stdout** (C's `printf`-based `non_fatal`/`yyerror`, `main.c:1256`), keeping `spin.y:475-479`'s array-init warning and `spinlex.c:1584`'s `value out of range` on stderr — those two really are `fprintf(stderr,…)`. fuzz-v2 shows this is 10 probes wide: the oracle prints `spin: <file>:<line>, Error: syntax error …` (+ often `aborting (ana_stmnt)`), the port prints e.g. `spin: expected an expression, found Semi` with no file:line. The stream half is XS; the **shape** half is step 8.4. **Blast radius is wider than "parse errors"** (0a): several *semantic* diagnostics — `cannot hide channels (q)`, `array in parameter list, a`, `no runable process` — also print bare `spin: Error: …` with no `<file>:<line>,`. Expect to touch every prefix site, not just `yyerror`. | step 0b; `spin -a bad.pml 2>/dev/null` must show the message | **XS** (stream only) |

| ~~1.4~~ | ~~PORT STACK OVERFLOW on a self-referential typedef~~ | **DONE `92e7352`** — and the root cause was NOT a missing recursion guard. It is classification ORDER: C's `setuname` runs in `utype`'s CLOSING action (`spin.y:261-271`), and it is the only writer of the `Unames` list `isutype` reads, so a typedef's own name is a plain `NAME` inside its own body and the grammar says syntax error. The port declared the name first. With the declaration moved the cyclic graph is UNREPRESENTABLE, so **no depth guard was added** — C has none either. **Correction to what this row used to say:** the model is TWO lines, `typedef T { T a }; T s;` — the variable is the trigger and the proctype is irrelevant |
| **1.5** | **`non_fatal`'s lookahead is the SEPARATOR, not the token after it (NEW, found by the 1.2 stream)** | C's `non_fatal` (`main.c:1245-1254`) prints `" statement separator"` when `yychar == SEMI` and `"\tsaw '<explain(yychar)>'"` otherwise. By the time it runs, bison has pulled the token AFTER the trailing separator; the port reports the separator itself (`crates/spin-parser/src/stmt.rs:585-594`, `let yychar = self.peek()`). `stmt.rs:586-591` already half-knows this — on `yychar == Semi` it takes `yytext`/line/file from `peek_at(1)` and never advances `yychar`. | **Minimal pair is ONE NEWLINE.** `active proctype P(){ if :: q?1 :: else -> skip fi }` MATCHES; the same with a newline (or an explicit `;`) between `fi` and `}` gives oracle `,\tsaw ''}' = 125'` vs port `, statement separator`. `fi;; }` matches BY COINCIDENCE — the next token is another `;`, so both say "statement separator", which is what pins the diagnosis. Boundary by the token after the separator: `}` diverges, `::` diverges on the `near` tail only, `od`/a statement/another `;`/no separator all match. **Not cosmetic:** the `xr` twin `invalid use of 'else' combined with i/o and xr/xs assertions` is a FATAL, so this costs an exit-status-bearing message. Verified pre-existing against a pristine `1767564` binary. | **S** |

> **Why 1.0/1.1 first.** A false reject is the only failure mode with no user workaround.
>
> **1.4 is here because an abort is not a rejection.** It is on invalid input, so a user *has*
> a workaround, but the port dying on a signal with no diagnostic is the one outcome a drop-in
> replacement may never produce — and it is the only defect in the tree where the port, not the
> oracle, is the one that crashes.

## Phase 2 — cheap correctness, provably zero corpus surface · **S** · [ORACLE, low risk] · **DONE**

Landed as a 13-commit series, `62f84b3`..`d9340df`, gated with `VERIFY_PAN=1`. Every step moved
zero corpus bytes, as predicted. Order was forced twice: **2.3 immediately before 2.2** (2.3
makes `priority 0` yield weight 0, which only 2.2's fatal then rejects), and each commit
retiring its own reject-parity row / scope-out in the same commit.

| Step | Finding | Landed |
|---|---|---|
| ~~2.1~~ | ~~B2 — `NTIM` write-never~~ | **DONE `62f84b3`** — the missing `else` at `main.c:1382-1385`; asserts BOTH directions so the branch cannot be always-taken |
| ~~2.2~~ | ~~B5 — `priority` range fatal~~ | **DONE `02e4c11`** — raised in `spin_flow::build` at C's own `runnable` call site (`sched.c:69-71`), so it fires in EVERY mode; `pang::priority_fatal` deleted. Flips `b05.priority_zero`/`b05.priority_256` to MATCH |
| **2.2b** | **the SECOND range check, on a `run` (NOT previously in this roadmap)** | **DONE `ec2f154`** — `pangen2.c:2468-2470`, a different site, message and range (`< 0 \|\| > 255`; C's own comment says *"0 itself is allowed"*). Found while doing 2.2 |
| ~~2.3~~ | ~~B4 — `priority 0` indistinguishable from no clause~~ | **DONE `8c90596`** — `Option<i64>` on `Proctype`/`InitProc`/`Expr::Run`; note C's two DIFFERENT defaults (`?:1` for a header, `?:0` for a run) which one `i64` cannot express |
| ~~2.4~~ | ~~B3 `#line` canonicalization~~ | **DONE `9512133`** |
| ~~2.5~~ | ~~B34 — dropped array-`= expr` warning~~ | **DONE `de39fc1`** — needed `initialization_ok` (`flow.c:20`) ported with its full four-part lifecycle; emitted at the reduction so it interleaves with the lexer's stderr in source order |
| ~~2.6~~ | ~~N7 — uninitialized-channel messages~~ | **DONE `2ead026`** |
| ~~2.7~~ | ~~N8 — poll never prints `[Recv]`~~ | **DONE `ac1772d`** |
| ~~2.8~~ | ~~PD-J — `Starting P with pid N` loses ` priority N`~~ | **DONE `4ba5623`** — `has_priority` was reading the FLOW WEIGHT; it is a parse-time counter keyed on the clause |
| ~~2.9~~ | ~~PD-G — `Escape taken` never printed~~ | **DONE `39f94f5`** — the `!s_trail` guard travels with the printf (`run.c:259`); its probe rewrites a real pan trail, since pan never re-enters an escape with the escape live |
| ~~2.10~~ | ~~PD-F — `printm()` default arm dropped~~ | **DONE `8e444ab`** — `find_mtype_list` CREATES the `_unnamed_` list (`sym.c:397-401`); a comment render mutates `Mtypes` |
| ~~2.11~~ | ~~PD-E — `-d` prints the wrong proctype count~~ | **DONE `6cb50ba`** — `spin.y:152`'s `if (dumptab)` overwrite, so `-d`-only |
| ~~2.12~~ | ~~PD-T — `d_step` remote ref loses a line~~ | **DONE `700ae13`** — `illegal()`'s `printf` + `comment()` (`dstep.c:102-107`); scope-out **re-keyed** to 1.3, not retired, because the `<file>:<line>` half remains |
| ~~2.13~~ | ~~PD-R — `unknown labelname` loses two lines~~ | **DONE `d9340df`** — `fix_dest`'s two plain `printf`s routed through `parse_diags` (they are raised during the PARSE); the middle `non_fatal` is deliberately still missing, for want of a line on `Expr::RemoteLabel` |

> **The one AST widening these leave behind.** 2.2b's residual line attribution, 2.12's and
> 2.13's missing `<file>:<line>` prefixes, and 2.13's absent middle `non_fatal` are all the
> same gap: `Expr::Run` and `Expr::RemoteLabel`/`RemoteVar` carry no line. One item, not four.

## Phase 3 — accept/reject parity (the silent-accept cluster) · **M-XL** · [ORACLE]

The port writes six `pan.*` and exits 0 where the oracle rejects with nothing. **Order matters** —
C's precedence is pipeline order; land them in C's order and re-check the earlier ones each time.

### What "C's pipeline order" actually is (traced 2026-08-11, before wave 3)

This section said "order matters" for months without ever saying what the order IS, so every
stream had to re-derive it. Each check's enclosing C function was traced to its caller:

| C stage | Checks that fire here, in C's own order | Step |
|---|---|---|
| **lex**, per token | `check_name` classifies against the four name lists (`spinlex.c:1837-1901`); `prep_inline` sets `s->type = PREDEF` (`:1204`) | 3.14, 3.13 |
| **parse**, at each reduction | `setmtype` (`sym.c:442`) · `setptype` (`sym.c:274`) · the `active` count (`spin.y:175`) · `validref` (`structs.c:376`, called from `spin.y:563`) · `if_seq` (`flow.c:390`, reached via `flow.c:291`) · `walk_atomic` (`flow.c:1094`, via `make_atomic` `:838`) · `for_index` (`flow.c:966`) · `set_lab` (`flow.c:608`) | 3.10, 3.11, 3.8, 3.6a, **3.1+3.3**, 3.12, 3.4, 3.8b |
| **codegen** | `typ2c` (`pangen1.c:1278`, called from `:878`/`:895`) | 3.6b, and where 3.7's undeclared-variable half becomes uncompilable C |

**Within the parse stage the order is SOURCE order, not step order** — each check fires as its
own construct reduces. So the constraint that actually binds is only the three-stage split plus
`fatal` vs `non_fatal`: a `fatal` ends the run, a `non_fatal` prints and continues (and C still
writes all six `pan.*`, which is why 3.10 diverges on the FILESET while its text matches
byte for byte).

### 3.1 and 3.3 are ONE loop in C, and cannot be landed separately

`if_seq`'s loop (`flow.c:399-416`) is a single pass over the option list that does both jobs at
once: the duplicate-`else` `fatal` is at `:403-404`, and `ref_chans |= has_chanref(...)` is
**the `else` arm of the same `if`** at `:413-414` — so `ref_chans` is accumulated only over
options that are NOT `else`-headed, and only 3.1's walk produces the `prev_z` that 3.3's test
at `:424-437` reads. This is the 6.4/6.6/6.7 situation again: **one C function, therefore one commit.**
Merge the two rows before starting; the table below still lists them apart.

Two mechanisms inside that loop the rows do not mention, both of which move bytes:

* **`move_else` REORDERS the option list.** When `else` is not already last, C unlinks it and
  re-appends it (`:405-412`, `:417-423`), mutating `n->sl` — the very list codegen emits. This
  is not diagnostics; it changes emitted option order, so it needs the same `VERIFY_PAN=1`
  care as 3.3's own "CAN move a corpus model's pan.h" warning.
* **`nr_errs--` (`:436`).** After the dubious-`else` `non_fatal`, C *decrements* the error
  counter, so that diagnostic deliberately does NOT count toward the exit status. A port that
  routes it through the normal `non_fatal` path gets the text right and the exit code wrong.

| Step | Finding | Change | Verify | Effort |
|---|---|---|---|---|
| **3.1** | **B21b — duplicate `else`** | replace the `position(…Else…)` scan with C's full `z`/`prev_z`/`move_else` walk, fatal on the second (`flow.c:403-405`); C's loop also `continue`s over options with `!z->this->frst` when computing `prev_z`/`ref_chans`. `build.rs:1194-1204`. | 0a row; `if :: else->x=1 :: else->x=2 :: x>5->x=3 fi` | **S** |
| ~~3.2~~ | ~~B21a `xr`/`xs` + `else` + i/o~~ | **DONE `cab57e2`** | | |
| **3.3** | **B20 — `has_chanref` over-recursion** | restrict to the option's own first element node: C's `has_chanref` (`flow.c:304-323`) walks one Lextok's `lft`/`rgt`, and `ATOMIC`/`D_STEP`/`IF`/`DO` children hang off `n->sl`, which C never enters. **Also add the missing direction** — C *does* return 1 for a `Label{body: Send}` option head. | `if :: atomic{full(q)->skip} :: else->skip fi` → no `dubious use of 'else'`, no `HAS_BADELSE`/`NOREDUCE`. **CAN move a corpus model's pan.h** — re-gate 78/78 × 7 carefully | **M** |
| **3.4** | **N10/N5 — for-in fatals** | **Mostly DONE `5a4bea7`.** Residual: C's two remaining struct-index checks — `bad channel type %s in for` (the channel must carry exactly one STRUCT message field, `flow.c:986-991`) and `type of %s does not match chan` (`match_struct`, `:993`). Both need the channel's message-type list, which `SymbolTable` does not carry per-symbol. | `typedef T{byte a}; chan c=[2] of {byte}; T s; for (s in c)` → `bad channel type c in for` | **S** |
| ~~3.5~~ | ~~N9 `creates proc` before a flow fatal~~ | **DONE `77ab8e6`** (all three of C's fatal points now reproduced) | | |
| **3.6** | **B18 — non-struct `.field`** | make the `unwrap_or_default()` fallback an `Error::Fatal`: `structs.c:376-388 validref` (`no field '%s' defined in structure '%s'`) then `pangen1.c:1322` (`undeclared structure element %s`). `putstmnt.rs:824`, `:869`. **AUDIT-2 §1.1's "no artifacts" does NOT generalise** (0a): it holds for `byte g; g.f=1` (C exits 1 writing nothing), but for a *real* struct with an unknown field — `typedef T{byte a}; T s; s.nope=1` — C reaches the check as a `non_fatal`, **continues, and writes all six `pan.*`**. Do not make this one fatal path serve both. | 0a row; `byte g; active proctype P(){g.f=1}` | **S** |
| **3.7** | **B21c / PD-N — undeclared variable, unknown `run` target, send arity** | `run` of an undefined proctype and send-arity are small. **The undeclared-variable check is not** — it needs a real name-resolution pass. fuzz-v2 rates this the worst of its Tier 4. **Correction (0f, verified): the port does NOT ship a "working verifier" for `active proctype P(){ missing_name = 1 }` — it ships a BROKEN one.** rc 0 and six `pan.*`, but `gcc -c pan.c` dies with `pan.m:26:38: error: 'missing_name' undeclared`, and `x02_stdin_recv` (`STDIN?v`) fails the same way. So these are N4-class (uncompilable C), which makes 3.7 a **Phase 1 drop-in-killer symptom** as well as a Phase 3 parity gap — the 0f lane holds both as scope-outs citing this row. **Send arity needs C's CONTEXT lines, not just the fatal** (0a): on `q!1,2,3`, `g!1` and unsized-`chan` sends, C's *first* stdout line is `channel name: q`, then `3 msg parameters sent, 1 expected`, then the error. A port that emits only the error diverges on the first-line comparison even once the reject itself is right. | 0a rows; also `byte x; byte x;`, `chan q…; q++`, `STDIN?v` | **XL** — its own milestone; do the two small ones here |
| **3.8** | **PD-O — exit 0 where the oracle exits 1, artifacts on both sides (NEW)** | `active [300] proctype P()` → `Error: max nr of processes is 255` (`spin.y:174-175`, a `non_fatal`); late array-list initialiser; duplicate label under `-d` (where the port also prints the wrong line for the second `L`). **The duplicate-label half is narrower than written** (0a): under `-a` the two agree on all four fields — same exit 1, same six `pan.*`, byte-identical `label L redeclared\tsaw ''}' = 125'` — and it is landed as a MATCH regression lock. Only `-d` diverges, and only on `exit`. | fuzz-v2 probes `r13`, `r19` | **S** |
| **3.9** | **PD-P — port ACCEPTS an LTL formula the oracle rejects (NEW)** | `ltl c { [] (len(q) <= 2) && <> empty(q) }` → oracle exit 1 `syntax error saw 'function-name: empty'`; port exit 0 with a full claim in pan.b/m/c. Related to codex #4 — the same "translate failure is silently dropped" seam. | fuzz-v2 probe `l07_ltl_chan_probe` | **S** |
| **3.10** | **`mtype = { a, a }` — reject text agrees, ARTIFACTS do not (NEW, 0a)** | Exit status and the whole diagnostic are **byte-identical** (`spin: m.pml:1, Error: name a appears twice in mtype declaration`, rc 1 both) — and the oracle still writes all six `pan.*` because C's `non_fatal` continues, where the port writes none. Nothing else in the tree can see this class: the corpus diff compares a fixed 6-file list and both fuzz lanes key on text. **This one finding is the concrete justification for 0a's fileset field.** | `tests/reject/models/` row `new.mtype_dup`; oracle `pan.b pan.c pan.h pan.m pan.p pan.t` vs port none | **S** |
| **3.11** | **`unsigned w : 0` — wrong text, wrong stream, wrong fileset (NEW, 0a)** | rc agrees (1). Oracle: `spin: m.pml:2, Error: unsigned without width-field statement separator near 'active'` on **stdout**, plus all six `pan.*`. Port: `spin: (w) has invalid width-field` on **stderr**, no artifacts. Three of the four tuple fields diverge; the stream half is 1.3's, the text and the artifacts are this row's. | `tests/reject/models/` row `new.unsigned_zero_width` | **S** |
| **3.12** | **`d_step { {…} unless {…} }` — SILENT ACCEPT (NEW, 0a)** | The `unless` *is* the d_step body. Oracle: `spin: error, m.pml:2, unless in d_step (ignored)` on stdout, **rc 1**, and six `pan.*`. Port: **rc 0**, completely silent, six `pan.*`. So the fileset agrees and only exit+stdout diverge — but the port shipping a verifier with no word said is the silent-accept class at its purest. Distinct from the closed W9-tail work, which covered `unless` **not** at the head. | `tests/reject/models/` row `new.dstep_unless_body` | **S** |
| **3.13** | **an `inline` name clobbers an earlier GLOBAL of the same name (NEW, found by the 1.1 stream)** | `prep_inline` does `s->type = PREDEF` (`spinlex.c:1204`), so `byte foo; inline foo(){…}` leaves C with no global `foo` at all and it never reaches the state vector. The port keeps both. | `byte foo; inline foo(){skip} active proctype P(){ foo(); }` -> both sides exit 0, but the port emits one extra `/* hidden variable: */ uchar foo;` in `pan.h` and three extra lines in `pan.c` (`foo = 0;` + an empty `VAR_RANGES` block). **Verified: the variable is emitted HIDDEN, so it sits outside the state vector — this is verdict-equivalent, but NOT byte-exact, which is the project's actual bar.** Reproduces with an explicit `;`, so it is independent of ASI and was not introduced by 1.1. | **S** |
| **3.14** | **no declaration-position reject when a name collides across namespaces (NEW, found by the 1.1 review)** | C's `check_name` hands back `CONST`/`UNAME`/`PNAME`/`INAME` for a name already in one of the four lists (`spinlex.c:1837-1901`), so the SECOND declaration sees a typename/constant where the grammar wants a fresh NAME and `yyerror`s — `syntax error saw 'a typename'`. It is a `non_fatal`, so C prints, continues, and still writes six `pan.*`. The port has no such check. | Measured over the collision matrix: the oracle exits 1 on every ordering; the port exits 0 with six `pan.*` on `inline`-then-`typedef`, `proctype`-then-`inline`, `mtype`-then-`typedef` and bare `typedef`+`inline`. **Pre-existing, and NOT introduced by 1.1** — 4 of 5 shapes behave identically before and after. The fifth (`typedef T; inline T;` plus a USE of `T`) is the one 1.1 changes, and only because the base port rejected it BY ACCIDENT: the `declare` clobber broke the parse downstream and produced `expected '}', found Name("s")`, not C's diagnostic. Fixing the clobber makes the family uniform, which is what makes it filable as one row. | **L** |

## Phase 4 — the two large unported mechanisms · **L** · [ORACLE, highest regression surface]

Each gets its own commit and its own adversarial review. Do not combine; do not start before
Phase 0.

| Step | Finding | Change | Verify | Could break | Effort |
|---|---|---|---|---|---|
| **4.1** | **B19 — `prune_opts`/`check_sequence` not ported at all** (0 hits workspace-wide; the largest single unported C mechanism found) | port `check_sequence` (`flow.c:108-136`) and call it where C calls `prune_opts($$)` on **every** `IF`/`DO` reduction (`spin.y:616`, `:623`). It unlinks the 2nd+ consecutive **unlabelled** `skip` from each option (`e->status \|= DONE; le->nxt = e->nxt;`), guarded by `e != s->frst && e != s->last && e != s->extent` and `ntyp != PRINT/PRINTM`. `is_skip` and `has_lab(e,0)` both already exist in the port. **Three corrections to this cell, read out of the C on 2026-08-11 before wave 3 was briefed:** (a) `prune_opts` is NOT unconditional — `flow.c:142-144` returns early when `context && claimproc && strcmp(context->name, claimproc) == 0`, so **pruning is skipped inside the never claim**. That omission IS the over-pruning risk the last column names but does not locate. (b) "consecutive unlabelled `skip`s" is too narrow: `is_skip` (`flow.c:99-107`) is `PRINT \|\| PRINTM \|\| ('c' with `lft` a `CONST` of value 1)`, so `printf`/`printm` **increment the run** while `ntyp != PRINT/PRINTM` keeps them from ever being the element removed — `skip; printf("x"); skip` prunes the third element, with a print between the two skips. (c) after the unlink C does `e = le`, rewinding the cursor so `le` stays the true predecessor across consecutive removals. `is_skip`'s only caller is `check_sequence`, so it can be ported as that function's private helper. | `byte x; active proctype P(){ if :: skip; skip; x=1 :: x=2 fi; x=3 }` -> `src_ln0` must become `0,4,0,4,5,3,7,7,8,0` (today `0,4,4,4,...`), `src_file0` 3 ranges (today 1), `pan.t` 751 lines (today 752). Then full gate **+ `VERIFY_PAN=1`**. | **BLAST RADIUS IS ZERO — measured, and this column's original claim is refuted.** 0 of 78 corpus, 0 of 166 probe, 0 of 9 synthetic and 0 of 29 third-party models — **0 of 282 gated models** — contain two consecutive unlabelled `skip`s in an `if`/`do` option. Confirmed two independent ways, one of them C's OWN detector: `-v` prints `redundant skip` from outside the removal guard, and it prints zero lines over the corpus. **Correction (b) does not weaken this.** It widens the predicate, so one might expect the zero to be an artifact of having measured the narrow one — it is not: `-v` is `verbose += 32` (`main.c:1021`) and the `verbose&32` printf sits INSIDE `check_sequence`'s own `is_skip(n) && !has_lab(e, 0)` test, so the measurement was made with C's real predicate, print statements and all. The "changes state numbering across the board" claim is also wrong — `pan.h` is byte-identical in all 12 pruning cases tried. The real risk is the opposite one, **over**-pruning, which this row never named. | **L** |
| ~~4.2~~ | ~~B1 — `ModelFacts` computed on the pre-lowering program~~ | **DONE `ff269bb`** + **`e46c088`** (REM_REFS) + **`9867483`** (the `W` alias). One `ParseCounts` per ENTRY into the grammar, and there are THREE — `analyze`, `scan_formula` (`ltl_body`, `spin.y:207`, at `context == 0`), and `rescan_claims` (`main.c:1164-1177`) — folded by one `commit` implementing `nn()`'s bump-then-move. That structure is where the row's 1 + 2 = 3 comes from. `REM_REFS` gained two counts (`count_remote_refs` counted post-`decompose`). `W` is the only production aliasing a subtree, so its duplicate is discounted at the parser |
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

## Phase 6 — the CLI argument parser · **S** · [ORACLE] · **DONE**

Landed as five commits, `8a78ff2`..`7823daf`. Not one commit as planned: 6.4/6.6/6.7 are a
single C function and splitting them is what produced the first cut's defects, while 6.3
had to wait for Phase 2 to release `sim.rs`.

| Step | Finding | Landed |
|---|---|---|
| ~~6.1~~ | ~~B53 — `atoi` semantics~~ | **DONE `8a78ff2`** — FIVE sites, not the four listed here (`-t` has the same defect). Overflow clamps the SIGNED value then truncates, which `-u-9223372036854775807` distinguishes |
| ~~6.2~~ | ~~B52 — `verbose \|=` should be `+=`~~ | **DONE `077d513`** — and the refusals of `-l`/`-v`/`-w` are now per-bit AND per-dispatch, because `+=` makes bit 2 reachable as `-g -g` and C reads each bit in only some dispatches (`-v` also in `chanaccess`, `sym.c:682`). 12 previously-refused combinations now match |
| ~~6.3~~ | ~~B50 — `qhide`~~ | **DONE `7823daf`** — the observable DOES exist (two channels are needed to see it); ported rather than declared unsupported |
| ~~6.4~~ | ~~B54 — `-P`~~ | **DONE `45a6017`** — `-P` replaces `PreProc` wholesale and is a COMMAND LINE handed to `system(3)`, so `-Pecho LEAK; cat` binds the redirect to `cat` alone |
| ~~6.5~~ | ~~N2 / PD-1 — `_spin_nvr.tmp`~~ | **DONE `f054f6f`** — written as a BY-PRODUCT of the claim lowering, so the claim is translated once. Retires the 17-model allowance in `run-tests.sh` AND 0c's `NVR_TMP_MODELS` |
| ~~6.6~~ | ~~PD-2 — `pan.pre` after `-C`/`-I`~~ | **DONE `45a6017`** — `-C`/`-I` return without calling `alldone`. Corpus `-C`, `-C -g`, `-I` all 0/78 → 78/78 |
| ~~6.7~~ | ~~PD-S — cpp failure surface~~ | **DONE `45a6017`** — the same `cmd` string that ran is the one printed, on stdout |

> **What this retires.** All three `run-tests.sh` fileset allowances (17, 156, 78) are gone and
> the whole `DS_ALLOW` mechanism with them — every lane now compares the CWD file set strictly.
> `selftest.py`'s `TOLERATED_SELFTEST_DIVERGENCE` is `{}`. `known.spin_nvr_tmp_left_behind` is
> deleted (7 probes) and `probes` matched went 132 → 139.
>
> **One widening, recorded rather than absorbed.** 6.5 makes PD-P (3.9) wider: the port accepts
> an ltl formula the oracle rejects, so it now also writes a claim file C never wrote.
> `known.ltl_chan_poll_accepted` and `pdp.ltl_chan_probe` each gained a `fileset` axis.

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
9. **Do not "fix" the oracle SIGSEGV either** (NEW, found by F11d). `byte g; active proctype
   P(){ g = 1; return 1 }` — a `return` outside an inline — segfaults C: signal 11, core
   dumped, **no diagnostic whatsoever**, and it leaves `pan.pre` behind. The port's
   `spin: return statement outside inline` is correct. Second oracle crash in the corpus and
   the only one that says nothing on the way down, which is why `mutate.py`'s
   `return.outside_inline` declares `expect_signal = 11` rather than a message.
