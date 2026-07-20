# Plan Review — `spin-rust-migration.md`

Critical review of the migration plan after completing Phases 0–2 (oracle harness,
workspace scaffold, and the LTL→Büchi translator at byte-identical parity). Goal:
are we confident that executing the rest of the plan yields a **correct** port?

**Verdict:** The strategy (oracle-driven differential testing, bottom-up by C
module, frozen oracle as ground truth) is sound and has now been *proven* on the
hardest self-contained subsystem (LTL). Confidence is **high for the approach**,
with **four concrete risks** that must be addressed before/within Phases 3, 7, 8.
Evidence below is from `Src/` (audited) and the frozen oracle (Spin 6.5.2).

---

## What is validated so far

- **Phase 0–1**: oracle frozen (`Spin Version 6.5.2 -- 18 September 2025`),
  differential harness, workspace.
- **Phase 2 (LTL)**: byte-identical to `spin -f` on the 159-formula golden corpus
  and ~4500+ random formulas (`tools/oracle/ltl_fuzz.sh`). The only non-matches
  are formulas where Spin's own GPVW tableau blows up (exponential) — reproduced
  faithfully, excluded by timeout, **not** correctness gaps.
- This de-risks the central bet: a clean Rust reimplementation **can** be made
  byte-identical to Spin, including its quirky normalization.

---

## Risks & gaps (prioritized, evidence-based)

### HIGH 1 — The preprocessor must NOT be reimplemented; the oracle shells out to `gcc -E`

Plan Phase 3 (Steps 3.4–3.5) says to *port* `#define`/`#include`/`#if`. But the
oracle does not preprocess internally — for **both** `spin -a` and simulation it
shells out to an external CPP (default `gcc -std=gnu99 ... -E -x c`, `main.c:106`,
invoked at `main.c:606`). Macro expansion, `# <line> "file"` directives, and
comment stripping therefore come from the host's gcc. Those `#`-directives set
`Fname` (`spinlex.c:1131-1150`), which is embedded into `pan.c` and sim output.

- **Impact:** A hand-written Rust preprocessor will diverge from gcc on macro
  edge cases and line directives → cascading byte diffs in every later phase.
- **Recommendation:** spin-rs should **shell out to the same preprocessor** (and
  honor `-P`), not reimplement CPP. Rewrite Phase 3.4/3.5 accordingly. Pin the
  exact cpp in the harness so oracle and port agree.

### HIGH 2 — Byte-identical `pan.*` (Definition of Done #3) embeds host-specific text

`pan.c` is deterministic across repeated runs (verified), but:
- line 1: version+release-date string — a **compile-time constant**
  (`version.h:9`, emitted at `pangen2.c:461`); safe to hardcode identically.
- line 2: **absolute source path** verbatim (`pangen2.c:462`, `From source: %s`),
  plus `#define PanSource` (`pangen2.c:226`) and many per-state source comments.
  No `realpath`/`getcwd` is applied — it is "the name as passed".

- **Impact:** The committed goldens under `tests/golden/` embed
  `/home/dougct/Spin/...`; they are **not portable** across machines/CWDs. The
  spin-rs-vs-oracle diff still matches *locally* (same path passed to both), but
  CI on another checkout path will mismatch the committed goldens.
- **Recommendation:** Either (a) normalize the source-name lines before diffing
  (strip/replace the path), or (b) treat goldens as *locally regenerated* (run
  `capture_golden.sh` in CI before diffing, never commit path-bearing goldens).
  Keep the byte-identical goal but state the path/version normalization explicitly
  in the Definition of Done.

### MEDIUM 3 — Simulation RNG: de-risked, but pin the exact generator

Good news that resolves the biggest Phase-7 worry: simulation does **not** use
libc `rand()`. It uses a self-contained Park–Miller "minimal standard" PRNG
(`run.c:38-43`: `Seed = 16807*(Seed%127773) - 2836*(Seed/127773); ...`), seeded
by `-n<N>` (`main.c:1152` `Srand(T)`), with choices via `Rand()%k`
(`sched.c:441,461,800`, `run.c:176`). This is fully portable and bit-reproducible.

- **Impact / recommendation:** Phase 7.3 must port **exactly this** generator
  (not `rand()`), and the harness must **always** pass `-n<seed>` — the default
  seed is `time()` (`main.c:888`), i.e. non-reproducible without `-n`. Add a unit
  test asserting the `Rand()` sequence for a known seed before wiring the scheduler.

### MEDIUM 4 — Corpus/coverage and diagnostics

- Construct coverage: the corpus is `find Examples -name '*.pml'` (~78 models).
  It may not exercise every grammar production / statement kind. Fuzzing is only
  scheduled at the very end (Phase 10.3).
  - **Recommendation:** add a per-phase coverage check (Phase 4: every `spin.y`
    production hit by ≥1 corpus/fixture; Phase 8: every emitted-fragment branch).
    Pull the LTL fuzzer's pattern forward into Phases 6/8 (generate random valid
    models, diff pp + `pan.c`).
- Error/diagnostic parity: matching error text (Steps 5.5, 9.x) is asserted but
  there is **no negative corpus**. Spin's errors carry line numbers and exact
  phrasing.
  - **Recommendation:** add `tests/corpus/bad/` with malformed models and capture
    oracle stderr+exit code as goldens.

### LOW — confirmed safe (no action)

From the `Src/` audit: emission order is source-appearance/`Ordered`-list based
(`sym.c:135`), not pointer/hash-iteration order; the `HASH_CONST[]`/hashgen table
is a fixed literal (`pangen2.h:173`), not gen-time computed; no `__DATE__`/`time()`
in generators; no PID/hostname/username; `%p` appears only as escaped `%%p`
template text fired inside *pan* at runtime. None threaten byte-identity.

---

## Plan accuracy fixes (Phase 2 hindsight)

- **Step 2.2 example is inverted.** It claims `p && q U r == (p && q) U r`. In
  `tl_parse.c`, `U`/`V` are the *tighter* precedence level, so `p && q U r`
  parses as `p && (q U r)` (verified against the oracle). The example assertion
  should be `Until(Q,R)` under the `And`.
- **Phase 2 module structure drifted (acceptably).** The plan anticipated
  separate `rewrite.rs`/`trans.rs`/`buchi.rs`/`cache.rs`. The working result is a
  single `tl.rs` built on an **index arena**, because byte-identity requires
  reproducing C's pointer *sharing* (the `tl_cache.c` memoization can freeze a
  non-canonical AND/OR form that a clone-based AST re-canonicalizes differently).
  Lesson for later "self-contained leaf" estimates: faithfulness sometimes
  requires mirroring C's *memory model*, not just its algorithm.
- **API note:** the entry point is `spin_ltl::tl::translate` (re-exported as
  `spin_ltl::translate::translate`), not `spin_ltl::translate`.

---

## Bottom line

Execute the plan with these adjustments: (1) shell out to cpp instead of porting
it, (2) normalize/regenerate path-bearing goldens and state it in the DoD,
(3) port `run.c`'s Park–Miller `Rand()` exactly and always seed with `-n`,
(4) add per-phase coverage + a negative corpus. With those, the differential
approach is very likely to reach a correct, byte-faithful port. The Phase-8
`pan.c` byte-identity remains the single largest effort and the place most likely
to need the "compile-and-compare-verdict" fallback (already in the plan, 8.7/10.2)
as the primary acceptance gate if any residual nondeterminism surfaces.
