# Adversarial review brief — parse-time inline rearchitecture (M4–M8)

You are an ADVERSARIAL code reviewer for a byte-for-byte C→Rust port of the SPIN 6.5.2
model checker. Your job is to find real defects, not to praise. Review focus, in order:
**Correctness > Simplicity > Elegance > NO HACKS.**

## What was done
The port used to expand Promela `inline` calls in a POST-PARSE isolated re-parse pass.
It was rearchitected to C's REAL mechanism: **parse-time, in-scope expansion** — at an
inline call, the live lexer is redirected into `{ raw_body }` with each formal replaced by
its actual's raw token text, and the body is parsed IN the live parser (live block-scope
counter, symbol table, inline registry). This closed four pre-existing gaps:

- **M4 / W19** (`crates/spin-parser/src/stmt.rs` `inline_call`): a body-declared LOCAL is
  scope-mangled per call site (`_1_1_t`, `_1_2_t`) via the live `bump` `scope_seq` counter
  (C `spinlex.c:1708`). The old `seq_declares_local` bail was deleted.
- **M5 / W22** (`inline_call` + `crates/spin-parser/src/lib.rs` `bump` IArg capture): the
  formal→actual splice uses the RAW captured token text (C `IArg_cont`, `spinlex.c:1965`),
  not AST re-rendering — preserves inner parens (`f((y))`→`(y)=1` rejects) and never
  auto-parenthesizes (`g(a+b)` into `x=p*2` → `x=a+b*2`). An mtype actual renders as its
  decimal value (C's CONST `%d` rule, `spinlex.c:1987`), resolved in the `bump` capture.
- **M6 / W20** (`crates/spin-pangen/src/facts.rs`, `pant.rs`, `pang.rs`; `Program.3`
  side-table): C counts a parse-time-accounted feature in an actual (enabled/get_priority/
  _priority/_last/remote) ONCE per call regardless of body use, additive with the per-use
  count from the expanded body (`spin.y:841`, `spinlex.c:1846-1849`, `main.c:1420/1444`).
  A remote actual also marks the referenced label globally (CHECK2) and interns `_p` in
  the caller's context (VAR_RANGES / `c_splurge`) even for an unused formal — with a
  LABEL-vs-VAR asymmetry (a `:var` actual → empty VAR_RANGES only; an `@label` actual →
  both). Also: the enabled/pc_value-outside-never-claim gen.txt warning (`main.c:1409`)
  was moved to `crates/spin-ast/src/parsewarn.rs` (shared by generator + simulator) and
  extended to scan the call-site actuals.
- **M7**: deleted the obsolete machinery (most of `crates/spin-parser/src/inline.rs`, the
  `Program.3` bail field, the `Stmt::InlineCall` AST variant).
- **M8 / W21**: the declaration-order VIEW falls out of live-syms parsing (a symbol
  declared before the CALL is visible in the body). The undeclared-variable REJECT (symbol
  declared AFTER the call) is deliberately SCOPED — the port lacks C's general
  `undeclared variable` fatal (`spin.y:561`); see the residual note below.

## The diff to review
`git -C /home/dougct/Spin diff ac92521` — this is the entire M4→M8 change vs the M3
byte-for-byte no-op baseline (M4/M5/M6 are commits `57ab57e`/`2f0f40b`/`eaf3f45`; M7/M8
are uncommitted working-tree changes). Read the commit messages for rationale.

## Inviolable rules (flag any violation as a HACK)
- `Src/` is the FROZEN SPIN 6.5.2 C oracle — READ-ONLY. Never edit it. You MAY run
  `./Src/spin -a <model>` / `./Src/spin -n <model>` to verify behavior.
- No corpus-fitting: the port must reproduce C's MECHANISM (cite `Src/<file>:<line>`), not
  hard-code today's corpus outputs. Look for any special-case that only works on the
  current test set.
- Every claim of faithfulness should be checkable against the oracle. If you suspect a
  divergence, CONSTRUCT a model, run `./Src/spin -a` on it, and diff against the port
  (`cargo run -q -p spin-pangen --example dump -- <abs.pml> <outdir>` writes pan.* +
  gen.txt; or use the stagek probes in `crates/spin-pangen/tests/stagek_oracle.rs`).

## Specific things to scrutinize (be adversarial)
1. **M5 comma-split & IArg capture** (`lib.rs` `bump`): C splits actuals on EVERY comma at
   ANY nesting; the port zips `def.params` with the captured slots. Is there a case where
   `iarg_text.len()` mis-aligns with the params (e.g. `run P(a,b)` as an actual, a nested
   inline call as an actual, a char literal)? Does the mtype resolution ever mis-fire for a
   non-mtype name that shadows an mtype?
2. **M6 additive accounting**: is the per-call count ever double-counted with the body's
   per-use count? Consider a USED feature actual (in the expanded body AND in `Program.3`).
   Check `_last` body counting (newly added to `scan_body`) — any model where it now
   over/under-counts vs the oracle? Is `has_priority` from a `get_priority` actual correct?
3. **M6 remote per-caller effects** (`collect_check2`, `body_refs_remote`,
   `proc_makes_remote_label_ref`): the LABEL-vs-VAR asymmetry (VAR_RANGES for both,
   c_splurge only for labels). Is the `ctx` matching (`Program.3` entry's context vs the
   proctype name / `:init:` / never / trace) correct for all unit kinds? A remote actual in
   an `init` or never claim?
4. **M6 `parse_time_warnings` move to spin-ast**: is it byte-identical to the old
   spin-sim version for the simulator (order, warn_nn one-shot, chan-decl)? The added
   `Program.3` scan — could it double-warn (body has the used actual + the call-site scan)?
   Order of the warning relative to `program.2` diagnostics and ltl echoes?
5. **M7 deletions**: was anything deleted that is still reachable? Any behavior change from
   removing `Program.3` / `Stmt::InlineCall` (should be pure no-ops)?
6. **Simplicity/elegance**: is `Program.3` as a context-tagged `Vec<(String, Vec<Expr>)>`
   the right shape? Is preserving it through lowering (claims.rs/forsel.rs) clean? Any
   duplicated logic that should be shared? Any over-complex control flow?

## Output
Produce a numbered list of findings. For each: severity (BLOCKER/MAJOR/MINOR/NIT),
category (correctness/simplicity/elegance/hack), file:line, a concrete failing model or
scenario if it is a correctness bug, and the faithful fix (with the `Src/` citation). If
you find NO real defects, say so explicitly and list what you verified. Do NOT modify any
files — this is a review only. Do NOT run the full `./run-tests.sh` (it is already running
in another process); use targeted `cargo test -p spin-pangen --test stagek_oracle` or
direct oracle diffs instead.
