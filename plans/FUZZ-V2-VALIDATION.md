# fuzz2 validation — independent audit

Validator worktree `/home/dougct/Spin/.claude/worktrees/agent-aa4db53029120dd1b`,
port `target/release/spin` built at **9512133**, oracle `tools/oracle/spin-oracle`
(banner identical: `Spin Version 6.5.2 -- 18 September 2025`). 72 cores, /dev/shm
112 G free, Python 3.12.13. fuzz2 copied verbatim from `agent-a1a1cb250d8439c5f`;
no fuzz2 source file was modified (verified by `diff -r`).

## A. Claim-by-claim, my own measurements

| # | Claim | Verdict | My measurement |
|---|---|---|---|
| 1 | accept: 4 000 models, 100.00 % oracle-accepted, ~26 s, deterministic | **TRUE, with a caveat on "accepted"** | 4 000 models, 100.00 %, **25.6 s** wall at 8 jobs. But `accepted` = "pan.c non-empty", not exit 0. Re-measured strictly: **accept 3 978 (99.45 %) / non_fatal 22 (0.55 %) / reject 0**. ~6 of the 22 are hard `Error:` diagnostics (`type error saw '}'`, `missing array index for 'g7'`). Determinism: harness only checks seeds (1,2) × 40 = 80 models; I re-checked **4 000 models × 4 PYTHONHASHSEEDs including aux files and shape hash → 0 divergent**. |
| 2 | probes: 166, 0 stale; 2 652 comparisons → 1 273 divergent / 70 sigs | **TRUE for the base it was built on; the current port is better** | 2 652 comparisons exactly, 0 stale, 13.8 s. Against a binary I built at **02531cf** I reproduce **1 273 / 70 exactly**. Against **9512133**: **996 divergent / 39 signatures**. 271 (probe,lane) pairs fixed, **0 regressions**. |
| 3 | campaign smoke: 0 generator bugs, 100 % distinct shapes | **TRUE** | 3 seeds × 120 = 360 models → 699 cases / 1 398 invocations / 431 matched / **268 mismatches in 118 sigs / 41 families**, genbug 0, distinct shapes 360/360, 56 s. (Their 180-model figures are half of mine and consistent.) |
| 4 | 153 of 164 catalogued features reached in a 180-model run | **TRUE** | 164 catalog ids confirmed. 174-model run → 153/164; 360-model run → 157/164. But this is a *generator-side* number; it says nothing about port code paths. |
| 5 | 21 unit tests + selftest pass | **TRUE** | 21 tests, 0.73 s, OK. Selftest PASS in 1.8 s, and it correctly prints the port path it is testing. |

`run.sh all` end to end: **64 s** wall at 8 jobs.

**It really is testing my binary.** Three independent confirmations: selftest prints
`/…/agent-aa4db53029120dd1b/target/release/spin`; every `record.json` records the same
path; and swapping in a deliberately-wrong port changes every result (below).

## B. Harness audit — can it lie?

### B.1 Does `compare()` really diff the union? — YES, verified by sabotage

I wrapped the real port in 9 saboteurs and ran one probe through each:

| Sabotage | Detected? |
|---|---|
| delete one line of pan.c | yes (`file:pan.c`) |
| write an extra file in CWD | yes (`fileset`) |
| delete pan.b | yes (`fileset`) |
| exit 3 instead of 0 | yes (`exit`) |
| extra line on stderr | yes (`stderr`, separate from stdout) |
| extra line on stdout | yes (`stdout`) |
| append one space to pan.h | yes (`file:pan.h`) |
| create `sub/deep/x.txt` | yes (`fileset`) |
| write a 9 MB file | yes (`fileset`) |

This is genuinely stronger than the current gate, which compares six fixed
filenames (`crates/spin-pangen/tests/corpus_gen.rs:266-271`) and whose golden
capture explicitly does `rm -f pan.pre _spin_nvr.tmp` (`tools/oracle/capture_golden.sh:37`).
That is exactly why PD-1/PD-2 below are invisible today.

Caveat: the coarse `signature()` collapses "extra file", "missing pan.b",
"deep file" and "9 MB file" into **the same sig8**. Fine as a shrink predicate,
too coarse for triage.

### B.2 Silent under-reporting — ONE REAL LEAK, PROVEN

`campaign.py:236-238`:
```python
try:
    o, r, hits = subj.run_pair(inv, case_dir)
except Exception:            # pragma: no cover - defensive
    continue
```
`local.invocations`/`local.cases` are incremented **after** this, so a swallowed
case is invisible. I proved it by monkeypatching `run_pair` to raise `OSError(ENOSPC)`
on every third call (`/tmp/faultinject.py`) — what /dev/shm exhaustion or an fd-limit
hit looks like in a soak:

```
clean:  compared: 64 cases / 128 invocations | matched 44 | MISMATCH 20 in 16 sigs
fault:  compared: 43 cases /  86 invocations | matched 29 | MISMATCH 14 in 12 sigs
```
21 of 64 cases (33 %) vanished with **no counter, no warning, no exit-code change**,
and `models: 30` unchanged so the loss is not even inferable from the footer. Had the
lost third contained the only mismatches, the run would have exited 0 = PASS.
Mitigating: the default `sh -c 'ulimit -t 40; exec …'` wrapper turns exec failures
into ordinary non-zero exits, so a plain missing/bad binary is loud, not silent.

Everything else I could find is counted: `matched + MISMATCH + inconclusive + genbug
== cases` holds in every run I made. Both-sides timeout → `inconclusive` (verified
with `--timeout 0.02`); one-sided timeout → a mismatch (verified with a 40 s-sleep port).

### B.3 336 probe comparisons silently skipped

`probes.py:121`: `if p.expect == "reject" and grp not in ("gen",): continue`.
21 of the 166 probes are `expect="reject"`; each loses 8 non-gen lanes × 2 path
modes. Computed exactly: **2 988 possible − 336 skipped = 2 652 reported**. The
footer prints `comparisons: 2 652` and no `skipped: 336`. Defensible on the merits
(a rejected model has nothing to inspect), but it contradicts the registry's own
rule that *anything declined must be named, counted and printed* — and the skip is
keyed on the **declared** `expect`, not the oracle's behaviour.

### B.4 PROBE-STALE is real but only covers gen + absolute

`probes.py:82`: `stale = lane is GENERATION and path_mode == "absolute" and …`.
I mislabelled `d03_mtype_named` from `accept` to `reject` and re-ran:

| invocation | result |
|---|---|
| `--lanes gen` (default) | `PROBE-STALE : 1` ✔ |
| `--lanes inspect` | `comparisons: 0`, `PROBE-STALE : 0` — the probe **silently vanished** |
| `--lanes gen --path-modes relative` | `PROBE-STALE : 0` |

So a probe **can** decay into a no-op if the mislabel is `reject` and the run does
not include the gen/absolute cell. Additionally `run.sh all` runs
`probes --report-only`, so PROBE-STALE never fails the aggregate run today.

### B.5 `accept`'s definition of "accepted"

`accept.py:68` — `pan.c` exists and is non-empty. A rejected model cannot satisfy
that (`fatal()` unlinks pan.*), so it is not *trivially* satisfiable; but it merges
SPIN's `non_fatal` bucket into "accepted". Measured cost: 22/4 000 models the oracle
diagnoses as errors are counted as clean. Six of them are real generator validity
bugs. The 100.00 % headline is therefore true-as-defined but weaker than it reads.

### B.6 `shape_hash` is IR-based, not a proxy

`ir.py:787` hashes the sorted multiset of `(node.kind, feature id, min(depth,6))`.
Genuinely structural, deliberately identifier-blind. It ignores edge structure, so
collisions understate diversity — i.e. `360/360 distinct` is a conservative claim.

### B.7 `data/scope.toml` hides nothing — but it *under*-declares

Only `cli.o5/o6/o7`, all three cross-checked live by the selftest, all three real.
No `known` entries, so nothing is absorbed. **But** `SIM_DISPLAY_COMBOS` includes
`("-c",)` and `("-p","-l")`, which the port declares unsupported
(`crates/spin-cli/src/main.rs:105,112`), and those are *not* registered. In my smoke
run that is **12 signatures / 15 occurrences (~10 % of the signature count)** reported
as MISMATCH when they are BY DESIGN. There is no reverse check ("does the port
declare an unsupported feature the registry does not know about?"). Direction of
error is safe (over-report), but it makes the campaign un-greenable as written.

### B.8 The campaign is NOT reproducible run to run

`campaign.py:198`: `generate(seed, index, "general", steer, dict(st.coverage), bias=1.0)`.
The swarm draw is biased by the **live, shared, concurrently-mutated** coverage
counter, so generation depends on thread interleaving. Two identical invocations
(`--seeds 1 --models 80 --no-shrink`): 39 vs 40 signatures, 2 findings in run 1 only,
3 in run 2 only. Consequences:
* a green re-run does not prove a fix;
* `case_id` is not replayable — `run.py gen` calls `generate(seed,i,lane)` with **no**
  coverage argument and produces different text;
* `dict(st.coverage)` is read from workers while the main thread `update()`s it — a
  `RuntimeError: dictionary changed size during iteration` is possible in the
  warm-up window (would crash loudly, not silently).
Mitigation: bundles keep `original.pml`, so the artefact survives.

### B.9 `--budget` does not bound the run

`--budget 5` on the smoke profile took **60.3 s**. With `--no-shrink` the same
command takes **5.7 s**. The deadline gates only entry into `one_case`; the shrink
phase (up to 24 findings × 300 attempts × 8 s) and bundle writing are outside it.
The README's swap-in text — *"`FUZZ2_BUDGET_S` bounds the campaign by wall time … so
it can never make the gate slower than intended"* — is **false as implemented**.
Also, budget-skipped models are not counted anywhere (`local` returns empty), only
inferable by comparing `models: 174` against `seeds × models = 360`.
(The `other.cancel()` + `as_completed` + `fut.result()` combination is a latent
`CancelledError` crash; I could not trigger it in 3 attempts down to `--budget 1`
on 300 models, so I report it as theoretical only.)

### B.10 Bundle hygiene

* `diff.txt` is always the **original** model's diff, while `minimal.pml` is the
  shrunk one. For `d13e2ffc` the diff says `redeclaration of 'v10' … near 'd_step'`
  while the minimal is `proctype Pr14() { cg1-- }` (an undeclared variable). Both
  reproduce the same *signature*, but the printed evidence describes a different
  root cause. Misleading during triage.
* The findings dir is never cleaned; the default `/dev/shm/fuzz2-$UID/findings`
  accumulated 240 bundles across my runs, mixing two different port builds.
* `shrunk: 22 of 118 (95 skipped)` — 22 + 95 = 117 ≠ 118. A shrink that runs but
  fails to verify is counted in neither bucket.

### B.11 Lanes advertised but never scheduled

`README.md` lists L12 (`-f` LTL), L13 (`-N` claim), L14 (Stage-J verdict) and L17
(CLI error surface). None of them is reachable from `campaign.py` or `probes.py`:
`stage_j()`, `have_cc()`, `CLI_SURFACE` and `ltl_lane` are dead; `CLAIM_LANE` appears
only in `_lane_by_id`. `cfg.stage_j` only controls one report line. (`FUZZ-V2-STATUS.md`
does disclose L11/L14/L15 as unscheduled; the README does not, and omits L12/L13/L17.)

### B.12 Injector expectations

README: *"Each injector declares the oracle message it must provoke."* In fact
**25 of the 40 injectors have an empty `expect_substr`** and therefore auto-pass the
BROKEN check (`campaign.py:261-262` — `elif not want: injector_expect_ok += 1`).
Only 15 are genuinely checked.

### B.13 Things I confirmed are sound

* Per-invocation private scratch dir; no shared-CWD corruption. Verified by
  running 8-way with `pan.*`-writing lanes and getting the byte-identical corpus.
* Env is scrubbed (`PATH`/`HOME`/`TMPDIR` + `LC_ALL=C`), which defeated my first
  sabotage attempt — good hygiene.
* The `-pp` lane really consumes stdin: a port wrapper with `< /dev/null` makes
  145/145 pp comparisons diverge.
* `normalised: 0` in every run — the scratch-prefix rewrite never fires, so no
  normalisation is masking anything. (It also makes that footer line vacuous.)
* The `relative` / `deep_relative` axis was the harness's #1 win at 02531cf and now
  adds **zero** additional signatures on the probe corpus (39 in each mode, no
  mode-exclusive signature). Keep it, but sample it rather than doubling the matrix.

## C. Triage

### PORT DEFECTS (open at 9512133), by severity

I cross-checked every finding against `plans/AUDIT-UNCLOSED-GAPS.md` and
`plans/SPIN-RS-REMAINING-GAPS.md`. **13 of the 19 defect classes below are NEW —
they appear in neither register.** The 6 already-catalogued ones are marked with
their gap id. That is the strongest single argument for the harness: it found new
Tier-1/Tier-2 defects in a port that has already been audited twice.

**Tier 1 — FALSE REJECT of valid Promela**

* **PD-A `byte a[k]` with a const-initialised variable bound. (NEW)**
  ```
  byte k = 4;
  byte a[k];
  active proctype P() { a[0] = 1 }
  ```
  oracle: exit 0, all six pan.*, `spin: <f>:2, warning: 'k' in array bound evaluated as 4`
  port: exit 1, **no artifacts**, `spin: expected a constant expression, found Name("k")`
  This is an **entire unported grammar production**: `Src/spin.y:520-535`
  `vardcl : NAME '[' NAME ']'` — *"make an exception for an initialized scalar"* —
  with a documented `evaluated as %d` / `evaluated as 1 by default (to avoid zero)`
  warning on stderr. Affects every lane (`-a`, `-d`, `-C`, `-I`, sim). Probe
  `d06_array_name_bound`; campaign `f06bf889` ×3. Not in either gap register.

**Tier 2 — silently wrong bytes / wrong verifier semantics on VALID input**

* **PD-B `D_proctype` loses `uerror("non-determinism in D_proctype")` in pan.m.**
  ```
  D_proctype W() { skip }
  init { run W() }
  ```
  Every transition of the D_proctype is missing the `if (trpt->o_pm&1) uerror(...)`
  guard, so the generated verifier no longer detects the condition. Probe
  `u02_dproctype`; campaign `71769d77` ×11, `403f90c0`.
* **PD-C `xr` + random receive loses `uerror("rand receive on xr channel violates po reduction")` in pan.m.**
  Probe `s11_xr_poll_sorted`; campaign `b603f758` ×4 (minimal: `xr g5; g5??v8,cg1,0`).
* **PD-D `src_ln0` source-line map is wrong.** Two distinct shapes, both minimal:
  ```
  proctype P() {           # oracle 0, 3, 3, 4, 0
    end_L:;                # port   0, 2, 3, 4, 0
    skip
  }
  init { run P() }
  ```
  ```
  byte g;                  # oracle 0, 4, 7, 3, 8, 9, 0
  active proctype P() {    # port   0, 4, 7, 3, 7, 9, 0
    {
      g = 1
    }
    unless {
      skip
    }
  }
  ```
  Also reproduces in `pan_s.c` under `-S1` and in pan.c under `-o*`/`-D*`.
  Probes `s23_unless_do`; campaign `99b9ddf7` ×18, `10147804`, `ae8a4b5a`, 8 sigs / 30 occ.
* **PD-E `-d` prints the wrong count for `active [N]` / `D_proctype` proctypes.**
  `byte n = 3; active [n] proctype P() { skip }` → oracle `proctype P 3`, port `proctype P 0`.
  Probes `u01_active_name_count`, `u02_dproctype`.
* **PD-F `printm()` default arm dropped from pan.c when only named mtype lists exist.**
  The `if (strcmp(s,"_unnamed_")==0) switch(x){default: Printf("%d",x); return;}` block
  is absent. Probe `d03_mtype_named`.
* **PD-G simulator: `Escape taken <file>:<line>` line never printed.**
  `{ g = 1; g = 2 } unless { g > 0 -> g = 3 }` under `-p -g`. Probes `s22_unless`,
  `s39_nested_unless_atomic`.
* **PD-H simulator: remote reference rendered as `(Q@L)` instead of `(Q._p==L)`.**
  Probe `e13_remote_label_noidx`.
* **PD-I simulator: the value line after a remote-variable read is missing.**
  `g = Q:v` prints `[g = Q.v]` but not the following `g = 3`. Probe `e14_remote_var_noidx`.
* **PD-J simulator: `Starting P with pid 1 priority 1` loses the ` priority N` suffix.**
  `proctype P() priority 3 { skip }`. Probe `u03_proctype_priority`.
* **PD-K simulator diagnostics attribute an error to the wrong file with `#include`.**
  `sub/dir/m.pml` = `#include "inc.pml"`, error inside `inc.pml`:
  oracle `spin: sub/dir/inc.pml:4, Error: division by zero`,
  port `spin: sub/dir/m.pml:4, …`. Adjacent to the just-landed "path verbatim" fix,
  which corrected the parse-time name but not the runtime one. Campaign `0beb1e8b`.
* **PD-L simulator emits spurious/missing `value (…) truncated in assignment` errors,**
  and at the wrong line. Three distinct campaign findings: extra error at `:0`
  (`362dcc5d`, exit 0 vs 1), extra error (`79fb6f89`), a whole error missing with the
  error count in the exit status changing 53→52 (`28d61af0`), wrong line 9 vs 6
  (`6c57aeae`). Not further minimised — these need a port owner.
* **PD-M `-c` (`5fb1bce3`) and `-p -l` (`70d0e8e0`) print nothing.** Classify as
  BY DESIGN — see below — but they must be registered.

All of Tier 2 (PD-B … PD-M) is **NEW** — none of it appears in
`AUDIT-UNCLOSED-GAPS.md` or `SPIN-RS-REMAINING-GAPS.md`.

**Tier 3 — artifact/CWD-state divergence on VALID input (invisible to the current gate)**

*Both are already catalogued as **gap G10** ("blocks-drop-in (artifact)"), and G34
explicitly notes that the corpus diff's 6-file comparison hides them. fuzz2 is the
first harness in the tree that actually observes them.*

* **PD-1 `_spin_nvr.tmp` is not left in the CWD.** `spin -a` / `spin -d` on any model
  with an inline `ltl {}`: the oracle leaves the generated never-claim file behind
  (C only unlinks it in `fatal()` and on the `-run` path, `Src/main.c:471,1271`); the
  port does not. All six pan.* are byte-identical. 28 probe comparisons, campaign
  `6ec1595f` ×27 + 13 more sigs / 43 occ.
* **PD-2 `pan.pre` is not left in the CWD** for `-C`, `-C -g`, `-I`. Those modes
  `return 0` from `main()` without calling `alldone()`, which is what unlinks
  `out1 == "pan.pre"` (`Src/main.c:270-272`, `1182-1199`). 846 probe comparisons
  (3 lanes × 141 probes × 2 modes), campaign 8 sigs / 47 occ.

**Tier 4 — false accept / missing diagnostic on INVALID input**

* **PD-N (= gap G05 / G05a) port emits exit 0 + a full pan.* set where the oracle rejects and writes nothing.**
  `active proctype P() { missing_name = 1 }`; also `byte x; byte x;`, `chan q…; q++`,
  `STDIN?v`. Probes `r01/r02/r04/x02`; campaign `d13e2ffc` ×15, `b13498d5`.
  Worst of this tier: the port ships a verifier for a model with an undeclared variable.
* **PD-O exit 0 where the oracle exits 1, artifacts on both sides.**
  `active [300] proctype P()` (oracle: `Error: max nr of processes is 255`),
  late array-list initialiser (`r13`), duplicate label under `-d` (`r19`, where the
  port also prints the wrong line number for the second `L`).
* **PD-P port ACCEPTS an LTL formula the oracle syntax-errors on.**
  `ltl c { [] (len(q) <= 2) && <> empty(q) }` → oracle exit 1
  (`syntax error saw 'function-name: empty'`), port exit 0 with a full claim in pan.b/m/c.
  Probe `l07_ltl_chan_probe`.
* **PD-Q (= gap G06) the parse-error surface is Rust-native and on the wrong stream.**
  10 probes: the oracle prints `spin: <file>:<line>, Error: syntax error …` (+ often
  a second `aborting (ana_stmnt)` line) on **stdout**; the port prints e.g.
  `spin: expected an expression, found Semi` on **stderr**, with no file:line.
  Probes `c18/d13/d14/d24/r05/r07/r09/r10/r16/x01`.
* **PD-R diagnostics that exist but differ.** `dubious use of 'else' combined with i/o,`
  + `saw ''}' = 125'` vs `statement separator` (`r12/r14/r15/r20`); `unknown labelname`
  loses its file:line and the 2-3 preceding oracle lines (`r14`, `0fc1d27c`);
  `remote reference in d_step` loses both the file:line and the
  `illegal operator in 'd_step:' '((Q[1]._p==L))'` line (`r18`);
  `cannot use an array list initializer here` printed once instead of twice, exit 2 vs 0
  (`2e0ad5b1`); `wrong nr of params on call of 'inl5'` moves stdout→stderr (`15561724`).
* **PD-S (= gap G16) cpp failure surface.** `#if 1` with no `#endif`: the oracle prints
  `spin: preprocessing failed gcc -std=gnu99 … > "pan.pre"` on stdout; the port prints
  `spin: cannot preprocess <path>: preprocessing failed (exit status: 1)` on stderr.
  Campaign `838a590f` ×20 — the largest single stdout family.

### ALREADY FIXED (diverged at 02531cf, clean at 9512133) — 271 (probe,lane) pairs

| n | signature at 02531cf | cause |
|---|---|---|
| 128 | `L10.sim.n2.pg\|stdout\|stdout\|1:` | model path canonicalised in sim traces |
| 121 | `L1.generation\|file:pan.c,file:pan.m\|file:pan.c\|{` | model path canonicalised in `S_F_MAP` / `// STATE` |
| 3 | `…file:pan.t…` (`e14`, `e15`, `u04_provided_expr`) | same |
| 2+2+2+2 | `s19_accept_label`, `s21_progress_label` across gen/sim/dump | accept/progress label handling |
| 3 | `r19_label_redeclared` gen + sim | label redeclaration |
| 5 | `s07_rrcv_poll` across gen/sim/dump/-Z | `m.pml:2:37:` Rust-style diagnostic |
| 1 | `s04_printm_const` sim | printm |

**0 regressions.** 21 further (probe,lane) pairs narrowed (e.g. the `ltl` gen lane went
from pan.c+pan.m+fileset down to fileset only — i.e. only PD-1 remains).

### ORACLE BUG — verified, agreed

`active proctype P() { typedef T { byte a }; skip }`
→ `spin-oracle: spinlex.c:1714: lex: Assertion 'scope_level > 0' failed.`, **SIGABRT,
exit 134, core dumped**, and it leaves `pan.pre`. The port exits 1 with a clean
message. Probe `r11_typedef_in_proctype`. The port's behaviour is the right one; this
divergence should be scoped, not fixed.

### BY DESIGN / SCOPED — but not registered

`-c` / `-M` (E2) and `-l` / `-v` / `-w` (E3) are deliberately unimplemented
(`crates/spin-cli/src/main.rs:105,112`) and the port says so on stderr. fuzz2 drives
both through `SIM_DISPLAY_COMBOS` and reports them as MISMATCH: 12 sigs / 15 occ in
my smoke run. Add `cli.c`, `cli.M`, `cli.l`, `cli.v`, `cli.w` (and ideally the other
8 `unsupported()` arms) to `data/scope.toml` — the `lane_blocked` machinery already
handles them correctly, they are simply absent.

### HARNESS ARTEFACT — none found in the divergences

I did not find a single reported divergence that was the harness's own fault. No
timing, pid or temp-path instability leaked into a comparison (`normalised: 0`, and
in `absolute` mode both sides are handed literally the same path string). The
harness bugs I found (B.2, B.3, B.4, B.8, B.9, B.10, B.11, B.12) are all
*under*-reporting or *accounting* bugs, not false positives.

## D. Swap-in recommendation

Measured, at 8 jobs, on this box:

| lane | time | verdict |
|---|---|---|
| `run.sh tests` (21 unit tests, no oracle) | **0.7 s** | **HARD GATE NOW.** Zero risk, zero dependencies. |
| `run.sh selftest` | **1.8 s** | **HARD GATE NOW**, but first add the reverse scope check (B.7) and make `notes` count. It already catches the F1 class (wrong binary). |
| `probes --lanes gen` | **2.2 s** | `--report-only` now (35 divergences / 14 sigs). Hard gate once PD-A/PD-Q are triaged into `known` entries. Cheapest high-value lane in the whole harness. |
| `probes` full matrix | **13.8 s** | Nightly. Drop `--path-modes relative` to ~7 s: it adds **zero** signatures today (B.13). |
| `accept --models 250 --seeds 1,2` | **2.8 s** | **HARD GATE NOW** at the 99.5 % threshold — it is a generator test, independent of the port. |
| `accept --models 1000 --seeds 1,2,3,4` | **25.6 s** | Nightly. |
| `campaign --profile smoke` (360 models) | **56 s** (50 s of which is shrinking) | `--report-only` only, and not until B.2/B.8/B.9 are fixed. |
| `campaign --profile smoke --no-shrink --budget 30` | **~30 s** | The shape I would actually put in the gate once it is greenable. |

**Fix in the harness before any of it becomes a hard gate**

1. **B.2 (blocking).** Replace `except Exception: continue` with a counted
   `local.errors += 1` and print `errored: N` in the footer; make `errors > 0` fail
   the run. Without this a green campaign is not evidence of anything.
2. **B.9 (blocking for the README's own recipe).** Put the shrink phase inside the
   deadline, or document that `--budget` bounds only the comparison phase. As shipped,
   `FUZZ2_BUDGET_S=90` in `run-tests.sh` can cost several minutes.
3. **B.7 (blocking for greenability).** Register the `-c`/`-M`/`-l`/`-v`/`-w`
   scope-outs, and add the reverse cross-check so a new `unsupported()` arm that
   nobody registered shows up as a selftest failure rather than as 12 mismatches.
4. **B.8 (blocking for a *gate*, not for a *hunt*).** Pass a frozen coverage snapshot
   (or `bias=0`) when `--gate` is set, so a run is reproducible and a `case_id`
   replays. Keep the coverage bias for nightly hunting.
5. **B.3/B.4 (should).** Print `skipped: N (expect=reject on non-gen lanes)`, and
   evaluate staleness on whatever cell the run actually contains.
6. **B.10 (should).** Write the *minimal* model's diff into `diff.txt`, and clear
   the findings dir at the start of a run.
7. **B.11/B.12 (documentation).** Either schedule L12/L13/L14/L17 or delete them from
   the README's lane list; and say that 15 of 40 injectors have real expectations.

**Where it fits in the 13-minute `CLI_DIFF=1 SIM_SEEDS=1,2,3,17,99 ./run-tests.sh` budget**

Add `tests` + `selftest` + `accept --models 250 --seeds 1,2` + `probes --lanes gen
--report-only` as one serial step: **7.5 s**, ~1 % of the budget, and it immediately
covers three things the current gate structurally cannot (whole-CWD filesets, exit
codes, stderr-vs-stdout). Do that first and separately.

The campaign is the expensive part and the part that needs harness work. Backgrounding
it as the README suggests is right in principle — the suite is largely single-threaded
on a 72-core box — but only after fixes 1, 2 and 4, and it should start
`--report-only`. Budget `--no-shrink --budget 30` ≈ 30 s of 8-way load alongside the
existing suite.

**Do not retire `gen_fuzz.sh` / `sim_fuzz.sh` / `inline_fuzz.sh` yet.** fuzz2's
generator is stronger on grammar breadth, but parity has not been measured, and
fuzz2's campaign is currently non-reproducible while those are seed-deterministic.

## Machine note

`PID 2607624  /home/dougct/Spin/tools/oracle/spin-oracle -p -g -n1 -u200 Examples/wordcount.pml`
at 100 % CPU. It is in the **main** checkout, not mine — all my runs used
`.claude/worktrees/agent-aa4db53029120dd1b/tools/oracle/spin-oracle`. The 5-day
runaway noted in `FUZZ-V2-STATUS.md` (PID 1093714) is gone.

## What I added (and did not change)

No file under `crates/`, `Src/`, `tools/oracle/` or the main working tree was
touched. No fuzz2 source file was modified (`diff -r` against the fuzz2 worktree is
clean apart from `__pycache__`). I added four **validation-only** scripts inside my
worktree: `tools/fuzz2/dif.sh`, `tools/fuzz2/matrix.sh`, `tools/fuzz2/strict_accept.py`,
`tools/fuzz2/triage.py`. `tools/fuzz2/fz/probe_corpus.py` was tampered with
temporarily for the B.4 experiment and restored byte-identical.
