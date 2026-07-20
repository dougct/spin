# Phase-8 Deep Review (`spin-pangen` through Step 8.I0)

Deep, maximum-rigor review of the `spin-pangen` crate as of commit `00e1560`
(`git log --oneline a959d08..HEAD` = Steps 8.0, 8.1/a/b/c, 8.2, 8.3, 8.3b, R1-R7,
8.6, 8.I0). Reviewers: **codex / gpt-5.5** (read-only sandbox) + **Opus**
(independent). Every codex finding below was re-verified by me against the actual
Rust code **and** `Src/`, and — where the answer was non-obvious — by *running the
generator* in a throwaway harness against the real corpus models (not "the tests
pass"). False positives are rejected explicitly.

The user's priority order is honored: **(1) correctness/bugs, (2) simplicity &
elegance / hack elimination (paramount), (3) test coverage / idiom / clarity.** The
simplification items are grouped prominently in §4.A.

---

## 1. State of `spin-pangen` reviewed

Crate layout (8 source modules + 4 test files + the transcription tool):

- `lib.rs` — `generate(program, model_path) -> Result<GeneratedPan, Error>`; runs
  `facts` → `panh::preamble` → `panc::head` → `ntimes(pan_par)` → `gentxt`. The five
  other `pan_*` buffers are still empty.
- `emit.rs` — `Buffers{tc,th,tt,tm,tb,tp: Vec<u8>}` + `ntimes`/`fmt_line` (port of
  `Src/pangen1.c:486-493`).
- `facts.rs` — `ModelFacts::analyze`: per-model flags/counts driving the pan.h
  `#define`s (nr_rdy, merger, has_ltl, claimnr/NCLAIMS, e_timeouts, has_enabled,
  has_remote, …).
- `panh.rs` — pan.h **H1-H4** (gensrc prologue `Src/pangen2.c:223-459`) as large
  inline `b"…"` blocks + conditional `#define`s.
- `panc.rs` — pan.c **C1-C6** (`Src/pangen2.c:461-510`) — banner, `Pre0`, decls,
  `plunk_c_fcts` boilerplate, `Preamble`/`Separate`, `Index`.
- `comment.rs` — `comwork` (port of `Src/pangen3.c:286-545`, terse mode): the
  ProMeLa-expression renderer used by gen.txt now and pan.t/pan.m later.
- `gentxt.rs` — `build_gen_txt` + `render_ltl` (port of `recursive()` `spin.y:1030`
  and the `multi_claims` block `sched.c:602-619`).
- `walk.rs` — a pre-order expression visitor over statement bodies (feeds facts).
- `templates.rs` — GENERATED (`PAN_PAR`, `PRE0`, `PREAMBLE`, `SEPARATE`).
- `tools/transcribe_templates.py` — extracts `static const char *X[]` arrays from
  `Src/pangen*.h`, comment/`#if 0`-aware, with `--check`/`--selftest`.

**Verified status (by running it):** `cargo test -p spin-pangen` → all tests pass
(9+1+1+1+2+0). `pan.p` 78/78. `gen.txt` 77/78 (`FLOOR_GEN_TXT=77`; patterns.pml is
an oracle quirk — see below). `pan.h` H1-H4 prefix 68/78 (misses: ex_3a, bakery,
mobile1/2, petersonN, train, zune [REM_REFS]; priorities, rtos1 [HAS_PRIORITY];
leader_trace [EVENT_TRACE]). `pan.c` C1-C6 prefix 78/78. `transcribe --selftest`
extracts all **44** pangen arrays cleanly; `--check` exit 0.

**Independently confirmed correctness anchors** (all by reading `Src/` + running):

- The patterns.pml gen.txt quirk is **genuinely an oracle bug**, correctly not
  reproduced. Golden line 35 (`pc10`) is `…(!(R)&337)…`; `337` is the literal value
  of `#define NEXT 337` (`Src/y.tab.h:81`). The malformed `!R& X(...)` makes C's
  `comwork` hit its `default:` arm and print `now->ntyp` as a decimal token id.
  `FLOOR_GEN_TXT=77` is exact. **AGREE.**
- `claimnr`/`VERI`/`NCLAIMS` for leader.pml: ran the generator → emits `VERI 6`,
  `NCLAIMS 4`, `VERI 5` — byte-matches the golden. The non-obvious reason this is
  right is the lexer's **DEFER_LTL** mechanism (below).
- `comwork` operator/paren rules vs `Src/pangen3.c`: `Cat1("(", …, ")")` →
  `(l op r)` with **no spaces** around the op (`pangen3.c:261`); unary `!(X)`/`-(X)`/
  `~(X)` (`pangen3.c:300-302`); cond `( (c) -> (t) : (f) )` (`pangen3.c:432-438`).
  The Rust `comwork` matches each. The binop table matches `pangen3.c:304-322,337`.
- The pan.c `do_locinits` reverse loop: C iterates `ready` (reverse definition order
  via `mk_rdy`'s prepend) emitting `locinit{p->tn}` (`pangen1.c:331-332`,
  `spinlex.c:537`); the Rust `for tn in (0..nr_rdy).rev()` is exactly equivalent.
  **Correct.**
- `transcribe_templates.py` preprocessor: the only directives inside the template
  arrays are `#if 0` (12×), `#if 1` (2×), `#ifndef PRINTF` (1×), `#ifdef SOLARIS`
  (1×), `#else`/`#endif`. The empty `DEFINED` set is correct for the Linux build;
  `eval_cond` fail-louds on any other bare `#if EXPR`. **No current bug** (agrees
  with codex).

---

## 2. Codex findings — independently verified

Codex returned 3 Major, 2 Minor, 1 Nit, 1 coverage-gap, plus a clean bill on the
transcription tool. I verified each against `Src/` and by running the generator.

### Codex Major-1 — facts.rs assigns `tn` to ltl claims at source position
*codex: `facts.rs:85`; cites the deferred ltl reparse `main.c:1161-1224`,
`ltl_list` writing claims to a temp file.*

**Verdict: DISAGREE (false positive for the actual pipeline) — but document the
hidden invariant it depends on.**

Codex's C reading is correct: C's first `yyparse()` reads the model; `ltl` blocks
write `!(…)` never-claim text to `_spin_nvr.tmp` (`main.c` `ltl_list`) without
calling `mk_rdy`; after the first parse C **reopens and reparses that temp file**
(`main.c:1164-1173`), and only *then* do the generated claims get `mk_rdy` →
`tn = nrRdy++` (`sched.c:91`). So every non-ltl process gets a `tn` before any ltl
claim, regardless of source position.

**But the Rust pipeline already reproduces this** — in the *lexer*, not in facts.rs.
`spin_lexer` implements **DEFER_LTL** (`crates/spin-lexer/src/lib.rs:82-85,191-193,
245-290`): `capture_ltl_block` pulls each `ltl {…}` block out at its source position
into a `deferred` buffer and **replays it at EOF**. I confirmed by dumping the
parsed unit order for `Examples/LTL/leader.pml` (whose `ltl p0..p3` are at source
lines 28-31, *before* `proctype nnode`@40 and `init`@95): the AST `Program.0` order
is `Decl, Decl, Mtype, Decl, Proc(nnode), Init, Ltl(p0), Ltl(p1), …` — i.e. **ltl is
already last**. So facts.rs's source-order `tn` assignment is *correct*, and the
emitted `VERI`/`NCLAIMS`/`claimnr` byte-match the golden.

Codex's two concrete failure scenarios ("`ltl` before later units", "explicit
`never` after an `ltl`") do **not** break, because DEFER_LTL moves the ltl past them.

**Residual valid concern (downgraded to Minor):** facts.rs's correctness is
*load-bearing* on the DEFER_LTL invariant, and nothing in `spin-pangen` documents or
tests that coupling. If DEFER_LTL ever regressed, facts.rs would silently emit wrong
`tn`s and the only safety net is the corpus floor. Worth a one-line comment in
facts.rs (`analyze` relies on the lexer having deferred ltl units to the tail) and
an explicit unit test (`ltl-before-proctype model → ltl gets the higher tn`).

### Codex Major-2 — remote-label index rendered via `comwork`, not `putstmnt`
*codex: `comment.rs:42`; cites `comwork` using `putstmnt(fd, p->lft, 0)` for the
pid at `Src/pangen3.c:324,328`, and `putstmnt`'s leading-space unary at
`Src/pangen2.c:2399`.*

**Verdict: PARTIALLY AGREE — valid *latent* finding, no corpus impact today;
severity Minor (not Major).**

Confirmed: in the `comwork` remote-ref EQ branch (`pangen3.c:318-335`) the pid index
`p->lft` is rendered via **`putstmnt(fd, p->lft, 0)`**, not `comwork`. And
`putstmnt`'s unary cases emit a **leading space** — `" !("`, `" -("`, `" ~("`
(`pangen2.c:2399-2401`) — whereas `comwork`'s unary emits `"!("`. The Rust
`comment.rs:40-43` renders the `RemoteLabel.index` with `comwork`, so a unary pid
index would diverge by one space.

**However**, for the *corpus* indices it is correct: terse mode is on during
`comment()` (`pangen3.c:543`, sets `terse=nocast=1`, which persists into the nested
`putstmnt`→`putname`), so for a plain NAME index `putname`'s `now.`/`((P*)_this)->`
prefix is suppressed (`pangen2.c` `putname`: prefix only when `!terse`) and a NAME
renders **plainly** — exactly like `comwork`. I verified every corpus remote-label
pid index is a CONST (`p[0]`, `p[1]`, `user[1]`, `train[0]`) or a plain NAME
(`BS[a_id]`); **none is a unary expression**, and I confirmed by running the
generator that mobile1's gen.txt (`BS[a_id]@progress`) byte-matches the golden.

So the divergence is purely the leading-space unary case, which **no corpus model
exercises**. The fix codex proposes (route the index through a terse `putstmnt`-style
expr renderer that emits the leading-space unary forms) is correct and should land
**together with the Stage-E `putstmnt` port**, since that renderer is needed anyway.

### Codex Major-3 — mtype receive-poll arg renders as `eval(red)` not `red`
*codex: `comment.rs:132`; cites `symbolic()` `pangen3.c:387,390` and the `rarg :
CONST` grammar with `ismtyp` at `spin.y:982,986`.*

**Verdict: PARTIALLY AGREE — false positive for current gen.txt; valid *latent*
finding for the upcoming Stage-E `comment()` uses. Severity Minor.**

Confirmed C: `comwork`'s `'R'` poll case (`pangen3.c:387-394`) calls
`symbolic(fd, v->lft)` per arg; for an mtype CONST (`now->ismtyp`) `symbolic`
(`pangen3.c:265-283`) prints the mtype name directly and returns 1, suppressing the
`comwork` call — so `inp?[red]` echoes as `inp?[red]`. The grammar `rarg : CONST`
(`spin.y:982-989`) produces a `CONST` with `ismtyp`, **not** an `EVAL` node.

Codex correctly notes that the Rust parser maps an mtype recv arg to
**`RecvArg::Eval(Expr::Mtype(...))`** (`crates/spin-parser/src/expr.rs:356-358`) and
`comment.rs` `rarg` renders `Eval` as `eval(…)` — which *would* produce `eval(red)`.

**But I ran the generator on mobile1: its gen.txt byte-matches the golden
(`inp?[red]`).** The reason: in the ltl-formula parse the name `red` is *not*
classified as `NameKind::Mtype` (the formula is parsed without that model's mtype in
scope), so it falls through to `Tok::Name(_) => RecvArg::Var`, and `rarg`'s
`RecvArg::Var` path prints it plainly (`red`). It works **by accident** — a Var and
the correct mtype-CONST happen to render identically.

The latent bug is real for **pan.t/pan.m** (`comment()` over an actual `ch?[red]`
*statement* where `red` *is* classified as mtype): the Rust would then emit
`eval(red)` while C emits `red`. Codex's fix (add a `RecvArg::ConstMtype{value,name}`
variant — or, less invasively, a `RecvArg::Const`-with-mtype-name — parse mtype
rargs into it, and render via `symbolic`) is sound and should land with the
Stage-E send/recv `comment()` work (8.E10/8.E11/8.E15). **Note:** this touches the
parser/AST, which is outside `spin-pangen` and may be owned by the parallel agent —
coordinate.

### Codex Minor-1 (simplification) — large hand-transcribed `b"…"` blocks in panh/panc
*codex: `panh.rs:34`, `panc.rs:27`. Proposes a second `transcribe_templates.py`
extractor for consecutive `fprintf(fd_th/fd_tc,"…")` literal blocks.*

**Verdict: AGREE in spirit; the *exact* mechanism needs adjustment. See §4.A-S1.**

The panh.rs/panc.rs blocks faithfully reproduce C — but the C they reproduce is
**inline `fprintf` runs** (`pangen2.c:249-510`), *not* `ntimes` template arrays, so
they cannot be pulled by the current array extractor (which keys on
`static const char *X[]`). Codex's proposal (a *second* extractor that lifts
consecutive `fprintf(fd_*, "literal\n")` runs out of `pangen2.c` into named
`&[&str]` slices) is the right idea and would (a) make these blocks auditable by the
same source-drift guard that protects `templates.rs`, and (b) shrink panh.rs/panc.rs
to just the conditional logic. This is the single biggest hack-elimination win — see
the concrete design in §4.A-S1. **This is the highest-value simplification.**

### Codex Minor-2 (simplification) — facts.rs `countable` boolean + tuple state
*codex: `facts.rs:114`. Proposes a `BodyFacts{run,timeouts,enabled,remote,…}` value
returned from `seq_visit`, merged with a `BodyKind::{Normal,Claim}`.*

**Verdict: AGREE — clean, and it removes a real latent gap (claim-body timeouts).**
See §4.A-S2. The `countable` flag is C-global-accounting leakage; worse, it silently
**drops claim-body timeouts entirely** (they should go to `Ntimeouts`/NTIM, not be
discarded). A `BodyFacts` + explicit `BodyKind` makes the Ntimeouts-vs-Etimeouts
split explicit and gives one home for the future priority/pcvalue/remote counts.

### Codex Nit-1 (simplification) — repeated `format!(…).as_bytes()`
*codex: `panh.rs:25,30`, `panc.rs:17`. Proposes `use std::io::Write; writeln!(b,…)`.*

**Verdict: AGREE — pure idiom cleanup.** `Vec<u8>: Write`, so
`writeln!(b, "#define {name}\t{n}")` removes every intermediate `String`
allocation and reads closer to C's `fprintf`. The `def` helper becomes
`fn define(b, name, n: impl Display)`. See §4.A-S3.

### Codex coverage gap — no focused `comwork` tests for the tricky shapes
*codex: add render tests for `ltl x { P[!i]@L }`, `ltl x { c?[red] }`,
`ltl x { c??[red,eval(x)] }`.*

**Verdict: AGREE.** The corpus floors mask Major-2/Major-3 precisely because no
corpus model has a unary pid index or an mtype poll arg in a statement context. Add
unit tests in `comment.rs` (or a new `comwork_render.rs`) covering: unary pid index
(leading-space), mtype poll arg (`symbolic`), `eval(...)` poll arg, `??[` random
poll, and the cond/`run` shapes already coded. See §4.C.

### Codex closing — transcription tool is clean
**AGREE.** Independently reproduced: `--selftest` extracts all 44 arrays without a
raise; the `#if` evaluator covers exactly the directives present. No current bug.

---

## 3. Opus additional findings (bugs + simplifications)

### OPUS-1 (Minor, latent correctness) — `merger` is forced off by `rem_var`, not only `has_provided`
`facts.rs:99` computes `merger = !has_provided`. But C turns merging **off** in two
places: `main.c:1188-1190` (`has_provided && merger → merger=0`, the D7b path) **and**
`main.c:1447` inside `rem_var` (a `proc:var` remote-variable ref sets `merger = 0`,
`dataflow = 0`, `has_remvar++`). The facts.rs doc only mentions `has_provided`. The
`proc:var` form is genuinely **out of corpus** (I confirmed no golden pan.h carries
`#define REM_VARS`, and the AST does not model `proc:var`), so this is latent — but
it is a merger landmine: when `proc:var` support lands, `merger`/`dataflow` must also
flip off, or every such model's pan.t/pan.m transition shape (and `#define MERGED`)
will be wrong. **Fix:** when REM_VARS/`proc:var` is modelled, set
`merger = !has_provided && !has_remvar` (and turn `dataflow` off). Document now.

### OPUS-2 (Minor, latent correctness) — claim-body timeouts never reach NTIM
`facts.rs:114-136`: for a claim body (`countable=false`) the code computes `etim` but
**discards it** — it is never added to `n_timeouts` (NTIM). C moves each claim-body
timeout from Etimeouts to Ntimeouts (`main.c:1382-1384`: `Ntimeouts++; Etimeouts--`).
So a model with a `timeout` inside a `never` claim would emit a wrong (missing) NTIM.
No corpus model has this (verified the corpus has no claim-body timeout), and
ltl-derived claims are raw text (not scanned) so they'd be missed too — but it's a
real gap. Folds naturally into the §4.A-S2 `BodyFacts` refactor (compute both counts;
route claim-body timeouts to `n_timeouts`).

### OPUS-3 (Nit, latent) — gen.txt unnamed-ltl counter vs C's `static int nltl`
`gentxt.rs:20,27` numbers unnamed `ltl` blocks `ltl_{nltl}` starting at 0. C's
`optname2` (`spin.y:235-238`) uses a `static int nltl++` assigned **at parse time in
declaration order**, *before* DEFER_LTL reorders. Both count only unnamed ltls, and
the corpus has at most one unnamed ltl per model (verified), so they agree today. The
latent mismatch: if a model interleaves named and unnamed ltls, C assigns the
unnamed-ltl numbers in *original source* order while gentxt assigns them in *deferred
(emit)* order. For unnamed ltls those orders are the same subsequence, so even this
edge case agrees — I could not construct a real divergence. Keep as a documented
nit; ideally the auto-name should be assigned in the lexer/parser (matching C's
parse-time `optname2`) rather than re-derived in gentxt, which would also remove the
`nltl` state from gentxt (small simplification — see §4.A-S4).

### OPUS-4 (verification, not a defect) — `ntimes`/`fmt_line` matches C exactly
Re-diffed `emit.rs:28-35` against `pangen1.c:486-493`: line loop outer, counter loop
inner, `%d`→`i`, `%%`→`%`, trailing `\n`. Only `%d`/`%%` occur in the headers
(verified). The defensive lone-`%` path is unreachable (R6 from batch-1). **Correct.**

### OPUS-5 (verification, not a defect) — pan.c/pan.h prefix transcriptions are byte-faithful
Line-by-line diff of `panc.rs:14-99` vs `pangen2.c:461-510` and `panh.rs:22-265` vs
`pangen2.c:223-459`: banner (raw path) vs `PanSource` (backslash-doubled) split is
correct; `NRUNS=(runstmnts)?1:0` under `#ifdef BFS_PAR` (`pangen2.c:249-250`) matches;
the flag-`#define` order, the `NOREDUCE` condition (`pangen2.c:405-411`), the
`HAS_ENABLED`-from-priority coupling (`pangen2.c:393`), the `#ifdef NP`/claim blocks
(`pangen2.c:431-448`), and `S_F_MAP` (`pangen2.c:457-459`) all match. The only known
prefix divergences are the *deferred* flags (REM_REFS/HAS_PRIORITY/EVENT_TRACE),
correctly tracked by the 68/78 floor. **Correct.**

### OPUS-6 (Minor, robustness) — `templates_guard` silently no-ops without python3
(Carried from batch-1 R7, still open.) `templates_guard.rs:23-34` and the
`--selftest` test `:54-65` `return` early with an `eprintln!("skipping…")` when
`python3` is unavailable, so a python-less CI loses the *source-drift* guard with a
green result. The byte-exact corpus gate still protects output, so low severity.
Either assert python3 in the canonical CI lane or (better, longer-term) port the
extractor to Rust so the guard cannot be skipped. **Not blocking.**

---

## 4. Consolidated remediation plan (valid findings only)

Legend: **[BLOCK-E]** must land with/before the Stage-E `comment()`/`putstmnt`
work it affects; **[NICE]** quality/robustness, non-blocking; **[DOC]** comment/test
only. Nothing here blocks the *current* rungs — pan.p, pan.c head, and gen.txt are
byte-exact. **No item is a false alarm against the 78-model corpus today**; the
correctness items are latent (out-of-corpus shapes) and the simplifications are the
user's headline ask.

### 4.A — Simplifications & hack elimination (USER'S TOP PRIORITY)

| # | What | Where | Why | Concrete simpler design | Priority |
|---|------|-------|-----|-------------------------|----------|
| **S1** | Lift the hand-transcribed inline `b"…"` blocks in panh/panc into generated template slices | `panh.rs:34-265`, `panc.rs:27-79` | These are the biggest "transcription hack": ~230 lines of hand-copied C string text, auditable today only by the golden gate, not by the source-drift guard that protects `templates.rs` | Add a **second extractor** to `tools/transcribe_templates.py` that lifts runs of consecutive `fprintf(fd_th/fd_tc, "literal\\n")` from `Src/pangen2.c` (by line range) into named `pub const PANH_*/PANC_*: &[&str]` slices (decode the same C escapes; keep `\t`/`\n`). Then panh/panc become `emit_lines(b, PANH_BFS_HEAD); define(b,"NRUNS",…); emit_lines(b, PANH_BFS_TAIL); …` — only the *conditional* `#define`s stay as Rust. Extend `--selftest`/`--check` to cover the new slices (so a `pangen2.c` edit is caught at commit). **Net: panh.rs/panc.rs shrink to the flag logic; every literal byte is guard-checked against `Src/`.** | [NICE] — highest value |
| **S2** | Replace facts.rs `countable` bool + closure-tuple with a `BodyFacts` value | `facts.rs:114-136` | `countable` leaks C-global accounting into call sites and **silently drops claim-body timeouts** (OPUS-2); it won't scale to priority/pcvalue/remote counts | `fn body_facts(seq) -> BodyFacts{run,etimeouts,enabled,remote,…}` via one `seq_visit`; then in `analyze` merge with an explicit `BodyKind::{Normal,Claim}`: `Normal → e_timeouts += bf.etimeouts`, `Claim → n_timeouts += bf.etimeouts` (mirrors `main.c:1384`). Removes `countable`, makes NTIM vs ETIM explicit, one home for future counts. | [NICE] (do before adding priority/pcvalue counting) |
| **S3** | Use `writeln!`/`write!` (Vec<u8>: Write) instead of `format!(…).as_bytes()` | `panh.rs:25,30,31,47,243,253,255` + `def`; `panc.rs:17,84` | Every dynamic emit allocates a throwaway `String`; reads further from C's `fprintf` than necessary | `use std::io::Write; writeln!(b,"#define G_long\t{G_LONG}").unwrap();` and `fn define(b:&mut Vec<u8>, name:&str, n: impl Display){ writeln!(b,"#define {name}\t{n}").unwrap(); }`. (Pairs naturally with S1's `emit_lines`.) | [NICE] |
| **S4** | Assign unnamed-ltl names (`ltl_N`) at parse time, not in gentxt | `gentxt.rs:20,27` (+ parser `ltl_unit`) | Mirrors C's `optname2` `static int nltl` (`spin.y:235-238`); removes the `nltl` counter + name-fabrication from gentxt; makes the name available to every later consumer (pan.h `_nstatesN` comment, claim wrapper) | Have `ltl_unit` fill `LtlProp.name = Some(format!("ltl_{n}"))` from a per-parse counter; gentxt then just reads `p.name`. **Note:** parser change — outside `spin-pangen`; coordinate with the parallel agent. | [NICE] (do alongside the parser-owned 8.I0 wiring) |

### 4.B — Correctness (all latent / out-of-corpus today; harden before the coupled stage)

| # | What | Where | Why | Concrete change | Priority |
|---|------|-------|-----|-----------------|----------|
| C1 | Render a remote-label **pid index** through a terse `putstmnt`-style renderer (leading-space unary) | `comment.rs:40-43` | C uses `putstmnt(fd,p->lft,0)` for the index (`pangen3.c:324,328`); its unary forms have a leading space (`" !("`, `pangen2.c:2399`) that `comwork` lacks. No corpus model has a unary pid index, so latent | When the Stage-E `putstmnt` (terse mode) lands, route `RemoteLabel.index` through it instead of `comwork`. Until then, leave as-is (corpus-correct) but add the failing unit test (C-row below) so the gap is visible. | [BLOCK-E] (with 8.E13 remote refs / 8.E15) |
| C2 | mtype receive-poll arg must render via `symbolic` (`red`), not `eval(red)` | `comment.rs:129-135` (+ parser `expr.rs:356-358` AST shape) | C's `rarg : CONST(ismtyp)` + `symbolic()` (`pangen3.c:387-390`, `spin.y:982-989`) prints the bare mtype name. Current `RecvArg::Eval(Expr::Mtype)` would print `eval(red)`; corpus is unaffected only because ltl-formula mtype names parse as `Var` | Add `RecvArg::ConstMtype{value:i32, name:String}` (or extend `RecvArg::Const`), parse mtype rargs into it, render it as the bare symbolic name in `rarg`. Needed for pan.t/pan.m `comment()` over real `ch?[red]` statements. **Parser/AST change — coordinate.** | [BLOCK-E] (with 8.E11 recv / 8.E15) |
| C3 | `merger` (and `dataflow`) forced off by `rem_var` (`proc:var`), not only `has_provided` | `facts.rs:99` (+ doc) | `main.c:1447` sets `merger=0,dataflow=0,has_remvar++` inside `rem_var`; facts only handles `has_provided` (D7b). `proc:var` is out of corpus (no `REM_VARS` golden), so latent | When REM_VARS/`proc:var` is modelled: `merger = !has_provided && !has_remvar` and turn `dataflow` off; suppress `#define MERGED`. Add a doc line at `facts.rs:98` now noting the second off-switch. | [NICE] (block when proc:var lands) |
| C4 | Claim-body timeouts must increment NTIM | `facts.rs:133-135` | `main.c:1384` moves claim-body timeouts to `Ntimeouts`; facts discards them. Out of corpus | Folded into **S2**: `BodyKind::Claim → n_timeouts += bf.etimeouts`. | [NICE] |

### 4.C — Tests & docs

| # | What | Where | Why | Concrete change | Priority |
|---|------|-------|-----|-----------------|----------|
| T1 | Focused `comwork` render tests for the shapes the corpus can't reach | new `comment.rs` `#[cfg(test)]` (or `tests/comwork_render.rs`) | The corpus floors mask C1/C2; a unit test catches them at the byte level | Parser-to-render goldens for: unary pid index `P[!i]@L` (asserts the *current* `!(i)` and is updated to the leading-space form when C1 lands — red/green marker for C1); mtype poll `c?[red]` → `c?[red]` (red until C2); random poll `c??[red,eval(x)]`; cond `( (a) -> (b) : (c) )`; `run f(1,2)`. | [NICE] |
| T2 | Document + test facts.rs's dependence on lexer DEFER_LTL | `facts.rs:64-65` comment + a unit test | facts.rs's `tn`/`claimnr` correctness is load-bearing on ltl units being deferred to the tail (Codex Major-1 residual); nothing records it | One-line doc ("relies on `spin_lexer` DEFER_LTL having moved ltl units to the end") + a test: a model with `ltl p { … }` *before* a `proctype` → assert the proctype gets the lower `tn` and the claim the higher (so a DEFER_LTL regression fails here, not silently in a golden). | [DOC] |
| T3 | Assert python3 in the canonical CI lane (or plan a Rust extractor) | `templates_guard.rs:23-34` (CI config) | The source-drift guard silently no-ops without python3 (OPUS-6 / batch-1 R7) | Document/assert python3 presence in the CI lane that runs the guard; longer-term, port `extract_array` to Rust so the guard can't be skipped. | [NICE] |

---

## 5. Verdict counts

**Codex:** 7 findings. Valid: 4 (Minor-1/S1, Minor-2/S2, Nit-1/S3, coverage-gap/T1).
Partially valid / latent-only: 2 (Major-2→C1, Major-3→C2 — both real but
out-of-corpus and downgraded to Minor). Rejected as false positive: 1 (Major-1 — the
ltl `tn` deferral is handled by the lexer's DEFER_LTL; the residual is only the
undocumented invariant T2). Clean bill on the transcription tool: confirmed.

**Opus additional:** 6 (3 latent-correctness: C3/OPUS-1, C4/OPUS-2, OPUS-3 nit;
1 robustness: T3/OPUS-6; 2 verifications-not-defects: ntimes, panc/panh prefix).

**Nothing blocks the current rungs.** The user's paramount ask — simplicity / hack
elimination — is best served by **S1** (template-ize the inline panh/panc blocks),
then **S2** (BodyFacts) and **S3** (writeln!). The correctness items (C1/C2) are
latent and should land *with* the Stage-E `putstmnt`/`comment()` work they belong to,
backed by the **T1** focused tests so they can no longer hide behind the corpus
floors.
