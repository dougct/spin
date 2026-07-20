# Stage G / C7 review — remediation plan

Source: `plans/spin-rust-migration-phase8-C7-review.md`. Commit `59382f5`.

The batch is **ACCEPT (safe to land as staged)**. No correctness bug blocks landing —
every gap is MISS-only and cannot cause a false match, and the emitted bytes are
byte-faithful (17 golden matches + driven `Src/spin -a` cross-checks). The accepted
findings are documentation accuracy (F1/F2), one optional mechanism-fidelity nit (F3),
and one already-tracked deferral whose comment scope should be widened (F4). The
do-`.`-line (F5) is a flow-crate issue, not a C7 change.

Ordered by priority. None requires touching the C7 *emission* bytes except the
optional F3 and the deferred-mechanism F1 (which belongs to the never-claim sub-plan).

## P1 — F2: correct the limiter list (documentation) — REQUIRED before relying on the comments
The "ALL the do-`.`-line and/or d_step" framing is inaccurate; add the
claim/never-claim category.

* File: `crates/spin-pangen/tests/panc_section.rs`, the `FLOOR_C7` doc comment
  (the two-bullet list of pre-existing limiters).
  - Change: add a third bullet, e.g.
    "* claim / LTL-never proctypes: the never claim's synthetic `_spin_nvr.tmp` line
    numbering and the `short *src_claim;` line (pangen3.c:248) are not yet emitted, so
    claim models miss until the never-claim sub-plan lands."
  - Keep the "Neither/None can cause a false match" guarantee but phrase it over all
    three limiters.
* File: commit message body (for any future amend/rebase) — same three-way list.
* Verification: re-read the comment against the miss categorization
  (do-`.` / d_step / claim). No code change; `cargo test -p spin-pangen --test
  panc_section` still 78/17.

## P2 — F1: `short *src_claim;` for claim proctypes — schedule with the never-claim sub-plan
This is a real missing C7 mechanism but it can only land usefully once the never-claim
`src_ln` numbering also matches (otherwise the claim model still misses earlier). Do
it in the never-claim batch, not this one.

* C oracle: `Src/pangen3.c:248-251` — `if (pid_is_claim(m) && !did_claim) {
  fprintf("short *src_claim;\n"); did_claim++; }`, emitted between `src_file%d` and
  `dumpskip`.
* File: `crates/spin-pangen/src/srcmap.rs`, `SrcMap::dump` — after the `src_file`
  block (line ~66) and before the `reached` block (line ~69), emit `short *src_claim;`
  when the proctype is a claim and it has not yet been emitted in this run.
  - `dump` must learn whether `tn` is a claim and carry a once-flag (C's static
    `did_claim`). Plumb an `is_claim: bool` arg from `putproc` (the proctype already
    knows its kind: `p.b == N_CLAIM` / never) and a `did_claim: &mut bool` (or move the
    flag to the post-loop owner / `Walk`).
  - `pid_is_claim` (C) is true for `N_CLAIM`; mirror via the proc's claim kind in
    `spin-flow`'s `ProcMeta`/proc record.
* Verification: `Src/spin -a Examples/LTL/ltl_always_eventually.pml` golden has
  `short *src_claim;` between `src_file1` and `reached1`. After the never-claim line
  fix + this change, that model should reach the `src_claim` byte; gate it behind the
  never-claim sub-plan's floor raise.

## P3 — F4: widen the d_step deferral comment (documentation; mechanism stays deferred)
The `put_sub` comment frames the d_step deferral as only the first-state net no-op
(1193 + 310). The larger deferred part is the d_step's *inner* generic `.`/break/goto
putskips (putstmnt, pangen2.c:3293), which `dstep.rs` does not hook.

* File: `crates/spin-pangen/src/pant.rs`, the `put_sub` putskip comment (lines
  ~397-403). Add: "The d_step's INNER generic `.`/break/goto putskips (putstmnt
  pangen2.c:3293) are also deferred — `dstep.rs` has no srcmap hook yet — so a d_step's
  `reached` under-marks vs C (MISS-only); tracked with the d_step/dstep sub-plan."
* The actual hook (call `srcmap.putskip(seqno)` for d_step-inner `.`/break/goto in the
  `dstep` putCode/putstmnt port) lands with the d_step sub-plan, not here.
* Verification: `Src/spin -a` on a d_step-goto model — C `reached0` has a `1` at the
  inner goto state (e.g. `{0,0,0,1,0,0,0}`); Rust currently all-zeros there.

## P4 — F3 (OPTIONAL): express `putsrc` as keep-first — mechanism fidelity only
Inert today (unique seqno + DONE ⇒ first==last), but `HashMap::insert` is "keep last"
where C is "keep first".

* File: `crates/spin-pangen/src/srcmap.rs`, `SrcMap::putsrc` (line ~32) — replace
  `self.src.insert(seqno, (line, file))` with
  `self.src.entry(seqno).or_insert((line, file))`.
* This is the only behavioral choice that would matter if the per-proctype unique-seqno
  invariant were ever violated; it makes the code self-document C's "keep first".
* Verification: `cargo test -p spin-pangen` stays green (78/17); no golden change.
  Skip if the team prefers not to churn a proven-inert line.

## Not in scope here (separate batches)
* **F5 do-`.`-line**: fix `crates/spin-flow/src/build.rs:638` so the `do` loop-back
  join `.` gets the `do`'s own line (C `nn` → `lineno` at if_seq reduction,
  flow.c:445/main.c:1354) instead of `next_line`. This is a flow-crate change with its
  own gate impact (raises C1-C7 once landed); it must NOT regress pan.t/m/b. Its own
  batch, as the commit states.
* **Never-claim synthetic line numbering** (`_spin_nvr.tmp`): the precondition for
  F1/P2 to matter on claim models; never-claim sub-plan.

## If you only do one thing
P1 (the limiter-list comment) is the single required edit — it makes the staged gate
honest about *all three* blockers. Everything else is deferrable to the relevant
sub-plan. The C7 emission bytes themselves need no change to land.
