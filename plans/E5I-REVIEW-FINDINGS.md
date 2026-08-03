# E5-I adversarial review — findings (commit `86dd15c`)

Adversarial review of `spin -I` (`repro_src`), run in an isolated worktree against the
tracked oracle, with each "pre-existing" verdict confirmed by rebuilding the PARENT commit
`d5e18d0` and re-running the same model. Every oracle/port invocation ran in a separate
scratch dir (`_spin_nvr.tmp`/`pan.pre` clobbering — see the harness note at the bottom).

**Verdict: nothing in the `86dd15c` diff blocked.** One byte-level defect was attributable
to the new code (F8) and is FIXED in the follow-up commit; everything else is pre-existing
and merely newly *exposed* by `-I`, which walks the flow graph more exhaustively than any
prior mode.

## Verified clean

`-I` 78/78 byte-exact incl. exit codes; `-a` 78/78 across all six `pan.*` + stdout (so the
`CBody.dln` / shared `plunk_inline` change regresses nothing); 300 generator-fuzz models,
300 inline-fuzz models and 480 hand-written label/`unless`/`goto`/`c_code` models with 0
structural mismatches; nested `unless`, `d_step`-in-`atomic`, single-option `do`, `goto`
into a construct, `for`/`select`, `never`/`trace`/`init`, `D_proctype` + `provided` +
`active [N]` + `priority`, embedded C with/without `[prec]` and multi-line bodies, and the
full `-I` precedence matrix. `reprosrc.rs` was judged a faithful line-by-line port with **no
curve-fitting**; the `plunk_inline` sharing is correct for both call sites.

## FIXED in the follow-up commit

* **F8 — extra trailing newline on the `label placed incorrectly` block.** `(a) NEW`, but a
  family bug: `Error::FatalVerbatim`'s payload already ends in C's final `printf` newline and
  all three call sites render it with `println!`, so `-I`, `-d` AND `-a` each emitted 164
  bytes where the oracle emits 163. Fixed once in `Error`'s `Display`; regression probe
  `label_placed_incorrectly_has_no_trailing_blank_line` (red-green verified) covers all three.
* **Wrong citation** in `putstmnt.rs`'s new `plunk_inline` doc ("`how == 1` is the only form
  SPIN uses" — `run.c:452` is a `how == 0` call site). Corrected.
* **Harness** — the review found only 3 of ~7 live-oracle lanes had been isolated, and that
  the new `-I` lane shared its `ifail`/`itot` accumulators with the later claim-injection
  lane (benign today, latent false pass). Both fixed: `-p -g` and `-s -r` now use
  `run_isolated` on both sides, and the `-I` lane uses `rfail`/`rtot`.

## Pre-existing, NOT fixed here — ranked worklist

Each is a real oracle divergence on VALID input unless noted. `(b)` = pre-existing, exposed.

1. **`{ L: do … od }` is FALSELY REJECTED — all three modes.** *Highest severity: a false
   reject is the worst failure mode for a drop-in binary.* `spin-flow/src/build.rs:1895` (and
   the `unless`-operand twin at `:1528`) implements "label placed incorrectly" on the **AST**
   (`body.0.first()` is a `Stmt::Label`), but C checks `has_lab(s->frst, 0)` on the **BUILT**
   sequence (`flow.c:161`). For a `do`, `if_seq` adds the loop-back `.` target UPFRONT
   (`flow.c:445`) so `s->frst` carries no label and C accepts; likewise a `for` (its desugared
   init assignment takes the first slot). An `if` correctly errors in both, because `if_seq`
   adds no upfront target. Reproduced: oracle `-a` → six `pan.*`, exit 0; port → `error: (…:3)
   label L2 placed incorrectly`, no artifacts.
2. **`mov_lab` not modelled** (`flow.c:559-566`): `add_el` inserts a skip and moves only the
   FIRST labtab match (the outermost label) onto it; the port moves all of them.
   `L1: end0: goto L1;` → the port drops the `end0:` line and shifts `stopstate`/`progstate`
   in `pan.c`. The `BOUNDED GAP` note at `build.rs:2105` covers only the both-special case.
3. **`end0: L1: goto end0;` inserts no skip at all** — `is_special_label(name) && matches!
   (inner, Goto|Break)` only fires when the goto is the DIRECT child, so a special outer +
   non-special inner label is missed. `-a` additionally FALSE-REJECTS with `Error: infinite
   goto loop` on a model the oracle compiles.
4. **`loose_ends` never advances a wrapper body's `last` onto a `fix_dest` goto**
   (`flow.c:349-353`): with `atomic { g = 1; M: goto L }` + a remote ref to `M`, the port
   omits the goto and marks the element unreachable in `pan.c`. C's `fix_dest` warning
   `reference to label from inside atomic or d_step (M)` (`flow.c:797`) is also unported.
5. **`preruse` recursion order is reversed** — C is `preruse(rgt); preruse(lft)`
   (`spinlex.c:955`), the port is left-then-right (`putstmnt.rs:915`), so two `c_expr [prec]`
   in one guard emit their `uerror` blocks in the opposite order in `pan.m`.
6. **The `dln` fix stopped one line short**: `no_side_effects` (`spinlex.c:1052`) sets
   `lineno = tmp->dln`, but `spin-parser/src/expr.rs:199` still uses the keyword's line for
   the `c_expr … has side-effects` diagnostic. Worse, C never RESTORES that clobbered
   `lineno`, so every later statement's `src_ln` shifts — also unmodelled, and the port exits
   0 where C exits 1.
7. **`label placed incorrectly` line number**, two sub-cases: nottop 1-5 use the outer
   `Stmt::Label`'s `body_line` (for stacked labels that is the INNER label's line); nottop 6
   uses the label's own line. C prints `s->frst->n->ln`, the labelled STATEMENT's line
   (`flow.c:163`). Also, the single `flow.fatal` slot means the port prints only the last
   report where C prints every non-aborting nottop-6 block.
8. **Never-claim parse-time checks missing** (`main.c:1372-1390`): no `Warning, never claim
   has side-effect`, no `never claim contains i/o stmnts`, no `#define NTIM 1`.
9. **A bare remote-label ref as a statement/guard does not parse**: `never { do :: P[0]@L od }`
   → `spin: expected 'od', found Char('@')`; the oracle accepts (`spin.y:866`).
   `(P[0]@L)` parses, so it is the statement path not routing through `name_or_recv_poll`.
10. **`-Z` prints to stdout**; C writes `pan.pre` and prints nothing (`main.c:1099`).
    Independent of `-I`; also reported as G02 in `AUDIT-UNCLOSED-GAPS.md`.

`(c)` residuals consistent with the documented policy: fatal PRECEDENCE differs when a model
has several errors (both still reject); an empty `{ }` option, where C's yacc `error`
production recovers and dumps with exit 0 while the port aborts (the yacc error-recovery
residual). `-I` + an unwired flag (`-A`/`-e`/`-L`/`-O`) is refused rather than dumping — C
returns at `main.c:1182` before those matter, but refusing is *correct* for `-O` (old scope
rules reach `set_lab`, `flow.c:617`) and for `-v` (`verbose&32` makes `prep_inline` prefix
each `c_code` body with `/* line N file */`, `spinlex.c:1233` — confirmed to change the
oracle's dump); for `-A`/`-e`/`-L` it is a pure drop-in gap tracked in G07.

## Deferred nits (not defects)

* `repro_src` re-implements `generate_with_opts`'s lowering prologue; a pass added to
  `generate` later would silently not apply to `-I`. Extract a `lower_for_flow()` helper.
* The `flow.fatal → Error` mapping is now copy #4 (`reprosrc.rs:223`, `dumptab.rs:205`,
  `lib.rs:381`, `spin-sim/lib.rs:232`). One `Error::from_flow_fatal` would remove it.
* `stagek_oracle.rs` skips all 101 probes with a bare `eprintln!` when `Src/spin` is absent
  (any worktree or fresh clone) even though the tracked `tools/oracle/spin-oracle` is present
  — a silent loss of 101 probes for anyone reviewing in a worktree.

## Harness: why the lanes are now isolated

The oracle WRITES `_spin_nvr.tmp` into its CWD and READS it back for every model with an
`ltl {}` claim (`ltl_list`, `main.c:1205-1219`, gated on `s_trail || analyze || dumptab`), and
writes `pan.pre` there unconditionally. Two oracle processes sharing a CWD therefore corrupt
each other: measured, one extra concurrent `spin-oracle -d` in the repo root takes the `-d`
lane from **0/78 to 62/78 DIFFER**. Separately, `spin-oracle -d Examples/LTL/patterns.pml`
genuinely takes **57.7s** (the oracle rebuilds the Büchi automaton per claim; the port hits
its `/tmp` claim cache and takes 0.12s) against the old `timeout 60` — a 4% margin. Both are
now closed (`run_isolated` + `ORACLE_TIMEOUT`, default 300); verified 0/78 under a deliberate
clobberer.
