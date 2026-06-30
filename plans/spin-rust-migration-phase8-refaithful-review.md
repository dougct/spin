# Phase 8 — Re-faithfulness review of the two re-implemented commits

Reviewer: Opus-4.8. Scope: confirm the re-implementations of the two REJECTED commits are
TRULY faithful to C's mechanism (not new coincidences), or find where they still diverge.

Commits reviewed:
- `00dd6b9` — P1: bare condition/assert guard line = the expr's C `nn` origin (replaces 462de27).
- `bce4973` — P2: if/do option join uses the next option's `::` marker line (replaces 678ae30).
- `ad14371` — trivial doc NIT (C7 limiter comment now lists salesman2).

Method: independently derived C's `nn` line for each guard form from `Src/spin.y` +
`Src/main.c:1337-1356` (`nn` = first non-null of s/rl/ll, else `lineno`), then DROVE the C
oracle (`Src/spin -a`, already built) and the Rust generator (`spin_pangen::generate`, via a
throwaway test) on hand-built one-guard models and diffed the `short src_ln0[]` arrays. For
the expression forms the Rust walker still gates out (poll-recv / `len` / probe / remote —
no C7 emitted), I verified at the parser level (`parse_body(src).0[0].line`, the value that
WOULD feed `src_ln` once the walker supports the form). Throwaway test files were deleted.

NOTE on the CLI: `crates/spin-cli` (`target/debug/spin`) is a placeholder that only prints a
version banner — it does NOT generate pan.c. The generator is exercised only through the
`spin_pangen::generate` library entry. (An initial pass that ran `target/debug/spin -a` and
read a stale C-produced pan.c gave a false "match"; all results below are from the library.)

---

## P1 — `Parser::nn_line` (bare guard / assert line = C `nn` origin)

### Derivation of C's nn line per form (spin.y + main.c)
- binary `nn(ZN,OP,$1,$3)` -> rl = right operand line.
- paren `l_par expr r_par {$$=$2}` -> pass-through (inner expr's line; NOT the `)`).
- ternary -> `nn(ZN,'?',$2, nn(ZN,OR,$4,$6))` -> rl(OR) -> rl($6) = ELSE branch.
- `run` `nn($2,RUN,$5,ZN)` -> s = proctype-name HEAD.
- `len`/probe `nn($3,..,$3,ZN)` -> s = varref line.
- bare varref pass-through -> head line.
- poll-recv `nn($1,'R',$1,$5)` -> s = channel HEAD.
- enabled `nn(ZN,ENABLED,$3,ZN)` -> ll = operand line.

### Driven evidence — WALKABLE forms (C7 src_ln, C vs Rust, both EXACT)
All hand-built as `do :: <guard> -> skip :: else od`, guard split across lines.

| case (source layout)                  | C src_ln (guard state) | Rust | match |
|---------------------------------------|------------------------|------|-------|
| `(a &&` / `b)` (a@5,b@6)              | 6 (rl=b)               | 6    | YES   |
| `a ||` / `b ||` / `c` (a@5,b@6,c@7)   | 7 (rl=c)               | 7    | YES   |
| `(c ->` / `t :` / `e)` ternary       | else branch line       | =    | YES   |
| `run Q(` / `)`                        | proctype-name HEAD     | =    | YES   |
| `a[` / `i]` bare indexed varref       | 4 = HEAD (NOT index 5) | 4    | YES   |
| `a[i] &&` / `b` varref-led + infix    | 5 = rl=b (overrides head)| 5  | YES   |
| `assert(a &&` / `b` / `)`             | 4 = b (NOT the `)`@5)  | 4    | YES   |
| `enabled(` / `_pid)`                  | operand line (ll)      | =    | YES   |

Every walkable adversarial case — including the exact ones the old "last token" shortcut got
wrong (parenthesised tail, ternary else, run head, assert before `)`) — now matches C by
mechanism. The `varref_led_stmt` head-seed + `led_loop` override is correct (bare varref =
head; varref + infix = right operand).

### Driven evidence — NON-WALKABLE forms (parser-level Step.line; C oracle for the truth)
The Rust walker bails on poll-recv/`len`/probe/remote (no C7 emitted), so these are checked
at the parser level. C's expected value is from `Src/spin -a` on a walkable poll-recv model.

| case                              | C nn (truth) | Rust Step.line | match |
|-----------------------------------|--------------|----------------|-------|
| `len(` / `q)` bare                 | q line (3)   | 3              | YES   |
| `(len(`/`q) > 0)`                  | rl=0 (3)     | 3              | YES   |
| `full(` / `q)` probe               | q line (3)   | 3              | YES   |
| poll-recv as OPERAND `(ch?`/`[x])` | head (2)     | 2              | YES   |
| **bare poll-recv GUARD `ch?`/`[x]`** | **head (2)** | **0 (stale)**  | **NO** |

C oracle for the bare poll-recv guard (driven, walkable in C): channel `ch?`@5, `[x]`@6 ->
`src_ln0` guard state = **5** (the channel HEAD), confirming `nn($1,'R',$1,$5)` -> s = head.

### FINDING P1-A (MEDIUM, latent) — bare poll-recv guard line is NOT faithful
The commit's `name_or_recv_poll` correctly sets `nn_line = head_line` for a poll-recv parsed
as an EXPRESSION OPERAND. But a bare poll-recv GUARD at statement level does NOT go through
`name_or_recv_poll`: `stmt()` routes a channel name (a `Name`) to `varref_led_stmt` ->
`recv_stmt` -> (when `?[`) `expr_from_varref` (crates/spin-parser/src/stmt.rs:474-482).
`expr_from_varref` builds `Expr::Recv` and calls `led_loop` but **never sets `nn_line`**, so
the bare poll-recv guard takes a stale `nn_line` (0 in isolation), not the channel HEAD line
that C's `nn($1,'R',$1,$5)` stamps.

This is the EXACT case the directive listed ("poll-recv `ch?\n[x]` as a guard") and is the
common, natural form of a poll guard. The operand path is covered; the reachable guard path
is not. The commit message claims "run/poll-recv/varref/remote override to the s-HEAD line",
which is only half-true for poll-recv.

Why it does not currently regress any gate: the Rust walker gates `Expr::Recv {poll}` out
(`pant.rs` `expr_supported`), so no model with a poll-recv guard emits C7, and the wrong line
never reaches pan.c. It is a LATENT mechanism defect: when the walker gains poll-recv
support, this state will be numbered wrong. By the NO-HACKS directive ("port C's mechanism,
not just its output on today's corpus") this is a real, though non-blocking-today, gap. It is
NOT a coincidence-match like the prior rejections — it is an INCOMPLETE port of the very
mechanism this commit claims to have completed.

Recommended fix: in `expr_from_varref`, capture the channel head line before consuming `?`
and set `self.nn_line = head_line` after building the `Recv` (mirroring `name_or_recv_poll`).
Equivalently, have `recv_stmt`/`varref_led_stmt` seed `nn_line = head_line` on the poll path.
Add a parser unit test pinning the bare poll-recv guard line to the channel head.

### Minor latent note (P1-B, LOW) — RemoteLabel line
The commit sets `RemoteLabel`'s line to `head_line`. C's `rem_lab` (main.c:1419-1431) returns
`nn(ZN,EQ,tmp1,tmp3)` whose line resolves (rl->ll->all-null) to **`lineno` at reduce time**,
not strictly the proc HEAD. For a single-line `P@L` these coincide. Remote-label is a
not-yet-supported feature (walker bails; not parseable as a bare statement guard in Rust at
all, since `varref_led_stmt` does not handle `@`), so this is latent and low priority. Worth a
comment correction rather than code change for now.

### Other P1 entry paths — checked, no stale nn_line
The only consumers of `nn_line` are bare `Stmt::Expr`/`Stmt::Assert` steps (step.rs:112-113).
All other expr-headed statements C stamps from their HEAD ($1), which Rust uses `line` for
(assign/send/recv/incr/decr) — consistent with C's `nn($1,...)`. The non-Name-led guard arm
(`stmt()` `_ =>`) and the assert arm both go through `self.expr(0)` which sets `nn_line` in
`nud`. The `varref_led_stmt` `_` arm seeds head + `led_loop`. The ONLY gap is the poll-recv
statement path above.

### P1 unit test sanity-check
`guard_line_follows_nn_origin` (tests.rs) values cross-checked against the C oracle semantics:
binary->rl, paren-tail->inner leaf, ternary->else, run->head, bare `a[\ni]`->head(2 not 3),
assert->b not `)`. All correct. It does NOT cover the bare poll-recv guard (the defect).

**P1 verdict: NOT fully faithful.** The walkable forms are exact ports of C's nn mechanism.
The bare poll-recv guard (a listed adversarial case) is an incomplete port — stale line via
`expr_from_varref` — but latent (walker gates poll-recv out, so no gate regresses today).

---

## P2 — `Step::opt_marker` (option join = next option's `::` marker line)

### Driven evidence (C7 src_ln, C vs Rust)
1st option ends in a nested `if`; 2nd option's `::` on its own line, then a comment, then the
statement — the case that distinguishes the marker line from the first-statement line.

| model                                         | nested-if join state | match |
|-----------------------------------------------|----------------------|-------|
| `::`@6, comment@7, `skip`@8 (split)           | C=6, Rust=6 (MARKER) | YES   |
| `:: skip` both @6 (same-line control)         | C=6, Rust=6          | YES   |
| inline call as 1st step of 2nd option, `::`@7 | C=7, Rust=7 (marker preserved through inline expansion) | YES |

In the split case the join state takes the `::` MARKER line (6), NOT the statement line (8) —
exactly the divergence the prior review flagged (where the old first-statement shortcut gave
the wrong line). In the same-line control both mechanisms agree (6), which is why ex_6 matched
coincidentally before and still matches now. The inline case confirms `opt_marker` is
propagated through `inline.rs` (all four push sites copy `step.opt_marker`).

### Design note
`Step::opt_marker: Option<u32>` is a purpose-specific field on the general `Step`, defaulting
to `None`, meaningful only on an option's first step, set in `options()` and threaded through
inline expansion. An `Opt` struct would be conceptually cleaner but would ripple through the
parser, AST, inline, and flow `build_branch` for a single line-attribution value. The current
minimal field is ACCEPTABLE.

**P2 verdict: FAITHFUL.** Exact port of C's `lineno`-at-`if_seq` mechanism (the next option's
`::` marker line), verified on the split / same-line / inline cases. Pure rewrite of the
rejected logic; no golden/floor change.

---

## ad14371 (doc nit)
Pure comment fix: the C7-limiter comment now lists `salesman2` alongside `salesman1` under the
`src_ln` subtlety category. Confirmed accurate: a corpus scan shows the walked-but-mismatch
set is {patterns, salesman1, salesman2, sat}, and patterns' mismatch is the claim-injection
issue (separate category, as the comment states). ACCEPT.

---

## Regression / floor
`./run-tests.sh` (FUZZ_N=0): fmt clean, clippy clean, 42 test binaries green, sim 78/78, pp
matches, pan.t 36, pan.m 30, pan.b 32, pan.p 78, gen.txt 77, pan.c C1-C6 78/78.
`panc_section`: **C1-C6 = 78, C1-C7 = 31** (floor held; no floor lowered). The new unit tests
`guard_line_follows_nn_origin` and `option_marker_is_the_sep_line` pass. The two faithful
commits are pure rewrites of the rejected logic (diffs touch only mechanism, not goldens/floor).

## Cross-check with gpt-5.5 (reachable; ran successfully)
gpt-5.5 independently drove `Src/spin -a` and `spin_pangen::generate`/`spin_parser` on its own
throwaway adversarial models and INDEPENDENTLY REACHED THE SAME CONCLUSION:
- All walkable P1 cases (||, &&, paren tail, ternary else, run head, indexed varref head,
  assert-before-`)`, enabled operand) match C exactly; full `src_ln0[]` arrays byte-equivalent.
- `len(\nq)`, `full(\nq)`, and parenthesised poll-recv-as-operand `(ch?\n[x])` all match.
- **Bare poll-recv guard `ch?\n[x]`: C=3 (channel head), Rust=0 — DIVERGES.** gpt-5.5 rated
  this HIGH-severity faithfulness and pinpointed the SAME root cause: `varref_led_stmt` ->
  `recv_stmt` -> `expr_from_varref` (stmt.rs:474) builds `Expr::Recv` without setting
  `nn_line` to the consumed varref head.
- P2: FAITHFUL — split nested-`if`/nested-`do` cases drive to the next option's `::` marker
  line (not the statement line); same-line control matches; full arrays match.

Two independent reviews (Opus-4.8 + gpt-5.5) agree exactly: P2 faithful, P1 faithful except
the bare poll-recv guard, which is the one incomplete mechanism (latent — walker gates
poll-recv out today). gpt-5.5 weights it HIGH; this review weights it MEDIUM on the grounds
that it cannot regress any gate until the walker supports poll-recv. Either way it is a real,
agreed-upon gap requiring the fix in the remediation plan.

---

## Overall verdict
- **P2: FAITHFUL** (exact port; driven split/same-line/inline cases all match C).
- **P1: NOT FULLY FAITHFUL** — walkable guard/assert forms are exact ports of C's nn
  mechanism, but the **bare poll-recv guard** is an incomplete port (stale line via
  `expr_from_varref`, should be the channel HEAD per `nn($1,'R',$1,$5)`). Severity MEDIUM,
  latent (the walker gates poll-recv out, so no current gate regresses), but it is a genuine
  mechanism gap in the exact form the directive called out, not a coincidence-match.
- ad14371: ACCEPT (accurate doc fix).
- ex_6 still byte-exact through C7 by mechanism (not coincidence): the split-marker and
  parenthesised/ternary/assert oracle cases confirm the new code follows nn / the `::` marker.
