# FUZZ-V2: A Thorough Differential Fuzzing Framework for the SPIN 6.5.2 → Rust Port

STATUS: COMPLETE

Author: research agent
Target: /home/dougct/Spin, branch `spin-rs-migration`
Goal (user's words): *"generate much more than the current ~2.5k tests … exercise all corners of Promela, all its core functionality."*

## 0. Executive summary

1. **Today's ~5 000 per-commit "tests" are ~5 000 LTL formulas and 45 Promela models.** The
   model-shaped surface is the thin one, and the one generator feeding it emits no `goto`, no
   `inline`, no preprocessor, no `xr/xs`, no `!!`, no poll forms, no `timeout`/`_pid`/`np_`/
   `enabled`/`pc_value`, no `D_proctype`, no named `mtype`, and no `printf` conversion other
   than `%d` (§1.2, measured over 200 generated models).
2. **The abandoned `fuzz_v2` failed for eight concrete, reproducible reasons** — chief among
   them comparing against a *test-helper* binary instead of the shipped CLI, a scope-out
   registry keyed on output hashes so it could not express "`-o5` is unimplemented", a regex
   that never matched and silently produced structurally-doomed models, and coverage quotas
   wired as a hard pass/fail gate no generator could satisfy. I ran it: 9 "failures" in a
   61-second smoke run, **all nine harness defects** (§2).
3. **The four audit blind spots close by construction** if the comparison record is
   *exit code + stdout + stderr + the entire CWD file set + every file in the union*, run under
   an explicit `path_mode` axis. Not a fixed list of seven filenames (§6.0).
4. **This is already validated.** 18 hand-written probes over the uncovered grammar found
   **6 divergences in about half an hour** — a missing `uerror` on `xr`+`??`, a missing
   `uerror` on every `D_proctype` transition, a missing `printm` default arm for named `mtype`,
   a diagnostic that differs in text *and stream*, an invalid model (`STDIN?v`) the port
   silently accepts, and `_spin_nvr.tmp` which the oracle leaves in the CWD after every `ltl`
   model and the port never writes (§3.8).
5. **Scale is not the hard part.** Measured: a `-a` differential pair is ~60 ms, so a 90-second
   background budget at 12 jobs is ~18 000 models per commit — 400× today. The hard parts are
   *diversity* (swarm testing + shape-hash dedup + coverage-guided weights) and *triage*
   (IR-level delta-debugging to a ≤10-line repro, with dedup before shrinking) (§4, §7).
6. **Start with Phase 0 and Phase 1** — a static feature-probe corpus over the uncovered
   grammar, plus retrofitting the universal comparison record onto the existing lanes. That is
   ~2 days, needs no new generator, and is already demonstrated to produce findings. The typed
   IR (§5) is what makes it *scale* and *shrink*; it is not what produces the first 30 bugs.

## Section skeleton

- [x] 0. Executive summary
- [x] 1. What exists today (measured inventory)
- [x] 2. Post-mortem: why `tools/oracle/fuzz_v2/` + `fuzz_campaign.py` failed
- [x] 3. Coverage map of Promela (from `Src/spin.y`)
- [x] 4. The scale story (2.5k → N)
- [x] 5. Architecture
- [x] 6. Comparison lanes
- [x] 7. Shrinking / minimisation
- [x] 8. Invalid-input fuzzer
- [x] 9. Steering / scope-out accounting
- [x] 10. Sequenced implementation plan
- [x] 11. Uncertainties / not verified
- [x] 12. NOT COVERED
- [x] Appendix A. The six divergent probes, verbatim + driver script

---

# 1. What exists today (measured inventory)

## 1.1 The gate (`run-tests.sh`) and its fuzz lanes

| Lane | Script | Default in gate | Generator | What is compared |
|---|---|---|---|---|
| LTL formula fuzz | `ltl_fuzz.sh` | ON, `FUZZ_N=500` × seeds 1-5 ⇒ ~2500 | `genltl.py` | `spin -f F` combined stdout+stderr vs `target/debug/examples/ltl` (a **test helper**, not the CLI) |
| LTL echo fuzz | `ltl_echo_fuzz.sh` | ON, `FUZZ_N=500` × seeds 1-5 ⇒ ~2500 | `genltl_mixed.py` | one line (`ltl p: …`) from `spin -a` vs `examples/ltl_echo` |
| Generator fuzz (§6.B) | `gen_fuzz.sh` | ON, `GEN_FUZZ_N=15` × seeds 1,2,3 ⇒ **45 models** | `genmodel_gen.py` | 7 artifacts `pan.{c,h,t,m,b,p}` + `gen.txt` (stdout+stderr merged), oracle vs `examples/dump` |
| Simulator fuzz | `sim_fuzz.sh` | **OFF** (`SIM_FUZZ_N=0`) | `genmodel.py` | `spin -n<seed>` transcript |
| Inline fuzz | `inline_fuzz.sh` | **OFF** (`INLINE_FUZZ_N=0`) | `inline_gen.py` | 7 artifacts |

**Measured headline:** of the ~5000 "tests" the gate runs per commit, ~5000 are *LTL formulas* and **45 are Promela models**. The user's "~2.5k" is really 2×2.5k formula-shaped cases plus a 45-model model-shaped lane. The model-shaped surface is the one that is thin.

Non-fuzz differential gates that already exist and must not be duplicated:
- `tests/corpus/MANIFEST.txt` — 78 checked-in models × 7 artifacts (`corpus_gen`), + `-pp`, + multi-seed sim (`multi_seed_sim`, 78×8 seeds = 624), + Stage J compile-and-run verdict equivalence (`compile_verifier`).
- `tests/synthetic/` — 9 oracle-free golden models.
- `tools/oracle/thirdparty_diff.sh` — external corpora ratchet.
- `crates/spin-pangen/tests/metamorphic_oracle.rs` — 4 metamorphic transforms.

## 1.2 What the current model generators actually emit — verified

`genmodel_gen.py` (the only model generator in the per-commit gate). Verified by reading all 747 lines and by generating samples.

Emits: `mtype = {…}` (single unnamed list only), `typedef` (incl. nested struct field and nested struct-array field, scalar-array field), globals (scalars incl. `unsigned x : N`, arrays, struct, struct array, `chan` and `chan[]`), `hidden`, `active [N] proctype` with `byte/short/int/mtype/chan/struct` params, `provided`, `priority` (opt-in), `init` with `run … priority`, local decls, `= {list}` array initialiser, assignment, `printf("%d …")`, `printm`, `assert`, `!`, `?`, `??`, `??<…>`, `eval()`, `_`, `len/full/empty/nfull/nempty`, `if`/`do`/`break`/`else`, `for(i:lo..hi)`, `select`, `for (x in arr)` (opt-in), `atomic`, `d_step`, bare block, `unless` (opt-in), `c_expr{1}`/`c_code{…}` (opt-in, one fixed string each), remote `P[i]@L` and `P[i]:v`, `ltl name {…}`, `trace`/`notrace` with a single `do :: chan!… od`.

**Never emits — measured, `python3 genmodel_gen.py 1 200 /tmp/gg`, counts are "files containing":**

```
inline               0/200     goto                 0/200     xr / xs              0/200
never { }            0/200     #define              0/200     #include             0/200
#if                  0/200     chan field in typedef 0/200    timeout              0/200
_last / _nr_pr       0/200     np_                  0/200     enabled( / pc_value( 0/200
accept_/end_/progress_ label 0/200                  sorted send !!       0/200
poll ?[ ] / ??[ ]    0/200     ++ / --              0/200     ternary (a->b:c)     0/200
printf %c %x %o %u %e 0/200    char literal 'A'     0/200     negative constant    0/200
'/' or '%' operator  0/200     `local` keyword      0/200     `show`               0/200
D_proctype           0/200     named mtype (mtype:N) 0/200    c_decl/c_state/c_track 0/200
run outside init     0/200
```

For contrast, present at these rates: `d_step` 72/200, `ltl` 125/200, `trace|notrace` 30/200,
`provided` 37/200, i/o guard in a `::` clause 22/200. Opt-in knobs (all OFF in the default gate,
all ON in `run-tests.sh` step 6): `unless` 99/200, `priority` 97/200, `c_expr|c_code` 143/200,
`for (x in arr)` 20/200.

Two of these have separate generators: `inline_gen.py` (inline lane, OFF by default) and `genmodel.py` (sim lane, OFF by default, and *far* narrower — it must stay terminating so it emits only bounded loops, no channels-of-channels, no claims).

So: **`goto`, labels with `accept_`/`end_`/`progress_` prefixes, `never{}`, `xr`/`xs`, sorted send `!!`, poll `?[]`, `timeout`, `_last`, `_nr_pr`, `np_`, `enabled`/`pc_value`/`get_priority`/`set_priority`, all preprocessor directives, `c_decl`/`c_state`/`c_track`, chan-typed struct fields, chan-of-chan, `++`/`--`, ternary, char literals, negative literals, `/` and `%`, and every `printf` conversion except `%d` are generated by NO fuzzer in the repo.** Several are exercised only by the 78-model corpus, and several by nothing at all (§3 quantifies this).

## 1.3 The four audit blind spots (`plans/AUDIT-RUST-QUALITY-2.md` §8)

Independently confirmed in this session:

1. **Relative model paths.** `gen_fuzz.sh` documents the footgun ("the oracle silently emits garbage if `-a` gets a relative path from a scratch CWD") and always passes absolute. So the *relative-path* code path (which the port must also replicate — `#line` directives, error-message paths, `-Z` output) is never compared.
2. **CWD artifact set.** All lanes diff a fixed list of 7 names. Nothing checks that the *set* of files created is the same: `pan.pre`, `_spin_nvr.tmp`, `pan_s.*`/`pan_t.*`, `*.trail`, leftovers. Evidence: the repo working tree currently contains untracked `pan.pre` and `Examples/pan.pre` — artifacts nothing gates on.
3. **Exit codes.** `gen_fuzz.sh` explicitly says "its reject check is an EMPTY pan.c, not the exit code". Verified live below: the port returns **0** where the oracle returns **1** on at least two invalid inputs, and no gate notices.
4. **stderr.** Every lane merges stdout+stderr into one blob (`>gen.txt 2>&1`, `2>&1`). A message moving between the two streams is invisible.

## 1.4 Verified live divergences that today's gate cannot see

Run from `/tmp` with absolute paths (oracle `tools/oracle/spin-oracle`, port `target/release/spin`, both report `Spin Version 6.5.2 -- 18 September 2025`):

```
model: byte x; byte x; active proctype P() { skip }
  oracle: exit=1  stdout="spin: …:1, Error: redeclaration of 'x' statement separator near 'active'"  files: (none)
  port  : exit=0  stdout=""                                                                          files: pan.{c,h,t,m,b,p}

model: active proctype P() { missing_name = 1 }
  oracle: exit=1  stdout="spin: …:1, Error: undeclared variable: missing_name	saw 'operator: ='"   files: (none)
  port  : exit=0  stdout=""                                                                          files: pan.{c,h,t,m,b,p}
```

The second is the documented W21 residual; the first is a Tier-4-adjacent gap. Both are *silent acceptance of invalid input*, i.e. exactly the class an invalid-input lane exists to find, and both are invisible to every current lane.

---

# 2. Post-mortem: why `fuzz_v2/` + `fuzz_campaign.py` failed

I ran the abandoned campaign (smoke profile, 30 models + 20 LTL, pre-built binaries, from `/tmp`):

```
python3 tools/oracle/fuzz_campaign.py --profile smoke --models 30 --ltl 20 --jobs 8 \
  --no-verifier --no-trails --out /tmp/fv2/out --overwrite \
  --oracle …/spin-oracle --rust-spin …/target/release/spin \
  --rust-ltl …/examples/ltl_strict --rust-ltl-echo …/examples/ltl_echo

completed models: 30, LTL: 19
statuses: match=72, mismatch=9, resource_inconclusive=1
coverage deficits: 11     unexpected failures: 9     known differences: 0
exit code: 1
```

9/82 comparisons "failed" in a 61-second smoke run. Every single one is a harness defect, not a port bug. Here is the diagnosis, cause by cause.

### F1 — Compared against the wrong candidate binary (LTL lane, ~100% false positives)

The LTL lane compares `spin -f F` against `target/release/examples/ltl_strict`, a **test helper**, not the shipped CLI.

Evidence — same formula, three binaries:

```
$ spin-oracle -f 'a &&& b'          → stdout "tl_spin: expected '&', saw ' '" + caret line, exit 1
$ target/release/spin -f 'a &&& b'  → IDENTICAL bytes, exit 1        ← the real CLI matches
$ examples/ltl_strict 'a &&& b'     → stderr "ERROR: expected '&'"   ← what fuzz_v2 compared
```

So the entire `malformed` family (5% of formulas — 500 cases in the full profile) was guaranteed to "fail". The `valid` family failed too whenever the whitespace mutation fired:

```
$ spin-oracle -f '(c  <TAB>||  <TAB>d)'         → /* (c   ||   d) */   (tabs → spaces)
$ target/release/spin -f '(c  <TAB>||  <TAB>d)' → /* (c   ||   d) */   IDENTICAL
$ examples/ltl_strict …                          → tabs preserved      ← false positive
```

**Root cause:** the harness picked helper binaries because they were convenient, without checking that they implement the same output contract. The differential subject must be the *product surface*, not a test scaffold.

### F2 — No mechanism for documented scope-outs, so the catalog demanded them

`known_differences.toml` is empty by design and its matcher requires an exact `lane+mode+features+sha256-signature` tuple. It cannot express "`-o5` is deliberately unimplemented". But `feature_catalog.toml` lists `cli.-o5/-o6/-o7` with `min_full = 20`. Verified:

```
$ spin-oracle -a -o5 m.pml         → exit 0, full pan.*
$ target/release/spin -a -o5 m.pml → exit 1, "spin -a: unsupported feature: -o5 (case caching)"
```

Same for `-o6` (old priority rules) and `-o7` (implied semicolons). These are *deliberate, announced* scope-outs (memory: "T5.6 … `-o5/-o6/-o7` SCOPED OUT"). The campaign reported them as unexpected failures on every run, forever.

**Root cause:** the scope-out registry was designed as an exception list keyed on output hashes (which change whenever the model changes) instead of as a *capability declaration* keyed on input features / CLI surface.

### F3 — Re-derived the two documented gen.txt residuals

`general-…` mismatch:

```
- oracle: spin: …:28, Error: dubious use of 'else' combined with i/o,	saw ''}' = 125'
+ port  : spin: …:28, Error: dubious use of 'else' combined with i/o, statement separator
```

This is one of the exactly two messages `gen_fuzz.sh` documents as irreducible residuals and strips (`flow.c:433` yacc-lookahead suffix; the other is `pangen2.c:3170` array-list). fuzz_v2 dropped the strip without adding an equivalent. Same class as F2.

### F4 — A regex that never matched, silently producing invalid models

`generators.py:75`:

```python
return re.sub(r"(\\[[^]\\n]+\\])\\s*=\\s*\\{[^}\\n]*\\}", r"\\1", source)
```

Inside a raw string `\\[` is *backslash-backslash-bracket* — the pattern demands a literal `\` before `[`. It never matches a Promela array initialiser. Verified: `re.sub(pat, r"\1", "byte l0[3] = {1,2};")` returns the string unchanged. The comment says "Drop only the initializer"; the code drops nothing.

Consequence: legacy models keep `l0[3] = {1,2}` after the first statement, the oracle emits the `non_fatal` "cannot use an array list initializer here" and **exits 1 while still writing a full `pan.*`**. `runtime._accepted()` requires `kind == "success"` (exit 0), so `oa=False`, and `compare_generation` classifies `expected_valid and not oa` as `generator_failure`. A whole slice of the general lane was structurally doomed.

**Root cause:** a post-hoc textual patch over a generator the author did not control, with no test that the patch fires.

### F5 — `expected_valid` conflated "oracle exits 0" with "input is valid Promela"

SPIN routinely produces complete, correct artifacts *and* exits non-zero (any `non_fatal`). `_accepted()` folds exit-code-0 into acceptance, so every `non_fatal`-warning model in the general lane is mislabelled `generator_failure`. The exit code deserves to be *compared*, not used as the validity oracle.

### F6 — The invalid lane found real bugs but reported them indistinguishably from harness noise

Two of the ten invalid seeds (`duplicate-name`, `undeclared-name`) are genuine port gaps (§1.4). They appeared in the same "unexpected failures" list as F1–F4 noise, with no shrinking and no triage. With 9 failures in a 50-case smoke run and no way to tell signal from noise, "constantly failing" is the correct description and abandonment was rational.

### F7 — Coverage quotas as a hard gate, with no generator able to meet them

`aggregate_report` returns exit 1 if **any** coverage deficit exists. The catalog has 87 features, 7 pair-groups (→ hundreds of pair quotas), 18 options. The generators are 10 hand-written targeted families + the legacy seed generator + 5 sim variants + 5 claim variants + 10 invalid strings. In the smoke run above, a *clean* campaign still reported 11 deficits (`decl.hidden`, `claim.notrace`, `process.priority+stmt.run`, `cli.-Z`, 6 LTL pair quotas, and an off-by-one "completed LTL formulas: 19/20" because family partitioning under-counts). Exit 1 even with zero real findings.

**Root cause:** coverage was wired as a *pass/fail* condition on a system whose generator could not, in principle, satisfy it. Coverage should be a **report + ratchet**, never the gate's pass condition.

### F8 — Hand-written model families do not scale, and were not oracle-validated

`_targeted_model` is 10 hardcoded strings, `_simulation_model` 5, `_claims_model` 5, `_INVALIDS` 10. The "much more than 2.5k" ambition rests on `index % 10` cycling 10 fixed models with a comment appended. Worse, several were never checked against the oracle. Spot check of family 1:

- `byte global_value = INIT_VALUE` with **no `;`** before `active proctype` — needs `-o7`-style implied semicolons to parse.
- family 2's `inline unused_bad() { x = = 1 }` relies on the inline body never being parsed.

I did not confirm each individually (see §11), but the pattern — untested literal Promela in a differential harness — is the same failure mode as F4.

### F9 — Structural issues that would have bitten later

- `_apply_registry` mutates a `Comparison` in place from a thread pool; `KnownDifferenceRegistry.match` raises on ambiguity *during* the run, converting a registry typo into a harness crash mid-campaign.
- `run_limited` sets `RLIMIT_FSIZE` to 16 MB in a `preexec_fn`. `pan.c` for a large model can approach that; the process gets `SIGXFSZ` and is classified `signal`, indistinguishable from a crash.
- Threads (not processes) with `preexec_fn` — `preexec_fn` is documented as unsafe in the presence of threads.
- No shrinking at all: a mismatch bundle is the whole model plus a 128 KB-capped unified diff.

### F10 — Summary of the lesson

fuzz_v2 was **architecturally over-built and empirically under-validated**. It has a schema, a registry, a metadata format, a replay script and a coverage-quota engine — and a generator that emits 30 distinct models, compared against the wrong binary, with a regex that never fires. Every hour went into the reporting layer; none into "does the oracle accept what I generate, and am I diffing the right two things?"

### What FUZZ-V2 (this plan) does differently

| fuzz_v2 failure | This plan |
|---|---|
| F1 wrong binary | **One** subject: the shipped `spin` CLI, on both sides, same argv shape. Helper binaries are banned from lanes. A `lane self-test` asserts `oracle X == port X` on a fixed 3-model tuple before any campaign starts. |
| F2 no scope-out mechanism | A first-class **capability manifest** (`scope_outs.toml`) keyed on *inputs* (feature id, CLI flag, model predicate) — not output hashes. Every suppression is counted and printed: `steered: 314 (cli.-o5 300, dstep-midstream-unless 14)`. Silent caps are forbidden. |
| F3 residual diffs | Residuals live in the same manifest with a `normalizer` (a named, reviewed line filter) and a required `probe` reference pointing at the stagek test that gates them exactly. |
| F4 untested textual patching | No post-hoc text rewriting. The generator emits a **typed AST** and renders once; validity is a property of the builder, checked by an oracle-acceptance smoke over 500 models in CI. |
| F5 exit-code-as-validity | `accepted` = "oracle wrote a complete artifact set". Exit code is a *compared field*, never a classifier. |
| F6 no triage | Automatic shrinking to a minimal model before a bundle is written (§7); bundles are keyed by a *shrunk-input* signature so duplicates collapse. |
| F7 coverage as gate | Coverage is a report + a monotone ratchet file. The gate fails on **mismatches only**. |
| F8 hardcoded families | Grammar-driven typed generator with weighted feature composition; hand-written models only as *seeds* for mutation, and every seed is oracle-validated at load. |
| F9 resource/threading | Processes, no `preexec_fn`, per-lane `ulimit` via a wrapper script, generous `FSIZE`. |

---

# 3. Coverage map of Promela (derived from `Src/spin.y`)

Method: every alternative of every production in `Src/spin.y` (1165 lines) plus the
`spinlex.c` keyword table (lines 1746–1810) and the `main.c` PREDEF list (lines 1154–1159).
Columns:

- **C78** — number of the 78 corpus models containing it (measured by regex; approximate for
  operator rows, exact for keyword rows).
- **GF** — emitted by `genmodel_gen.py` (the per-commit generator fuzzer). `opt` = only under a
  `GENFUZZ_*` knob (all knobs ARE on in `run-tests.sh` step 6).
- **SF/IF** — `genmodel.py` (sim, off by default) / `inline_gen.py` (inline, off by default).
- **Verdict** — `OK` covered with variation; `THIN` fixed shape or ≤3 corpus models and no
  fuzzer; **`NONE`** generated by nothing and absent from the corpus.

## 3.1 `unit` — top-level

| Construct | `spin.y` | C78 | GF | SF | IF | Verdict |
|---|---|---|---|---|---|---|
| `proctype N(...)` | `proc:129` | 60 | yes | yes | yes | OK |
| `active proctype` | `inst:170` | 17 | yes | yes | yes | OK |
| `active [const] proctype` | `inst:172` | 9 | yes | – | – | OK |
| `active [NAME] proctype` (const-var count) | `inst:177` | 0 | no | no | no | **NONE** |
| `D_proctype` | `proctype:167` | 0 | no | no | no | **NONE** |
| proctype formal params (scalar / mtype / chan / struct) | `proc` `decl` | 24 | yes | – | – | OK |
| `priority N` on proctype header | `Opt_priority:875` | 3 | opt | – | – | THIN |
| `provided (expr)` | `Opt_enabler:914` | 2 | yes (`g>=0` only) | – | – | THIN |
| `provided error` recovery | `Opt_enabler:918` | 0 | no | no | no | **NONE** |
| `init { }` | `init:191` | 56 | yes | yes | yes | OK |
| `init` + `priority` | `init` `Opt_priority` | 0 | no | – | – | **NONE** |
| `never { }` | `claim:211` | 2 | no | no | no | THIN (corpus only) |
| `never` with a NAME | `optname:226` | 0 | no | no | no | **NONE** |
| `ltl name { }` | `ltl:201` | 16 | yes | – | – | OK |
| `ltl { }` (unnamed → `_ltl_0`) | `optname2` | ? | no | – | – | THIN |
| `trace { }` | `events:244` | 0 | yes (1 shape) | – | – | THIN |
| `notrace { }` | `events:244` | 1 | yes (1 shape) | – | – | THIN |
| `typedef N { … }` | `utype:261` | 3 | yes | no | no | OK-ish |
| `inline` definition (`ns:281`) | `ns:281` | 5 | no | no | **yes** | OK only when `INLINE_FUZZ_N` set |
| `c_code { }` top level | `ccode:312` | 0 | opt (1 literal) | no | no | THIN |
| `c_decl { }` | `ccode:329` | 0 | no | no | no | **NONE** |
| `c_state S S` / `c_state S S S` | `cstate:294` | 0 | no | no | no | **NONE** |
| `c_track S S` / `c_track S S S` | `cstate:299/305` | 0 | no | no | no | **NONE** |
| top-level `;` as a unit | `unit:118` | ? | no | no | no | THIN |
| top-level `error` recovery | `unit:119` | – | (invalid lane) | – | – | **NONE** |

## 3.2 Declarations (`one_decl`, `ivar`, `vardcl`, `ch_init`)

| Construct | `spin.y` | C78 | GF | Verdict |
|---|---|---|---|---|
| `bit` / `bool` | lex 1749/1750 | 14/15 | yes | OK |
| `byte` | 1752 | most | yes | OK |
| `short` / `int` | 1800/1776 | 8/many | yes | OK |
| `pid` (alias of byte) | 1789 | 0 | no | **NONE** |
| `unsigned N : k` bitfield | `vardcl:513` | 0 | yes | OK (fuzzer only) |
| `chan` | 1760 | many | yes | OK |
| `mtype` var | 1780 | many | yes | OK |
| `mtype = { … }` (unnamed) | `one_decl:399` | 25 | yes | OK |
| `mtype : Name = { … }` (named) | `osubt:390` | 1 | **no** | THIN |
| **multiple** `mtype = {}` lists (appended) | `one_decl` | ? | no | **NONE** (unverified, see §11) |
| `mtype` list with trailing `,` | `nlst:1018` | ? | no | **NONE** |
| UNAME (typedef'd) var decl | `one_decl:409` | 3 | yes | OK |
| array `T n[const]` | `vardcl:517` | 16 | yes | OK |
| array `T n[NAME]` (const-var bound) | `vardcl:519` | 0 | no | **NONE** |
| scalar init `= expr` | `ivar:466` | many | yes | OK |
| array init `= {c,c,…}` | `ivar:456` | 0 | yes | OK (fuzzer only) |
| chan init `= [n] of {…}` | `ivar:481` | many | yes | OK |
| rendezvous `[0]` | `ch_init:495` | 12 | yes | OK |
| chan of `chan` | `typ_list` | 3 | **no** | THIN |
| chan of UNAME (struct) | `typ_list:947` | ? | no | **NONE** (unverified) |
| `hidden` | `vis:379` | 0 | yes | OK (fuzzer only) |
| `show` | `vis:381` | 1 | no | THIN |
| `local` | `vis:382` | 0 | no | **NONE** |
| `xr` / `xs` (`XU vref_lst`) | `step:373` | 9 | **no** | THIN |
| `NAME : XU` (labelled xr/xs) | `step:376` | 0 | no | **NONE** |
| `NAME : one_decl` (labelled decl) | `step:374` | 0 | no | **NONE** |

## 3.3 Statements (`Special`, `Stmnt`)

| Construct | `spin.y` | C78 | GF | Verdict |
|---|---|---|---|---|
| assignment `v = e` | `Stmnt:659` | all | yes | OK |
| `v++` / `v--` | `Stmnt:664/670` | 30 | **no** | THIN (corpus only) |
| `set_priority(a,b)` | `Stmnt:677` | 1 | no | THIN |
| `printf("…", args)` | `Stmnt:679` | 32 | yes (`%d` only) | THIN |
| `printf` with `%c %x %o %u %e %s` | `putprfx` | 0/0/0/2 | no | SF only (`%c %x %o %u`) |
| `printm(varref)` / `printm(CONST)` | `Stmnt:681/682` | 1 | yes / no | THIN |
| `assert(e)` | `Stmnt:683` | 30 | yes | OK |
| `c_code {}` as a statement | `Stmnt:684` | 0 | opt (1 literal) | THIN |
| `ch ? args` (receive) | `Special:588` | 39 | yes | OK |
| `ch ?? args` (random receive) | `Stmnt:685` | 0 | yes | OK (fuzzer only) |
| `ch ? <args>` (fifo poll) | `Stmnt:691` | 1 | yes | OK |
| `ch ?? <args>` (rrcv poll) | `Stmnt:698` | 0 | yes | OK |
| `ch ? [args]` / `ch ?? [args]` (side-effect-free poll) | `Special`/lexer | 5 / 0 | **no** | THIN / **NONE** |
| `ch ! args` (send) | `Special:594` | 47 | yes | OK |
| `ch !! args` (sorted send) | `Stmnt:705` | 0 | **no** | **NONE** |
| `_` don't-care receive arg | `rarg` | 1 | yes | OK |
| `eval(e)` receive arg | `rarg:986` | 0 | yes | OK (fuzzer only) |
| `- CONST` receive arg | `rarg:991` | ? | no | **NONE** |
| `rargs` in parens (`rarg(rargs)`) | `rargs:1004` | ? | no | **NONE** |
| `margs`: `expr(arg)` form | `margs:966` | ? | no | **NONE** |
| `if … fi` | `Special:610` | 36 | yes | OK |
| `do … od` | `Special:617` | 38 | yes | OK |
| `break` | `Special:625` | 20 | yes | OK |
| `goto L` | `Special:629` | 15 | **no** | THIN (corpus only) |
| `L: stmnt` | `Special:638` | 50 | yes (1 shape) | OK |
| `L:` bare (implicit skip) | `Special:647` | ? | no | **NONE** |
| `accept…:` label | naming | 2 | no | THIN |
| `end…:` label | naming | 12 | no | OK-ish |
| `progress…:` label | naming | 7 | no | OK-ish |
| `stmnt unless stmnt` | `step:377` | 0 | opt | OK (fuzzer only) |
| `atomic { }` | `Stmnt:715` | 33 | yes | OK |
| `d_step { }` | `Stmnt:723` | 1 | yes | OK |
| bare `{ }` block | `Stmnt:733` | ? | yes | OK |
| `for (v : lo .. hi) { }` | `Special:601` | 1 | yes | OK |
| `for (v in arr) { }` | `Special:604` | 2 | opt | OK |
| `for_post` with leading `;` | `for_post:585` | ? | no | **NONE** |
| `select (v : lo .. hi)` | `Special:607` | 4 | yes | OK |
| inline call `f(args)` | `Stmnt:739` | 5 | no | IF only |
| inline call as rvalue `v = f(args)` | `Stmnt:746` | ? | no | IF only |
| `return e` | `Stmnt:752` | 0 | no | IF (partially) |
| `else` | `Stmnt:713` | 26 | yes | OK |
| `timeout` | `expr:855` | 6 | **no** | THIN |
| bare-expression statement (guard) | `Stmnt:712` | many | yes | OK |
| `;` vs `->` separators (`semi:770`) | | both | `;` only | THIN |

## 3.4 Expressions (`expr`, `Expr`, `Probe`, `const_expr`)

| Construct | `spin.y` | C78 | GF | Verdict |
|---|---|---|---|---|
| `+ - * / %` | `expr:804-814` | many | `+ - *` only | THIN (`/` `%` untested by fuzzers) |
| `& ^ | ~` | `expr:816-820,842` | 34 | `& ^ |`, no `~` | THIN |
| `<< >>` | `expr:840` | 0 | yes | OK (fuzzer only) |
| `> < >= <= == !=` | `expr:822-832` | many | yes | OK |
| `&& || !` | `expr:834-838` | many | `&&`/`||` in LTL only | THIN |
| unary `-` | `expr:844` | 4 | **no** | THIN |
| `! expr` (`SND expr %prec NEG`) | `expr:846` | ? | no | **NONE** |
| ternary `(c -> a : b)` | `expr:848` | 4 | **no** | THIN |
| `run N(args)` as an expression | `expr:850` | 45 | yes (stmt only) | OK |
| `run` with `priority` | `expr:850` `Opt_priority` | ? | opt | THIN |
| `len(ch)` | `expr:852` | 6 | yes | OK |
| `enabled(e)` | `expr:853` | 0 | **no** | **NONE** in models (IF passes `enabled(0)` as an inline actual) |
| `get_priority(e)` | `expr:854` | 1 | no | THIN |
| `pc_value(e)` | `expr:857` | 0 | **no** | **NONE** |
| `timeout` | `expr:855` | 6 | no | THIN |
| `np_` | `expr:856` | 0 | **no** | **NONE** |
| `P[e]@L` | `expr:858` | 6 | yes | OK |
| `P[e]:v` | `expr:860` | 0 | yes | OK (fuzzer only) |
| `P@L` (no index) | `expr:862` | 1 | **no** | THIN |
| `P:v` (no index) | `expr:864` | 0 | **no** | **NONE** |
| `c_expr { }` in an expression | `cexpr:334` | 0 | opt (`{1}`) | THIN |
| `full/nfull/empty/nempty` (`Probe`) | `Probe:908` | 6 | yes | OK |
| `Expr AND/OR expr` mixed-probe forms | `Expr:900-906` | ? | no | **NONE** |
| `CONST`, `true`, `false`, `skip` | lex | many | numeric only | THIN |
| char literal `'A'` | lexer | 3 | **no** | THIN |
| `_pid` | PREDEF | 12 | **no** | THIN |
| `_nr_pr` | PREDEF | 1 | no | THIN |
| `_last` | PREDEF | 0 | no | **NONE** |
| `_priority` | PREDEF | 1 | no | THIN |
| `_` (write-only global) | PREDEF | 1 | yes (rcv arg) | THIN |
| `const_expr` arithmetic in `[…]`/`active[…]` | `const_expr:782` | ? | no | **NONE** |
| `STDIN` receive | lexer/`main.c` | 0 | no | **NONE** |

## 3.5 LTL sub-language (`ltl_expr`, `full_expr`)

| Construct | C78 | LTL fuzz | Verdict |
|---|---|---|---|
| `[] <> X ! U V -> <->` | 16 | yes (2500/commit) | OK — the single best-covered area |
| `W` (weak until, `ltl_expr:887`) | 0 | **no** (`genltl.py` docstring says "no weak-until W") | **NONE** |
| temporal under a Promela operator (`comwork` leak) | – | yes (`genltl_mixed.py`) | OK |
| `ltl` referencing remote refs / chan probes | few | GF only (atoms) | THIN |
| `ltl` body `error` recovery (`ltl_body:209`) | – | invalid lane | **NONE** |
| `never` claim with `accept`/`end` labels | 2 | no | THIN |

## 3.6 Preprocessor and lexical surface

| Construct | C78 | Any fuzzer | Verdict |
|---|---|---|---|
| `#define` object-like | 37 | **no** | THIN (corpus only) |
| `#define` function-like with args | ? | no | **NONE** (unverified) |
| `#include` | 5 | no | THIN |
| `#if` / `#ifdef` / `#ifndef` / `#else` / `#endif` | 10 | no | THIN |
| `#undef` | ? | no | **NONE** |
| `-D` / `-U` on the command line | 0 | no | **NONE** |
| `//` and `/* */` comments | many | no | THIN |
| line continuations / CRLF / tabs / trailing whitespace | ? | no | **NONE** |
| `#line` directives in input | ? | no | **NONE** |
| very long identifiers / deep nesting | – | no | **NONE** |
| non-ASCII bytes in strings | – | no | **NONE** |

## 3.7 The verdict in one paragraph

The corpus is broad but *static* (78 fixed inputs — zero variation, so it can only catch a
regression, never a new interaction). The 2500+2500 LTL cases give genuinely deep coverage of
**one** sub-language. The single lane with model-shaped variation, `gen_fuzz`, runs **45 models
per commit** and never emits `goto`, `inline`, `xr/xs`, `!!`, `?[]`, `timeout`, `_pid`,
`enabled`, `pc_value`, `np_`, `_last`, `D_proctype`, `never`, named `mtype`, any preprocessor
directive, `c_decl/c_state/c_track`, `/`, `%`, `~`, unary `-`, ternary, `++/--`, char literals,
or any `printf` conversion other than `%d`.

Ranked by **(risk × absence)**, the biggest wins are:

1. **`goto` + labels + `unless` + `break` interaction** — 15 corpus models use `goto`, zero
   fuzzers do; this is exactly the `flow.c` area where the port has had the most fixes.
2. **`inline` at scale** — the parse-time re-lex mechanism (W10/W2/M0-M8) is the most
   intricate ported subsystem and its fuzzer is OFF by default.
3. **Preprocessor** — 37 corpus models use `#define`; no fuzzer touches it, and it interacts
   with `#line`/error line numbers, which are in *every* diagnostic.
4. **`printf` conversions + strings** — `putprfx` handling of `%c/%x/%o/%u/%e/%s` and escapes
   only lives in the OFF-by-default sim lane.
5. **Poll forms `?[ ]` / `??[ ]` and sorted send `!!`** — the remaining `Special`/`Stmnt`
   alternatives with no coverage anywhere.
6. **`_pid`/`_last`/`_nr_pr`/`_priority`/`np_`/`timeout`/`enabled`/`pc_value`** — the PREDEF
   and builtin family, each of which sets a global `has_*` flag that changes `pan.*` output.

## 3.8 Validation: 18 hand-written probes over the uncovered constructs

To prove the coverage map is actionable (and that a generator emitting these shapes produces
oracle-accepted Promela), I hand-wrote 18 models covering `NONE`/`THIN` rows and ran the full
differential (6 `pan.*` + stdout + stderr + exit code + **CWD file set**), oracle vs
`target/release/spin`, both from a scratch dir with absolute paths. **13 matched; 6 diverged**,
every one in a construct no current lane generates:

| Probe | Result |
|---|---|
| `p03` `xr`/`xs` + `!!` + `?[ ]`/`??[ ]` | **pan.m differs** — the port omits `uerror("rand receive on xr channel violates po reduction")` inside the `q_claim[now.q]&1` guard |
| `p07` `D_proctype` | **pan.m differs** — the port omits `if (trpt->o_pm&1) uerror("non-determinism in D_proctype");` on every D_proctype transition |
| `p08` named `mtype:Colour` / `mtype:Fruit` | **pan.c differs** — the port omits the `strcmp(s,"_unnamed_")` default arm of `printm()` when only *named* mtype lists exist |
| `p09` `printf("%s", "str")` | **diagnostic differs, and on a different stream** — oracle: 2 lines on **stdout** (`syntax error saw 'a string' near '"str"'` + `aborting (ana_stmnt)`); port: 1 line on **stderr** (`expected an expression, found Str("str")`). Both exit 1. |
| `p17` `STDIN?v` | **the port ACCEPTS invalid input** — oracle exits 1 with `undeclared variable: STDIN` and writes nothing; the port exits 0 and writes all six `pan.*` |
| `p18`/`p19` any `ltl` claim | **CWD file set differs** — the oracle leaves `_spin_nvr.tmp` behind after `spin -a` (`main.c:1205-1215` writes it; `main.c:471`/`1271` only unlink it on the `-run` and `fatal` paths); the port never creates it. 16 of the 78 corpus models have an `ltl` claim and this has never been noticed, because no gate compares the file set. |

I am **not** claiming all six are bugs to fix — some may be deliberate (see §11). I am claiming
that **an afternoon of probes in the uncovered region produced six divergences that ~5000
per-commit "tests" do not see**, which is the strongest possible argument for this plan.

Reproduce: the six divergent probes are reproduced verbatim, with the exact driver script, in
**Appendix A** at the end of this document.

---

# 4. The scale story: 2.5k → useful N

## 4.1 Measured unit costs (this machine: 72 cores, 223 GB RAM, 112 GB `/dev/shm`)

| Operation | Wall time |
|---|---|
| `spin-oracle -a model` (31-line model → 14 164-line pan.c) | 24 ms |
| `target/release/spin -a model` | 22 ms |
| `spin -n1 -u200 model` | 18 ms |
| `cc -O0 -DSAFETY pan.c -o pan` | 360 ms |
| `./pan -m10000` | 110 ms |
| `spin -f '<formula>'` | 6.4 ms |

Derived per-case pair costs (oracle + port + compare):

| Lane | per case | 12-way parallel throughput |
|---|---|---|
| LTL formula (`-f`) | ~14 ms | ~850 / s |
| LTL echo (`-a`, tiny model) | ~50 ms | ~240 / s |
| Model generation (`-a`, 7 artifacts) | ~60 ms | ~200 / s |
| Model + one extra CLI mode (`-p`,`-d`,`-C`,`-I`,`-pp`,`-Z`,`-S1`…) | ~110 ms | ~110 / s |
| Model + simulation × 3 seeds | ~170 ms | ~70 / s |
| Model + Stage-J compile & run both sides | ~1.0 s | ~12 / s |

**These are the numbers the budget must be built from.** They say a per-commit budget of
90 seconds of wall time at 12 jobs buys ~18 000 model-generation cases — a **400× increase**
over today's 45 — and that Stage-J verification is ~80× more expensive per case, so it must be
sampled, never run on every case.

## 4.2 Proposed budgets

| Profile | Trigger | Wall budget | Composition |
|---|---|---|---|
| `smoke` | per-commit, inside `run-tests.sh` | **≤ 90 s** (12 jobs) | 6 000 model `-a` + 1 500 model×extra-mode + 800 sim + 60 Stage-J + 5 000 LTL. Fixed seed set `S0` (regression-stable). |
| `nightly` | cron / manual | **≤ 60 min** (48 jobs) | 400 000 model `-a` + 120 000 model×mode + 60 000 sim×3seeds + 4 000 Stage-J + 300 000 LTL. Rotating seed derived from the date. |
| `soak` | on-demand / release | hours–days | unbounded, resumable, writes a coverage ratchet |
| `focus` | on-demand | minutes | a single feature/lane at 100 % weight, for a developer working on that area |

Everything is one driver with `--profile`; the only differences are counts, seeds and the
Stage-J sampling rate.

`smoke` must be *strictly* a subset of `nightly` in seed space (`nightly` seeds ⊃ `smoke`
seeds) so that "nightly found it, smoke didn't" is always explained by count, never by shape.

## 4.3 How to get volume that isn't 100 000 near-duplicates

Four mechanisms, in order of importance:

**(a) Swarm testing.** For each model, first draw a random *feature subset* (a "swarm config")
from the catalog — typically 30-60 % of features enabled — then generate under that config.
Fixed-distribution random generation converges to "every model contains a bit of everything";
swarm testing produces models that are individually *lopsided* (one is all channels, the next
is all control flow, the next is `goto`-dense) and collectively far more diverse. This is the
single highest-leverage change and it is ~30 lines of code.

**(b) Shape-hash dedup.** Hash the multiset of `(node kind, feature id, depth bucket)` over the
generated AST — not the text. Maintain the set of shape hashes seen this campaign; a repeat is
generated-but-not-counted (and, in `nightly`, re-rolled up to 3 times). Report
`distinct shapes / total models` in the summary: if that ratio drops below ~0.9, the generator
has saturated and the campaign should *stop growing* and instead grow the catalog.

**(c) Coverage-guided weighting.** Persist a `coverage.json` of per-feature and per-feature-pair
counts across campaigns. At the start of each campaign, bias the swarm draw toward the
least-covered pairs (softmax over `1/(1+count)`). This turns "100 000 more models" into
"100 000 models that reach the parts the last 100 000 didn't".

**(d) Size discipline.** Bug density per byte falls fast with model size, and shrinking cost
rises. Draw model size from a distribution weighted toward **small**: 60 % ≤ 20 lines,
30 % ≤ 60 lines, 9 % ≤ 200 lines, 1 % large (the "does anything explode at scale" tail). Small
models also make diffs readable when shrinking fails.

## 4.4 Determinism and reproducibility

- A case is fully determined by `(GENERATOR_VERSION, profile, lane, seed, index)`; the model
  text is a pure function of that tuple. No wall-clock, no PID, no `os.environ` reads inside
  the generator (fuzz_v2 violated this: `_legacy_general` wrote `os.environ["GENFUZZ_*"]`).
- Every failure line prints its exact single-case repro:
  `python3 tools/oracle/fuzzv2/run.py --case general:918273:4471 --keep`.
- `GENERATOR_VERSION` is asserted in every artefact and bundle. Bumping it is a deliberate act
  that invalidates the coverage ratchet — the driver prints a warning when it does.
- The seed for `nightly` is `int(YYYYMMDD)`, printed in the summary. Reruns of a given night
  are exact.

---

# 5. Architecture

```
tools/oracle/fuzzv2/
  __init__.py            GENERATOR_VERSION, ARTIFACTS, paths
  ir.py                  the typed Promela IR (dataclasses) + scope/type environment
  render.py              IR -> text; N renderers (canonical, arrow-separators,
                         whitespace-noise, cpp-obfuscated) for metamorphic pairs
  build.py               the generator: swarm config -> IR, validity by construction
  catalog.py             feature ids, weights, dependencies, incompatibilities
  features.toml          the data (the ONLY file most contributions touch)
  scope.toml             scope-outs + normalizers, with required probe references (§9)
  mutate.py              structural mutators (valid->valid) and fault injectors (valid->invalid)
  shrink.py              delta-debugging over the IR (§7)
  lanes.py               one function per comparison lane (§6)
  runner.py              process execution, artifact capture, comparison primitives
  campaign.py            profiles, scheduling, dedup, coverage, reporting
  run.py                 CLI entry point
tools/oracle/fuzzv2_smoke.sh   thin bash wrapper for run-tests.sh (mirrors gen_fuzz.sh)
```

## 5.1 Typed IR, not string templates — the justification

Four reasons, in decreasing order of force:

1. **Shrinking is impossible without it (§7).** Delta-debugging Promela text does not work:
   deleting a line breaks `;`/`->` separator rules, orphans a `goto` target, or removes a
   declaration a later statement references. Over an IR, "delete statement *i*", "replace
   subtree with `skip`", "drop this declaration and everything referencing it", "inline this
   `for` to its body" are all *validity-preserving by construction*. A mismatch reduces from
   a 300-line model to a 5-line repro automatically. This alone decides the question.
2. **Validity is an invariant, not a hope.** The builder threads a `Scope` (name → type, plus
   `in_dstep`, `in_atomic`, `in_never`, `loop_depth`, `labels_in_scope`, `chan_sigs`) through
   generation. `send(ch, args)` can only be constructed with `args` matching `ch`'s signature;
   `break` can only be constructed when `loop_depth > 0`; a remote ref can only be constructed
   for a proctype that actually has that label. fuzz_v2 tried to bolt validity on afterwards
   with a regex and it silently did nothing (§2 F4).
3. **Exact feature accounting.** Each IR node carries the feature ids it realises. Coverage
   becomes a fold over the tree, not a regex scan of the text (fuzz_v2's regex catalog
   mis-scanned: its "named mtype" pattern also matched plain `mtype = {`).
4. **Free metamorphic pairs.** One IR, several renderers: canonical, `->`-instead-of-`;`,
   whitespace/comment noise, `#define`-wrapped constants, reordered independent declarations.
   The port must produce *identical* `pan.*` for the separator/whitespace/comment renderings
   and *predictably different* output for reorderings. This reuses
   `crates/spin-pangen/tests/metamorphic_oracle.rs`'s idea at fuzz scale and costs nothing
   extra to generate.

**Language: Python 3, zero third-party dependencies.** Rationale: the generator must be
*independent of the implementation under test*, so reusing `spin_ast` is disqualified; the
existing tooling is Python + bash so contributors already read it; and there is no build step
to slow the loop. The cost — Python's ~1 ms/model generation time — is 4 % of the 60 ms case
cost and irrelevant.

## 5.2 The IR (sketch)

```python
@dataclass class Model:   decls: list[Decl]; procs: list[Proc]; claims: list[Claim]
                          cpp: list[CppDirective]; inlines: list[InlineDef]
@dataclass class Proc:    kind: PROCTYPE|D_PROCTYPE|INIT|NEVER|TRACE|NOTRACE
                          name; active: None|int|ConstName; params: list[Param]
                          priority: int|None; provided: Expr|None; body: Seq
@dataclass class Decl:    vis: None|HIDDEN|SHOW|LOCAL; typ: Type; name; nel: int|ConstName|None
                          init: None|Expr|ConstList|ChanInit; bits: int|None
@dataclass class Stmt:    one of Assign, Incr, Decr, Send(kind=NORMAL|SORTED),
                          Recv(kind=NORMAL|RANDOM|POLL|RPOLL|SIDEFREE|RSIDEFREE),
                          Print(fmt, args), Printm, Assert, Expr, Else, Skip, Break,
                          Goto(label), Labelled(label, stmt), If(opts), Do(opts),
                          Atomic(seq), DStep(seq), Block(seq), Unless(normal, escape),
                          ForRange(v, lo, hi, body), ForIn(v, arr, body), Select(v, lo, hi),
                          InlineCall(name, actuals, lhs=None), Return(expr),
                          CCode(text), SetPriority(a, b)
@dataclass class Expr:    Const, CharLit, Var(path), BinOp, UnOp, Ternary, Run(name, args, prio),
                          Len, Full/Empty/NFull/NEmpty, Enabled, PcValue, GetPriority,
                          Timeout, NonProgress, Predef(_pid|_last|_nr_pr|_priority|_),
                          Remote(proc, idx|None, label|field), CExpr(text), RecvExpr
@dataclass class Claim:   Ltl(name|None, formula) | Never(name|None, body) | Trace/Notrace(body)
```

`Type` covers `bit bool byte short int pid unsigned:N mtype mtype:NAME chan UNAME`.
Everything in §3's tables maps to exactly one constructor; the mapping table is the
acceptance criterion for "the IR covers the grammar".

## 5.3 Feature catalog: composition, weights, dependencies

`features.toml` — one entry per §3 row:

```toml
[[feature]]
id       = "stmt.sorted_send"
grammar  = "spin.y:705 Stmnt: varref O_SND margs"
weight   = 3                  # relative draw weight inside its family
requires = ["decl.chan_buffered"]     # hard dependency: must exist in scope
conflicts= ["decl.chan_rendezvous"]   # cannot combine on the same channel
lanes    = ["generation", "simulation"]
since    = "fuzzv2.1"
```

Composition rules:
- `requires` is satisfied *structurally* (the builder guarantees a buffered chan exists before
  it may emit `!!`), never by post-filtering.
- `conflicts` prunes the swarm config up front.
- A feature that is drawn but ends up unrealisable (e.g. `goto` drawn but the body has no
  labels yet) is recorded as `unrealised` and reported, so a permanently-unrealisable feature
  is visible rather than silently absent. **This is the failure mode fuzz_v2's coverage engine
  should have detected and instead turned into a hard gate failure.**

## 5.4 Guaranteeing validity

Three layers, in order:

1. **Construction invariants** (above) — the primary mechanism.
2. **A generator self-test in CI:** generate 2 000 models across all lanes and assert
   `oracle accepts ≥ 99.5 %`. Any model the oracle rejects is written to
   `tools/oracle/fuzzv2/rejects/` with its case id. This is a *test of the generator*, run in
   the nightly, not a gate on the port. fuzz_v2 had no such test and shipped a generator whose
   general lane was structurally doomed.
3. **A per-case classification that never conflates the two:** if the oracle rejects a model
   the generator declared valid, that is a `GENERATOR_BUG`, counted and reported in its own
   bucket, and it does **not** fail the run (the port is not implicated). It fails the run only
   if the rate exceeds a threshold (default 1 %).

## 5.5 Concurrency and isolation

- Multiprocessing (`ProcessPoolExecutor`), one case per task, **no `preexec_fn`** (fuzz_v2 used
  it from threads, which is documented-unsafe).
- Every case gets `$SCRATCH/<case_id>/{oracle,port}/`, with `$SCRATCH` on **`/dev/shm`** by
  default (112 GB available here). Each `pan.*` set is ~500 KB, so 12 concurrent cases is
  ~12 MB live; the directory is removed unless the case failed or `--keep`.
- Both sides are invoked **the same way**: same argv shape, same cwd depth, same stdin
  (`/dev/null`), same env (a scrubbed `PATH`+`HOME`+`TMPDIR` only).
- Limits via `ulimit` in a tiny wrapper (`sh -c 'ulimit -v … -t …; exec "$@"'`), with
  `RLIMIT_FSIZE` left generous (fuzz_v2's 16 MB cap could kill a legitimate large `pan.c` and
  report it as a crash).
- Timeouts are symmetric and *classified*: `both timed out` = inconclusive (counted, not a
  failure); `one timed out` = **failure** (a 100× perf divergence is a real defect).

---

# 6. Comparison lanes — what each one diffs

## 6.0 The universal comparison record (closes all four audit blind spots by construction)

Every invocation, in every lane, on both sides, produces the same record:

```python
@dataclass class Run:
    argv:      tuple[str, ...]      # identical shape on both sides
    cwd_rel:   str                  # scratch dir, same depth on both sides
    exit_code: int                  # COMPARED  (blind spot 3)
    signal:    int | None
    stdout:    bytes                # COMPARED SEPARATELY (blind spot 4)
    stderr:    bytes                # COMPARED SEPARATELY (blind spot 4)
    files:     dict[str, bytes]     # the ENTIRE CWD after the run (blind spot 2)
    duration:  float
```

and the comparison is:

```
compare(o, r) = [ ("exit",  o.exit_code, r.exit_code) if differ ]
              + [ ("signal", …)                        if differ ]
              + [ ("stdout", diff)                      if differ ]
              + [ ("stderr", diff)                      if differ ]
              + [ ("fileset", sorted(o.files) vs sorted(r.files)) if differ ]
              + [ ("file:"+n, diff) for n in o.files & r.files if differ ]
```

Note what this is *not*: it is not a fixed list of seven names. It is the **union of whatever
each side wrote**. That is what surfaced `_spin_nvr.tmp` in §3.8 and it will surface
`pan.pre`, stray `.trail` files, `pan_s.*`/`pan_t.*` naming, and anything else, automatically
and forever.

**Blind spot 1 (relative paths)** is closed by the `path_mode` axis: every case is run with
`path_mode = absolute`, and a sampled 20 % are *additionally* run with `path_mode = relative`
(model copied into the scratch dir, invoked as `spin -a model.pml`) and with
`path_mode = deep_relative` (`spin -a sub/dir/model.pml`). The two sides always use the *same*
`path_mode`. Model paths appear in `#line` directives, `// STATE … file:line` comments and
every diagnostic, so this is a real axis, not a formality.

`stdin` is always `/dev/null` except in the `-pp` lane. The environment is scrubbed to
`PATH`, `HOME`, `TMPDIR`, `LC_ALL=C`, `TZ=UTC` on both sides.

## 6.1 The lanes

| # | Lane | Invocation (both sides) | Extra comparison | Cost | Profile |
|---|---|---|---|---|---|
| L1 | **generation** | `spin -a M` | — | 60 ms | smoke+nightly, every model |
| L2 | **generation options** | `spin -a -oN M` for N∈1..4; `-a -m`; `-a -DK=V`; `-a -UK` | — | 60 ms | 1 sampled option per model |
| L3 | **separate compilation** | `spin -a -S1 M`, `spin -a -S2 M` | artifact names `pan_s.*` / `pan_t.*` come from the file set automatically | 60 ms | 10 % sample |
| L4 | **symbol dump** | `spin -d M` | — | 30 ms | 20 % sample |
| L5 | **channel access** | `spin -C M`, `spin -C -g M` | — | 30 ms | 20 % sample |
| L6 | **inline/preproc repro** | `spin -I M` | — | 30 ms | 20 % sample |
| L7 | **statement print** | `spin -p M`… (non-sim uses) | — | 30 ms | 10 % sample |
| L8 | **preprocess only** | `spin -Z M` | `pan.pre` compared via the file set | 30 ms | 20 % sample |
| L9 | **pretty printer** | `spin -pp < M` (stdin!) | stdout is the artifact | 30 ms | 20 % sample |
| L10 | **simulation** | `spin -n<seed> -u<N> M` for seed ∈ a per-case sample of {1,2,3,17,99}, plus display-flag combos `-p -g -s -r -c -b -B -q1 -j2` | — | 50 ms/seed | 20 % of models × 1-3 seeds |
| L11 | **trail replay** | `spin -a M` → compile+run `pan` → `spin -t [-k f] M` on **the oracle's trail on both sides** | must feed the *same* trail to both, else it isn't a comparison | 1.2 s | 2 % sample, nightly |
| L12 | **standalone LTL** | `spin -f 'F'`, `spin -F file` | — | 14 ms | 300 k nightly / 5 k smoke |
| L13 | **claim from file** | `spin -a -N claim.pml M` | — | 60 ms | 5 % sample |
| L14 | **Stage-J verdict** | `cc pan.c` on both sides then `./pan -mN` | compile stdout/stderr, exit, and the normalised verdict (errors/states/transitions) | 1.0 s | 1 % sample nightly, 60 cases smoke |
| L15 | **metamorphic** | `spin -a M_canonical` vs `spin -a M_rendered'` where `'` ∈ {arrow-separators, whitespace noise, comment noise, `#define`-wrapped constants} — compared **oracle-to-oracle** and **port-to-port**, then cross | catches "the port is self-consistently wrong" | 120 ms | 5 % sample |
| L16 | **invalid input** | §8 | message + stream + exit + file cleanup | 40 ms | own lane, 15 % of the model budget |
| L17 | **`-V`, no-args, missing-file, unreadable-file, empty-file, directory-as-file** | fixed set | the CLI's own error surface | 10 ms | 12 fixed cases every run |

### Notes that matter

- **L11 is the one lane where "run both sides independently" is wrong.** A trail is an input.
  Generate the trail once (from the oracle's `pan`), then replay it on both `spin -t`
  implementations. Comparing *self-generated* trails compares two different inputs. The port's
  documented `-t` scope-outs (never-claim trails `-2`, acceptance cycles `-1`, `-v`) must be
  in `scope.toml` (§9) so those trails are steered away from, counted.
- **L14 must normalise.** `./pan` prints memory usage, elapsed time and hash-table sizes.
  Compare only: `errors: N`, `N states, stored`, `N states, matched`, `N transitions`,
  `N atomic steps`, the presence/absence of each `pan:` error line, and the exit code. Anything
  else is environment noise. (fuzz_v2 had this part right; keep it.)
- **L15 is the only lane that can find a bug without the oracle disagreeing** — it catches the
  case where the port is *consistently* wrong in a way the oracle happens to match on the
  canonical rendering. Cheap, and it reuses the IR renderers for free.
- **L9 (`-pp`) is the only stdin lane**; it must be its own code path or the "stdin is always
  /dev/null" invariant will silently make it a no-op (a real risk — that class of bug is why
  fuzz_v2's LTL echo lane compared blank output).

## 6.2 Which lane finds which class of bug

| Bug class | Lane |
|---|---|
| Codegen byte divergence | L1, L2, L3 |
| Diagnostic text / line number | L1 stdout, L16 |
| Diagnostic on the wrong **stream** | any lane (stdout/stderr compared separately) — found `p09` in §3.8 |
| Wrong **exit code** | any lane — found `p17` in §3.8 |
| Missing/extra **artifact file** | any lane — found `_spin_nvr.tmp` in §3.8 |
| Wrong acceptance (accepts invalid) | L16, and L1's "oracle rejected, port accepted" |
| Wrong rejection (rejects valid) | L1's "oracle accepted, port rejected" |
| Simulator step/format divergence | L10 |
| Semantic divergence not visible in bytes | L14 |
| Self-consistent wrongness | L15 |
| Path-dependence (`#line`, error paths) | the `path_mode` axis on every lane |

---

# 7. Shrinking / minimisation

**Requirement:** a mismatch on a 300-line model must arrive as a ≤10-line repro with the
divergence preserved, automatically, before a bundle is written.

## 7.1 The predicate

```python
def still_diverges(ir) -> bool:
    text = render(ir)
    o, r = run_both(text, lane.argv, path_mode)
    return signature(compare(o, r)) == target_signature
```

`target_signature` is a **coarse** fingerprint of the original divergence, deliberately not the
byte diff: `(lane, sorted(kinds), first_differing_artifact, first_differing_line_kind)` where
`line_kind` is the diff hunk's leading token class (e.g. `uerror`, `case N:`, `Printf`). Using
the exact diff text as the predicate causes the shrinker to stall immediately (every reduction
changes line numbers); using only "some difference exists" causes it to drift to a *different*,
usually already-known, bug. This choice is the single most important detail in the shrinker,
and it is where naive implementations fail.

## 7.2 The reduction passes (over the IR, deterministic, applied to fixpoint)

Ordered cheapest-and-most-productive first; each is a `list[Transform]` and the driver runs
classic ddmin (delete a contiguous chunk of candidates, halve on failure):

1. **Drop claims** — remove `ltl`/`never`/`trace` units one at a time.
2. **Drop proctypes** — remove whole procs; then remove `run` calls that referenced them.
3. **Drop statements** — ddmin over the flattened statement list of each body.
4. **Drop declarations** — remove a decl, and recursively every statement referencing it.
5. **Unwrap** — `atomic{S}`→`S`, `d_step{S}`→`S`, `{S}`→`S`, `X unless Y`→`X`,
   `for(i:a..b){S}`→`S`, `if::g->S::else->T fi`→`S`, `do…od`→ first option.
6. **Simplify expressions** — subtree → `0`, `BinOp(a,b)`→`a`, remove a `printf` arg.
7. **Simplify declarations** — `int`→`byte`, drop array dimensions, drop initialisers,
   drop `hidden`/`show`/`provided`/`priority`.
8. **Rename** — canonicalise every identifier to `a,b,c,…` / `P0,P1,…` (last pass, cosmetic,
   makes duplicate findings collapse to the same text).
9. **De-parameterise** — remove proctype params and their `run` actuals.

## 7.3 Budget and guarantees

- Each shrink attempt costs one lane invocation (~60 ms). Cap at **300 attempts** (~20 s) or
  **8 s wall**, whichever first; the shrinker is *any-time* — it returns the best model found
  so far. Never let shrinking block a campaign.
- Shrinking runs **in the worker**, immediately, before the bundle is written. A campaign with
  200 identical findings therefore spends 200 × 20 s… which is why:
- **Dedup before shrink**: compute the coarse `target_signature` first; if it has already been
  seen this campaign, increment a counter and skip both shrinking and bundling. Report
  `finding X: 200 occurrences, 1 bundle`. This is the difference between a usable nightly and
  an unusable one.
- The shrunk model is re-verified once at the end (`still_diverges(shrunk) == True`) and the
  bundle records both the shrunk model and the original case id.

## 7.4 Bundle contents

```
findings/<signature8>/
  minimal.pml          the shrunk model (target: ≤10 lines)
  original.pml         the full generated model
  repro.sh             exact two commands, absolute paths, no harness dependency
  diff.txt             unified diff of the FIRST differing artifact only, capped at 200 lines
  record.json          argv, path_mode, exit codes, file sets, feature ids, case id,
                       generator version, oracle version, port commit, occurrence count
```

`repro.sh` must run standalone with only the two binaries — a reviewer should never need the
harness to reproduce. (fuzz_v2's `replay.sh` called back into the 1152-line campaign script.)

---

# 8. The invalid-input fuzzer

## 8.1 Why it is a separate, first-class lane

The port must **reject exactly what C rejects, with the same message, on the same stream, with
the same exit code, leaving the same files behind**. §3.8 found two silent-acceptance bugs
(`STDIN`, and earlier `byte x; byte x;` / `missing_name = 1`) in minutes. C has ~200 `fatal()`
call sites and ~150 `non_fatal()` call sites; the port's fidelity to them is barely gated.

Critically, **`non_fatal` is not rejection**: C emits the message, sets exit status 1, and
*still writes a complete `pan.*`*. So "invalid input" splits into three outcomes the harness
must distinguish:

| Outcome | Oracle behaviour | What must match |
|---|---|---|
| `fatal` | message, exit 1, **unlinks** `pan.*`/`pan.pre`/`_spin_nvr.tmp` (`main.c:1262-1275`) | message + stream + exit + *the cleanup* |
| `non_fatal` | message, exit 1, full `pan.*` still written | message + stream + exit + all seven artifacts |
| `warning` (`-v`-gated etc.) | message, exit 0 | message + stream + exit + artifacts |

The `fatal` cleanup path is itself a comparison surface nothing currently checks — the file set
after a fatal must be *empty of artifacts on both sides*, including any `pan.*` written by a
previous run in the same directory. That is a real scenario (SPIN is normally run repeatedly in
one directory) and it deserves a dedicated case shape: **pre-populate the scratch dir with
stale `pan.c`/`pan.pre`/`_spin_nvr.tmp`, then run a fatal model, and compare what survives.**

## 8.2 Generation strategy: mutate valid, don't generate invalid

Generating invalid Promela from scratch produces uninteresting lexical garbage that dies in the
first token. Instead: **take a valid IR from the generator and apply exactly one fault
injector**, so the error is deep in an otherwise-well-formed model and exercises the specific
`fatal()` the injector targets. One fault per model keeps attribution unambiguous.

Fault injector catalogue (each maps to a named C call site; the id is the scope-out/report key):

| Injector | Targets |
|---|---|
| `undeclared.var` / `undeclared.chan` / `undeclared.proc` | `spin.y:561` family, `undeclared variable` |
| `redeclare.global` / `redeclare.local` / `redeclare.param` | `redeclaration of 'x'` |
| `label.duplicate` / `label.undefined_goto` / `label.wrong_proc` | `get_lab` `flow.c:688`, W23 |
| `label.misplaced` (label on a decl, `NAME: XU`) | `nottop` 1-5 |
| `chan.arity_over` / `chan.arity_under` / `chan.type_mismatch` | `spin.y` `margs`/`rargs` checks |
| `chan.arith` (`ch++`) | `arithmetic on chan` |
| `chan.hidden` / `chan.local_hidden` | `dohidden` `pangen1.c:864` |
| `proc.array_param` / `proc.struct_array_param` | `put_pinit` `pangen1.c:1170` |
| `proc.initializer_in_params` | `initializer in parameter list` |
| `active.too_many` (`active[300]`) | `max nr of processes is 255` (non_fatal!) |
| `active.nonconst` | `need constant initializer` |
| `dstep.remote_ref` / `dstep.rendezvous` / `dstep.goto_out` / `dstep.unless` | `filterbad` family |
| `break.outside_loop` | `pushbreak`/`break_dest` |
| `return.outside_inline` | `return_statement` |
| `inline.arity` / `inline.recursion` / `inline.undefined` | `pickup_inline` |
| `inline.empty_body_used` | `spinlex.c:1267` |
| `remote.bad_label` / `remote.wrong_proctype` | `remotelab` `sched.c:1133` |
| `mtype.unknown` / `mtype.too_many` (>255) | mtype table limits |
| `array.list_init_late` | `pangen2.c:3170` non_fatal |
| `block.empty` (`{}`) | `body_end_loc` |
| `cexpr.side_effect` | `spinlex.c:1056` |
| `cstate.array_init` | `spinlex.c:484` |
| `else.with_io` | `flow.c:433` non_fatal |
| `claim.body_syntax` | `ltl_body: error` |
| `preproc.unbalanced_if` / `preproc.missing_include` / `preproc.bad_macro` | cpp error passthrough — **note the message comes from the external `cpp`, so compare it too** |
| `lex.unterminated_string` / `lex.unterminated_comment` / `lex.bad_char` / `lex.nul_byte` | `spinlex.c` |
| `syntax.token_swap` / `syntax.delete_token` / `syntax.duplicate_token` | generic yacc `syntax error … saw …` |
| `depth.deep_nesting` (1 000 nested `{`) | stack/recursion behaviour on both sides |
| `size.huge_array` / `size.huge_const` | overflow paths |

Plus a **generic bit/byte/token mutator** at low weight (delete a random token, duplicate one,
swap two adjacent, replace an identifier with a keyword) to catch what the catalogue misses.

## 8.3 Comparison for invalid inputs — exact bytes, not categories

fuzz_v2 compared invalid-input diagnostics through a lossy `diagnostic_signature()` bucket
(`syntax`, `undeclared`, …). That is the wrong call for a byte-exact port: it would have
passed `p09` in §3.8 (both sides "syntax") while the messages and streams differed completely.

**Compare the exact bytes of stdout and stderr, the exit code, and the file set.** The only
normalisation permitted is the model's own absolute path, and only when `path_mode=absolute`
makes it unavoidable — and even then, normalise it *identically on both sides* by replacing
the known scratch prefix, never by regex-stripping "something that looks like a path".

Rate-limit expectations honestly: the port has documented residuals here (W21 undeclared-var,
Tier-4 W14–W18, the `else`+i/o suffix). Those go in `scope.toml` **as input-keyed entries**
(`injector = "undeclared.var"`), not as output hashes, and the report says
`invalid lane: 4 812 compared, 611 steered (undeclared.var 402, label.misplaced 209)`.

---

# 9. Steering and scope-out accounting

## 9.1 The rule

> Anything the framework declines to compare must be **named, counted, and printed** on every
> run. A silent cap reads as "we covered everything" when we didn't.

## 9.2 `scope.toml` — one schema, three kinds of entry

```toml
[[scope_out]]
id       = "cli.o5"
kind     = "cli"                   # cli | feature | shape | normalizer
match    = { flag = "-o5" }
reason   = "case caching deliberately unimplemented"
evidence = "crates/spin-cli/src/main.rs GenOpts::unsupported; port prints 'unsupported feature: -o5'"
owner    = "T5"
expires  = 2027-01-01              # a review date, not an auto-delete

[[scope_out]]
id       = "shape.dstep_midstream_unless"
kind     = "shape"
match    = { feature_pair = ["control.d_step", "control.unless"], predicate = "unless_inside_dstep_body" }
reason   = "putCode e->sub fan-out, dstep.c:397 — documented deferral"
evidence = "plans/... ; tools/oracle/genmodel_gen.py:455 comment"

[[scope_out]]
id       = "diag.else_io_suffix"
kind     = "normalizer"
match    = { stream = "stdout", regex = "dubious use of 'else' combined with i/o" }
action   = "truncate_after_comma"       # a NAMED, reviewed transform — not a free regex
reason   = "yacc lookahead suffix; port emits a faithful best-effort"
probe    = "crates/spin-pangen/tests/stagek_oracle.rs::missing_diagnostics_match_oracle"
```

Rules enforced by a loader test (`test_scope_toml`):
- `kind = "normalizer"` **requires** a `probe` field naming an existing `#[test]`. A normalizer
  without a probe is a silent cap and the loader rejects it. (This is the mechanism that keeps
  `gen_fuzz.sh`'s two strips honest, generalised.)
- `kind = "cli"` entries are **cross-checked against the port**: a start-up self-test runs
  `spin <flag> tiny.pml` and asserts the port actually says "unsupported feature". If a scope-out
  is stale (the feature has since landed), the loader fails loudly — the opposite of fuzz_v2,
  where a stale entry would have silently hidden a regression.
- `expires` is a review date; past it, the run prints `SCOPE-OUT REVIEW DUE: <id>` (warning,
  not failure — an expiry that fails the build teaches people to bump dates thoughtlessly).

## 9.3 Two suppression *mechanisms*, deliberately distinct

- **Steering (pre-generation).** The swarm config drops features/pairs matching a `feature` or
  `shape` scope-out *before* generating, so no oracle time is wasted. Counted as
  `steered[id] += 1` each time a draw is suppressed.
- **Filtering (post-generation).** For shapes only detectable after building (e.g. an `unless`
  that happened to land inside a `d_step` body), the model is generated, detected, and
  discarded. Counted as `filtered[id] += 1`.

Both are always reported. A third bucket, `absorbed[id]`, counts normalizer hits.

## 9.4 The mandatory report footer

Every run, every profile, prints:

```
FUZZV2 smoke  gen=fuzzv2.3  oracle=6.5.2  port=26a0cbd
  compared      : 8 412 cases / 21 305 invocations
  matched       : 8 412
  MISMATCH      : 0
  steered       : 1 204  (cli.o5 300, cli.o6 300, cli.o7 300, shape.dstep_midstream_unless 190,
                          feature.trail_never_claim 114)
  filtered      :    38  (shape.dstep_midstream_unless 38)
  absorbed      :   271  (diag.else_io_suffix 240, diag.array_list_count 31)
  generator-bug :     3  (0.04 %, threshold 1 %)
  inconclusive  :     6  (both-timeout 6)
  distinct shapes: 7 940 / 8 412 (94.4 %)
  coverage      : 291/312 features ≥ quota, 21 below  (see coverage.json)
  NEW-UNCOVERED : 0 features that were covered last run and are not now
```

`NEW-UNCOVERED` is the coverage **ratchet**: coverage never gates pass/fail (fuzz_v2's F7), but
a feature *losing* coverage relative to the checked-in `coverage.baseline.json` is a warning,
and in `nightly` an explicit line item. That gives the benefit of a coverage gate without the
pathology.

---

# 10. Sequenced implementation plan

Effort is in engineer-days for someone already fluent in this repo. Every phase ends in a
*landable* state: nothing is a big-bang.

## Phase 0 — Static feature-probe corpus (0.5–1 day) — **DO THIS FIRST**

The highest coverage-per-hour action in this document, and the one already validated: 18
hand-written probes found 6 divergences in about half an hour (§3.8).

**Do:** write one minimal model per `NONE`/`THIN` row of §3 (~120 models, 3-12 lines each) into
`tests/feature_probes/models/*.pml` with a `MANIFEST.txt`. Add
`tools/oracle/feature_probe_diff.sh` that, for each model, runs oracle and port under the §6.0
universal comparison (exit + stdout + stderr + **file set** + every file) and prints
`FEATURE PROBES: M/N match`.

**Files:** `tests/feature_probes/` (new), `tools/oracle/feature_probe_diff.sh` (new),
`run-tests.sh` (one new step, ~10 s).

**Verify:** every probe is oracle-accepted (or intentionally rejected and marked so in the
manifest); the script reproduces the six §3.8 findings; total runtime < 15 s.

**Why first:** it is a *permanent grammar-coverage floor* independent of any fuzzer, it doubles
as the acceptance test for the Phase-2 IR ("the IR must be able to express every probe"), and
it converts §3's table from analysis into an executable checklist.

**Expected output:** a triage list of ~6-15 divergences to be classified as bug-to-fix or
scope-out. That classification is the input to `scope.toml`.

## Phase 1 — Universal comparison record, retrofitted (1–2 days)

Close audit blind spots 2/3/4 on the lanes that already exist, before writing a new generator.

**1a. Runner** (`tools/oracle/fuzzv2/runner.py`): `Run`, `run_one()`, `compare()` exactly as
§6.0 — full CWD capture, separate streams, exit code, `path_mode`.

**1b. Retrofit `gen_fuzz.sh`**: add a `--v2-compare` mode that shells to the new comparator
instead of the fixed 7-file diff. Keep the old path until the new one is green.

**1c. Switch the LTL lanes to the shipped CLI.** `ltl_fuzz.sh` currently compares
`spin-oracle -f` against `target/debug/examples/ltl`, a helper that does **not** implement the
oracle's contract — verified: on `a &&& b` the helper prints `ERROR: expected '&'` and exits 0,
while the oracle prints three lines (message + echo + caret) and exits 1; on tab-separated
formulas the helper preserves tabs and the oracle normalises them. The lane passes today only
because `genltl.py` never generates those inputs. Verified that the real CLI is correct:
**299/299 well-formed formulas** and **25/25 hand-written malformed formulas** match the oracle
byte-for-byte on stdout, stderr *and* exit code. So this change is free, and it immediately
enables a malformed-LTL sub-lane.

**Files:** `tools/oracle/fuzzv2/{__init__,runner}.py` (new), `tools/oracle/gen_fuzz.sh`,
`tools/oracle/ltl_fuzz.sh`, `tools/oracle/ltl_echo_fuzz.sh`.

**Verify:** `gen_fuzz.sh` still reports the same match count on the same seeds *plus* any new
findings from the file set / exit code / stream split — each of which must be triaged before
the phase lands. `ltl_fuzz.sh` reports ≥ the previous match count.

## Phase 2 — Typed IR at feature parity (3–4 days)

**Do:** `ir.py`, `render.py`, `build.py`, `catalog.py`, `features.toml` covering exactly the
feature set `genmodel_gen.py` emits today (§1.2 list). Plus the generator self-test.

**Files:** `tools/oracle/fuzzv2/{ir,render,build,catalog}.py`, `features.toml`,
`tools/oracle/fuzzv2/tests/test_generator.py`.

**Verify (three gates, all required):**
1. `--self-test`: 2 000 generated models, oracle acceptance ≥ 99.5 %; rejects are written out.
2. **Parity**: on an equal budget, the IR generator finds the same set of mismatches as
   `genmodel_gen.py` on seeds 1-3 (i.e. zero on the current port).
3. **Expressiveness**: every Phase-0 probe can be constructed as an IR term and re-rendered to
   a model the oracle accepts. (This is what stops the IR from quietly omitting grammar.)

## Phase 3 — Shrinker (2 days)

**Do:** `shrink.py` per §7, with the coarse `target_signature` predicate, ddmin over the nine
pass families, budget caps, and pre-shrink dedup.

**Files:** `tools/oracle/fuzzv2/shrink.py`, `tests/test_shrink.py`.

**Verify:** seed a *synthetic* divergence by comparing the port against a deliberately patched
copy of itself (or simply against `-o1`), and assert that a 300-line model shrinks to ≤10
lines in ≤300 attempts, ≥ 90 % of the time over 50 trials. Also assert idempotence: shrinking
an already-shrunk model changes nothing.

**Why before feature expansion:** Phase 4 will produce findings in volume; without shrinking,
triage cost dominates and the effort stalls (this is what happened to fuzz_v2).

## Phase 4 — Feature expansion + swarm + dedup (4–6 days) — **the coverage payload**

**Do:** extend the IR/builder/catalog to every row in §3, in this order (highest risk × absence
first, matching §3.7):

1. `goto` / labels (`accept_`, `end_`, `progress_`, bare `L:`) / `break` / `unless` interaction
2. `inline` (definitions, nesting, args, rvalue calls, `return`, unused bodies) — fold
   `inline_gen.py`'s shapes into the IR and retire it
3. preprocessor (`#define` object- and function-like, `#include` with generated side files,
   `#if/#ifdef/#else/#endif`, `#undef`, `-D`/`-U` on the command line)
4. `printf` conversions and string escapes (`%c %x %o %u %e %s %%`, `\t \n \" \\`, char
   literals), `printm(CONST)`
5. poll forms `?[ ]` / `??[ ]`, sorted send `!!`, `eval`, `-CONST` receive args, parenthesised
   `rargs`
6. PREDEF and builtins: `_pid _last _nr_pr _priority _`, `timeout`, `np_`, `enabled`,
   `pc_value`, `get_priority`, `set_priority`, `run` as an expression, `run … priority`
7. `D_proctype`, `active[NAME]`, `T n[NAME]`, named/multiple `mtype` lists, `pid` type,
   `local`/`show`, `xr`/`xs` (incl. labelled), chan-of-chan, chan-of-struct
8. `c_code`/`c_expr`/`c_decl`/`c_state`/`c_track` with *generated* (not fixed-string) bodies
9. `never {}` bodies, unnamed `ltl {}`, `trace`/`notrace` with varied bodies, weak-until `W`
10. operator completeness: `/ % ~` unary `-`, ternary, `++/--`, `&&`/`||`/`!` in models,
    `->`-vs-`;` separators, `const_expr` arithmetic in array bounds

Plus swarm configs (§4.3a), shape-hash dedup (§4.3b), coverage-guided weights (§4.3c), and the
size distribution (§4.3d).

**Files:** `features.toml` (grows to ~300 entries), `build.py`, `catalog.py`, `scope.toml`.

**Verify per sub-step:** (i) the generator self-test still ≥ 99.5 % accepted; (ii) the new
feature appears in `coverage.json` at ≥ its quota within a 2 000-model run; (iii) any mismatch
is shrunk and triaged the same day. Land each of the ten sub-steps separately — each is a
day-sized unit and each is independently valuable.

**This phase is where the "much more than 2.5k" happens** — and where the findings are.

## Phase 5 — Invalid-input lane (2–3 days)

**Do:** `mutate.py` fault injectors per §8.2, the three-outcome classification (§8.1), the
stale-artifact-cleanup case shape, exact-byte comparison, and `scope.toml` entries for the
documented residuals.

**Files:** `tools/oracle/fuzzv2/mutate.py`, `scope.toml`, `lanes.py`.

**Verify:** for each injector, at least one generated case must reach the intended C call site
— assert by matching the oracle's message against an expected substring recorded in the
injector's definition. An injector whose oracle message never matches its expectation is
**broken and must be reported**, not silently counted as covered. (This is the check that
would have caught fuzz_v2's F4.)

## Phase 6 — The remaining lanes (3–4 days)

L2–L15 from §6.1, in cost order: options/`-S1`/`-S2` → `-d`/`-C`/`-I`/`-Z`/`-pp` → simulation
with display flags → metamorphic → `-N` → trail replay → Stage-J. Each is ~50 lines given the
Phase-1 runner.

**Verify:** each lane runs green on the 78-model corpus before being pointed at generated
models — the corpus is the known-good input set, so a red lane there is a harness bug.

## Phase 7 — Profiles, coverage ratchet, CI integration (1–2 days)

**Do:** `campaign.py` profiles (§4.2), `coverage.baseline.json` + the `NEW-UNCOVERED` ratchet,
the mandatory report footer (§9.4), and the two entry points.

**`run-tests.sh` integration — the key constraint is "don't slow the per-commit gate":**

- Add the campaign as a **background job started at the very top of `run-tests.sh`** and
  collected as the last step. The suite is ~12 minutes of largely single-threaded `cargo` and
  oracle work on a 72-core box; a 12-way campaign running alongside it costs **~0 additional
  wall time**. This is worth doing regardless of budget size.
- `FUZZV2_BUDGET_S` (default `90`, `0` to skip) bounds the campaign by *wall time*, not by
  count, so it can never make the gate slower than intended. The campaign generates until the
  budget expires and reports how many cases it managed — that number goes in the footer, so a
  slow machine is visible rather than silently under-testing.
- Once Phase 4 reaches parity, **retire `gen_fuzz.sh`, `sim_fuzz.sh` and `inline_fuzz.sh`**
  (their generators become IR feature families), so the net wall-time change is negative.
- Keep the two LTL lanes as-is (they are fast, deep, and now CLI-based) but move their bulk to
  the nightly: `FUZZ_N=200` per-commit (~1 000 formulas), 300 000 nightly.
- Nightly: a cron/CI job running `--profile nightly --seed $(date +%Y%m%d)`, publishing
  `summary.txt`, `coverage.json` and the `findings/` bundles.

**Verify:** `run-tests.sh` wall time does not increase by more than 5 %; the footer appears;
a deliberately injected divergence (e.g. run the campaign with `--port-args -o1`) is caught,
shrunk and reported.

## 10.1 Summary table

| Phase | Days | Lands | Blind spots closed | Expected findings |
|---|---|---|---|---|
| 0 Feature probes | 0.5–1 | grammar-coverage floor | 2,3,4 on 120 shapes | **6+ already demonstrated** |
| 1 Comparison record | 1–2 | correct diffing everywhere | 2,3,4 everywhere; LTL on the real CLI | medium |
| 2 Typed IR | 3–4 | generator at parity | — | low (parity) |
| 3 Shrinker | 2 | usable triage | — | — |
| 4 Feature expansion | 4–6 | **the coverage payload** | 1 (path_mode) | **high** |
| 5 Invalid lane | 2–3 | reject-fidelity | fatal-cleanup surface | **high** |
| 6 Other lanes | 3–4 | full CLI surface | — | medium |
| 7 Profiles + CI | 1–2 | sustainable | — | — |
| **Total** | **17–25** | | | |

## 10.2 If there is only one week

Phase 0 + Phase 1 + Phase 5's injector list applied *textually* to the Phase-0 probes (skip the
IR). That is ~4 days, closes three of four blind spots, gives a permanent grammar floor, and
will surface most of the reject-fidelity gaps. The typed IR and swarm generation are what turn
that into a *scalable* system — but they are not what produces the first 30 findings.

---

# 11. Uncertainties and things I could not verify

Flagged honestly; each needs a decision or an experiment before the relevant phase.

1. **The six §3.8 divergences may not all be bugs.** I verified the byte differences; I did not
   read the port's source to see whether any is a deliberate, documented scope-out. Specifically
   `D_proctype` and `xr`-`??` `uerror` emission, named-`mtype` `printm`, and `_spin_nvr.tmp`
   could each be an intentional deferral I did not find a record of. **Action:** triage each
   against `plans/` and the crate docs before filing.
2. **`_spin_nvr.tmp`**: I confirmed the oracle leaves it after `spin -a` on any `ltl` model and
   the port does not create it. I did *not* determine whether the port deliberately avoids the
   temp file (it clearly models the re-read internally — `spin-pangen/src/claims.rs`). Whether
   "leave an identical temp file behind" is in scope is a **product decision**, not a bug
   report. Either way the framework must see it and `scope.toml` must record the decision.
3. **`STDIN`**: I assumed the oracle's rejection is correct behaviour for 6.5.2 as built here.
   I did not check whether some build flag predefines `STDIN`. The port accepting it is a
   divergence either way.
4. **Corpus feature counts in §3 are regex-derived.** Keyword rows (`goto`, `timeout`, `xr`) are
   reliable; operator rows (`div/mod`, `bitwise`, `ternary`) over-count because comments and
   strings are not masked. Treat operator rows as upper bounds. The Phase-0 probe corpus makes
   this moot.
5. **`mtype` with multiple unnamed lists**, **function-like `#define`**, **chan-of-struct**, and
   **`for_post` with a leading `;`** are marked `NONE` on the basis of grammar reading plus a
   corpus grep; I did not write probes for them. They may already be exercised somewhere I did
   not look.
6. **fuzz_v2's `_targeted_model` families 1-9**: I diagnosed family 1's missing semicolon by
   inspection and did not run each family individually against the oracle. The F8 claim
   ("several were never oracle-validated") rests on family 1 plus the F4 regex evidence; treat
   the specific count as unverified.
7. **Timing numbers** are from one 31-line model on this machine with warm caches. Large models
   (the 1 % tail) will be much slower; the wall-clock budget mechanism (§10 Phase 7) exists
   precisely because per-case cost is not uniform.
8. **The claim that a background campaign costs ~0 wall time** assumes `run-tests.sh` does not
   already saturate the box. I did not run it (instructed not to). If it is already parallel
   across 72 cores, the campaign will contend and the assumption fails — measure before relying
   on it.
9. **Stage-J at scale**: `cc -O0` on a 14 000-line `pan.c` is 360 ms here, but `pan.c` for a
   large generated model can be much bigger, and `./pan` runtime is unbounded in general. The
   1 % sampling rate and a hard `-mN` bound are guesses; tune from the first nightly.
10. **I did not run `run-tests.sh`**, so I cannot confirm the current pass state of any existing
    lane, only that the pieces behave as documented when invoked individually.
11. **Shrinker success-rate targets** (≤10 lines, ≥90 %) are engineering targets, not measured
    results. Delta-debugging on a byte-exact-output predicate can behave unusually; the coarse
    signature design (§7.1) is my mitigation but it is untested here.

---

# 12. NOT COVERED by this plan

- **Coverage measurement of the *port's Rust code*** (e.g. `cargo llvm-cov` over a campaign) as
  a generator-guidance signal. This would be the natural next step after Phase 4 — a
  coverage-guided (AFL-style) feedback loop on the Rust side, using the IR as the mutation
  substrate. I deliberately left it out: it is a large addition and the grammar-guided approach
  has an unexhausted backlog first.
- **Fuzzing `./pan` itself** (the generated verifier's runtime behaviour beyond the Stage-J
  verdict comparison) — e.g. differential trail contents, `-DBITSTATE` hash behaviour,
  multi-core `-DNCORE`.
- **`-run`/`-search`/`-replay`** end-to-end (the port refuses these; they would need the
  compile-and-run driver ported first).
- **Performance/complexity differential** (does the port blow up on inputs the oracle handles).
  The symmetric-timeout classification in §5.5 detects the extreme case only.
- **Concurrency/reentrancy of the port itself** (running two `spin` processes in one directory).
- **A precise mapping from each `fatal()`/`non_fatal()` call site in `Src/*.c` to an injector.**
  §8.2 lists ~35 injectors against a population of ~350 call sites; completing that mapping is a
  worthwhile mechanical task I did not do.
- **Non-Linux platforms**, and locale/encoding variation beyond `LC_ALL=C`.
- **Any modification to existing files** — per the constraints of this task, nothing in the repo
  was changed; every path in §10 is a proposal.

---

# Appendix A — The six divergent probes from §3.8, verbatim

These were written and run in `/tmp` (which will be wiped). Reproduce with:

```bash
mkdir -p /tmp/pr/{models,o,r} && cd /tmp/pr           # write the models below into models/
O=/home/dougct/Spin/tools/oracle/spin-oracle
P=/home/dougct/Spin/target/release/spin
for m in models/*.pml; do
  rm -rf o r; mkdir -p o r
  (cd o && $O -a /tmp/pr/$m >so.txt 2>se.txt; echo $? >rc)
  (cd r && $P -a /tmp/pr/$m >so.txt 2>se.txt; echo $? >rc)
  echo "== $m  exit $(cat o/rc)/$(cat r/rc)  fileset $(ls o|tr '\n' ' ')|$(ls r|tr '\n' ' ')"
  for f in pan.c pan.h pan.t pan.m pan.b pan.p so.txt se.txt; do
    cmp -s o/$f r/$f || { echo "-- $f"; diff o/$f r/$f | head -12; }
  done
done
```

**p03 — `xr`/`xs` + sorted send + poll forms** → port omits a `uerror` in `pan.m`
```promela
chan q = [3] of { byte };
active proctype P() {
  byte v;
  xr q; xs q;
  q!!3; q!!1; q!!2;
  if
  :: q?[v] -> q?v
  :: q??[v] -> q??v
  :: empty(q) -> skip
  fi
}
```
Oracle emits, port does not:
`uerror("rand receive on xr channel violates po reduction");` inside `if (q_claim[now.q]&1)`.

**p07 — `D_proctype`** → port omits a `uerror` on every transition in `pan.m`
```promela
byte g;
D_proctype W() { g = 1; g = g + 1 }
init { run W() }
```
Oracle emits, port does not: `if (trpt->o_pm&1) uerror("non-determinism in D_proctype");`

**p08 — named `mtype` lists only** → `pan.c` `printm()` differs
```promela
mtype:Colour = { red, green, blue };
mtype:Fruit  = { apple, pear };
mtype:Colour c = red;
mtype:Fruit  f = pear;
active proctype P() { c = blue; f = apple; printm(c) }
```
Oracle emits, port does not:
```c
	if (strcmp(s, "_unnamed_") == 0)
	switch (x) {
	default: Printf("%d", x); return;
	}
```

**p09 — `printf` with a string argument** → different message, different **stream**
```promela
active proctype P() {
  byte b = 65;
  printf("%c|%x|%o|%u|%d|%%|%s\n", b, b, b, b, b, "str")
}
```
- oracle → **stdout**, exit 1:
  `spin: …:3, Error: syntax error	saw 'a string' near '"str"'` and
  `spin: …:5, Error: aborting (ana_stmnt)`
- port → **stderr**, exit 1: `spin: expected an expression, found Str("str")`

**p17 — `STDIN`** → port accepts invalid input
```promela
active proctype P() { byte v; STDIN?v; printf("%d\n", v) }
```
- oracle → exit 1, `undeclared variable: STDIN	saw 'operator: ?'`, no files
- port → exit 0, writes all six `pan.*`

**p19 — any `ltl` claim** → CWD file set differs
```promela
byte x;
active proctype P() { x = 1 }
ltl a { [] (x < 2) }
```
- oracle CWD after `spin -a`: `pan.b pan.c pan.h pan.m pan.p pan.t` **`_spin_nvr.tmp`**
- port CWD: `pan.b pan.c pan.h pan.m pan.p pan.t`

(`main.c:1205-1215` opens `_spin_nvr.tmp` whenever `s_trail || analyze || dumptab`;
`main.c:471` unlinks it only on the `-run` path and `main.c:1271` only on `fatal`.)

The twelve probes that **matched** — and which therefore make good Phase-0 regression floors —
covered: `goto`+labels, `accept_`/`end_`/`progress_`+`never`, PREDEF (`_pid _nr_pr _last
_priority`), `timeout`+`np_`, `enabled`+`pc_value`, ternary/`++`/`--`/char-literal/`~`/unary-`-`
//`%`, `#define`+function-like macro+`#ifndef`, `c_decl`/`c_state`/`c_code`/`c_track`/`c_expr`,
chan-of-chan, `local`/`show`/`pid`, `active[NAME]`, bare label + `for`-range + `goto` back-edge.
