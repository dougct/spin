# Phase 6 (`spin -pp` pretty-printer) — Remediation Plan

Scope: `crates/spin-pp/src/lib.rs` (~370 lines), its tests
(`crates/spin-pp/tests/corpus_pp.rs`), and example (`crates/spin-pp/examples/pp.rs`).
Oracle of record: `Src/reprosrc.c::pretty_print`/`blip`/`purge`/`doindent` (lines
312-388, 141-285, 287-307, 20-25) driven by `Src/spinlex.c::lex` in `pp_mode`.
Gate: `cargo test -p spin-pp --test corpus_pp` (78/78, byte-for-byte). Verified
**green** at the start of this work.

Correctness here means **byte-for-byte vs `spin -pp`**, where `spin -pp` reads
**stdin** and dispatches to `pretty_print()` only (`Src/main.c:939-942`). The
AST-based reproducer (`repro_seq`/`repro_sub`/`repro_proc`/`repro_src`) is **not**
on the `-pp` path and is irrelevant to Phase 6 — do not port it.

All differentials below were captured by piping the input to `./Src/spin -pp` and
comparing against `./target/debug/examples/pp <file>`.

---

## Scope-level facts established (read before touching anything)

These were verified directly and constrain every fix:

- **`-pp` reads stdin**, not a file argument. (`Src/main.c:939`, and
  `printf ... | ./Src/spin -pp` works; a path arg is ignored.) Relevant to the
  example NIT.
- **The C lexer never emits a raw `!`, `?`, `#`, or `'` token to
  `pretty_print`.** `!`→`SND`/`O_SND`/`NE` (`spinlex.c:1702`), `?`→`RCV`/`R_RCV`
  (`:1703`), `#`→`PREPROC` (`:1538-1543`), `'…'`→`CONST` (`:1561-1572`). The
  Rust lexer matches (`crates/spin-lexer/src/lib.rs:655-670, 177-191, 463`).
  Therefore the C space-rule clauses `c != '!' && lastc != '!'`,
  `c != '#' && lastc != '#'` (`reprosrc.c:352, 355`) are **dead in C too**, and
  the Rust `space_between` correctly omits them. No `Tok::Char('!'/'#'/'?')` ever
  reaches the formatter.
- **`in_c_code`/`in_c_decl` are write-only in `reprosrc.c`** (set in `blip:183-184`,
  reset in `purge:305-306`, **never read**; only `in_decl` is read, at `:328`).
  Rust omits both fields entirely — this is **correct**, not a bug. Do not "fix"
  by adding them. (The review did not flag this; noted here so a future reviewer
  doesn't re-add dead state.)
- **`-pp` keeps `ltl_mode` off**; `ltl {…}` blocks are deferred and replayed as
  *ordinary* tokens, so `[]`→`Char('[')`+`Char(']')`, `<>`→`Lt`+`Gt`. The
  `Always`/`Eventually`/`Until`/… arms in `tok_text` (lib.rs:305-312) are
  **unreachable** in pp; they are defensive. Verified: `ltl q { <> (a -> b) }`
  matches the oracle. (Confirms the in-code comment at lib.rs:303-304.)
- **`<289?>`/`<292?>` are the real yacc token IDs**: `Src/y.tab.h:33`
  `SELECT 289`, `:36 DOTDOT 292`. A non-expanding `select(i:a..b)` and a bare
  `1 .. 2` both reach `blip`'s `default` arm and print `<289?>`/`<292?>` — verified
  against the oracle.

---

## BUGS

### B1 — Preproc branch sets `last`, breaking the `if`/`do` indent rollback  `[gate-risk]`
Review: BUGS #1 (lib.rs:83). **Verdict: REAL bug. Confirmed against the oracle.**
Classification: **bug**, severity **medium** (latent — not in the corpus, so the
gate is green today; affects any model with a `#` line between `if`/`do` and the
next non-`::` token).

**Evidence.**
- C control flow (`reprosrc.c:339-348`): the `PREPROC` branch ends with
  `continue;`, so `lastc = c` (`:385`) is **skipped** — `lastc` keeps its prior
  value across a `#` line.
- The `if`/`do` rollback (`reprosrc.c:322-324`):
  `if ((lastc == IF || lastc == DO) && c != SEP) indent--;` — fires when the
  token *after* `if`/`do` is not `::`.
- Rust (`crates/spin-pp/src/lib.rs:84-93`) sets `last = c;` before `continue;`,
  so after a `#` line `last == Tok::Preproc(..)`, and the rollback at lib.rs:54
  cannot fire.

**Confirmed divergence** (input → oracle vs rust):
```
init {
  if
#define X 1
  x = 1
  fi
}
```
Oracle prints `x = 1` at **column 0** (rollback fired: `lastc` stayed `IF`).
Rust prints `   x = 1` (3-space indent: rollback skipped). Same divergence for
`do`, for multiple statements after the `#` line, and for two consecutive `#`
lines. The `:: x = 1` case (token after `#` *is* `::`) matches both ways
(no rollback), so the fix must not over-trigger.

**Fix.** In the Preproc branch (lib.rs:84-93) delete the single line `last = c;`
so it mirrors C's `continue` that bypasses `lastc = c`:
```rust
if let Tok::Preproc(s) = &c {
    let oi = self.indent;
    self.purge();
    self.buf.push_str(s);
    self.indent = 0;
    self.purge();
    self.indent = oi;
    continue;            // <-- no `last = c;` (matches reprosrc.c:347)
}
```
Reasoning about correctness: with `last` preserved, the first real token after the
`#` line(s) re-enters the rollback check with `last==If/Do`; it fires once, then
`last` is updated to that token at lib.rs:116. Identical to C, which evaluates
`lastc==IF/DO` on the same first post-`#` token. A leading `#` (last==Eof) is
unaffected (Eof is neither If nor Do).

**Test strategy (TDD red→green).** Add a unit test in `crates/spin-pp/src/lib.rs`
`mod tests`, exact-match (capture expected with
`printf '<input>' | ./Src/spin -pp`):
- `preproc_after_if_rolls_back_indent`:
  input `"init {\n  if\n#define X 1\n  x = 1\n  fi\n}\n"`,
  expected (column-0 `x = 1`, trailing space after `fi `):
  ```
  init
  {
     if
  #define X 1
  x = 1
  fi 
  }
  ```
- `preproc_after_if_then_sep_no_rollback`:
  input `"init {\n  if\n#define X 1\n  :: x = 1\n  fi\n}\n"`,
  expected keeps `:: x = 1` indented (verified: matches both pre/post fix) — guards
  against over-correcting.
Write both as RED first (the first fails today), apply the one-line fix, confirm
GREEN.

**Risk & validation. `[gate-risk]`** (emitted-byte path). Re-run
`cargo test -p spin-pp` (unit + corpus). The corpus has no `#`-after-`if/do`
model, so the gate should stay 78/78; the new unit test is the real proof. If any
corpus model regresses, it would reveal an unmodeled interaction — investigate
before proceeding.

---

### B2 — Corpus gate is a loose floor and swallows errors  `[gate-safe]`
Review: BUGS #2 (corpus_pp.rs:33). **Verdict: REAL. Confirmed by reading the test.**
Classification: **bug** (test quality / regression-detection gap), severity
**medium** (today exact because corpus size == FLOOR == 78, but silently degrades
as goldens are added; `unwrap_or_default()` lets a panic-worthy I/O failure or
formatter error masquerade as an empty match).

**Evidence** (`crates/spin-pp/tests/corpus_pp.rs`):
- `:10` `const FLOOR: usize = 78;`
- `:31-32` `unwrap_or_default()` on both golden and source reads.
- `:33` `spin_pp::pretty_print(&src).unwrap_or_default() == golden` — turns an
  `Err` (unreachable today, see S4) and a missing/empty golden into `""`, which
  matches an empty golden.
- `:38` `assert!(ok >= FLOOR …)` — passes if *any* 78 of N match.

**Fix.** Make the gate exact and loud:
- Replace the floor assertion with `assert_eq!(ok, total)` *and* keep a lower
  bound `assert!(total >= FLOOR, "corpus shrank: {total} < {FLOOR}")` so deleting
  goldens also fails.
- Replace `unwrap_or_default()` with `.expect(...)` carrying the path for golden
  and source reads.
- Replace `pretty_print(&src).unwrap_or_default()` with an explicit
  `.expect("pretty_print")` (or, after S4, drop the `Result` and call directly).
  Print a per-model diff hint on mismatch (first differing line) to make future
  failures debuggable.

**Test strategy.** This *is* a test; validation is that it still reports 78/78 and
`ok == total`. No new ProMeLa input needed.

**Risk & validation. `[gate-safe]`** (test-only; no emitted-byte change). Re-run
`cargo test -p spin-pp --test corpus_pp`; confirm it still passes and that the
printed line reads `pp corpus: 78/78 match`.

---

## SIMPLICITY

### S1 — `purge` mutates `self.indent` to outdent `::` lines  `[gate-risk]`
Review: SIMPLICITY (lib.rs:131). **Verdict: REAL observation; refactor is
behavior-preserving.** Classification: **simplification/readability**, severity
**low**.

**Evidence.** C `purge` (`reprosrc.c:292-300`) does `indent--; doindent(); indent++`
for a `::`-prefixed line — net change to `indent` is **zero**. Rust mirrors this
(lib.rs:135-143). Computing `effective = self.indent - 1` for `::` lines (else
`self.indent`) and emitting that many indents, *without* touching `self.indent`,
yields identical bytes and identical final `indent`. Equivalent.

**Fix.** Add `fn indent_n(&mut self, n: i32)` (the loop body of `indent`), then in
`purge`:
```rust
if !self.buf.ends_with(':') {
    let n = if self.buf.starts_with("::") { self.indent - 1 } else { self.indent };
    self.indent_n(n);
}
```
Keep a comment noting the C net-zero equivalence so nobody "simplifies" it back to
a mutation, and keep `indent()` (used by the Preproc path indirectly) or replace
its body with `self.indent_n(self.indent)`.

**Test strategy.** No new behavior; covered by the corpus + the existing
`proctype_if_with_indent_and_spacing` unit test (which exercises `::` outdent).
Optionally add a 2-line assertion that two `::` options under nested `if` indent
correctly (already implied by corpus).

**Risk & validation. `[gate-risk]`** (emitted-byte path, even if equivalent).
Re-run full `cargo test -p spin-pp`.

### S2 — `space_between` is a wall of negative conditions  `[gate-risk]`
Review: SIMPLICITY (lib.rs:164). **Verdict: REAL; faithful to C; refactor optional.**
Classification: **readability**, severity **low**.

**Evidence.** `space_between` (lib.rs:164-199) is a 1:1 port of the giant
`if (...) strcat(buf," ")` in `reprosrc.c:350-368`. It is correct (verified across
many operator/adjacency differentials: `->`, `!`/`?`/`!!`/`??`, `.`, `@`,
`[ ]`, `< >`, `( )`, `//`, `do/od/if/fi/::`). The only real readability risk is
that a future token addition is mis-slotted.

**Fix (optional).** Split into named helpers mapping to the C clause groups:
`no_space_before(c)` (`: ; , ( -> ! ? !! ?? do od if fi ::`),
`no_space_after(last)` (`-> ! ? !! ??`), and `no_space_pair(last, c)`
(`. .`, `@ @`, `[ ]`, `< >`, `( )`, `/ /`). Add a comment that `Snd` is the C `SND`
(send **and** boolean `!`), `Rcv` the C `RCV`, etc., and that the raw `'!'`/`'#'`
C clauses are intentionally absent (the lexer never produces them — see
"Scope-level facts"). Preserve evaluation order exactly; do not let an early
`return true` slip in.

**Test strategy.** Behavior-preserving; the corpus is the guard. Optionally add a
small exact-match unit test pinning `c!1,2 ; c?x` → `c!1,2;` adjacency and
`a[0]`/`x.y`/`P@l` spacing, anchored to oracle output.

**Risk & validation. `[gate-risk]`.** Re-run full `cargo test -p spin-pp`.

### S3 — `tok_text` allocates a `String` per token  `[gate-risk]`
Review: SIMPLICITY (lib.rs:201). **Verdict: REAL but low value.** Classification:
**nit/perf**, severity **very low**.

**Evidence.** `tok_text` returns `String` (lib.rs:202), allocating even for static
spellings. Performance is irrelevant at this scale; the only concern is clarity.

**Fix (optional, low priority).** Return `Cow<'static, str>` (borrow static
spellings, own only `Name`/`Preproc`/`Str`/`Const`/`Char`/types/`Xu`), **or** write
straight into `self.buf` from `blip`. The `Cow` change touches only the function
body; keep `blip` calling `self.buf.push_str(&tok_text(t))`.

**Test strategy.** Behavior-preserving; corpus is the guard.

**Risk & validation. `[gate-risk]`** (every spelling flows through it). Re-run full
`cargo test -p spin-pp`. **Recommend deferring** — see "Findings not worth doing".

### S4 — `pretty_print` returns `Result<String, String>` with an unreachable `Err`
Review: SIMPLICITY (lib.rs:17). **Verdict: REAL.** Classification: **API
simplification / readability**, severity **low**. `[gate-safe]`-ish but touches the
public signature.

**Evidence.** `run` (lib.rs:32-120) converts a lexer error into oracle-formatted
*output* and returns `Ok(...)` (lib.rs:41-45); the only other return is
`Ok(std::mem::take(...))` (lib.rs:119). The `Err` arm is **unreachable**, yet
callers (corpus test, example) carry `.unwrap()`/`match Err`.

**Fix.** Change the crate API to `pub fn pretty_print(src: &str) -> String` and
`fn run(&mut self, src: &str) -> String` (lexer errors are part of the returned
oracle text, by design). Update the two call sites:
`crates/spin-pp/tests/corpus_pp.rs:33` (drops `unwrap_or_default`/`expect`) and
`crates/spin-pp/examples/pp.rs:4-7` (drops the `match`). If preserving the
signature is preferred for caller stability, instead add a doc line stating the
`Err` is unreachable and lexer errors are emitted as output — but removing it is
cleaner and these are the only two callers.

**Test strategy.** No behavior change. Re-run `cargo test -p spin-pp`. Note this
interacts with B2 (the test's `pretty_print(...).unwrap_or_default()` line) — do
**B2 and S4 together** to avoid churning the same line twice.

**Risk & validation.** `[gate-safe]` for output bytes; mechanical signature change.
Re-run `cargo test -p spin-pp` and `cargo build -p spin-pp --example pp`.

---

## READABILITY (comments / naming — all `[gate-safe]` unless predicates extracted)

### R1 — Comment "c_code-style `if`" overstates the rule (lib.rs:52)
**Verdict: REAL.** The condition (lib.rs:54) undoes the optimistic indent for *any*
non-`::` token right after `if`/`do`, matching `reprosrc.c:322-324`. Reword to:
"`if`/`do` optimistically raise indent (lib.rs:108); if the very next token is not
`::` (an option separator), this was a c_code-style guard with no options, so undo
the raise — mirrors `reprosrc.c:322`." **Add the B1 nuance**: a `#` line does not
reset `last`, so the rollback still considers the pre-`#` `if`/`do`. Severity: low.
`[gate-safe]` (comment only). Pairs with B1.

### R2 — Main loop phases unnamed (lib.rs:58)
**Verdict: REAL, faithful.** Add phase comments mapping each block to the
`reprosrc.c::pretty_print` paragraph it ports (rollback `:322`; new-line tokens
`:325-330`; inline-`{` `:332-337`; PREPROC `:339-348`; spacing `:350-368`;
close-block `:370-373`; `blip` `:374`; open-block `:376-379`; end-of-line flush
`:381-384`). **Prefer comments over extracting predicates** (predicate extraction
risks reordering a flush across `blip` and is `[gate-risk]`). Severity: low.
`[gate-safe]` if comments only.

### R3 — Magic `<292?>`/`<289?>` token IDs (lib.rs:282-285)
**Verdict: REAL.** Introduce `const C_SELECT_TOKEN_ID: i32 = 289;` and
`const C_DOTDOT_TOKEN_ID: i32 = 292;` (cite `Src/y.tab.h:33,36`) and format the
strings, or expand the comment to name the source. Verified these IDs are correct
and reachable (see Scope-level facts). Severity: low. `[gate-safe]`.

### R4 — `Trace | Notrace => "trace"` quirk (lib.rs:274)
**Verdict: REAL, and the existing comment is good.** Keep it; optionally add a
back-reference `reprosrc.c:278 (case TRACE)` so it is not "fixed" to print
`notrace`. The Rust lexer splits `trace`/`notrace` into two `Tok`s
(`spin-lexer/src/token.rs:101-104`) but C has one `TRACE` token → `"trace"`;
mapping both to `"trace"` is exactly right. Severity: low. `[gate-safe]`.

---

## NITS

### N1 — `#![allow(dead_code)]` (lib.rs:11)  `[gate-safe]`
**Verdict: REAL — and removing it is safe.** Verified by scratch-compiling the lib
without the attribute: **zero warnings**. (The defensive LTL match arms are arms,
not items, so they don't warn; the `BIT…XS` imports are all used in `tok_text`.)
Remove the line. Severity: very low. Re-run `cargo build -p spin-pp` (and
`cargo test`) to confirm no warnings appear.

### N2 — `timeout_is_parenthesised` uses `contains` (lib.rs:359)  `[gate-safe]`
**Verdict: REAL.** Make it exact. Captured oracle output (note the trailing space
after `od `):
```
init
{
   do
   ::( (timeout) )->break
   od 
}
```
Replace the `assert!(...contains(...))` with `assert_eq!(pretty_print(src), "init\n{\n   do\n   ::( (timeout) )->break\n   od \n}\n")`. Severity: very low. Re-run
`cargo test -p spin-pp`.

### N3 — `examples/pp.rs` takes a path; `spin -pp` reads stdin (examples/pp.rs:2)  `[gate-safe]`
**Verdict: REAL.** Verified `spin -pp` reads stdin (`Src/main.c:939`; a path arg is
ignored). Make the example read stdin by default, accepting an optional path for
convenience, so it faithfully mirrors `spin -pp`:
```rust
fn main() {
    let src = match std::env::args().nth(1) {
        Some(p) => std::fs::read_to_string(p).unwrap_or_default(),
        None => { use std::io::Read; let mut s = String::new();
                  std::io::stdin().read_to_string(&mut s).ok(); s }
    };
    print!("{}", spin_pp::pretty_print(&src)); // after S4; else .unwrap()
}
```
Severity: very low. Re-run `cargo build -p spin-pp --example pp` and spot-check
`printf '...' | ./target/debug/examples/pp` vs `./Src/spin -pp`.

---

## Findings the review MISSED

1. **`in_c_code`/`in_c_decl` are write-only dead state in C** (verified
   `reprosrc.c` greps). Rust's omission is correct — document it (see Scope-level
   facts) so it isn't "restored" during the `purge` refactor (S1) when porting the
   C `purge`'s three resets. **No action needed beyond a comment.**

2. **Lexer error-message format mismatch for `string not terminated`** — a REAL
   divergence, but **out of Phase 6 scope** (it lives in `crates/spin-lexer/src/lib.rs`
   `read_string`, line ~521, not in spin-pp). Evidence: input
   `init { printf("hi }` →
   - oracle: `... Error: string not terminated near '"hi }'`
     (C `fatal("string not terminated", yytext)`, `spinlex.c:1550`)
   - rust: `... Error: string not terminated at line 1`.
   The other two error classes the corpus exercises — `character quote missing: '`
   and `ltl definition not terminated near '...'` — **do** match the oracle (corpus
   is green). Because (a) it's in the lexer crate, (b) the task forbids modifying
   source outside scope and scopes work to spin-pp, and (c) no corpus model
   triggers it, this is **NOT a Phase 6 task**. Recommend filing it as a separate
   spin-lexer fidelity item: change `read_string`'s error to
   `format!("string not terminated near '\"{partial}\"'")` and add a lexer-level
   test. **Flagged, not actioned, in this plan.**

3. **The `if`/`do` rollback fires for the token after `#` because of `last`
   preservation** — this is the *mechanism* behind B1 and is the subtle interaction
   the review's R1 comment should capture (it correctly hinted at this but did not
   prove the column-0 effect; proven here).

4. **Nested constructs, `atomic`/`d_step`/`unless`, `for`, `select` (both
   expand-and-not), labels, `provided`, ternary `(a->b:c)`, char literals,
   `c_code`/`c_decl`/`c_state` bodies, comments, leading/embedded `#` lines** were
   all differential-tested and **match the oracle** today. No defects there; the
   port is faithful. Nothing to do — recorded so the plan's "untouched" claim is
   evidence-backed, not assumed.

---

## Findings NOT worth doing

- **S3 (`Cow`/in-place `tok_text`)** — pure micro-optimization with `[gate-risk]`
  and negligible clarity gain over the current single-allocation form. Defer
  indefinitely unless the function is being touched for another reason.
- **S2 predicate extraction** — the *comment* improvement is worth it; the
  structural extraction is `[gate-risk]` for near-zero benefit on a stable,
  verified function. Do the comment, skip the extraction unless a new token is
  actually being added.
- **R2 predicate extraction** — do comments only; skip predicates (flush-ordering
  risk).
- **Lexer `string not terminated` fix** — real, but out of Phase 6 scope (see
  Missed #2). File separately.

---

## Recommended EXECUTION ORDER (lowest-risk-highest-value first)

1. **N1** remove `#![allow(dead_code)]` — `[gate-safe]`, zero-warning verified;
   tightens the crate immediately.
2. **R3, R4, R1, R2** comment/naming fixes — `[gate-safe]`, no byte risk, improve
   auditability (R1 also documents the B1 nuance before the code change).
3. **N2** exact `timeout` unit test; **N3** stdin example — `[gate-safe]`, small,
   align tests/example with `spin -pp` reality.
4. **B2 + S4 together** — tighten the corpus gate to `ok == total` and drop the
   unreachable `Result`, updating both call sites in one pass (they touch the same
   line). `[gate-safe]` for output bytes; this *strengthens* the safety net before
   the byte-affecting change in step 6.
5. **B1** — the only real correctness bug. RED the two new unit tests
   (`preproc_after_if_rolls_back_indent`, `preproc_after_if_then_sep_no_rollback`),
   delete `last = c;` from the Preproc branch, GREEN. `[gate-risk]`; re-run full
   `cargo test -p spin-pp`. Highest value but done after the gate is tightened
   (step 4) so a regression cannot hide.
6. **S1** `purge` `effective_indent` refactor — `[gate-risk]`, behavior-preserving;
   re-run full suite. Optional cleanup, lowest urgency.
7. **S2 comments / S3** — optional; defer S3.

After every `[gate-risk]` step (B1, S1, and S2/S3 if attempted): run
`cargo test -p spin-pp` and confirm the corpus prints `78/78` (with B2 applied,
`ok == total`). Run `arc lint` before producing any diff (per repo workflow).
Do not commit (per task constraints).

## Sign-off checklist
- [ ] `cargo test -p spin-pp` green (unit + corpus, `ok == total`, `total >= 78`)
- [ ] New unit tests for B1 pass; the `:: ` non-rollback case still passes
- [ ] `cargo build -p spin-pp` emits **no warnings** (after N1)
- [ ] `cargo build -p spin-pp --example pp`; spot-check `printf … | examples/pp`
      == `printf … | ./Src/spin -pp` on the B1 inputs
- [ ] No source/tests/goldens/oracle changed outside `crates/spin-pp/`
