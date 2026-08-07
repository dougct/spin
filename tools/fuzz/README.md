# fuzz — differential fuzzing for the SPIN 6.5.2 → Rust port

Implementation of `plans/FUZZ-V2-PLAN.md`.

**This tree owns its own entry point.** Nothing under `tools/fuzz/` depends on
`run-tests.sh`, on anything under `tools/oracle/`, or on any crate — the dependency
runs one way only. `run-tests.sh` step 5d calls five of these lanes; everything else
is run manually via `tools/fuzz/run.sh` (see [Swap-in](#swap-in-into-run-testssh)).

---

## Quick start

```bash
tools/fuzz/run.sh            # tests + selftest + probes + surface + accept + campaign
tools/fuzz/run.sh tests      # 52 harness unit tests; needs NEITHER binary, ~1 s
tools/fuzz/run.sh probes     # Phase 0 only, ~3 s
tools/fuzz/run.sh surface    # the fixed CLI-error and -f cases, <1 s
tools/fuzz/run.sh selftest   # is the harness wired correctly?  ~3 s
tools/fuzz/run.sh accept     # generator self-test (oracle acceptance + determinism)
tools/fuzz/run.sh campaign   # the differential campaign
```

Knobs (all environment variables, all optional):

| Variable | Default | Meaning |
|---|---|---|
| `FUZZ_JOBS` | `8` | parallel jobs. **The box is shared; raising this is a deliberate act.** |
| `FUZZ_PROFILE` | `smoke` | `smoke` \| `nightly` \| `soak` \| `focus` |
| `FUZZ_SEEDS` | `1,2,3` | comma-separated seeds |
| `FUZZ_MODELS` | profile | models per seed |
| `FUZZ_BUDGET_S` | `0` | wall-clock cap for the campaign (0 = none) |
| `FUZZ_ORACLE` / `FUZZ_PORT` | auto | binaries to diff |
| `FUZZ_OUT` | `/dev/shm/fuzz-$UID/findings` | finding bundles |
| `FUZZ_SCRATCH` | `/dev/shm/fuzz-$UID` | scratch root |
| `FUZZ_STRICT` | `0` | `1` ⇒ propagate a stage's non-zero exit |

`run.py` is the real CLI if you want finer control:

```bash
python3 tools/fuzz/run.py probes --lanes gen,inspect,pp,sim --path-modes absolute,relative
python3 tools/fuzz/run.py campaign --profile nightly --budget 300 --jobs 8
python3 tools/fuzz/run.py accept --models 500 --seeds 1,2,3,4
python3 tools/fuzz/run.py surface --only L12          # just the -f formula cases
python3 tools/fuzz/run.py materialize /tmp/probes   # probes as .pml + MANIFEST.txt
python3 tools/fuzz/run.py gen /tmp/models --seed 1 --models 20   # generator only
```

---

## What it is

### The universal comparison record (`fz/runner.py`) — plan §6.0

Every invocation, in every lane, on both sides produces the same record:

```
exit code + signal + stdout + stderr (SEPARATELY)
          + the ENTIRE CWD file tree + the contents of every file in the union
          + duration,   under an explicit `path_mode`
```

This closes all four audit blind spots **by construction**:

| Blind spot | Closed by |
|---|---|
| 1 — relative model paths never compared | the `path_mode` axis (`absolute` / `relative` / `deep_relative`), sampled per case |
| 2 — only 7 fixed filenames diffed | `Run.files` is a walk of the whole CWD; the comparison is over the **union** |
| 3 — exit codes not compared | a compared field, never a validity classifier |
| 4 — stdout+stderr merged | captured and compared separately |

**The single most important correctness property:** the oracle and the port both
write `pan.*` / `pan.pre` / `_spin_nvr.tmp` into their *current working directory*.
Every invocation therefore gets its own freshly-created scratch dir. There is no
code path that runs a subject in a caller-supplied CWD.

Path handling: in `absolute` mode both sides are handed **the same** absolute path
to **one** shared copy of the model, so no normalisation is needed at all. In the
relative modes each side gets its own copy at the same relative path, and each
side's own scratch prefix is rewritten to `<CWD>` — symmetrically, and **counted**
(`normalised: N` in the footer), never as a regex over "something that looks like a
path".

### Phase 0 — the static feature-probe corpus (`fz/probe_corpus.py`)

**166 probes**, one per `NONE`/`THIN` row of the plan's §3 coverage map, plus the
plan's Appendix-A divergences and a reject-fidelity set. Each declares
`expect ∈ {accept, nonfatal, reject}`, which is **checked against the oracle on
every run**:

```
accept    oracle exit 0 and a non-empty pan.c
nonfatal  oracle exit ≠ 0 but a non-empty pan.c   (SPIN's non_fatal())
reject    no pan.c                                (fatal() / syntax error)
```

A probe whose oracle behaviour drifts is reported `PROBE-STALE` and **fails the
run**. That is the check that would have caught fuzz_v2's F4: a probe that has
quietly become a no-op must not read as coverage.

They live in one module rather than 166 `.pml` files because the driver feeds model
*text* to the runner and never a path — and `run.py materialize DIR` writes them out
as `.pml` + `MANIFEST.txt` whenever you want files.

### The typed IR + generator (`fz/ir.py`, `fz/build.py`, `fz/render.py`)

Validity is an invariant, not a hope. A `Scope` is threaded through generation:
`Send` can only be built with args matching the channel signature; `Break` only
inside a loop; a `Goto` only to a label the body *will* emit; a `Remote` only to a
proctype that has that label; no `goto`/remote-ref/rendezvous-i/o/`do` inside a
`d_step`; side-effect-free guards only inside a `never`.

Measured: **2 000 models, 100.00 % oracle-accepted**, and determinism verified
across three `PYTHONHASHSEED`s (`run.sh accept`).

*Accepted* means the oracle wrote a complete artifact set, **not** that it exited 0
— SPIN emits a full `pan.*` and exits 1 on any `non_fatal`, so the exit code is a
compared field, never a validity classifier. Both numbers are now reported. At
4 000 models the artifact rate is 100 % and the **clean** rate — accepted *and*
exit 0 — is **99.45 %**: 22 models draw a diagnostic, about 6 of them hard
`Error:`s. The threshold is on the artifact rate, at 99.5 %.

Diversity, per plan §4.3: swarm configs (each model draws a lopsided 25–65 % feature
subset), shape-hash dedup over the multiset of `(node kind, feature id, depth
bucket)` — *not* the text, coverage-guided weighting, and a size distribution
weighted hard toward small.

Four renderers over one IR (`canonical` / `arrow` / `noise` / `cpp`) give the
metamorphic lane for free.

### Shrinking (`fz/shrink.py`) — plan §7

ddmin over the IR with a **coarse** target signature
`(lane, sorted diff kinds, first differing artifact, first-hunk line kind)`.
Using the exact byte diff stalls the shrinker (every reduction moves line numbers);
using "some difference exists" lets it drift onto a different, usually already-known
bug.

Dedup happens **before** shrinking, so 200 identical findings cost one shrink.
Measured on a live campaign: 40-line originals reduce to **4–9 line** repros.

### The invalid-input lane (`fz/mutate.py`) — plan §8

**39 fault injectors** (26 IR-level, 13 text-level). Strategy: mutate valid, don't
generate invalid — one fault per model, deep inside an otherwise well-formed model.
Comparison is **exact bytes**, never a lossy `syntax`/`undeclared` bucket (that is
what let fuzz_v2 pass the plan's `p09` probe, where both sides say "syntax" but the
message *and the stream* differ).

**Every** injector declares what the oracle must do, on **two** axes, and both are
checked against a campaign:

* `expect_substr` — the message it must provoke. Never provoked ⇒ **BROKEN**.
  38 declare a message; the 39th declares `expect_signal = 11` instead, because its
  target is an oracle **segfault** with no diagnostic at all. Declaring neither is
  refused at import: 25 of the original 40 declared nothing and therefore
  *auto-passed* the BROKEN check.
* `outcome` — `fatal` (no artifacts) / `non_fatal` (artifacts, exit ≠ 0) /
  `warning` (artifacts, exit 0). Never produced ⇒ **MISDECLARED**. The field had
  been declared on every injector since the beginning and read by **nothing**;
  wiring it immediately found three injectors claiming `fatal` while the oracle
  wrote a full artifact set.

Both ask "did it *ever*", not "does it always", and each declared value is the
majority measured over the real generated corpus — where a text-level fault lands
decides whether `pan.*` was already on disk when SPIN gave up, so the same injector
is honestly `fatal` on a three-line model and `non_fatal` on a forty-line one.

The outcome is decided from **artifacts + exit status only**, never from "something
was printed": `cpp` writes notes to stderr on perfectly clean models.

`chan.arity_under` was **deleted** rather than declared. It truncated a send's
argument list, and C accepts that at generation time — too *few* parameters is a
runtime `uerror` compiled into the verifier (`pangen1.c:1531`), only too *many* is a
generation-time `fatal` (`pangen2.c:2649`). Measured: 6/6 exit 0 with a complete
`pan.*`. It injected no fault, so every draw of it reported invalid-lane coverage
for a run over a valid model.

### Scope-out accounting (`data/scope.toml`, `fz/scope.py`) — plan §9

> Anything the framework declines to compare is **named, counted and printed**.

There is no code path that suppresses a comparison without incrementing a counter
that appears in the footer (`steered` / `absorbed`). Entries are keyed on **inputs**
(a flag, a feature id) — never on output hashes. Loader rules:

* Kinds are `cli`, `feature` and `known`. The plan also describes `shape`
  (build-then-discard filtering) and `normalizer`; **nothing implements either**, so
  the loader now **rejects** them rather than accepting an entry that would suppress
  nothing and count nothing. A `shape` matching every model once loaded clean and
  filtered zero of 684 comparisons. Wire the mechanism first, then re-admit the kind.
* `kind = "known"` **requires** a `probe` reference **that resolves** to a probe in
  `fz/probe_corpus.py`. The name-resolution half was missing, so the citation
  requirement enforced a string rather than a reproduction.
* `kind = "known"` entries are **cross-checked in both directions** by
  `run.py probes`, the lane that owns the probes they are required to cite.
  *Forward:* the divergence is absorbed and counted by id — previously only the
  campaign called `match_known`, so an entry left the probe matrix's `DIVERGENT`
  count exactly where it was. *Reverse:* the cited probe must **still** produce the
  divergence, on the lane its signature names, or the run reports `KNOWN-STALE` and
  **fails** — including under `--report-only`, because a registry hole is a harness
  defect rather than a port finding. "The entry absorbed something" is deliberately
  not enough: an entry keeps absorbing whatever else lands in its signature long
  after its own repro was fixed, so the check asks whether *this* entry absorbed
  *that* probe's cell. An entry the current `--only`/`--lanes` selection excludes is
  printed as `not cross-checked`, never counted as checked.
* `kind = "cli"` entries are **cross-checked against the port at startup**: the port
  must actually print "unsupported feature". If the feature has since landed, the
  self-test **fails loudly** — the opposite of fuzz_v2, where a stale entry would
  have hidden a regression. The **reverse** check is there too: a lane flag the port
  refuses but nobody registered also fails the self-test.
* `expires` is a review date: past it the run warns, it does not fail.

Shipped scope-outs: **five** — `cli.o5`, `cli.o6`, `cli.o7`, and (since F3
`d3fc4e9`) `cli.msc` (`-c`) and `cli.verbose_lvw` (`-l`). **No divergence found so
far has been absorbed** — every one is reported as a finding with a minimal repro.
Triaging them into `known` entries is a port-owner decision, not the harness's.

The self-test carries a second, separate registry: `TOLERATED_SELFTEST_DIVERGENCE`
in `fz/selftest.py`, the eleven `(lane, model)` pairs allowed to differ on its
three-line tuple. Same both-directions rule — an unlisted divergence fails, and so
does a listed one that stopped diverging. Before it existed, *any* file-level
difference in the self-test was downgraded to a `[note]`, so a "port" that ran the
real binary and then deleted every `pan.*` it produced passed.

### Lanes (`fz/lanes.py`) — plan §6.1

**Scheduled by the campaign:** L1 generation · L2 options (`-o1..-o7`, `-m`, `-D`,
`-U`) · L3 `-S1`/`-S2` · L4 `-d` · L5 `-C`, `-C -g` · L6 `-I` · L8 `-Z` · L9 `-pp`
(the only stdin lane) · L10 simulation with display-flag combos.

**Scheduled by the `surface` lane** (`fz/surface.py`): L17 `CLI_SURFACE` — 12 fixed
CLI-error cases (missing file, a directory where a model should be, two models,
unknown flag, `--`, empty stdin, …) — and L12 `ltl_lane`, 8 fixed `-f` formulas.
Both were defined and called by nothing until F11e.

Step 4's LTL fuzzer is far broader on `-f` (2 498 random formulas); this lane is
narrow on purpose and earns its place on **shape**, because it runs the universal
comparison record — stdout and stderr **separately**, plus the whole CWD file set —
where step 4 compares `2>&1` merged and never looks at the directory.

**Reachable but never scheduled:** L13 `CLAIM_LANE` (`-N`). `_lane_by_id` resolves
it when reproducing a finding, so it is not dead code, but no campaign run will
produce an L13 finding.

**Deleted (F11e):** L14 `stage_j`, which compiled each side's `pan.c` and compared
the verifier verdict. In *this* harness it cannot reach a verdict the existing
comparison has not: every lane compares the whole CWD byte for byte, so identical
`pan.c` ⇒ same compiler, same flags, same verdict, and differing `pan.c` is already
a MISMATCH. The question it *was* for — does the port's `pan.c` compile and behave,
judged on its own — belongs to `run-tests.sh` step 5 (`VERIFY_PAN=1`) and ROADMAP
0f, which extends exactly that lane beyond the corpus.

### Report footer

```
FUZZ smoke  gen=fuzz.1  48.8s  jobs=8
  models        :    180 | compared: 349 cases / 698 invocations | matched: 186
  MISMATCH      :    163 in 82 distinct signatures / 46 families
  errored       :      0  (comparisons the harness could not perform)
  shrunk        :     22 of 82  (60 skipped: --max-shrink=24, or no IR)
  steered       :     11  (cli.o6 5, cli.o7 4, cli.o5 2)
  absorbed      :      0
  oracle outcome: accept=159 non_fatal=4 reject=17  (accept-rate 90.6%)
  generator-bug :      0  (0.00%, threshold 1%)
  distinct shapes: 180/180 (100.0%)
  coverage      : 148/160 features seen, 12 unrealised
  injectors     : 18/39 exercised; expectations declared: 38 message, 1 signal
  invalid lane  :     47 applied of 56 drawn  (9 declined: no site for the chosen injector)
  NEW-UNCOVERED : 3
```

`generator-bug` is its own bucket: a model the oracle rejects that the generator
declared valid does **not** implicate the port and does not fail the run unless the
*rate* exceeds 1 %. Coverage is a report + ratchet and **never** the pass condition
— fuzz_v2 failed clean runs on coverage quotas no generator could satisfy (F7).

`errored` counts comparisons the **harness** could not perform — a failed
`run_pair`, not a port verdict. It is neither a match nor a mismatch but an
*unknown*, so it is counted apart from both and printed even when it is 0.

### `--gate` vs hunting

Coverage-biased generation (§4.3c) steers the feature draw toward the
least-covered features by reading the campaign's coverage counter — which the
result loop mutates as futures land, so the draw depends on thread scheduling.
Two identical invocations produced 39 and 40 signatures with findings unique to
each. **Without `--gate`, a green re-run does not prove a fix.**

`--gate` turns the bias off. Generation becomes a pure function of
(`GENERATOR_VERSION`, seed, index), which is the same property `run.py gen`
relies on, so a `case_id` from a gate run replays exactly:

```bash
python3 tools/fuzz/run.py gen /tmp/repro --seed 1 --models 2   # case general:1:1
diff /tmp/repro/m00001.pml <findings>/<sig8>/original.pml       # identical
```

Measured: `--gate` twice → identical 14-signature sets; the same command without
it → 3 signatures differed. Nightly hunting keeps the live bias, where the
non-determinism is the point — it is what makes run N+1 explore what run N did
not. The footer always says which mode ran.

**Campaign exit codes.** `3` outranks the others: if any comparison went missing we
cannot claim the run found everything there was to find, so a clean-looking `0` is
not a result the harness is entitled to report.

| code | meaning |
|---|---|
| `0` | every comparison was performed and every one matched |
| `1` | mismatches were found (the normal "there is a bug" exit) |
| `2` | the generator-bug rate exceeded `--genbug-threshold` — a *generator* defect |
| `3` | `errored > 0`: the run is not trustworthy and proves nothing about the port |

### Finding bundles

```
findings/<sig8>/
  minimal.pml    the shrunk model
  original.pml   the full generated model
  repro.sh       standalone: needs only the two binaries, not this harness
  diff.txt       every Diff, capped -- OF minimal.pml when it was shrunk, and
                 its first line says which model it describes
  record.json    argv, path_mode, exit codes, diff kinds, case id, injector,
                 occurrence count, generator + oracle + port identity
```

The findings directory is cleared of previous runs' bundles at the start of each
campaign (only directories named as an 8-hex signature; anything else you keep
there is left alone), and the count is reported. It used to accumulate — 240
bundles across two port builds — which is how a stale bundle once got mistaken for
a fresh one during triage.

---

## Swap-in into `run-tests.sh`

### What has landed (step 5d, ~10 s)

| lane | verdict | why |
|---|---|---|
| `tests` | **HARD** | pure Python; compares nothing, so it needs neither binary and never skips |
| `selftest` | **HARD** | the two binaries agree on a trivial tuple; the scope registry is cross-checked in *both* directions |
| `accept` (250 models × 2 seeds) | **HARD** | a *generator* test — it runs the oracle only, so it is independent of the port and could be hard from day one |
| `probes --lanes gen` | **HARD** (since F11c) | all 35 divergences / 14 signatures are triaged into `data/scope.toml` `known` entries — 13 naming the Stage P step that closes them, the 14th (`r11_typedef_in_proctype`) the oracle SIGABRT under "Explicitly DO NOT DO" #7. A divergence reaching the gate is one nobody has looked at |
| `surface` | **report-only findings, hard everything else** | 20 fixed CLI-error and `-f` cases; 3 divergences today — two are ROADMAP 6.7 (PD-S, the cpp failure surface) and one is 1.3 (N1/PD-Q). All 8 `-f` cases match |

`probes` fails the gate on **any** of: no footer (it did not run), 0 comparisons
(the selection matched nothing), a **PROBE-STALE** probe whose declared `expect` no
longer matches the oracle, a **KNOWN-STALE** scope-out whose cited probe stopped
diverging, or an **untriaged divergence**.

Absorbing is bounded by named probes, not by the signature alone — a signature is a
coarse class (`L1.generation|stdout|stdout|spin:` covers four unrelated probes), so
signature-only absorbing would have swallowed the next regression that landed in the
same class. That narrowing is what made the flip to hard safe, and it is why these
entries do **not** absorb in the campaign, whose generated models carry no probe
name.

**When a Stage P step lands, this gate fails.** Its entry stops absorbing, the
KNOWN-STALE line names the probe, and the fix is to drop that probe from
`match.probes` (and the entry, when its last probe goes). That is the intended
lifecycle: an entry outliving its bug is precisely the hole the registry must not
have.

The nightly 4-lane matrix stays **report-only**: the inspect/pp/sim lanes have never
been triaged, and every `known` entry pins `signature = "L1.generation|…"`.

The gate reads each verdict out of the lane's log rather than out of an exit code,
because which findings are *fatal* is `run-tests.sh`'s policy decision, not this
harness's. Every one of those greps fails **closed**: change a footer's shape and
the lane reports `[FAIL]`, never a silent pass.

### And under `FUZZ_NIGHTLY=1` (~52 s, ROADMAP F9)

The wider probe matrix, `accept` at 1 000 × 4 seeds, and a 30 s campaign — same
rule as above, port findings are reports and harness defects are hard. The campaign
deliberately runs **without** `--gate`: coverage-biased generation does not replay,
which is a defect in a gate and the entire point in a hunt.

The probe matrix runs `--path-modes absolute` only. Measured 2026-08-06 over all
four lanes, 166 probes, by three independent runs:

| path modes | comparisons | signatures | wall (3 runs) |
|---|---|---|---|
| `absolute` | 1 326 | 39 | 7–11 s |
| `absolute,relative,deep_relative` | 3 978 | **39** | 21–31 s |

The two relative modes cost ~3× and find **zero** additional signatures. The counts
are exact and reproduced in every run; the seconds are load-dependent on a shared
box and are an order of magnitude, not a benchmark. "Zero additional signatures" is
a statement about today's port, not a property of the harness — re-measure before
relying on it.

### Still available, not wired

1. **Background the campaign at the very top of `run-tests.sh`**, collect it last.
   The suite is ~12 min of largely single-threaded cargo/oracle work on a 72-core
   box, so a bounded 8-way campaign alongside it costs ≈ 0 additional wall time:

   ```bash
   # near the top, before step 1
   FUZZ_BUDGET_S="${FUZZ_BUDGET_S:-90}"
   if [ "$FUZZ_BUDGET_S" != "0" ]; then
     ( FUZZ_JOBS=8 FUZZ_BUDGET_S="$FUZZ_BUDGET_S" \
       bash tools/fuzz/run.sh campaign > /tmp/fuzz-gate.txt 2>&1 ) &
     FUZZ_PID=$!
   fi
   ```

   ```bash
   # as the last step
   if [ -n "${FUZZ_PID:-}" ]; then
     wait "$FUZZ_PID"; FUZZ_RC=$?
     cat /tmp/fuzz-gate.txt
     [ "$FUZZ_RC" -ne 0 ] && bad "fuzz campaign reported mismatches"
   fi
   ```

   `FUZZ_BUDGET_S` bounds the campaign by **wall time**, not by count, so it can
   never make the gate slower than intended; the footer reports how many cases it
   managed, so a slow machine is visible rather than silently under-testing.

   The deadline covers **both** phases — comparison and shrinking. Shrinking is
   any-time, so a finding that runs out of budget is simply reported unshrunk, and
   the footer says how many (`N skipped: out of budget`). Measured: `--budget 3`
   → 3.7 s, `--budget 5` → 5.8 s. The residual overshoot is bounded by whatever
   was already in flight when the deadline passed — an in-progress case owns two
   live subprocesses and cannot be cancelled — plus bundle writing, so the worst
   case is one case's lanes × `--timeout`.

   A budget-truncated run says `BUDGET CUT: N of M models never attempted`. Treat
   such a run as a **sample**: it is evidence of the bugs it found, never evidence
   of their absence.

2. **Retiring the old fuzz lanes** — `gen_fuzz.sh`, `sim_fuzz.sh` and
   `inline_fuzz.sh` stay until parity is **measured**, not assumed. fuzz's
   generator is stronger on grammar breadth, but it is the old lanes that are
   seed-deterministic, and breadth does not replace reproducibility. See
   `plans/ROADMAP.md` F10.

3. **The LTL lanes**: the plan's Phase 1c recommendation — point `ltl_fuzz.sh` at
   the shipped CLI instead of `target/debug/examples/ltl` — landed separately in
   `e0668b0`. fuzz's L12 lane already used the shipped CLI on both sides.

---

## Layout

```
tools/fuzz/
  run.sh              standalone entry point (jobs/profile/seeds/budget flags)
  run.py              the CLI: probes | selftest | accept | campaign | gen | materialize
  data/features.toml  the feature catalog — the one file most contributions touch
  data/scope.toml     the scope-out registry
  fz/runner.py        the universal comparison record (§6.0)
  fz/lanes.py         lane definitions + Stage-J verdict normalisation
  fz/probe_corpus.py  166 Phase-0 feature probes
  fz/probes.py        the Phase-0 driver
  fz/ir.py            the typed Promela IR (§5.2) + features() + shape_hash()
  fz/render.py        4 renderers (canonical/arrow/noise/cpp)
  fz/catalog.py       catalog loader + swarm draw
  fz/build.py         the generator — validity by construction
  fz/mutate.py        39 fault injectors (invalid-input lane)
  fz/shrink.py        ddmin over the IR
  fz/scope.py         scope-out registry + counters
  fz/selftest.py      harness wiring check
  fz/accept.py        generator self-test (oracle acceptance + determinism)
  fz/campaign.py      profiles, dedup, coverage ratchet, reporting
```

Python 3.11+ stdlib only (`tomllib`); no third-party dependencies, no build step.
The generator must be independent of the implementation under test, so reusing
`spin_ast` is disqualified.
