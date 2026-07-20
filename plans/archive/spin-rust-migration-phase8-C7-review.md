# Stage G / C7 review — pan.c source-map arrays (dumpsrc/dumpskip)

Commit under review: `59382f5` ("[spin-rs] Stage G / C7: pan.c source-map arrays
(dumpsrc/dumpskip) — pan.c C1-C7 17/78").

Reviewers: Opus-4.8 (primary) + gpt-5.5 (second opinion, reachable, completed exit 0).

## Verdict

**ACCEPT — safe to land as explicitly-staged work.** The bytes that C7 *emits* are
byte-faithful to the C oracle (proven by 17 byte-exact golden matches plus driven
`Src/spin -a` cross-checks on hand-built do-loop, two-proctype, d_step-goto, and
claim models). Every gap is **MISS-only** (a wrong/short byte breaks
`golden.starts_with(&pan.pan_c)`); none can produce a false match. The gate is
structurally honest: C1-C6 stays 78 (truncated at the Index macro, insulated), C1-C7
is a NEW floor at 17, nothing lowered.

The one substantive critique is **documentation completeness**, not correctness: the
commit/gate comments claim the C1-C7 misses are "ALL the do-`.`-line and/or d_step",
which is **incomplete** — a third blocker exists (never-/LTL-claim proctypes:
synthetic `_spin_nvr.tmp` line numbering **plus** the missing `short *src_claim;`
line, pangen3.c:248). This is latent (it cannot affect the current 17, none of which
is a claim model — verified) but should be recorded so future readers don't trust an
under-counted limiter list. gpt-5.5 independently flagged the same `src_claim` gap.

## How the bytes were verified (ground truth, not just unit tests)

Drove `Src/spin -a` and the Rust `spin_pangen::generate` on identical hand-built
models and diffed the emitted `src_ln`/`src_file`/`reached`/`src_all`/`flref`:

* **do-loop** (`do :: x<3 -> x++ :: else -> break od; x=9`): C and Rust `reached0`
  **byte-identical**; `src_file0` byte-identical (3 ranges, `{"-",0,0}`,
  `{"file",1,9}`, `{"-",10,11}`); `src_ln0` differs at exactly ONE state (the do
  loop-back `.`): C=3 (do line), Rust=9 (next_line). This isolates the divergence to
  the flow's line assignment — C7 formatting itself is exact.
* **two non-claim proctypes**: `src_all`/`flref` byte-identical to C — reverse-decl
  order (`{1,&src_ln1[0]},{0,&src_ln0[0]}`), `,`-then-` ` separator, all correct.
* **d_step-goto**: C `reached0 = {0,0,0,1,0,0,0}` (inner goto putskip via
  pangen2.c:3293); Rust emits 0 there → under-marks → MISS (deferred, safe).
* **claim model** (`ltl_always_eventually`): golden has `short *src_claim;` between
  `src_file1` and `reached1`; Rust never emits it → MISS (gap, safe).

## Findings (each tagged; cross-checked between reviewers)

### F1 — `src_claim` not emitted for claim proctypes — MED — ACCEPT (latent gap; doc fix required)
C's `dumpsrc` emits `short *src_claim;` once, after `src_file%d` and before
`reached%d`, when `pid_is_claim(m) && !did_claim` (pangen3.c:248-251). The Rust
`SrcMap::dump` (srcmap.rs:44) has no claim/proctype-type context and goes straight
from `src_file` to `reached`, so it can never emit it. Confirmed in the
`ltl_always_eventually.pml` golden. **Cannot cause a false match** (omitting a line
golden has → prefix breaks → MISS) and **does not affect the current 17** (all 17
matched goldens have `golden_has_src_claim=false`, verified by probe — none is a claim
model). Both reviewers raised this. It is a genuine missing C7 mechanism, and the
commit's limiter list omits it. Accept as a tracked gap + fix the documentation; the
emission itself can land with the never-claim sub-plan (it needs the same
claim-line-numbering fix to ever match anyway).

### F2 — Limiter list undercounts the C1-C7 blockers — MED — ACCEPT (doc fix)
The commit and the `FLOOR_C7` comment in `tests/panc_section.rs` enumerate only two
limiters (do-`.`-line, d_step reached) and assert the misses are "ALL" those. The
miss-categorization probe (39 walked, 17 matched, 22 missed) shows a **third
category**: claim/LTL-claim proctypes (`ltl_always_eventually`, `patterns`,
`ltl_gen`) diverge on the never-claim's synthetic `_spin_nvr.tmp` line numbers and
the missing `src_claim` (F1) — not the user-level do-`.` line. `patterns.pml` even
emits 50 `src_ln` arrays where the golden has 51 (a proctype/claim-count divergence).
None of this changes the floor or admits a false match, but the "ALL do-`.`/d_step"
phrasing is inaccurate. Both reviewers refuted the "ALL" claim. Fix: amend the
comment to list the claim/never category as a third tracked blocker.

### F3 — `putsrc` is last-wins (HashMap::insert); C is first-wins — LOW — ACCEPT (mechanism fidelity, optional)
C's `putsrc` inserts into an ordered list and **returns on a matching seqno** (keeps
the FIRST record; pangen3.c:131-137, also printing a mismatch diagnostic). Rust uses
`HashMap::insert` (srcmap.rs:32-33), keeping the LAST. **Proven inert**: `seqno` is
unique per element within a proctype (`m->seqno = Elcnt++`, flow.c:297; `Elcnt`
resets per proctype, the srcmap is cleared per proctype) and each element is recorded
at most once (put_seq's `DONE` guard skips re-visits before the putsrc call). So
first==last always; no counterexample exists (both reviewers agree). It is, however,
not C's *mechanism*. Optional: switch to `entry(seqno).or_insert(...)` to express
"keep first" and stay correct even if the uniqueness invariant were ever violated
(defense-in-depth). Not a bug; do not block on it.

### F4 — d_step inner `reached` deferred (putskip 3293 + unskip 310) — LOW — ACCEPT (honest staging)
For a d_step, C's `put_sub` does `putskip(s->frst->seqno)` (1193) but `putCode`
immediately `unskip`s the first state (dstep.c:310) — a net no-op for the first state.
The Rust correctly omits *that* putskip by placing `put_sub`'s putskip AFTER the
d_step early-return (pant.rs:393-403). What remains deferred is the d_step's *inner*
generic `.`/break/goto putskips (putstmnt, pangen2.c:3293), which `dstep.rs` does not
yet hook. Hand-built d_step-goto: C marks one inner state reached; Rust under-marks →
MISS only (never false-match). The "first-state net no-op" argument in the put_sub
comment is sound (verified: no other site adds the d_step first within the d_step's
own putCode walk), but the comment frames the whole d_step deferral as just that
no-op; the inner-control deferral (3293) is the larger part. Honest staging; the only
corpus d_step model (`life.pml`) also misses on do-`.`, so it is doubly-blocked.

### F5 — do-`.`-line diagnosis — CONFIRMED (pre-existing flow issue, NOT a C7 bug)
**Confirmed by both reviewers via `Src/spin -a`.** C creates the if/do join `.`
target with `nn(ZN,'.',ZN,ZN)` → `n->ln = lineno` (main.c:1354), the line at the
moment `if_seq` reduces, which for a `do` is the `do`'s own line; the loop-back reuse
is `add_el(t, cur_s->this)` (flow.c:445-446) with that same `.` element. The Rust
flow stamps the shared `Nop` join target from `self.next_line` (build.rs:638), giving
it the *next* statement's line. The do-loop probe pinpointed the divergence to exactly
the loop-back `.` state's `src_ln` (C=do-line, Rust=next-line); `reached` and
`src_file` were byte-identical, and the `.` is a generic state so it never showed in
pan.m/pan.b. C7 faithfully emits whatever line the flow assigned — the bug (if fixed)
belongs in the flow crate (its own batch), exactly as the commit states. Floor 17 is
the honest count of models where the flow line already agrees with C through C7.

### REJECTED concerns (both reviewers agree these are non-issues)
* **putnr col-wrap** — REJECT. Rust `if *col==8 {"\n\t"; *col=1} else {*col+=1}`
  exactly reproduces C `if (col++ == 8){...;col=1;}` (post-increment ⇒ compare old
  value): 8 `%3d, ` fields, then `\n\t`, then field 9. Verified on a >8-entry array
  (do-loop golden wraps after 8 in both C and Rust, byte-identical). col resets to 0
  per array in both.
* **putfnm coalescing** — REJECT. `{ "file", from, j-1 },\n\t` on change,
  `{ "file", from, j }\n` at flush (`j = maxel+1`), gaps use `"-"`. The Symbol-pointer
  (C `lastfnm==s`) vs path-string (Rust) comparison is faithful: filenames are
  interned via `lookup()` (`Fname = lookup(...)`), so pointer identity ≡ string
  identity (even two same-named files share one symbol). Multi-range golden
  byte-matched.
* **Normal putskip site placement** — REJECT. `put_el` generic is gated *after* the
  merge exclusion so merged `.`/goto correctly do NOT putskip (mirrors the
  `goto non_generic` at pangen2.c:1897-1898); `generic_casenr` returns Some exactly
  for {ELSE→2, Nop/Break/Goto→1, `'c'`-const-1→1}, matching C's switch-putskip set
  (1904/1910/1926) and excluding non-`(1)` guards (non_generic, no putskip).
  `put_branch` uses the RAW option-first seqno (`self.g.el(f).seqno`, pre-huntstart),
  matching C `h->this->frst->seqno` (2034). Non-d_step `put_sub` marks `s->frst`
  (1193).
* **post_loop bytes/order** — REJECT. `src_all`/`flref` reverse-decl order, `tp`
  values, and the `,`-vs-` ` separator are byte-identical to C for a 2-proctype model.
* **Gate discipline** — REJECT (no false-pass). C1-C6 = 78 (truncated at Index,
  immune to C7); C1-C7 = 17 (new tier, not a raise); pre-commit was a single
  `FLOOR=78` with `ends_with(Index)`, so nothing was lowered. `C7_MARK="short src_ln"`
  is a correct walked-only filter (bailed walks emit no C7, return None before
  post_loop). No false-pass is possible: the real gate is `golden.starts_with(rust)`,
  exact prefix equality.

## Reviewer cross-check

| Topic | Opus-4.8 | gpt-5.5 | Agreement |
|---|---|---|---|
| putnr / putfnm / post_loop / normal putskip | REJECT (correct) | REJECT (correct) | full |
| do-`.`-line is pre-existing flow issue | CONFIRMED | CONFIRMED | full |
| "all misses are do-`.`/d_step" | REFUTED (claim category exists) | REFUTED | full |
| `src_claim` missing | found via probe (F1) | MED ACCEPT | full |
| putsrc first-vs-last | inert, LOW fidelity nit (F3) | LOW ACCEPT, `or_insert` | full |
| d_step inner reached deferred | LOW, honest staging (F4) | LOW ACCEPT | full |
| floor-17 / gate safety | honest, MISS-only, no false-match | new tier, nothing lowered | full |
| Overall | ACCEPT as staged; fix docs | "not faithful enough to land as *complete*" | nuance |

Nuance: gpt-5.5's "not faithful enough to land" applies to landing it as a *complete*
C7. As an *explicitly staged* batch (which the commit message frames it as), the
emitted bytes are faithful and every gap is MISS-only, so it is safe to land. The
binding action item both reviews converge on is the **documentation** (F2) + the
`src_claim` mechanism (F1) for the claim sub-plan.

## Floor-17 honesty: CONFIRMED
17 is the honest count of walked models whose flow-assigned lines/files and putskip
set already agree with C through the full C7 section. The 22 misses decompose into
(a) do-`.`-line (the majority, incl. `select`-expanded do-loops like `sat`), (b) the
single d_step model `life` (also do-`.`-blocked), and (c) claim/LTL-claim models
(never-line numbering + missing `src_claim`). All three are MISS-only. Nothing
coincidental props up the 17.
