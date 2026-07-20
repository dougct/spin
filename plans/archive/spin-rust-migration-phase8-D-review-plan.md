# Batch D review — remediation plan

> Companion to `plans/spin-rust-migration-phase8-D-review.md` (the codex/gpt-5.5 deep
> review, cross-verified against `Src/dstep.c` / `Src/pangen2.c` by Opus-4.8). This plan
> accepts/rejects each finding against the C oracle and prioritizes the work.
>
> **Bottom line, independently verified:** Batch D introduces **no ACTIVE
> byte-divergence**. `life.pml` is the *only* corpus source model that uses `d_step`,
> and it uses it exactly once (`grep -l d_step Examples/*.pml` → only `life.pml`;
> `grep -c` → 1). Every d_step finding below is therefore LATENT — no corpus model
> exercises it, and the corpus gate (pan.t/m/b = 30/27/28) passes. The two simplicity
> findings are maintainability-only. **Nothing here should be rushed in before the
> model that activates it lands** — premature fixes on contrived unit tests alone carry
> byte-exactness risk with no golden to validate against (the same trap the plan calls
> out for A3 in §1 of the master sub-plan).

## How to read the priority tiers
- **TIER 1 — fix when the activating feature/model is next worked on** (small, faithful,
  low-risk; do it *with* the golden that proves it).
- **TIER 2 — fix opportunistically / under Batch G** (simplicity + the multi-d_step
  bookkeeping that only a contrived model would hit).
- **TIER 3 — defensive hardening only** (legality diagnostics; correctness of *rejection*,
  not of *generation*).
- **REJECTED / RE-SCOPED** — findings I judged wrong, redundant, or mis-prioritized.

Every accepted item carries the same gate: a focused unit test where the bug is latent,
**plus** `./run-tests.sh` green and the corpus floors staying **≥ 30/27/28** (raised only
in a separate commit, only when a new golden actually flips — per master sub-plan §3).

---

## TIER 1 — fix alongside the activating feature

### T1.1 — GenCode channel send/recv: route block-check through `bailout`, skip recv backup under GenCode  (review #5)
- **Verdict: ACCEPT.** Verified real on both sides.
  - Rust `send` (`putstmnt.rs:574`) hardcodes `"))\n\t\t\tcontinue;"`; Rust `recv`
    (`putstmnt.rs:615`) hardcodes `") == 0) continue;"`; neither calls `bailout`.
  - Rust `recv` (`putstmnt.rs:623`) calls `bup.bup_target(b)` unconditionally.
  - C oracle: send block check `Bailout(fd, ";")` (`pangen2.c:2616`); recv block check
    `putname(fd,"if (q_len(",…) … Bailout(fd,"")` (`pangen2.c:2787-2788`); recv backups
    wrapped in `if (!GenCode)` (`pangen2.c:2864`, the `if (!GenCode)` at offset +85 in the
    2780-block). C uses `sv_save`/`sv_restor` for d_step rollback, so per-statement
    receive backups must be suppressed under GenCode.
- **Concrete change:**
  1. In `send`: replace the literal `"))\n\t\t\tcontinue;"` tail with `b"))\n\t\t\t"` +
     `self.bailout(b, ";")` (matching C's `Bailout(fd, ";")`).
  2. In `recv`: replace `") == 0) continue;\n\n\t\tXX=1"` so the `continue` becomes
     `self.bailout(b, "")` (C passes `""` then continues with `;\n\n`), preserving the
     exact surrounding bytes for the non-GenCode path.
  3. In `recv`: guard the `bup.bup_target(b)` receive-target backup with `if !self.gen_code`
     (mirror the existing ASGN guard at `putstmnt.rs:541`).
- **Byte-exactness risk: LOW for the non-d_step path** (the `bailout` non-gencode arm is
  exactly `continue`, and `gen_code` is false everywhere outside `put_code`), **but assert
  it**: the non-GenCode `bailout(b, ";")` must reproduce the current `"))\n\t\t\tcontinue;"`
  byte-for-byte. This is the load-bearing check — the whole corpus (every send/recv) flows
  through these two functions.
- **Verification:** existing `send_async_emits_qfull_and_qsend` / `recv_store_emits_qlen_and_qrecv`
  unit tests must stay byte-identical (they assert the exact `continue;` strings). Add a new
  unit test driving `recv`/`send` with `set_gencode(true, false)` asserting the `Uerror`
  bailout + no backup. Corpus must stay 30/27/28.
- **When:** fold into **Batch E** (XU) — the first batch that broadly reworks send/recv — or
  into the first d_step-with-channel-op model. Do **not** ship standalone (no golden yet).

### T1.2 — IF/DO-headed d_step + the full `putcode` head switch  (review #1, #2)
- **Verdict: ACCEPT, combine into one step.** `collect_guards` is a `false` stub
  (`dstep.rs:323`) and the head `match` (`dstep.rs:97-118`) only handles `'c'` and `IF`
  (and IF emits `if (!(1)) continue;` because the stub never writes a guard). The other C
  head cases (`UNLESS` recurse+warn @212-215, `NON_ATOMIC` guards-only @216-219, `'.'`-then-`DO`
  @227-235, `'R'`/`'r'`/`'s'` @236-254, `ELSE` @262-271, `ASGN`→`IfNotBlocked` @272-274,
  `default` @275-276) all fall through `_ => {}`.
- **Concrete change:** port `CollectGuards` (`dstep.c:146-202`) faithfully (option `huntstart`,
  OR-join, `NON_ATOMIC`/`IF` recursion, `'.'`-then-`DO`, `ELSE`/`R`/`r`/`s`/`c` with `TstOnly`
  + `pid_is_claim`/`boq` clauses), and complete the `putcode` head switch (`dstep.c:212-277`).
- **Byte-exactness risk: NONE for life** (life's d_step head is the `'c'` expr `moveall > 0`,
  which is already exact). The risk is in matching C's exact `||`/`(boq == -1 && …)`/`TestOnly`
  byte layout — which is *why this must wait for an IF/DO-headed d_step golden*.
- **Verification:** needs a NEW corpus model with an `if`/`do`-headed d_step (none today).
  Until one lands, a unit test on `collect_guards` over `d_step { if :: x>0 -> … :: else -> … fi }`
  can pin the *shape*, but the only trustworthy gate is a golden. **When:** when such a model
  is added (or proactively if Batch E/F introduces one). Keep the stub + doc note until then.

### T1.3 — `bno` blocking-sel counter must persist across d_steps  (review #8)
- **Verdict: ACCEPT.** Verified: C `static int bno = 0` inside `putCode` (`dstep.c:319`) —
  function-static, so `nr.0, nr.1, …` continue across *all* d_step blocks in the whole
  generated file, not per-d_step. Rust stores `bno` in `Dstep` and resets to 0 in
  `Dstep::new` (`dstep.rs:49`), which is recreated per `put_dstep` (`pant.rs:409`).
- **Concrete change:** lift `bno` to the same scope as the `uniq` counter — i.e. a field on
  `Walk` (`pant.rs`), threaded into `Dstep::new(g, bno_start)` and read back out, OR a
  module-level counter on the walk. (Mirror how `uniq` is a `Walk` field, not a `Dstep`
  field.) Note: C's `bno` is process-global-`static`, but SPIN regenerates per `run`, so
  per-generation (per `Walk`) scope is the faithful equivalent.
- **Byte-exactness risk: NONE for life** (single d_step → first `bno` is 0 either way).
- **Verification:** unit/golden test needs a model with **two branch-containing d_steps**
  (none today). **When:** Batch G (the bookkeeping-scope sweep) or whenever a second-d_step
  model lands. LATENT — do not raise floors for it.

---

## TIER 2 — Batch G / multi-d_step bookkeeping + simplicity

### T2.1 — collapse the three merge-chain walkers onto one iterator  (review #11)
- **Verdict: ACCEPT — this IS Batch G.1** (master sub-plan §4, Batch G). The `stopat`
  threading just added to `next_el` makes the dedup natural now: `put_el`'s merge loop
  (`pant.rs:663-694`), `lastfirst` (`pant.rs:795-803`), and `nrhops` (`pant.rs:889-904`)
  share `next_el(g, eid, stopat)` but each re-implements the stop-at / bad-hop loop.
- **Concrete change:** introduce one `merge_chain(g, merge, start, stopat)` iterator yielding
  the chain elements (forward), with a reverse-collect helper for `lastfirst`. Put the
  `huntele`/`stopat`/bad-hop rule in exactly one place. **Pure refactor, corpus byte-identical.**
- **Risk: low-medium** (the corpus diff is the equivalence check). Per the plan, do this
  **after** B/D/E settle the traversals (E still reshapes merge chains via XU) — doing it now
  would churn. **When:** Batch G, as planned. Defer.

### T2.2 — multi-d_step label bookkeeping (DONE2 / Tojump / Special scope)  (review #7)
- **Verdict: ACCEPT but RE-SCOPE as latent + correct-for-now.** Verified: `DONE2` is set in
  **only** `dstep.c` (nowhere else in `Src/`), so it is a purely d_step-local concept. The
  per-`Dstep` `HashSet<ElId>` is **exactly equivalent to C for a single d_step**: `nxt` (the
  post-d_step element) starts DONE2-clear, so C's `!(nxt->status & DONE2)` and Rust's
  `!self.done2.contains(&n)` agree. The divergence only appears with **2+ d_steps in one
  proctype targeting the same successor label**, where C's persisted DONE2/Special-2 exit
  labels suppress a duplicate `S_NNN_0:` in the later d_step.
- **Concrete change (only when a multi-d_step model lands):** persist the exit-label set
  (the `Special==2` survivors of `Mopup`) at `Walk` scope across `put_dstep` calls, so a later
  d_step's `first_time`/exit-label check sees the earlier emission. Bundle with T1.3 (same
  scope lift).
- **Risk: NONE today.** **When:** Batch G alongside T1.3. LATENT.

### T2.3 — naming / magic-marker readability  (review #10)
- **Verdict: ACCEPT (weak) — optional polish, do NOT prioritize.** `putcode`/`put_code` faithfully
  mirror C's `putcode`/`putCode` (the migration's house style is to mirror C names — this is a
  *feature* for cross-referencing the oracle, the user's stated review value of "faithful
  shape"). The `/* 1 */`/`/* 2 */`/`/* 3 */` markers are **byte-exact required output** (they
  appear in the golden: `S_000_0: /* 2 */`, `S_010_1: /* 3 */`, `S_NNN_0: /* 1 */`), NOT
  arbitrary internal comments — so they must remain those exact strings.
- **Concrete change (if done at all):** named consts `const EXIT_LABEL = "/* 1 */"` etc., and a
  one-line doc cross-ref table (Rust method ↔ C function). Do **not** rename `putcode`/`put_code`
  away from the C names — that would *hurt* oracle-traceability, which the migration prizes.
- **Risk: none (no output change).** **When:** Batch G cosmetic pass, optional. Low value.

---

## TIER 3 — defensive legality (rejection correctness, not generation)

### T3.1 — `filterbad` legality checks on the d_step body  (review #4)
- **Verdict: ACCEPT as latent hardening, LOW priority.** C's `filterbad` (`dstep.c:110-144`)
  *rejects* illegal d_step contents (`run` in assert/print/expr, remote refs, process
  termination `@`, nested `d_step`, nested `atomic`) with a fatal. Rust silently renders or
  no-ops. This is a **diagnostics** gap, not a byte-output gap on valid models — the corpus is
  all valid input, so it never fires.
- **Concrete change:** add a `filterbad`-equivalent that errors (via the crate's
  `FatalUserException`/error path) on these constructs at d_step emit time.
- **Risk: none for valid corpus.** **When:** only if/when robustness against malformed input
  becomes a goal. The byte-exact migration goal does not require it. LATENT — lowest priority.

### T3.2 — nested NON_ATOMIC/block recursion inside a d_step body  (review #3)
- **Verdict: ACCEPT (latent), but note it overlaps T3.1.** The `ElNode::Seq { .. } => {}`
  no-op in `put_code` (`dstep.rs:282`) drops a nested *plain block* (`{ … }`) body that C
  would recurse into via `putCode(h->this->frst, h->this->extent, e->nxt, 0)` (`dstep.c:341-345`).
  For nested `atomic`/`d_step`, C's path is `filterbad` → fatal (T3.1), so only the plain-block
  arm is a *generation* gap; the atomic/d_step arms are a *rejection* gap (T3.1).
- **Concrete change:** split the `Seq` arm: `SeqKind::Block` → recurse `put_code(ofrst, oextent,
  enxt, false)`; `SeqKind::Atomic | SeqKind::DStep` → route to the T3.1 fatal.
- **Risk: none for life** (its d_step body is flat: expr guard + nested if/do, no `{…}` block).
  **When:** when a `d_step { {…}; … }` model lands. LATENT.

### T3.3 — `OkBreak` / `Mopup` break-dest + escaping-goto diagnostics  (review #6)
- **Verdict: ACCEPT (latent).** `put_dstep` never computes `OkBreak` (C `pangen2.c:1215-1219`:
  `OkBreak = target(huntele(s->last->nxt,…))->Seqno` when `s->last` is a BREAK, else -1), and
  `mopup` (`dstep.rs:312`) only trims tables — it does not emit the deferred
  `S_NNN_0: /* break-dest */` label (`dstep.c:61-64`) nor warn on a goto that escapes the d_step
  (`dstep.c:66-67`).
- **Concrete change:** thread `OkBreak` into `Dstep` (computed in `put_dstep` from the body's
  `last` when it is a `Break`), and port the full `Mopup` (`dstep.c:51-90`): the `Jumpto`×`Tojump`
  cross-check, the `OkBreak` break-dest label emit, the non-fatal escape warning, then the
  `Special`-2 retain trim.
- **Risk: none for life** (its d_step body ends in `if/fi` — `s->last` is not a BREAK, no goto
  escapes; verified `Mopup` is a no-op on life's bytes). **When:** when a d_step-ending-in-break
  (inside a surrounding `do`) or escaping-goto model lands. LATENT.

### T3.4 — settr tail: `tr_map` (non-merger), `put_escp`, m_loss send suffix  (review #9)
- **Verdict: ACCEPT (latent), split by activation:**
  - `tr_map(uniq-1, e)` (`pangen2.c:1241`) — emitted only when `!merger`. life is merged
    (`merger != 0`), so latent. This is the **same `tr_map`/`blurb` work as Batch F (#4,
    pathfinder)** — fold there, do not duplicate.
  - `put_escp(e)` (`pangen2.c:1251`) — the d_step *wrapper's* unless-escape. No corpus d_step
    has an `unless`. Latent.
  - `+delta_m; delta_m = 0` (`pangen2.c:1227-1230`) — only when `m_loss && s->frst->n->ntyp=='s'`
    (message-loss generation + send-headed d_step). Out of scope (no `-m` corpus run; life is
    expr-headed). Latent.
- **When:** the `tr_map` piece rides Batch F; the others when their feature lands. LATENT.

---

## REJECTED / RE-SCOPED findings

- **`set_nextlab0` / `NextLab[0]` "not wired" (raised as a question, not a finding).**
  **REJECT as a bug.** Verified: C sets `NextLab[0] = "Uerror(\"block in d_step seq, line %d\")"`
  (`dstep.c:291-292`) before `putCode`. That string is only consumed by `Bailout`'s `IsGuard`
  arm at `Level==0` (`pangen2.c:2357` `NextLab[Level]`). A `Level==0` guard bailout only happens
  for a **guard at the d_step top level with no enclosing branch option** — life's guards are all
  inside `if`/`do` options (Level ≥ 1, using the pushed per-option `goto S_…_K` labels). So the
  Rust `nextlab[0] = "continue"` default is never read in life, and `set_nextlab0` is correctly
  dead for now. The `#[allow(dead_code)]` + doc note is the right call. **Action:** keep as-is;
  wire `set_nextlab0` only if/when a top-level-guarded d_step model lands (bundle with T1.2).
  *Note:* codex's finding-5 "Bailout line suffix" sub-point correctly reached the same
  conclusion (its "checked claims" section) — no divergence today.

- **`extent` freeze sim-safety.** **CONFIRMED, not a finding.** Independently grepped: `extent`
  is read in exactly two places — `spin-flow/build.rs:734-743` (unless-escape attach, build-time)
  and `dstep.rs:93/132/207-211` (d_step emitter). **Zero** references in `spin-sim`. The
  codegen-only claim holds; `cargo test -p spin-sim` is unaffected. The author's comment at
  `build.rs:650-654` is accurate.

- **`next_el` huntele change affecting non-life models.** **CONFIRMED SAFE, not a finding.** The
  helper changed signature (added `stopat`) and behavior (goto → `huntele` toward `stopat`). The
  corpus gate covers all 78 models per-file, and it passes at 30/27/28 with the floors only
  *risen* (no regression). A goto-in-a-merge-chain in another model would be caught byte-for-byte.
  Reasoned: the change only alters behavior *when a goto's raw target ≠ stopat AND huntele moves
  it* — for chains with no goto, `next_el` still returns `nxt` unchanged. Matches C `more:`
  (`pangen2.c:1492-1500`, `1622-1629`, `1796-1801`) exactly. No action.

- **`unskip(s->frst->seqno)` omission (`dstep.c:310`).** **RE-SCOPE: out of Batch D scope, not a
  d_step bug.** Rust has **no `skip`/`unskip` reachability-list mechanism at all** (verified: no
  such code in `crates/spin-pangen/`). `putskip`/`unskip` feed SPIN's end-of-pan.m "states that
  need not be reached" reachability report (`pangen3.c:78-120`), a whole separate subsystem the
  migration has not ported (and the corpus byte-comparison evidently does not depend on for the
  compared region, since it is green). Calling out `unskip` as a *d_step* gap is misleading —
  it is a global un-ported feature. **Action:** track under whatever step ports the reachability
  report, not here. No d_step-specific work.

---

## Summary table

| Item | Review # | Verdict | Tier | Active? | Activating model/feature |
|---|---|---|---|---|---|
| recv/send GenCode bailout + skip-backup | #5 | ACCEPT | T1.1 | LATENT | d_step with channel op (Batch E) |
| IF/DO-headed d_step + full head switch | #1,#2 | ACCEPT | T1.2 | LATENT | if/do-headed d_step model |
| `bno` persists across d_steps | #8 | ACCEPT | T1.3 | LATENT | 2+ branch-d_steps in one proctype |
| merge-walker dedup (one iterator) | #11 | ACCEPT | T2.1 | n/a | Batch G refactor |
| multi-d_step DONE2/label scope | #7 | ACCEPT (re-scoped) | T2.2 | LATENT | 2+ d_steps, shared successor |
| naming / marker consts | #10 | ACCEPT (weak) | T2.3 | n/a | optional polish |
| `filterbad` legality | #4 | ACCEPT | T3.1 | LATENT | malformed-input robustness |
| nested block recursion | #3 | ACCEPT | T3.2 | LATENT | `d_step { {…} }` model |
| `OkBreak`/`Mopup` break-dest | #6 | ACCEPT | T3.3 | LATENT | d_step-ending-in-break / goto-escape |
| settr tail tr_map/put_escp/m_loss | #9 | ACCEPT (split) | T3.4 | LATENT | non-merger (Batch F) / unless / -m |
| `set_nextlab0` "not wired" | (Q) | REJECT-as-bug | — | n/a | correct as-is for life |
| `extent` sim-safety | (claim) | CONFIRMED | — | n/a | — |
| `next_el` non-life impact | (claim) | CONFIRMED SAFE | — | n/a | — |
| `unskip` omission | (note) | RE-SCOPED out | — | n/a | reachability-report port |
```
