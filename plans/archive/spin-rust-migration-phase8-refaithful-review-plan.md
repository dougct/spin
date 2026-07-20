# Phase 8 — Re-faithfulness review: remediation plan

Outcome of the review (see `spin-rust-migration-phase8-refaithful-review.md`):
- **P2 (`bce4973`)**: FAITHFUL — no action.
- **ad14371**: ACCEPT — no action.
- **P1 (`00dd6b9`)**: one finding to address (P1-A) + one low-priority note (P1-B).

---

## Finding P1-A (MEDIUM, latent) — bare poll-recv guard line not faithful

### What
A bare poll-recv guard `ch?[x]` parsed as a statement is routed
`stmt()` -> `varref_led_stmt` -> `recv_stmt` -> `expr_from_varref`
(crates/spin-parser/src/stmt.rs:474-482). `expr_from_varref` builds `Expr::Recv` and runs
`led_loop` but never sets `nn_line`, so the guard's step line is the stale `nn_line` (0 in
isolation) instead of the channel HEAD line that C's `nn($1,'R',$1,$5)` (spin.y:845) stamps.
Driven C oracle: a poll-recv guard with `ch?`@5 and `[x]`@6 -> `src_ln` state = 5 (the head).
Driven Rust parser: bare guard -> 0; poll-recv-as-operand (via `name_or_recv_poll`) -> 2 (ok).

### Why it matters / why it is not urgent
- NO-HACKS: the commit claims to port poll-recv's `s`-HEAD rule; it only did so for the
  operand path, not the reachable guard path. Incomplete mechanism, not a coincidence.
- It does NOT regress any gate today: the walker gates `Expr::Recv {poll}` out
  (pant.rs `expr_supported`), so no model with a poll-recv guard emits C7 and the wrong line
  never reaches pan.c. It becomes observable only when the walker gains poll-recv support.

### Fix (small, localized)
In `crates/spin-parser/src/stmt.rs`, make the statement poll path seed `nn_line` with the
channel head, mirroring `name_or_recv_poll`:

1. `recv_stmt` already receives `chan` after `varref_led_stmt` parsed it. Capture the head
   line in `varref_led_stmt` (it already computes `head_line`) and pass it down, OR set
   `nn_line` from within `expr_from_varref` using a head line captured before consuming `?`.
   Simplest: in `varref_led_stmt`, before the `match`, the `head_line` is in scope; for the
   `Rcv`/`RRcv` arms that lead to a poll expression, set `self.nn_line = head_line` on the
   poll branch. Cleanest single point: at the top of `expr_from_varref`, set
   `self.nn_line = head_line` (thread `head_line` in as a parameter from `varref_led_stmt`,
   which already has it) AFTER building the `Recv` and before/after `led_loop` so an infix
   right operand still overrides it (matching the binary-inherits-rl rule and
   `name_or_recv_poll`'s ordering: set head, then `led_loop`).

2. Mirror the exact ordering used in `name_or_recv_poll`: set `nn_line = head_line`
   immediately before `led_loop(poll, 0)`, so that a bare `ch?[x]` keeps the head line and a
   `ch?[x] && b` is overridden by the right operand (consistent with C, where a containing
   binary's `nn` takes rl).

### Tests
- Add a parser unit test (alongside `guard_line_follows_nn_origin`) pinning:
  - bare poll-recv guard `{\nch?\n[x]\n}` -> 2 (channel head).
  - `{\nch??\n[x]\n}` -> 2.
  - `{\n(ch?\n[x]) && c\n}`-style: right operand line (override), to lock the ordering.
- Optional, when the walker later supports poll-recv: a driven C7 differential on the
  poll-recv guard model used in this review.

### Risk
Minimal. The change only sets `nn_line` on a path that currently leaves it stale, and
`nn_line` is consumed only by bare `Stmt::Expr`/`Stmt::Assert` steps. No gate output changes
today (walker still bails on poll-recv); the only observable effect is the (now-correct)
parser-level step line. fmt/clippy/`./run-tests.sh` should stay green; C1-C7 stays 31.

---

## Note P1-B (LOW) — RemoteLabel line is `head_line`, C uses `lineno` at reduce
C's `rem_lab` (main.c:1419-1431) returns `nn(ZN,EQ,tmp1,tmp3)` whose line resolves to
`lineno` at reduce time (all inner leaves are `nn(ZN,...,ZN,ZN)` -> fall through to `lineno`),
not strictly the proc head. They coincide for single-line `P@L`. Remote-label is unsupported
(walker bails; not parseable as a bare statement guard in Rust). No code change recommended
now; if desired, adjust the `name_or_recv_poll` comment to state the C line is `lineno`, not
the head, for the remote form. Revisit when remote refs are implemented.

---

## If only P2/ad14371 mattered
P2 and ad14371 are clean; were P1-A not present, the conclusion would be "no remediation
needed." P1-A is the single actionable item.
