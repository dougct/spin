# Phase 8 — C7 line-fixes review: action plan

Ordered, concrete plan for every finding that is a defect. Three of the five commits
(94e747a, cc3f2b7, c983f80) are faithful and need NO action. Two (462de27, 678ae30) are
NO-HACKS faithfulness defects (HIGH, but MISS-only — the gate stays green and cannot
false-match, so this is not an emergency) plus one doc NIT.

> Constraint reminder: the gate is GREEN today (C7=31). Any faithful re-implementation
> MUST keep ex_6 byte-exact (it currently matches by coincidence; a faithful version must
> match by mechanism) and keep C1-C6 at 78, pan.t/m/b at 36/30/32. Do NOT lower any floor.

---

## P1 (HIGH) — Make the bare condition/assert line faithful to C's `nn` rule (replaces 462de27's shortcut)

**Problem.** `crates/spin-parser/src/stmt.rs:112-113` uses `self.last_line` (last consumed
token) for `Stmt::Expr | Stmt::Assert`. C uses the expression's `nn` origin
(main.c:1337-1356): for `nn(ZN,'c'|ASSERT,expr,ZN)` that is `expr`'s own `nn` line, which
diverges from "last token" for parenthesised tails, ternary tails, `run` (HEAD), and
poll-recv `R` (HEAD). Verified divergences in the review doc.

**Faithful fix (preferred).** Carry the C `nn` origin (`ln`) on expression nodes so a bare
guard/assert can read `expr.nn_line()`:
1. `crates/spin-ast/src/expr.rs` — give `Expr` an origin line (e.g. wrap leaf/op nodes with
   an `ln: u32` field, or add a parallel `Expr::line()` computed from structure). Minimal
   viable: record `ln` on each constructed `Expr` node at parse time.
2. `crates/spin-parser/src/expr.rs` — when building each node, stamp `ln` per C's nn rule:
   * binary `nn(ZN,OP,$1,$3)` → rl-then-ll → the RIGHT operand's line (`rhs` line);
   * prefix `nn(ZN,OP,$2,ZN)` → ll → the operand's line;
   * parenthesised `(expr)→$2` → inner expr's line (NOT the `)`);
   * ternary `(c->a:b)` (spin.y:825-827) → the `:`-else `b`'s line;
   * `run` (spin.y:836 `nn($2,RUN,$5,ZN)`) → s=$2 → the proctype-NAME line (HEAD);
   * poll-recv `R` (spin.y:845/849 `nn($1,'R',$1,$5)`) → s=$1 → the CHANNEL line (HEAD);
   * leaves (CONST/varref/TIMEOUT/…) → their own token line.
3. `crates/spin-parser/src/stmt.rs:112-113` — replace `self.last_line` with the parsed
   expr's `nn` line for `Stmt::Expr(e)` / `Stmt::Assert(e)`; remove `last_line` if it has no
   other use (it was added solely for this in 462de27: lib.rs:94/118/201).

**Lighter alternative (if full Expr-origin is too invasive now):** compute the nn-line by a
small recursive `nn_line(&Expr) -> u32` helper that mirrors the s/rl/ll precedence above,
using per-leaf line info. This still needs leaf lines on `Expr`, so step 1 is unavoidable
for a faithful port; the `last_line` cursor cannot be salvaged.

**Verification.**
* New parser unit tests (`crates/spin-parser/src/tests.rs`) asserting the Step line for:
  multi-line bare binary (`a==1 && b==2` over two lines → 2nd line), parenthesised tail
  (`(a && b\n)` → `b`'s line, NOT `)`), ternary tail (→ else-branch line), bare `run` (→
  proctype-name line), and assert with `)` on its own line (→ leaf line).
* Drive against the C oracle: build each as a one-`if`-guard model, `Src/spin -a m.pml`,
  diff `pan.c src_ln` vs the Rust output (a throwaway `spin_pangen::generate` driver).
  All five must match C.
* `./run-tests.sh` (FUZZ_N=0 ok for iteration; full before landing): ex_6 must STILL match
  (now by mechanism), C1-C6 = 78, C1-C7 ≥ 31, pan.t/m/b 36/30/32, clippy/fmt clean.

---

## P2 (HIGH) — Make the option join/loop-back line use the next option's `::` marker (replaces 678ae30's `first()`)

**Problem.** `crates/spin-flow/src/build.rs:631-635` uses `opts.get(i+1).first().line` (the
next option's first STEP). C numbers a trailing nested `if`/`do`'s `.` join / loop-back via
`lineno` at `if_seq`, which is the next option's `::` MARKER line. They diverge when `::`
and its first statement are on different lines (comment/blank after `::`). Verified.

**Faithful fix.** Carry each AST option's `::`-marker line (the token that opens the option),
not its first statement's line, and use that as the lookahead `nl/nf`:
1. Find where options (`AstSeq`) are produced in the parser (the `if`/`do` option list) and
   record the `::` marker line per option (e.g. an `opt_marker_line: u32` alongside each
   option, or a leading marker pseudo-token). Check `crates/spin-parser/src/stmt.rs`
   `options()`/`if`/`do` parsing for where `::` is consumed.
2. `crates/spin-flow/src/build.rs:631-635` — replace `next.0.first().map(|s| s.line)` with
   the next option's recorded `::`-marker line; keep `end_line/end_file` for the last option.

**Caveat to check first.** Confirm the AST currently retains the `::` marker line anywhere.
If not, step 1 (threading the marker line from the parser) is the bulk of the work. If the
parser already stamps the first step's line == marker line for the corpus, that is exactly
the coincidence to break — do not rely on it.

**Verification.**
* Driven oracle diff on a `do` whose 1st option ends in a nested `if`, with the 2nd `::` on
  its own line then a comment/blank then the statement (the review's `opt2.pml` model):
  C gives the nested-if join the `::` line (8); the Rust must now match (was 10).
* `./run-tests.sh`: ex_6 still matches (its `::` lines == first-statement lines, so the
  byte output is unchanged), C1-C6 = 78, C1-C7 ≥ 31, pan.t/m/b 36/30/32, clippy/fmt clean.

---

## P3 (NIT) — Fix the FLOOR_C7 limiter comment to include `salesman2`

`crates/spin-pangen/tests/panc_section.rs` (the C7 comment, currently ~lines 28-31):
the `src_ln` category lists "salesman1" but `salesman2` (a byte-identical model) also
misses for the same reason. Change "salesman1: …" → "salesman1/2: …". Pure doc; no code,
no floor change. Verify with `cargo test -p spin-pangen --test panc_section` (still green).

---

## Sequencing & notes
* P1 and P2 are independent and can land in either order (P1 in spin-parser/ast, P2 in
  spin-flow + parser marker threading). Each is its own commit; the floor stays at 31
  (these are faithfulness rewrites of already-passing logic, NOT new floor raises — do not
  raise C7 unless a faithful version newly closes additional models, in a separate commit).
* P3 is a trivial standalone doc commit, land anytime.
* If P1/P2 are deferred (they are MISS-only, not gate-breaking), record them explicitly as
  KNOWN faithfulness debts in the C7 limiter comment so they are not mistaken for closed —
  the current comment presents ex_6 as "closed" without noting the mechanism is approximate.

## Not-a-defect (no action)
* 94e747a, cc3f2b7, c983f80 — faithful mechanism ports, ACCEPT, no changes.
* Floor discipline, C1-C6=78, pan.t/m/b — all correct, no action.
