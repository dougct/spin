# Plan: Tier 5 — the CLI/flag-gated generation & simulation options

> **Status: PLANNING ONLY (2026-07-22).** This document plans the six Tier-5 items
> that `PENDING-WORK.md` currently lists under *"Tier 5 — OUT OF SCOPE by design
> (needs a CLI/API flag that does not exist)"*. The user has decided to bring them
> IN scope. **Nothing here is implemented yet.** Mirror the milestone style of
> `FINISH-PORT-PLAN.md` (M0–M8): per-item C-mechanism cites, exact Rust edit sites,
> oracle-reference recipe, probe/gate strategy, difficulty, risks, exit criteria.

## 0. Intro — what Tier 5 is, and the one inviolable constraint

The port is byte-/verdict-faithful for the **default** `spin -a` generator and
`spin -n` random simulator on all valid input the harness can generate or find
(green baseline: generator 78/78 × 7 artifacts, sim 78/78 + multi-seed 546/546,
Stage J 78/78, third-party 0 MISMATCH, §6.B fuzzer 0 MISMATCH). Tier 5 is the
set of behaviours that only appear when SPIN is invoked with a **non-default
flag** the port does not currently expose:

| ID | Flag(s) | Effect | Oracle globals |
|----|---------|--------|----------------|
| **D1** | `-S1` / `-S2` | separate compilation → `pan_s.*` / `pan_t.*` | `separate` (`main.c:47`, set `main.c:1001`) |
| **D2** | `-m` | message-loss send codegen (+ sim) | `m_loss` (`main.c:44`, set `main.c:930`) |
| **D3** | `-o4` | rendezvous optimization (`no_recvs`) | `rvopt` (`main.c:45`, toggled `main.c:737`) |
| **D4** | `-o1`/`-o2`/`-o3`/`-o5`/`-o6`/`-o7` | optimizer toggles | `dataflow`,`deadvar`,`merger`,`ccache`,`old_priority_rules`,`implied_semis` (`main.c:55`, `optimizations()` `main.c:711`) |
| **D5** | `-DSAFETY`/`-DBFS`/`-DBITSTATE` | verifier **compile-time** `#ifdef` variants (of the *generated* `pan.c`) | not spin flags — `cc` defines |
| **D6** | `-t` (+ `-k`, `-tN`) | guided-trail replay simulator | `s_trail`/`ntrail`/`trailfilename` (`main.c:45,89`, set `main.c:1013`,`924`), `guided.c` |

### The four pillars still bind (Correctness > Simplicity > Elegance > NO HACKS)

- Port C's **real mechanism**; cite `Src/<file>:<line>` for every behaviour. Never
  corpus-fit, never emit plausible-but-wrong bytes. `Src/` is the frozen 6.5.2
  oracle — **read-only forever**.
- Prove each item with a **synthetic-oracle probe**: run `./Src/spin` *with the
  relevant flag* on a hand-written model and diff the port's output byte-for-byte
  (probe style: `crates/spin-pangen/tests/stagek_oracle.rs`,
  `crates/spin-sim/tests/sim_integration.rs`).
- `./run-tests.sh` green after every item; the full gate is
  `VERIFY_PAN=1 THIRDPARTY_GEN=1 SIM_SEEDS=1,2,3,4,5,17,99 GEN_FUZZ_N=25 ./run-tests.sh`.
- DCO sign-off on every commit; floor/manifest ratchets in a SEPARATE commit.

### THE inviolable constraint

**The default `spin -a` / `spin -n` path must stay byte-exact.** Every Tier-5
flag is *off by default*; the default artifacts (78/78 × 7) and the default sim
(546/546) must be provably untouched — introduced as new code paths reached ONLY
when a flag is set, never by restructuring the default path. The regression gate
for every Tier-5 milestone is: `corpus_gen` 78/78 and `corpus_sim` 78/78 unchanged.

---

## 1. Current option surface in the port (investigated 2026-07-22)

The port has **no flag surface today** — but it already carries the *fields* for
several flags, computed from the model with C's default semantics:

- **Generator entry:** `spin_pangen::generate(program: &Program, model_path: &str)
  -> Result<GeneratedPan, Error>` (`crates/spin-pangen/src/lib.rs:109`). All
  analysis flags are derived *inside* `generate` from the program alone. There is
  no options argument. The seven artifacts are `GeneratedPan { pan_c, pan_h, pan_m,
  pan_t, pan_b, pan_p, gen_txt }`.
- **Simulator entry:** `spin_sim::simulate_bytes(prog, seed, cutoff, fname) ->
  Vec<u8>` (`crates/spin-sim/src/lib.rs:35`) and the lossy `simulate` wrapper.
  Fixed parameters (`-n<seed> -u<cutoff>`); no options struct.
- **CLI:** `crates/spin-cli/src/main.rs` is a **stub** — it prints the version and
  nothing else. All differential probes bypass it and call `generate` / `simulate`
  directly (as `stagek_oracle.rs` and `sim_integration.rs` do). A real CLI is
  optional for D2–D5 (probes call the API); D6 benefits from a small driver.
- **Latent scaffolding already present** (verified in code):
  - `facts::ModelFacts` (`crates/spin-pangen/src/facts.rs:16`) has
    `merger: bool` (`:26`), `dataflow: bool` (`:29`), and `m_loss: bool` (`:61`).
    Defaults are C-faithful: `f.merger = !f.has_provided && !f.has_remvar`,
    `f.dataflow = !f.has_remvar` (`facts.rs:343-344`), mirroring `rem_var`'s
    force-off (`Src/main.c:1449-1450`). `m_loss` is currently never set true.
  - `panh.rs:123-124` already emits `#define M_LOSS` when `f.m_loss` — i.e. the D2
    pan.h half is *wired but dead*.
  - `MergeFacts::analyze(g, syms, meta, merger, dataflow, u_sync, check2)`
    (`fsm.rs:99`) is already parameterized on `merger`/`dataflow`; the production
    caller passes `facts.merger`/`facts.dataflow` (`pant.rs:95-103`). **The
    merger-OFF and dataflow-OFF codegen paths already exist and are exercised by
    `has_remvar`/`has_provided` models.** (Confirm during T5.4 which corpus models
    hit them; if none, the fuzzer/probes must.)
  - `fsm.rs` has `DeadVar`/`dead` (the FSM_ANA dead-variable analysis) and a
    `case_cache` codegen mechanism in `pant.rs` — note the port's `case_cache` is
    C's `case_cache()` *function* (always run), **not** the `-o5` `ccache` flag
    (a different, off-by-default runtime optimization; see T5.4).

**Implication.** D2 and the D4 `-o1/-o2/-o3` toggles are *far* cheaper than the
raw "needs a whole new codegen path" framing suggests — the mechanisms exist; the
work is a faithful **option surface** that sets these fields (plus a handful of new
send-codegen sites for D2, and `no_recvs` for D3). D1 and D6 are the genuinely
large ports.

---

## 2. Option-surface design (T5.0 — the foundation for all six)

> **Do this first.** A single options struct mirroring C's globals, threaded to the
> generator and simulator, with `Default` = today's behaviour so the 78/78 corpus
> path is byte-identical (literally the same computed flags). This is the ONLY
> milestone that touches the default call path, and it must be a pure no-op there.

### 2.1 `GenOpts` (generator) — new `crates/spin-pangen/src/opts.rs`

```rust
/// Command-line generation options, mirroring the C globals SPIN's `main()`
/// parses before `gensrc()`. `Default` reproduces `spin -a` exactly (every field
/// = C's default after option parsing, BEFORE model-driven force-offs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenOpts {
    pub m_loss: bool,        // -m               (main.c:930; default 0)
    pub rvopt: bool,         // -o4              (main.c:737; default 0)
    pub separate: u8,        // -S1=1 / -S2=2    (main.c:1001; default 0)
    pub merger: bool,        // -o3 toggles      (main.c:55 default 1, :729)
    pub dataflow: bool,      // -o1 toggles      (main.c:61 default 1, :715)
    pub deadvar: bool,       // -o2 toggles      (main.c:55 default 1, :722)
    pub ccache: bool,        // -o5 toggles      (main.c:56 default 0, :744) [scoped]
    pub old_priority_rules: bool, // -o6         (main.c:750; default 0)     [scoped]
    pub implied_semis: bool,      // -o7 clears  (main.c:55 default 1, :755) [scoped]
}
impl Default for GenOpts { /* m_loss:false, rvopt:false, separate:0,
    merger:true, dataflow:true, deadvar:true, ccache:false,
    old_priority_rules:false, implied_semis:true */ }
```

- **New API:** `generate_with_opts(program, model_path, &GenOpts) -> Result<...>`.
  Keep `generate(program, model_path)` as a thin wrapper =
  `generate_with_opts(program, model_path, &GenOpts::default())`. The default
  corpus path calls the same code with the same flags → **byte-identical**.
- **Separate compilation changes the artifact set.** `GeneratedPan` today is a
  fixed six `pan_*` + `gen_txt`. For D1, extend the return so the caller can write
  `pan_s.*` / `pan_t.*` filenames (the *contents* differ per `separate`; the field
  names can stay `pan_c…pan_b` and the *dumper* chooses the on-disk name from
  `Cfile[i].nm[separate]`, `Src/pangen2.c:199-204`). Decide the exact shape in T5.1
  (a `separate: u8` echoed back, or a `filenames()` helper). Do NOT bloat the
  default path.

### 2.2 Faithful flag-resolution order (a real subtlety — do NOT get this wrong)

C resolves optimization flags in two phases:
1. **Option parse** (`main.c:900-1047`): `optimizations()` **toggles** the
   model-independent base — `-o1` flips `dataflow`, `-o3` flips `merger`, `-o2`
   flips `deadvar` (all default-1), `-o4` flips `rvopt` (default-0), `-o5` flips
   `ccache` (default-0), `-o6` sets `old_priority_rules`, `-o7` clears
   `implied_semis`.
2. **Parse-time model force-off** (`rem_var`, `Src/main.c:1449-1450`): a
   remote-**var** ref sets `dataflow = 0; merger = 0` unconditionally; a `provided`
   clause forces `merger = 0`. **These override the CLI toggle** (model wins).

The port must mirror the ORDER: the `GenOpts` field carries the *post-CLI* base
(e.g. `-o3` given ⇒ `merger:false`), and `ModelFacts::analyze` then ANDs the
model force-offs, i.e.

```
facts.merger   = opts.merger   && !has_provided && !has_remvar;   // AND, not "="
facts.dataflow = opts.dataflow && !has_remvar;
```

Today `analyze` hardcodes the base as `true` (`facts.rs:343-344`); T5.0 changes it
to take the base from `GenOpts`. **The default (`opts.merger = true`) reproduces
the current expression exactly** ⇒ default corpus unaffected.

### 2.3 `SimOpts` (simulator) — for D2's sim half and D6

Add `SimOpts { m_loss: bool, s_trail: bool, ntrail: i32, trailfile: Option<String> }`
and `simulate_with_opts(prog, seed, cutoff, fname, &SimOpts)`. `Default` = today
(`simulate_bytes` becomes the `Default` wrapper). Only D2 (`m_loss` in `mesg.c:316`
`q_full`) and D6 (`s_trail`) read it; the default sim path is byte-identical.

### 2.4 T5.0 exit criteria

- `GenOpts`/`SimOpts` + `generate_with_opts`/`simulate_with_opts` land; `generate`
  and `simulate_bytes` are `Default`-wrappers. **No behaviour change**: corpus_gen
  78/78, corpus_sim 78/78, Stage J 78/78, multi-seed 546/546 all unchanged (the
  commit is a pure refactor + new dead-until-set fields). fmt+clippy clean. DCO.
- A unit test asserts `GenOpts::default()` yields the same `ModelFacts` the current
  `analyze` produces on a few models (mechanism proof the refactor is a no-op).

---

## 3. Milestones (numbered T5.1…T5.6 = D1…D6; execute in the §4 order)

Each milestone: C mechanism (cited) → exact Rust edits → oracle-reference recipe →
probe/gate → difficulty → risks → exit. All build on **T5.0**.

### T5.1 — D1: separate compilation (`-S1` / `-S2`) — **LARGE / HIGH RISK**

**C mechanism.** `separate = atoi(&argv[1][2])` (`main.c:1001`; `-S1`⇒1, `-S2`⇒2)
selects an output *filename column* and gates ~43 codegen branches:
- Filenames: `Cfile[i].nm[separate]` (`pangen2.c:199-218`) →
  `-S1`: `pan_s.{c,h,t,m,b}` (the **model** side, no claim);
  `-S2`: `pan_t.{c,h,t,m,b}` (the **claim** side only). (Verified live: `-S1` emits
  a 328 KB `pan_s.c`; `-S2` a 3 KB `pan_t.c` for a one-`ltl` model.)
- Header include: `pangen2.c:468-471` (`#include "pan_s.h"` / `pan_t.h"`).
- `FORWARD_MOVES`/`BACKWARD_MOVES`/`TRANSITIONS` string defines point at the
  per-column files: `pangen2.c:659-662` (S1), `:695-697` (S2).
- The bulk of the split lives in `pangen1.c` (15 `separate` branches: `:80,196,248,
  257,303,312,340,372,382,449,1058,1126,1133,…`) and `pangen2.c` (28 branches:
  `:172,214-218,318,325,468,474,498,517,543,582,586,595,606,645,655,658,736,766,
  972,988,2423,2498,3119,…`). `separate==1` emits everything EXCEPT the claim
  proctype; `separate==2` emits ONLY the claim (`pid_is_claim(i)` gating,
  `pangen1.c:449-450`).

**Rust edits.**
- Thread `opts.separate` from `GenOpts` into `panc.rs`, `panh.rs`, `pang.rs`,
  `pant.rs`, `claims.rs` — every current C `separate ==`/`!=` branch becomes an
  `if opts.separate == …` in the corresponding port site. This is a *mechanical but
  wide* port: each of the 43 branches must be found in the port's already-faithful
  default emitter and given its S1/S2 variant.
- Extend the dumper (`examples/dump.rs`) / return type to write the
  `Cfile[i].nm[separate]` names.
- `-S1`/`-S2` imply `analyze = 1` (`main.c:1003`) and require a claim to be
  meaningful; a model with no claim under `-S2` produces a near-empty `pan_t.*`.

**Oracle reference.** `./Src/spin -a -S1 <abs>.pml` → diff `pan_s.{c,h,t,m,b}`;
`./Src/spin -a -S2 <abs>.pml` → diff `pan_t.{c,h,t,m,b}`. (Note: NOT the `pan.*`
names — a `run_both`-style helper must read the `pan_s`/`pan_t` set.)

**Probe/gate.** New `stagek_oracle.rs::separate_compilation_matches_oracle` with a
dedicated `run_both_separate(mode)` helper: models with `ltl{}`, `never{}`,
multi-proctype + channels, `xr`/`xs`, remote refs — each diffed byte-exact for both
S1 and S2. Corpus 78/78 default must hold (separate=0 is untouched).

**Difficulty: HIGH.** Widest blast radius of the six (43 branches across 5 emit
modules). **Risk:** a mis-threaded branch could silently regress the default path —
mitigate by gating every edit behind `opts.separate != 0` and corpus-guarding after
each module. **Scope guard:** if the claim/model split interacts with an unported
corner (e.g. `separate==2` + multi-claim, `pangen2.c:988`), *scope that sub-case*
with the exact oracle behaviour rather than hack it.

**Exit.** S1 + S2 byte-exact on the probe set (all 5 files each); corpus 78/78 +
sim 78/78 + Stage J 78/78 unchanged; adversarial review confirms no default-path
edit; `-S1`+`-S2` outputs additionally **compile together** (`cc pan_s.c pan_t.c`)
as a Stage-J-style smoke.

---

### T5.2 — D2: message-loss generation (`-m`) — **SMALL–MEDIUM / LOW RISK**

**C mechanism.** `m_loss = 1` (`main.c:930`). Codegen sites (all verified):
- **pan.h:** `#define M_LOSS` (`pangen2.c:379`) — **already ported** (`panh.rs:123`,
  dead until `f.m_loss` set).
- **pan.m (forward moves), send `'s'` codegen** (`putstmnt`/send path):
  - `pangen2.c:2590-2594`: full-channel test becomes `"1"` (send never blocks) vs
    `!q_full(...)`.
  - `pangen2.c:2612-2617`: `{ nlost++; delta_m = 1; } else {` in place of the
    `Bailout(fd, ";")` block-guard.
  - `pangen2.c:2666-2668`: closing `;\n\t\t}\n\t\t` for the m_loss `else`.
  - `pangen2.c:1826`: `+delta_m; delta_m = 0` appended when `e->n->ntyp == 's'`.
  - `pangen2.c:1228`: merge-chain guard `m_loss && s->frst->n->ntyp == 's'`.
- **pan.b (backward moves):** `pangen4.c:56` — `if (_m == 2) ` prefix before
  `unsend(...)`.
- **stderr/gen.txt:** `sym.c:354` — `warning, xs tag not compatible with -m` when a
  channel has an `xs` (exclusive-send) tag under `-m`.
- **sim:** `mesg.c:316` — `q_full` returns `m_loss` (a send to a full channel
  *succeeds by dropping* the message). D2 also changes `spin -n -m`.

**Rust edits.**
- `generate_with_opts` sets `facts.m_loss = opts.m_loss` (before `panh::preamble`).
- Send codegen (`putstmnt.rs`/`pant.rs`, the `Stmt::Send` emitter): add the m_loss
  variants at the five pan.m sites and the pan.b `unsend` prefix. These are
  localized to the send statement — find the port's current `q_full`/`Bailout`
  emission and branch on `facts.m_loss`.
- `sym`/gen.txt: emit the `xs`-tag warning (a recoverable diagnostic — reuse the
  M7.5d `Diagnostic` side-table pattern).
- sim: `simulate_with_opts` sets `SimOpts.m_loss`; the `q_full` check in `sim.rs`
  (`build_message`/send path) returns success-with-drop when `m_loss`.

**Oracle reference.** `./Src/spin -a -m <abs>.pml` → diff all 6 pan.* (+ gen.txt
for the xs warning). `./Src/spin -n1 -u200 -m <abs>.pml` → diff sim stdout.

**Probe/gate.** `stagek_oracle.rs::message_loss_matches_oracle` — models with a
buffered send, an async+sync mix, an `xs`-tagged channel (warning), a send inside a
d_step, a send in a merge chain (`pangen2.c:1228`). `sim_integration.rs::
message_loss_drop_in_sim` for the `-n -m` drop semantics. Corpus 78/78 (default
`m_loss=false`) unchanged.

**Difficulty: SMALL–MEDIUM.** pan.h done; five well-localized send sites + one pan.b
site + one warning + one sim site. **Risk: LOW** — all gated on `facts.m_loss`,
which the corpus never sets. **Watch:** the `+delta_m` / `delta_m = 0` interaction
with the merge chain (`:1228`/`:1826`) — trace C on a merge-chain send first.

**Exit.** `-a -m` byte-exact (6 artifacts + gen.txt) on the probe set; `-n -m` sim
byte-exact; corpus 78/78 + sim 78/78 unchanged; review; green.

---

### T5.3 — D3: rendezvous optimization (`-o4` / `rvopt`) — **SMALL / LOW RISK**

> **Correction to the PENDING-WORK label.** `rvopt` is toggled ONLY by `-o4`
> (`optimizations('4')`, `Src/main.c:737`), NOT by `-r` (`-r` alone is
> receives-verbose, `main.c:998` `verbose += 8`). D3 is therefore a member of the
> `-o*` surface (T5.4) but is carved out here because it is the smallest, cleanest,
> and self-contained optimizer toggle — a good first real Tier-5 codegen port.

**C mechanism.** `rvopt` (default 0). Two sites, both verified live:
- `pangen5.c:792-806`: emit the `int no_recvs(int me){…}` function into pan.c
  (walks all other procs; returns 0 if any has an enabled receive). Gated on
  `rvopt`. (The `Is_Recv[]` array it reads is emitted **unconditionally** already —
  confirmed present in the port: `panh.rs`, `pang.rs`.)
- `pangen2.c:2622-2623`: in the send codegen, when `u_sync && !u_async && rvopt`,
  emit `\n\n\t\tif (no_recvs(II)) continue;\n` after the full-channel check.

**Rust edits.**
- `generate_with_opts` carries `opts.rvopt`; thread into `facts` or pass to the
  engine emitter.
- `pang::emit_engine` (`pang.rs`) — add the `no_recvs` function after `Is_Recv[]`
  (the exact C text, `pangen5.c:794-805`) when `rvopt`.
- Send codegen — add the `if (no_recvs(II)) continue;` line when
  `facts.u_sync && !facts.u_async && opts.rvopt`.

**Oracle reference.** `./Src/spin -a -o4 <abs>.pml` on a **rendezvous-only** model
(`chan c = [0] of {…}`) → diff pan.c (no_recvs) + pan.m (the continue line).
Verified live: the diff is exactly those two additions.

**Probe/gate.** `stagek_oracle.rs::rvopt_matches_oracle` — sync-only, sync+async
mix (line must NOT appear), multiple rendezvous channels. Corpus 78/78 unchanged.

**Difficulty: SMALL.** Two additive sites; both gated. **Risk: LOW.** **Watch:**
the `u_sync && !u_async` gate — a model with any async channel must NOT get the
line (probe both directions).

**Exit.** `-a -o4` byte-exact on the probe set; corpus unchanged; review; green.

---

### T5.4 — D4: the remaining `-o*` optimizer toggles — **MIXED (see split)**

D4's `-o4` is T5.3. The rest split by feasibility:

#### T5.4a — `-o1` (dataflow) / `-o3` (merger) — **MEDIUM / MEDIUM RISK** — PORT

**C mechanism.** `-o1` toggles `dataflow` (dead-variable resets; `main.c:715`),
`-o3` toggles `merger` (statement merging; `main.c:729`). Both default 1.
Model-force-off order per §2.2 (`rem_var` / `provided`).

**Rust edits.** The OFF paths already exist (`MergeFacts::analyze` is
parameterized; `has_remvar`/`has_provided` models already run them). T5.4a is the
**flag surface + the force-off AND** (§2.2) — set `facts.merger`/`facts.dataflow`
from `GenOpts` base, ANDed with the model force-offs, in `facts.rs`
(`analyze` signature grows a `&GenOpts` or the two base bools).

**The new risk: combinations the corpus never exercises.** `has_remvar` turns BOTH
off *together*; the CLI can now turn ONE off independently (dataflow-off +
merger-on, or merger-off + dataflow-on). These crossed states are **new** to the
port. Prove them against the oracle.

**Oracle reference.** `./Src/spin -a -o1 <abs>` and `-a -o3 <abs>` (and `-o1 -o3`)
on models with mergeable chains / dead vars / var-ranges → diff all 6 artifacts.

**Probe/gate.** `stagek_oracle.rs::opt_dataflow_toggle_matches_oracle` /
`opt_merger_toggle_matches_oracle` — a d_step/atomic merge model (merger toggle),
a dead-local model (dataflow toggle: the `VAR_RANGES`/oval-backup diff seen live),
and the crossed combination. Extend the §6.B fuzzer with an optional `-o1`/`-o3`
mode. Corpus 78/78 (all defaults) unchanged.

**Difficulty: MEDIUM.** Machinery exists; the work is faithful flag resolution +
covering the crossed states. **Risk:** a crossed state exposes a latent bug in the
existing off-path (until now only reached with BOTH off) — treat any mismatch as a
real finding (systematic-debugging), never a hack.

**Exit.** `-o1`, `-o3`, `-o1 -o3` byte-exact on the probe set; corpus unchanged;
the fuzzer optionally sweeps these modes 0-MISMATCH; review; green.

#### T5.4b — `-o2` (deadvar) — **MEDIUM / MEDIUM RISK** — PORT (assess)

**C mechanism.** `-o2` toggles `deadvar` (`main.c:722`, default 1) — the
`deadvar` auto-hide in `sym.c:678` that decides which globals become `dohidden`.
The port implements deadvar via `globals::hidden_globals` (C's `chanaccess`/
`deadvar`); `has_code` already disables it (`facts.rs:71`). T5.4b threads
`opts.deadvar` into `hidden_globals` so `-o2` keeps otherwise-dead globals in the
`State` vector.

**Oracle reference.** `./Src/spin -a -o2 <abs>` on a model with a write-only /
dead global → diff pan.h (State membership) + pan.c (`now.`-prefix / iniglobals).

**Probe/gate.** `stagek_oracle.rs::opt_deadvar_toggle_matches_oracle`. Corpus
unchanged. **Difficulty: MEDIUM** (hidden-set is threaded through several emitters).
Assess cost first; if the deadvar-off path proves to touch many sites, port it
carefully with corpus guards; the mechanism is well-understood (inverse of the
existing auto-hide).

#### T5.4c — `-o5` (ccache), `-o6` (old_priority_rules), `-o7` (implied_semis) — **SCOPE OUT (documented)**

- **`-o5` ccache** (`main.c:744`, default OFF): case caching, gated at
  `pangen2.c:1712`. The port's default (ccache OFF) already matches the oracle; the
  ccache-ON codegen path is **not implemented** and is a genuinely different
  emitter. **Recommendation: SCOPE OUT** — document as "off-by-default, ON-path
  unported"; low value (a niche perf toggle), real cost. Revisit only on demand.
- **`-o6` old_priority_rules** (`main.c:750`): pre-6.2 priority codegen
  (`pangen3.c:399,406`, GET_P/SET_P). A backward-compat rule. **SCOPE OUT** —
  document; small but pure legacy-compat, no forward value.
- **`-o7` implied_semis** (`main.c:755`, clears the default-1): pre-6.3 semicolon
  rules — a **parser/lexer** behaviour change (implied semicolons off), not
  codegen. **SCOPE OUT** — touches the parse layer for legacy compat only.

Each scoped item gets a one-line PENDING-WORK entry with the exact C ref and the
"off-by-default, legacy/niche, ON-path unported" reason (NO silent skip; the flag,
if ever passed, must return `Error::Unsupported`, never wrong bytes).

---

### T5.5 — D5: verifier compile variants `-DSAFETY` / `-DBFS` / `-DBITSTATE` — **HARNESS DECISION / LOW RISK**

**Not a spin flag.** These are `cc` preprocessor defines when compiling the
*generated* `pan.c`; they select `#ifdef`-guarded regions of `pan.c`. The port's
job is that its byte-exact `pan.c` compiles+runs verdict-equivalently under each.

**Current state.** `crates/spin-pangen/tests/compile_verifier_variants.rs` already
compiles+runs a 6-model SAMPLE under each mode and asserts verdict-equivalence
(`6/6 × 3`). It is `#[ignore]` and in its own file (so `VERIFY_PAN`'s `--test
compile_verifier` never pulls it). **Honest caveat (already documented in the
file):** on a byte-exact corpus the two sides are identical `pan.c`, so it is
*largely tautological* — its value is (1) a compile-mode smoke that the mode-guarded
regions build at all, (2) a regression tripwire, (3) plumbing the differential
fuzzer reuses on novel models.

**Recommendation.** Do **not** make it a hard *equivalence* gate (tautological on
byte-exact `pan.c`). Instead:
- Promote a **compile-only smoke** to `run-tests.sh` behind an opt-in env
  (`VERIFY_PAN_VARIANTS=1`): assert every mode *compiles+runs* on the sample (catch
  a mode-region that fails to build), staying non-gating by default.
- Keep the equivalence assertion where it earns its keep: on **novel fuzzer
  models** (non-byte-exact), where the two sides can genuinely differ — extend the
  §6.B differential harness to compile a sampled novel model under each mode
  (`diff_gen_compile.sh` already scaffolds `safety|bfs|bitstate`).

**Oracle reference.** For a novel model: `./Src/spin -a m.pml` → oracle `pan.c`;
port `pan.c`; compile BOTH with each `-D` mode; diff normalized verdict/counts.

**Difficulty: LOW** (test-infra only; no production code). **Risk: LOW.**
**Exit.** Variant smoke is an opt-in `run-tests.sh` lane; the novel-model
equivalence extension runs in the fuzzer campaign; documented honestly as
non-gating.

---

### T5.6 — D6: guided-trail replay (`-t`) — **LARGE / HIGH RISK**

**C mechanism.** `-t` sets `s_trail = 1` (`main.c:1013`; `-tN` sets `ntrail`,
`-k file` sets `trailfilename`, `main.c:924`). `sched()` then calls
`match_trail()` instead of the random scheduler (`Src/sched.c:658-660`).
`match_trail` (`Src/guided.c:122-430`):
- Locates the `.trail` file (`guided.c:139-183`: `<model>.trail`, `.tra`,
  `<base>.trailN`, …), warns if the model is newer (`:185-188`), sets `Tval = 1`.
- `hookup()` (`:57-67`) pre-scans atomic/d_step starts.
- Reads `depth:prno:nst` triples (`:199`); handles control depths −1 (cycle
  start), −2 (start claim), −4 (statement merging), −5..−8 (permuted → bail with a
  message), and the cutoff (`-u`) limit (`:230-234`).
- For each real step: finds the element with `Seqno == nst` (`:238-241`), maps the
  step to a live process by walking `run_lst` (`:279-282`), validates `nst` is in
  the proc's `[find_min .. find_max]` range (`:301-314`), sets `X_lst->pc`, and
  executes (`eval_sub`/`p_talk`, the same statement machinery the random sim uses).
- **The `512` visited-marker bit:** `find_min` (`guided.c:78-111`) walks a
  sequence memoizing the minimum reachable `Seqno`, marking each visited element
  `e->status |= 512` (`:89`) and skipping already-marked ones (`:86-88`) to avoid
  re-descending shared sub-sequences; `find_max` returns `s->last->Seqno`
  (`:113-120`). This bit is set ONLY on the `-t` path (never `-a`).
- **Embedded-C caveat** (`guided.c:128-137`): a `has_code` model prints a big
  warning that c-code statements are only *printed*, not executed, on replay.

**Rust edits.** A new `crates/spin-sim/src/trail.rs` (the `match_trail` port),
reached via `SimOpts.s_trail`. It reuses the existing `Sim`/`Exec` statement engine
(`sim.rs`) but drives step selection deterministically from the trail file, adds
`find_min`/`find_max` over `spin_flow`'s element graph (with a per-element visited
set = the `512` bit, kept in the sim, not baked into the shared FlowGraph), and
ports the `p_talk`/`whichproc` trace formatting. `simulate_with_opts` dispatches to
`trail::replay` when `s_trail`.

**Oracle reference (needs a real trail).** A `.trail` is produced by the *compiled
verifier*, not by spin. Recipe (reuses Stage-J plumbing):
1. `./Src/spin -a m.pml` → `pan.c`; `cc -DMEMLIM=… -o pan pan.c`; `./pan` → on a
   found error writes `m.pml.trail`.
2. `./Src/spin -t m.pml` (in the model dir) → the oracle's replay stdout.
3. Diff the port's `simulate_with_opts(..., s_trail=true)` against (2), byte-exact.

**Probe/gate.** `crates/spin-sim/tests/trail_replay.rs` (own file, oracle-gated,
likely `#[ignore]` due to the compile+run dependency): a handful of corpus models
that reach an assertion/deadlock (reuse the 29 error-detecting Stage-J models),
each producing a real trail, diffed. Multi-seed random sim (546/546) unchanged
(the trail path is separate). **Watch:** the `.trail` is nondeterministic across
oracle runs only in *which* error it finds, not in replay — pin one trail per
probe model (capture it as a golden alongside the model, like `tests/golden`).

**Difficulty: HIGH.** A whole alternative scheduler (~430 C lines) + the trail-file
format + the `512` bit + the compile-to-get-a-trail harness. **Risk:** the trace
formatting (`p_talk`, `dotag`, `columns`) must match the oracle exactly across
verbose levels — scope to the default `-t` (no `-v`) first, and *document* the
verbose-level and permuted-trail (−5..−8) corners as staged sub-cases rather than
boiling the ocean.

**Exit.** Default `-t` replay byte-exact on the probe models; `find_min`/`find_max`
(+`512` bit) mechanism-proven against instrumented C on a shared-subsequence model;
multi-seed random sim unchanged; embedded-C warning reproduced; permuted/verbose
corners documented as scoped sub-items; review; green.

---

## 4. Recommended execution order (safe → risky)

Rationale: build the foundation, then climb difficulty; land the cheap
high-confidence wins first so the option surface is battle-tested before the two
large ports.

1. **T5.0 — option surface** (foundation; pure no-op on the default path). *Must be
   first — everything depends on it.*
2. **T5.3 — D3 `-o4` rvopt** (smallest real codegen port; two additive sites;
   validates the `GenOpts`→codegen threading end-to-end).
3. **T5.2 — D2 `-m`** (small–medium; pan.h already wired; localized send sites;
   exercises both generator and sim through the new surface).
4. **T5.4a/b — D4 `-o1`/`-o3` (+`-o2`)** (medium; machinery exists; the payoff is
   proving the crossed off-states). **T5.4c (`-o5`/`-o6`/`-o7`) is SCOPED OUT** with
   written reasons — do not implement.
5. **T5.5 — D5 variants** (test-infra only; can slot anywhere, but do it here so
   the novel-model equivalence extension can exercise the new `-o*`/`-m` models
   from steps 2-4).
6. **T5.1 — D1 separate compilation** (large, widest blast radius; do it once the
   option surface is proven and the reviewer/probe cadence is established).
7. **T5.6 — D6 `-t` guided-trail replay** (largest, own subsystem + compile-to-get-
   a-trail harness; last so it can reuse the mature `SimOpts` surface).

---

## 5. Per-item difficulty & scope summary

| Milestone | Item | Difficulty | Risk | Recommendation |
|-----------|------|-----------|------|----------------|
| T5.0 | option surface | Low (refactor) | Low (must be a no-op) | **DO FIRST** |
| T5.3 | D3 `-o4` rvopt | **Small** | Low | Port |
| T5.2 | D2 `-m` | Small–Medium | Low | Port (gen + sim) |
| T5.4a | D4 `-o1`/`-o3` | Medium | Medium (crossed states) | Port |
| T5.4b | D4 `-o2` deadvar | Medium | Medium | Port (assess cost first) |
| T5.4c | D4 `-o5`/`-o6`/`-o7` | High / legacy | — | **SCOPE OUT (documented)** |
| T5.5 | D5 `-D*` variants | Low (infra) | Low | Opt-in smoke; non-gating |
| T5.1 | D1 `-S1`/`-S2` | **High** | High (43 branches) | Port, module-by-module, corpus-guarded |
| T5.6 | D6 `-t` replay | **High** | High (whole subsystem) | Port default `-t`; scope verbose/permuted corners |

**Kept partially scoped (with reason):**
- **T5.4c `-o5`/`-o6`/`-o7`** — off-by-default / legacy-compat toggles whose ON /
  changed paths are unported and low-value; a faithful port is disproportionate.
  If ever passed, return `Error::Unsupported` (never wrong bytes).
- **T5.6 verbose-level & permuted-trail (−5..−8) corners** — staged after the
  default `-t` replay; documented, not silently skipped.
- **T5.1 `separate==2` multi-claim** and any separate sub-case that hits an already-
  unported corner — scope with the exact oracle behaviour if encountered.

---

## 6. Docs to update (in the T5.0 / final-sweep commits)

- **`PENDING-WORK.md`** — move the "Tier 5 — OUT OF SCOPE by design" block into an
  **in-scope worklist** (a new "Tier 5 — CLI/flag-gated options" section) with the
  T5.x milestones, their status (OPEN/CLOSED/SCOPED), and the scoped-item reasons.
  Update the green-baseline note to record the new flag-path gates.
- **`REMAINING-WORK-PLAN.md`** §1 "Out of scope without a new CLI/API flag"
  (lines ~96-108) — replace with a pointer to this plan; the items are now in scope.
- **`FINISH-PORT-PLAN.md`** — its "Out of scope by design" note (lines ~102-107)
  and the M8 tracker get a one-line "superseded by TIER5-PLAN.md" pointer (do NOT
  rewrite the M0–M8 history).
- **`HARNESS-FINDINGS.md`** — as each T5.x closes, record its probe + any findings
  (same cadence as M1–M7.5).
- **Rolling memory** (`.../memory/spin-8e13-remote-refs-design.md` + `MEMORY.md`
  index) — append a Tier-5 status line per milestone.

---

## 7. Risks & mitigations

- **Regressing the default corpus (the cardinal risk).** Every flag is off by
  default; every edit is gated behind `opts.<flag>` / `opts.separate != 0`. T5.0 is
  a proven no-op (unit test: default `GenOpts` reproduces today's `ModelFacts`).
  After *every* milestone: `corpus_gen` 78/78 + `corpus_sim` 78/78 + Stage J 78/78
  + multi-seed 546/546 must be unchanged — run before the probe, so a default-path
  regression is caught immediately.
- **The flag-resolution ORDER (§2.2).** CLI toggle first, model force-off
  (`rem_var`/`provided`) second (model wins). Get the `AND` vs `=` wrong and every
  `has_remvar`/`has_provided` model regresses. Mitigate: the default field values
  reproduce the exact current expression; add a mechanism unit test.
- **Crossed optimizer states (T5.4a).** `-o1`/`-o3` independently create off-states
  the corpus (which only turns both off via `has_remvar`) never saw — may expose a
  latent bug in the existing off-path. Treat any mismatch as a genuine finding
  (root-cause, faithful fix, probe), never a hack.
- **Separate compilation blast radius (T5.1).** 43 branches across 5 emit modules;
  a stray edit could touch the default. Mitigate: port module-by-module, each behind
  `opts.separate`, corpus-guard after each; adversarial review specifically checks
  no `separate==0` path changed.
- **Trail nondeterminism (T5.6).** The oracle's verifier may find a *different*
  error across runs. Mitigate: capture one real trail per probe model as a checked-
  in golden; the replay of a *fixed* trail is deterministic.
- **D5 tautology trap.** Do not present the byte-exact-corpus variant gate as
  meaningful equivalence proof; its honest value is compile-smoke + novel-model
  differential (documented in the harness).
- **Oracle drift.** The §6.F guard already asserts Spin 6.5.2 in `run-tests.sh` —
  keep it; every `-m`/`-S`/`-o*`/`-t` reference assumes the frozen build.

---

## 8. One-line milestone tracker

- [x] **T5.0** option surface (`GenOpts`/`SimOpts` + `*_with_opts`; default no-op) — `e146de5`
- [x] **T5.3** D3 `-o4` rvopt (no_recvs) — `6780aab`
- [x] **T5.2** D2 `-m` message loss (gen + sim) — `91fbead`
- [x] **T5.4a** D4 `-o1`/`-o3` dataflow/merger toggles — `c5d8df2`
- [x] **T5.4b** D4 `-o2` deadvar toggle (assess) — `c5d8df2`/`a6e8e80`
- [x] **T5.4c** D4 `-o5`/`-o6`/`-o7` — SCOPED OUT (documented)
- [x] **T5.5** D5 `-DSAFETY`/`-DBFS`/`-DBITSTATE` variant smoke (opt-in, non-gating) — `81209fb`
- [x] **T5.1** D1 `-S1`/`-S2` separate compilation — **BOTH SIDES DONE** (S1 `c9f30bb`
  + review `793abb9`; S2 core + probe + forbidden-reject, this commit)
  - **S1 (increment 1) DONE:** `-S1` byte-exact across ltl / never / multi-claim / remote /
    xr-xs / user-accept / never-first / trace / provided / claim-only-remote shapes (probe
    `separate_s1_model_side_matches_oracle`, 8 shapes). Walk skips the claim (case-number
    shift), np_ demon omitted, `pan_s.*` move-files + `#define SEPARATE` + `extern
    ini_claim`, `ini_claim`/`step_claim` glue, deadvar auto-hide suppressed (sym.c:676).
    Dual review (opus+codex) found+fixed 2 real S1-only divergences: `provided()` claim
    case (codex) + claim-only `visstate` leak (opus, hit bakery/train/zune/petersonN).
  - **S2 (increment 2) DONE:** `-S2` byte-exact (the claim-only `pan_t.*` emitter). Probe
    `separate_s2_claim_side_matches_oracle` (9 shapes: ltl/never/remote/multi/two-proc/
    user-accept/progress/nested-if+assert/anon-ltl) + corpus differential 18/18 real claim
    models MATCH. Threaded `separate==2` through the shared emitters (preamble `goto doless`,
    states claim-full+nonclaim-extern-stubs, header_defs T_ID/_T5-_T2-only, state_vector
    `extern emalloc`+no-dohidden, tail move-macros+`_start`-claim-only, panc `extern
    verbose/depth`+`c_add_def` early-return, `emit_tables` set_claim prologue/bare
    switch(forw)/claim-only walk/reached2/skip-gencodetable+Tail, putstmnt bare `o_pm`/`tau`
    for else/timeout/np_) + a dedicated `pang::emit_claim_side` (`ini_claim`/`step_claim`/
    `rev_claim` wrapper). Also ported the `incompatible with separate compilation` reject
    (main.c:1371-1408): a claim with i/o / side-effect-assign / `timeout` is rejected
    `Fatal` under `-S1`/`-S2` (probe `separate_forbidden_claim_constructs_are_rejected`).
    **Exit criterion met:** port `pan_s.*`+`pan_t.*` compile+link into a working verifier
    with `cc -fcommon` (the SPIN-6.5.2-era default; the oracle's own output needs the same
    flag — a naive `cc` "multiple definition" is SPIN's design, not a port defect).
  - **No-claim `-S2`:** matches the oracle byte-exact — the np_-demon-only claim side
    (`emit_claim_side` handles `nclaims == 0`); probe shape `s2_noclaim`. NOT rejected.
  - **No-claim `-S1` (A2) DONE 2026-07-29:** the `_:never_template:_` empty-claim injection
    (pangen2.c:318-324). The port appends a synthetic empty-body `Unit::Never` and adjusts
    facts exactly as C's `mk_rdy`+`fproc` (`has_claim`/`claimnr = tn`/`nr_rdy += 1` while
    `nclaims` stays 0 → `NCLAIMS 0`, `VERI` set); `spin_flow` builds a bare empty sequence
    for the empty body (no `Stop`, `_nstates{tn} 0`/`_endstate{tn} 0`). Everything else is
    the shared real-claim `-S1` path (P-struct, procname/Btypes, extern stubs, ini_claim
    glue, walk-skip). Byte-exact per `separate_s1_model_side_matches_oracle` (`s1_noclaim`/
    `s1_noclaim_multi`) + a 23-shape out-of-band sweep. Intended workflow verified: no-claim
    S1 (template reserves the slot) + a real claim's S2 compile+link into a working verifier.
    (A no-claim S1 + no-claim S2 does not link — undefined np_ tables — but the oracle's own
    output fails identically, a faithful SPIN property. See SPIN-RS-REMAINING-GAPS.md A2.)
  - **RESIDUAL:** the `-S2` forbidden-reject uses the core `Fatal` message, omitting the
    exact 2-line stdout + the rare `Ntimeouts && Etimeouts` timeout exception (in code).
- [x] **T5.6** D6 `-t` guided-trail replay — **DEFAULT (non-claim) DONE**, this commit
  - **Mechanism.** New `crates/spin-sim/src/trail.rs` = a port of `guided.c`'s
    `match_trail` (guided.c:122-406), reached via `SimOpts.s_trail` from
    `simulate_with_opts`. It reuses the SAME statement engine as the random simulator
    (`eval_sub`/`exec_leaf`/`dumpglobals`/`wrapup`) — only step SELECTION is
    trail-driven. Each `depth:prno:nst` record resolves `nst` to the element with
    `global == nst` (C's `e->Seqno`), maps `prno` to a live process by walking `run_lst`
    (`i = nproc-nstop`), validates `nst ∈ [find_min .. find_max]`, sets the pc, and
    executes via the `d_step` do-while (guided.c:321) or the `keepgoing` merge loop
    (guided.c:348). Statement merging is honored via `spin_pangen::trail_info` (C's
    `ana_src(0,1)`, reusing the generator's `MergeFacts` — faithful, since in C
    `match_trail` itself calls `ana_src`); the `merge`/`merge_start` linkage + a 3-arg
    `huntele_stopat` drive the chain. `find_min`/`find_max` (+the `512` visited bit +
    `minel` memo) are ported into the sim (not the shared FlowGraph).
  - **Shared-engine fixes (mirror C exactly).** (a) `complete_rendez` returns success
    immediately under `s_trail` (`if (s_trail) return 1`, sched.c:800) — a rendezvous
    send just leaves its message in the 0-slot queue for the matching receive, which the
    trail schedules as a SEPARATE step (fixed p105.1/p117). (b) `enable`'s process cap is
    the LIVE count `nproc-nstop >= 255` (sched.c:240), NOT total `nproc` — a latent bug
    that blocked recursive-`run` models like p108 (736 total / ≤43 live); also emits the
    `too many processes` message. (c) `state_line` prints just `proc N (name:prio) ` with
    NO `file:line` when the pc is null (`p_talk`'s `if (e)`, sched.c:1093), not
    `file:0 (state 0)` (fixed wordcount). (d) `newer` compares whole-SECOND `st_mtime`
    (guided.c:52). All shared-engine changes are guarded/proven no-op on the random path
    (corpus_sim + multi-seed unchanged).
  - **Bonus (M6 embedded-C gap closed for BOTH paths).** `c_code` statements are now
    printed (`<name>:\t{ <body> }`, run.c:450 `plunk_inline`) in `exec_leaf`, and the
    `c_code fragments remain uninterpreted` warning (sched.c:637) is emitted up front —
    so `spin -n` AND `spin -t` are byte-exact on embedded-C models (`model_has_code`).
  - **Gate.** `crates/spin-sim/tests/trail_replay.rs` (`#[ignore]`, opt-in
    `VERIFY_TRAIL=1`): 13 hand-written probes (straight/if/do/atomic/d_step/merge/
    chan/deadlock/timeout/rendezvous/terminate/recursive-run/embedded-C) **13/13** +
    a MANIFEST corpus differential **23/23** (20 claim models skipped). find_min/find_max
    are exercised by the atomic/d_step/branch/recursive corpus models (the range check
    never fires for a valid trail, so byte-exact replay of all 36 = no spurious reject;
    the frozen `Src/` cannot be instrumented, so this differential is the faithful proof).
  - **SCOPED (documented, honest — NOT silently wrong).** (1) Never-claim / `ltl`
    trails: a `-2 start_claim` record → `-t replay of never-claim trails is not yet
    supported` and stop (needs `start_claim` + `Have_claim` pid-shift + the
    `Never claim moves to line N [comment]` output — which needs `comment()`, shared with
    verbose). (2) Acceptance-cycle trails: a `-1` record → analogous note. (3) Verbose
    `-v` per-step trace (`comment()` + `<merge>` annotations). (4) Permuted trails
    (`-5..-8`) → the exact `used search permutation` message + stop (this one IS ported,
    not just scoped). Each is a distinct sub-item; the default `-t` exit criterion is met.
  - **Adversarial review: TWO full dual rounds (opus isolated-worktree + codex/gpt-5.5).**
    Round 1 (`3c7b700`): warning-order (c_code before never/trace, sched.c:637<663 — a real
    random-`-n` divergence), `Tval=1` (guided.c:189), `c_expr` (run.c:456), `-k` fallback,
    `find_min` dropping the `e->esc` walk (C never walks esc). Round 2 (`e84a8de`):
    `enabled()` s_trail short-circuit (run.c:416, was a spurious `enabled(thisproc)` fatal),
    `Tval=1` moved AFTER `startup()` (initializers must read `timeout==0`), `-k` first-dot
    strip, `model_has_code`/`trail_info` de-dup, tightened corpus claim-skip filter. Both
    round-2 reviewers enumerated a large NON-diverging surface. All fixed + probed (16
    probes + 23 corpus).
  - **Full gap audit:** `plans/SPIN-RS-REMAINING-GAPS.md` (independent Opus sweep) — zero
    `todo!()`/wrong-bytes on the default path; 5 genuine valid-input feature gaps remain
    port-wide, top being A5 (nested struct-array-with-chan-field, `pang.rs`, a
    silent-wrong-bytes risk that should be re-bailed).
