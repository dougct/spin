# Phase 3 (`crates/spin-lexer`) — Remediation Plan

Critically-vetted response to `PHASE3_REVIEW.md`. Every finding below was
independently re-verified against the actual Rust source (`lib.rs`,
`preprocess.rs`, `token.rs`), against the C oracle scanner (`Src/spinlex.c`), and
— for every behavioral claim — by running the frozen oracle (`tools/oracle/
spin-oracle -pp < model`, which reads the model on STDIN) and a throwaway Rust
probe against the live crate. Findings are marked **real / partial / wrong** with
evidence. Nothing in the source/tests/goldens/oracle was modified.

## Ground truth established up front (read before executing anything)

These facts were measured and they constrain every fix below.

1. **Baseline is green.** `cargo test -p spin-lexer` passes (`tests.rs` 12/12,
   `corpus_lex` 3/3). The three transitive gates are also green right now:
   `corpus_parse` (ratchet), `corpus_pp` (78/78), `corpus_sim` (78/78). Any fix
   must keep all four green.

2. **`corpus_pp` drives the lexer with `pp_mode = true`** (`crates/spin-pp/
   src/lib.rs:34`) over **raw** source (no cpp), via `lx.pull()` in a loop
   (`spin-pp/src/lib.rs:39`). So the `pp_mode` code path *is* on a live gate — but
   `#` lines in the corpus are ordinary `#define`/`#include`/`#if`, never wedged
   between `(` and `timeout`. This is decisive for B1's reachability/value.

3. **`corpus_parse` and `corpus_sim` drive the lexer in the NON-pp path** over
   **cpp-preprocessed** source (`spin_lexer::preprocess` → `spin_parser::
   parse_program`). cpp output contains only clean `# <n> "<abs-path>"` markers —
   never malformed directives, never `#ident`, never NUL bytes. This is decisive
   for B4 and B6 reachability.

4. **`Token.file` IS observable downstream.** It is read at
   `crates/spin-parser/src/lib.rs:145`, threaded through
   `crates/spin-parser/src/inline.rs:58,67,73`, and printed by the simulator in
   every process state line: `crates/spin-sim/src/sim.rs:1685` emits
   `{file}:{line} (state N)`. The `corpus_sim` gate canonicalizes the model path
   (`corpus_sim.rs:49`) to compare. **Measured:** the oracle prints the
   *absolute* path (e.g. `/tmp/abp_test.pml:35`) in sim state lines. Therefore the
   `std::fs::canonicalize(path)` in `skip_hash_line` (`lib.rs:447`) is **currently
   load-bearing and CORRECT** — it is what makes sim filenames match. This refutes
   the framing of B6 (see B6).

5. **The pp corpus ALREADY exercises lexer error paths.** 6 corpus models cause
   the oracle to error and the gate reproduces the exact text:
   - `character quote missing: '` — `Examples/life.pml`, `Examples/Exercises/
     ex_6.pml`, `Examples/Exercises/ex_3b.pml`, `Examples/werkplaats.pml` (a `'`
     in `//`-text or a URL — Spin has no `//` comments).
   - `ltl definition not terminated near '...'` — `Examples/LTL/mobile1.pml`,
     `Examples/LTL/mobile2.pml` (a `$ spin -a ...` line *inside a `/* */`
     comment*; C scans `$...$` even in comments).
   spin-pp turns a lex `Err(msg)` into `spin: nofilename:<line>, Error: <msg>`
   (`spin-pp/src/lib.rs:41-43`). **Consequence:** the comment-scanner rewrite (B2)
   is genuinely `[gate-risk]` — it must reproduce all 6 of these byte-for-byte,
   especially the two `$`-in-comment cases that the current `skip_block_comment`
   `$` branch handles.

6. **No oracle "token dump" exists.** Error/edge behaviors not present in the
   corpus are unexercised by the gates and can only be pinned with targeted
   `tests.rs` unit assertions whose *expected* value is captured mechanically
   from `spin-oracle -pp`. A divergence that the corpus does not contain (B4, B5,
   the non-pp half of B6) is real but **edge-only**; do not invent synthetic
   non-oracle expectations.

---

# BUGS

## B1 — `pp_mode` token return does not update `last_tok`; breaks the `timeout` rewrite after a `#` line — REAL, MEDIUM

**Review claim:** the `pp_mode` `Tok::Preproc` return (`lib.rs:181`) never sets
`last_tok`, unlike C `lex()` which does `last_token = PREPROC` before
`pre_proc()` (`spinlex.c:1538-1542`); because the `timeout` rewrite keys off
`last_token != '('` (`spinlex.c:1595-1602`), a `#` line between `(` and `timeout`
makes the oracle wrap `timeout` but the port does not.

**Independent verification — REAL, confirmed against the oracle and the live
crate.**

- C: `case '#': ... if (pp_mode) { last_token = PREPROC; return pre_proc(); }`
  (`spinlex.c:1540-1542`). So after a preproc line, `last_token` is `PREPROC`,
  not `'('`.
- Rust: the `pp_mode` arm (`lib.rs:177-189`) returns the `Preproc` token directly
  from inside the inner `loop`, **bypassing** the single `self.last_tok = ...`
  assignment at `lib.rs:228`. `last_tok` keeps whatever it was (`Char('(')`).
- **Measured (oracle, `-pp`)** on `init { (\n#define X 1\ntimeout ) }`:
  ```
     (
  #define X 1
     ( (timeout) ) )
  ```
  i.e. `timeout` IS wrapped into `( timeout )` after the `#` line.
- **Measured (Rust probe, `pp_mode=true`)** on the same input:
  `[Init, '{', '(', Preproc("#define X 1"), Timeout, ')', '}']` — bare `Timeout`,
  **not wrapped**. Divergence confirmed. (Without the `#` line both agree:
  `( (timeout) )`.)

**Classify:** real bug (accept/rewrite divergence on the live `pp_mode`/`corpus_pp`
path), **severity MEDIUM**. Not corpus-reachable today (no corpus model puts a `#`
between `(` and `timeout`), but it is a defect in the *exact code path the pp gate
runs*, trivially reproducible, and the highest-value bug here.

**Fix approach:** before returning the `Preproc` token (`lib.rs:181-188`), set
`self.last_tok = Tok::Preproc(...)` (any non-`Char('(')` value faithful to C's
`PREPROC`; the cleanest is to set it to the token actually being returned). The
robust form is to route *all* token returns through one finalizer — see **S1**,
which this bug motivates. Do **not** also set it on the EOF path (C returns raw
`EOF` without touching `last_token`).

**Test strategy (oracle-anchored; not in the corpus):**
- Capture expected oracle output: `spin-oracle -pp < f` for
  `init { (\n#define X 1\ntimeout ) }\n` (the `( (timeout) )`-after-`#` form
  above). This is stable.
- TDD red→green: add a `tests.rs` unit test that lexes that input with
  `pp_mode = true` and asserts the token stream contains `Char('('), Timeout,
  Char(')')` (the wrap) immediately after the `Preproc` token — red before the
  fix, green after. Also add an end-to-end `spin-pp` assertion (in `spin-pp`'s
  own tests, not `tests.rs`) pinning the captured oracle string.
- Do NOT add this to the pp golden corpus directory (it is a synthetic edge, not
  a model file); pin it as a unit assertion.

**Risk & validation:** `[gate-risk]` — touches token emission state on the pp
path. Re-run `cargo test -p spin-lexer` and `cargo test -p spin-pp --test
corpus_pp` (78/78 must hold). The fix only *adds* a `last_tok` update on a path
that currently sets nothing, so no corpus model can regress.

---

## B2 — `skip_block_comment` is not equivalent to C's `in_comment` mode — REAL, MEDIUM-HIGH

**Review claim:** C still runs the string / `$`-string / char-literal cases while
`in_comment` is set, and only `ValToken`/`SymToken` drop the resulting token
(`spinlex.c:68-80,1547-1572,1689-1695`); the Rust comment scanner only
special-cases `$`, so it accepts an unterminated string inside a comment that the
oracle fatals on, and it can close a comment at `*/` inside a quoted string where
C would consume it as string text.

**Independent verification — REAL; both directions confirmed against the oracle.**

C does *not* have a dedicated comment scanner. On `/*` it sets the global
`in_comment=1` and `goto again` (`spinlex.c:1690-1692`); the main `lex()` loop
then keeps tokenizing — strings (`1547`), `$`-strings (`1554`), char literals
(`1561`), operators — and the `ValToken`/`SymToken` macros `goto again` (discard)
while `in_comment` is set (`spinlex.c:68,75`). `*/` is recognized only as a
standalone `*` followed by `/`, which clears `in_comment` (`1693-1695`). The Rust
`skip_block_comment` (`lib.rs:379-408`) instead scans raw chars, handling only
`\n`, `*/`, and `$`. Measured divergences:

- **Unterminated `"` inside a comment** — `init { /* "unterminated\n */ skip }`:
  oracle **fatals** `string not terminated near '"unterminated'` (exit 1); Rust
  **accepts** → `[Init, '{', Const(1), '}']`. (C runs the string case inside the
  comment; `getword(notquote)` hits the newline and the `Getchar() != '"'` fatal
  fires regardless of `in_comment`.)
- **`*/` inside a quoted string within a comment** — `init { /* "a*/b" */ skip }`:
  oracle **accepts** → `1` (the `*/` is string text, comment continues to the real
  `*/`); Rust **errors** `string not terminated at line 1` (it closed the comment
  early at the first `*/`, then tried to lex `b" */ skip` and the `"` opened an
  unterminated string). Opposite direction.
- **Char-literal scan consuming the `*/`** — `init { /* x '*/ skip }`: oracle
  outputs only `init {` and stops (the `'` consumed `*` then `/` as the char body,
  the comment never closed, EOF reached in-comment so `skip }` is swallowed); Rust
  → `[Init, '{', Const(1), '}']` (it ignored the `'` and closed at `*/`). This is
  the cleanest concrete divergence and the review did not anchor it.

**Classify:** real bug (comment-model mismatch, both directions), **severity
MEDIUM-HIGH**. Not corpus-reachable in these exact forms, BUT the *same machinery*
is what reproduces the 6 green error goldens (Ground Truth #5) — so any rewrite is
`[gate-risk]` and must preserve mobile1/mobile2 (`$`-in-comment →
`ltl definition not terminated`) and the four `character quote missing` cases.

**Fix approach (faithful):** replace `skip_block_comment` with a comment-mode
that mirrors C: while in comment, run the *same* per-char dispatch as the normal
scanner for `"` (run `read_string`-equivalent, propagating its
`string-not-terminated` error), `$` (the existing behavior — keep it), `'`
(char-literal-equivalent **with the `in_comment` exception**, see Missed-1), and
`*` followed by `/` to exit; everything else is discarded. The lowest-risk
structure is to add an `in_comment: bool` field and let `next_tok`/`classify`
honor it (token results discarded), which most closely matches C and naturally
makes the string/char paths run inside comments. A localized rewrite of
`skip_block_comment` that *calls* `read_string`/the char-literal helper for `"`/`'`
is acceptable too, but must reproduce the exact `*/`-inside-string and
char-eats-`*/` semantics above.

**Test strategy (oracle-anchored):**
- Capture the four behaviors above with `spin-oracle -pp` (already captured here:
  unterminated-`"`-in-comment → error; `*/`-in-string-in-comment → `1`;
  `'`-eats-`*/` → `init {` only; and the existing `$`-in-comment → `ltl definition
  not terminated`).
- TDD red→green in `tests.rs`: one unit test per case asserting the exact
  `lex(...)` `Ok(tokens)` / `Err(msg)` shape. The `$`-in-comment and `"`-in-comment
  errors must match the message strings the oracle prints (so spin-pp's
  `nofilename:N, Error:` wrapper stays byte-identical).
- **Crucial regression check:** after the rewrite, re-run `corpus_pp` and confirm
  all 6 error goldens still match (mobile1/mobile2 are the canaries).

**Risk & validation:** `[gate-risk]` (high). Re-run `cargo test -p spin-lexer`,
`corpus_lex`, **`corpus_pp` (78/78, watch the 6 error models)**, and
`corpus_parse`. 60 corpus models contain block comments, so the happy-path is
well covered; the danger is the error-reproduction edges.

---

## B3 — no handling for a stray `*/` (or `*` `/`) outside an open comment — REAL, LOW-MEDIUM

**Review claim:** C treats every `*` followed by `/` as "leave comment, `goto
again`" even when `in_comment` was already 0 (`spinlex.c:1693-1695`), so
`init { */ skip }` pretty-prints as just `skip`; Rust emits `*` then `/`,
changing the stream.

**Independent verification — REAL, confirmed.**

- C `case '*': c = follow('/', 0, '*'); if (!c) { in_comment = 0; goto again; }`
  (`spinlex.c:1693-1695`). A bare `*/` outside a comment is silently swallowed
  (sets the already-0 flag and skips both chars).
- **Measured (oracle, `-pp`)** `init { */ skip }` →
  ```
  init
  {
     1
  }
  ```
  i.e. `*/` vanished; only `skip` (`1`) remains.
- **Measured (Rust probe)** `init { */ skip }` →
  `[Init, '{', Char('*'), Char('/'), Const(1), '}']`. Divergence confirmed.

**Classify:** real bug (token-stream divergence), **severity LOW-MEDIUM**. Same
root family as B2 (C's symmetric `*`/`/` comment toggling). Not corpus-reachable
(no model has a stray `*/`), but cheap to fix and it falls out naturally if B2 is
done via an `in_comment` flag.

**Fix approach:** in the operator/main path, add C's `*` case: `*` followed by `/`
when **not** in a comment is consumed and skipped (`goto again` equivalent).
Symmetrically the `/` `*` case must set comment mode (that already happens, but
note C's `/*` is *also* in the main switch, so `/` not followed by `*` falls to
the raw `Char('/')` — preserve that). If B2 is implemented with an `in_comment`
field, this is one extra arm; if not, add a standalone `*`-then-`/` skip in
`classify`/`operator` before falling to `Char('*')`. **Caveat:** `*` is also a
raw operator (`Char('*')`); the `*/`-skip must only fire when the next char is
exactly `/`, leaving a lone `*` as `Char('*')`. Verify multiplication (`a * b`)
and `c?[...]`-style code still lex unchanged.

**Test strategy:** capture `spin-oracle -pp < 'init { */ skip }'` (→ `init { 1 }`)
and pin a `tests.rs` unit test that `lex("init { */ skip }")` yields no
`Char('*')`/`Char('/')`. Also a guard test that `a * b` still yields `Char('*')`.

**Risk & validation:** `[gate-risk]` (changes accepted token streams). Re-run
`corpus_pp`, `corpus_parse`, `corpus_lex`. Multiplication appears throughout the
corpus, so a wrong `*` arm would fail `corpus_pp` immediately — a strong guard.

---

## B4 — `getchar` does not skip NUL bytes — REAL but UNREACHABLE, VERY LOW

**Review claim:** C `Getchar()` loops while `c == 0` for file input
(`spinlex.c:111-114`), so `init { a\0b = 1 }` tokenizes as `ab = 1`; Rust splits
into `Name("a")`, `Char('\0')`, `Name("b")`.

**Independent verification — REAL (behavior) but practically unreachable.**

- C `do { c = getc(yyin); } while (c == 0);` (`spinlex.c:112-113`, comment
  "ignore null chars"). Note: this only applies to **file** input (`Inlining<0`);
  the pushback buffer path does not strip NUL.
- **Measured (Rust probe)** `init { a\0b = 1 }` → `[Init, '{', Name("a"),
  Char('\0'), Name("b"), Asgn, Const(1), '}']` — split, as the review says.
- **Reachability: none.** No corpus model contains a NUL byte
  (`grep -rlP '\x00' Examples/` → 0 files), and cpp does not emit NUL into its
  output. The lexer here consumes a `&str` (already valid UTF-8) produced by
  `preprocess` or a test, so an embedded NUL would have to be deliberately
  injected.

**Classify:** real divergence, **severity VERY LOW** (defensive parity only).

**Fix approach:** in `getchar` (`lib.rs:107-113`), skip `'\0'`: advance past any
NUL and return the next non-NUL char (or `None` at EOF). One small loop. Mirrors
C exactly and is harmless. Note: faithfully, C strips NUL only from the *file*
path, not pushback — but since the Rust pushback (`splice`) only ever contains
synthetic select/timeout text with no NUL, stripping unconditionally is
equivalent in practice and simpler.

**Test strategy:** edge-only; pin a `tests.rs` unit test `lex("a\0b")` ==
`[Name("ab"), Eof]`, anchored to the oracle's `ab` behavior. No corpus change.

**Risk & validation:** `[gate-safe]` in effect — no corpus model has NUL, so no
gate can move. Re-run `corpus_lex`/`corpus_parse` for confidence.
**Recommendation:** do it (trivial, one loop) but it is low priority.

---

## B5 — integer literal overflow does not match `strtol` + cast-to-`int` — REAL but UNREACHABLE, LOW

**Review claim:** C parses with `strtol(...,10)`, reports `errno`, returns
`(int) nr` (`spinlex.c:1578-1587`); `2147483648` → `-2147483648`, and an
over-`long` value such as `9223372036854775808` → out-of-range diagnostic and
`-1`. Rust `parse::<i64>().unwrap_or(0)` keeps `2147483648` positive and maps i64
overflow to `0`.

**Independent verification — REAL; both values confirmed against the oracle.**

- **Measured (oracle, `-pp`)** `int x = 2147483648` → `int x = -2147483648`
  (strtol → long `2147483648`, `(int)` cast wraps).
- **Measured (oracle, `-pp`)** `int x = 9223372036854775808` →
  stderr `spin: value out of range: '9223372036854775808' read as '-1'`, body
  `int x = -1` (strtol overflow → `LONG_MAX`, `(int)` → `-1`).
- Rust `read_number` (`lib.rs:510`) `s.parse::<i64>().unwrap_or(0)`: `2147483648`
  → `+2147483648` (no `i32` truncation); `9223...808` → `0`. Both diverge.
- **Reachability: none.** No corpus literal has even 7 digits
  (`grep -rhoE '[0-9]{7,}' Examples/` → empty); all fit comfortably in `i32`.

**Classify:** real divergence, **severity LOW** (edge-only). Note this is *also*
an unmodeled question of whether `Tok::Const` should carry `i32`-truncated values
generally; the oracle stores `(int) nr` (32-bit), the port stores `i64`. On the
corpus this never matters, but it is a latent parity hazard if a future model uses
a literal in the `2^31..2^63` range.

**Fix approach (only if pursued):** faithful parity needs (a) parse as the
platform `long` the oracle uses (64-bit on this build, per the `9223...808`
out-of-range result), (b) on out-of-range emit the same `spin: value out of
range: '%s' read as '%d'` stderr line and use the saturated value, then (c) cast
through `i32` (`as i32 as i64`) before storing. Because the lexer is infallible
here and has no stderr channel, the diagnostic line is the awkward part — match
the corpus_pp/sim error-capture convention (merged stderr) rather than inventing
a new path.

**Test strategy:** edge-only. If implemented, capture the two oracle outputs above
and pin them as `tests.rs` unit tests (`read as '-2147483648'`, `read as '-1'`).
Anchor expected values mechanically from `spin-oracle`, never by hand.

**Risk & validation:** `[gate-risk]` if the `i32` truncation is applied to *all*
literals (it would change every `Tok::Const` payload type) — but on the corpus all
values are small so `corpus_pp`/`corpus_sim` stay green. **Recommendation:
DEFER/SKIP** the diagnostic+truncation machinery; at minimum add the `as i32`
truncation to match C's storage type and a TODO comment citing `spinlex.c:1582`.
See "NOT worth doing."

---

## B6 — `#` directive parsing too permissive; canonicalizes the filename — PARTIAL, framing WRONG

**Review claim:** C `do_directive` is strict about `# <number> "file"`, has a
special `#ident` path, does not increment `lineno` while discarding the directive
line, and stores the filename text exactly as read (`spinlex.c:1116-1154`); Rust
accepts malformed lines, increments the line before resetting, treats `#ident` as
ordinary, and **canonicalizes** the quoted filename (`lib.rs:447`), which "can
change later `file:line` output because parser/flow/sim propagate `Token.file`."

**Independent verification — PARTIAL; the canonicalize sub-claim is materially
backwards.**

- **Canonicalize is CORRECT and load-bearing, not a bug.** Per Ground Truth #4,
  the oracle prints the **absolute** path in sim state lines
  (measured: `/tmp/abp_test.pml:35 (state 25)`), the sim gate canonicalizes the
  model path to compare (`corpus_sim.rs:49`), and `corpus_sim` is **green
  78/78**. The `std::fs::canonicalize` at `lib.rs:447` is exactly what makes the
  port's `Token.file` match the oracle's absolute-path output. Removing it (to
  "preserve raw filename text") would **break** `corpus_sim`. So this part of B6
  is **WRONG** — do not "port `do_directive`'s raw filename storage."
- **The strict-grammar / `#ident` / line-counting sub-claims apply only to the
  NON-pp path, which only ever sees cpp-clean markers (Ground Truth #3).** cpp
  never emits `# 12 bad`, `#ident`, or `#pragma` into its output, so C's `fatal`
  on malformed directives is never triggered on the corpus, and neither path is
  reachable. In `pp_mode` (the `corpus_pp` path) the `#` line is returned verbatim
  by `read_hash_line_text` and `do_directive` is not used at all.
- **Line-counting off-by-one is INERT for line markers.** `skip_hash_line`
  (`lib.rs:428-455`) does `self.line += 1` on the directive's `\n`, then if a
  numeric marker is present overwrites `self.line = num` (`lib.rs:442`). So for a
  real `# <n> "file"` marker the `+= 1` is discarded — no off-by-one. The `+= 1`
  could only matter for a `#` line with NO leading number, which on the cpp path
  never occurs. (In `pp_mode`, `read_hash_line_text` correctly does NOT count the
  newline, matching C `pre_proc`.)

**Classify:** **mostly non-issue.** The one *defensible* kernel — that
`skip_hash_line` is laxer than C `do_directive` — is **unreachable** (cpp-clean
input) and the laxity is harmless. The canonicalize claim is **wrong** (it is
required for parity). **Severity: NONE actionable** beyond an optional clarifying
comment.

**Fix approach:** do **not** remove canonicalize and do **not** add `fatal`s for
malformed directives (there is no oracle-reachable malformed directive, and adding
a fatal risks rejecting some future-valid cpp output). The only worthwhile change
is a one-line comment at `lib.rs:447` noting that canonicalize is *deliberate* —
it matches the oracle's absolute-path sim output (`sim.rs:1685`, `corpus_sim`) —
so a future reader does not "fix" it back to raw text. Optionally drop the inert
`self.line += 1` (it is overwritten for markers; harmless either way).

**Test strategy:** none new — `corpus_sim` (78/78) already pins the filename
parity. If touched at all, re-run `corpus_sim` to prove no movement.

**Risk & validation:** `[gate-safe]` for the comment; `[gate-risk]` for ANY change
to canonicalize or marker parsing (would hit `corpus_sim`/`corpus_parse`).
**Recommendation:** comment only; do not "port do_directive."

---

# SIMPLICITY

## S1 — route all token returns through one `emit` finalizer that owns `last_tok` — REAL, HIGH VALUE

**Review claim:** `pull` (`lib.rs:135`) has several early return paths (`pending`,
`pp_mode`, normal, EOF), and the `pp_mode` path already shows the risk — it
bypasses `last_tok`. Add an `emit(tok, line, nl)` helper owning `Token`
construction and `last_tok`, with explicit exceptions for EOF and any path that
should not affect `last_tok`.

**Independent verification — accurate and directly tied to B1.** `pull` builds
`Token { tok, line, file }` and sets `self.last_tok` in at least four places
(`lib.rs:137-140` pending drain; `lib.rs:181-188` pp_mode — **missing** the
update, that is B1; `lib.rs:208-226` timeout rewrite; `lib.rs:228-236` normal).
The `pending` drain sets `last_tok` from the drained token (`lib.rs:138`) and the
EOF path correctly does NOT (matching C, which returns raw `EOF`). The duplication
is exactly the footgun that produced B1.

**Classify:** simplification, **severity LOW**, **value HIGH / risk LOW-MEDIUM** —
it both fixes B1 structurally and prevents the next instance.

**Fix approach:** add `fn emit(&mut self, tok: Tok, line: u32, nl: bool) ->
(Token, bool)` that builds the `Token` (with `self.file.clone()`) and sets
`self.last_tok = tok.clone()` before returning. Route the pending-drain, pp_mode,
timeout-`(`, and normal returns through it. Keep the EOF return *out* of `emit`
(it must not set `last_tok`). For the timeout rewrite, note C sets `last_token =
'('` (the returned `(`), not `timeout`; preserve that exact value via `emit`.

**Test strategy:** behavior-preserving except where it fixes B1; the B1 unit test
plus `corpus_pp` are the guard. No additional bespoke test beyond B1's.

**Risk & validation:** `[gate-risk]` (touches emission state on the pp path).
Re-run `corpus_pp` (78/78) and `corpus_lex`. **Do S1 and B1 together** — S1 is the
clean vehicle for B1's fix.

## S2 — replace `scan_field`'s magic `tst: u8` with an enum — REAL, gate-safe

**Review claim:** `scan_field` (`lib.rs:272`) encodes the predicate as `tst: u8`
(`0/1/2`), obscuring that the select variable intentionally uses C `isalnum`
(rejecting `_`), not `isalnum_` (`spinlex.c:1437-1456,1610-1614`); replace with an
enum and keep the exact predicates.

**Independent verification — accurate, and the underlying behavior is already
correct.** `scan_field` `tst==1 => c.is_ascii_alphanumeric()` (`lib.rs:296`)
correctly excludes `_`, matching C `isalnum` (NOT `isalnum_`). **Measured:** select
with an underscore name does not expand in *either* the oracle or the port:
- oracle `select(a_b : 1 .. 3)` → not expanded (prints the raw `SELECT` token,
  `<289?>( a_b: ...`); `select(ab : 1 .. 3)` → expands to `if :: ab = 1 ...`.
- Rust `select(a_b...)` → `[Select, '(', Name("a_b"), ...]` (not expanded);
  `select(ab...)` → `[If, '::', Name("ab"), '=', 1, ...]` (expanded). Both match.

So S2 is a **pure readability** change with no behavioral component.

**Classify:** readability, **severity NIT-LOW**, value LOW-MEDIUM, **risk none.**

**Fix approach:** introduce `enum ScanClass { Any, Alnum, Digit }` (name `Alnum`
deliberately = C `isalnum`, underscore-excluding; add a one-line comment so nobody
"fixes" it to include `_`). Replace the three call sites
(`lib.rs:321-325`) and the `match tst` (`lib.rs:295-299`). Keep
`is_ascii_alphanumeric`/`is_ascii_digit` exactly.

**Test strategy:** none new; `corpus_pp` exercises select expansion. Optionally add
a `tests.rs` unit pinning that `select(a_b:1..3)` does NOT expand (anchored to the
oracle non-expansion above) to lock the `isalnum`-not-`isalnum_` semantics.

**Risk & validation:** `[gate-safe]`. Re-run `corpus_pp`.

---

# READABILITY

## R1 — module-doc says `select` expansion and `timeout` rewrite are "deferred", but they are implemented here — REAL, doc-only

**Review claim:** `lib.rs:17` still lists `inline`/`select` expansion and the
`timeout` rewrite as deferred, but `select` expansion (`lib.rs:203`) and the
`timeout` rewrite (`lib.rs:207`) are implemented in this file.

**Independent verification — CONFIRMED stale.** The module doc bullet at
`lib.rs:17-18` says "`inline`/`select` expansion and the `timeout`→`(timeout)`
rewrite — parser/inline-state driven", yet `try_select_expand`
(`lib.rs:203,313`), the `timeout` rewrite (`lib.rs:207-227`), and DEFER_LTL
(`lib.rs:198-199`) are all here. Only `inline` expansion and identifier
classification / auto-semicolon are genuinely deferred.

**Classify:** readability/docs, **severity NIT**, **risk none.**

**Fix approach:** split the bullet: keep `inline` expansion, `check_name`
classification, and auto-semicolon insertion in the "deferred" list; move
`select` expansion, `timeout` rewrite, and DEFER_LTL into a new "implemented
lexer-time rewrites" note. Cite the in-file anchors.

**Test strategy / Risk:** none / `[gate-safe]`.

## R2 — `skip_block_comment` doc-comment understates the C comment model — REAL, do AFTER B2

**Review claim:** the comment above `skip_block_comment` (`lib.rs:375`) says C
processes `$` inside comments but omits that C also processes quoted strings and
char literals before dropping tokens via `SymToken`/`ValToken`
(`spinlex.c:68-80,1547-1572`); after the B2 fix, replace it with a note that
comments are scanned through the same quote/dollar/char machinery as normal
lexing.

**Independent verification — accurate.** The current comment (`lib.rs:375-378`)
only mentions `$`; per B2's measurements, C also runs `"` and `'` inside comments.

**Classify:** readability/docs, **severity NIT**, **risk none.** **Sequencing:**
do this *as part of* B2 — the comment should describe whatever the fixed scanner
does. Updating it before fixing B2 would describe behavior the code does not yet
have.

**Fix approach:** after B2, rewrite the doc to: comments are scanned through the
same `"`/`$`/`'`/`*/` dispatch as `lex()`, with the resulting tokens discarded
(C's `in_comment` + `ValToken`/`SymToken` `goto again`), so the same
`string not terminated` / `ltl definition not terminated` fatals fire inside
comments; cite `spinlex.c:68-80,1689-1695`.

**Test strategy / Risk:** none / `[gate-safe]`.

---

# NITS

The review reported "None." I concur there are no further free-standing nits
worth a line item; the small clarifying comments (B6 canonicalize rationale, B5
TODO, S2 `isalnum` note) are folded into their parent findings above.

---

# Issues the review MISSED (found during verification)

**Missed-1 — `read_char_const` lacks C's `!in_comment` exception (same root as B2,
but a distinct concrete divergence).** C `case '\''` does `if (Getchar() != '\''
&& !in_comment) fatal("character quote missing: %s")` (`spinlex.c:1570`). Inside a
comment, a `'` with no matching close quote does **not** fatal — C consumes the
char(s) and discards the token. The Rust `read_char_const` (`lib.rs:537-557`)
always errors on a missing close quote and has no comment awareness. **Measured
divergence:** `init { /* x '*/ skip }` → oracle outputs only `init {` (the `'`
swallowed `*/`, comment ran to EOF), Rust → `[Init, '{', Const(1), '}']`. The B2
fix MUST route `'` through a char-literal path that honors `in_comment` (suppress
the missing-quote fatal in comments), or these will still diverge after B2. The
review's B2 mentioned "char literals" only in passing and gave no anchor or
input; this pins it.

**Missed-2 — investigated and NOT a bug: `read_word` omits C `getword`'s
backslash branch.** C `getword` (`spinlex.c:181-184`) takes `\` + the next char
into the token unconditionally. But that branch is only reached when the loop
condition `tst(c)` is true, and for identifiers `tst == isalnum_` returns false on
`\`, so the `\` branch is **dead for identifiers**. It only fires for
`notquote`/`notdollar` (string bodies), which the Rust `read_string`
(`lib.rs:516-533`) already handles. So `read_word`'s lack of `\` handling is
**correct**; no change needed. Recording it so a future reviewer does not
"restore" the dead branch.

**Missed-3 — `corpus_pp` runs the lexer in `pp_mode` (Ground Truth #2) — this
*raises* B1's importance** and means B1/S1 are exercised by a live gate's code
path (just not by data that triggers the wrap). The review treated `pp_mode` as a
side mode; in fact every pp golden goes through it. Worth stating so the implementer
prioritizes B1/S1.

**Missed-4 — `Token.file` is printed by the simulator (Ground Truth #4) — this
*refutes* B6's canonicalize claim.** The review asserted canonicalize "can change
later `file:line` output" as a defect; in fact it is *required* for the green
`corpus_sim` parity (oracle prints absolute paths). Flagged so nobody removes it.

---

# Recommended EXECUTION ORDER (dependency-aware; lowest-risk-highest-value first)

1. **R1 + (B6 comment-only) + S2** — pure doc/clarity, no behavior change:
   fix the stale module-doc bullet (`lib.rs:17`), add the canonicalize-rationale
   comment (`lib.rs:447`), and convert `scan_field`'s `tst: u8` to an enum with
   the `isalnum` note. All `[gate-safe]`. **Validate:** `cargo test -p spin-lexer`,
   `corpus_pp`, `corpus_sim`.

2. **S1 + B1 together** — add the `emit` finalizer and set `last_tok` on the
   `pp_mode` path; add the B1 oracle-anchored unit test (red→green) and a spin-pp
   e2e pin. `[gate-risk]` (pp path). **Validate:** `corpus_pp` (78/78),
   `corpus_lex`. Highest-value bug; clean structural vehicle.

3. **B4** — make `getchar` skip NUL (one loop). Edge-only, effectively
   `[gate-safe]`. Add the `lex("a\0b") == [Name("ab")]` unit test. **Validate:**
   `corpus_lex`, `corpus_parse`.

4. **B3** — add C's stray-`*/` skip (one operator arm). `[gate-risk]` (multiply
   `*` must stay `Char('*')`). Add unit tests for `*/`→skip and `a * b`→`Char('*')`.
   **Validate:** `corpus_pp`, `corpus_parse`, `corpus_lex`. Do before B2 if using
   the `in_comment`-field approach (B2 then reuses the same `*`/`/` exit).

5. **B2 + R2 + Missed-1** — the comment-mode rewrite. Highest risk; do last among
   the behavioral fixes. Implement the `in_comment` model (run `"`/`$`/`'`/`*/`
   inside comments, discard tokens, honor the char-literal `!in_comment`
   exception), add the four oracle-anchored unit tests (unterminated-`"`-in-comment
   → error; `*/`-in-string-in-comment → `1`; `'`-eats-`*/` → `init {`;
   `$`-in-comment → `ltl definition not terminated`), update the doc comment
   (R2). `[gate-risk]` (high). **Validate:** `corpus_pp` with explicit attention to
   the 6 error goldens (mobile1/mobile2 + 4 char-quote models), plus `corpus_lex`
   and `corpus_parse`.

## Deliberately NOT worth doing

- **B5 diagnostic + 64-bit `strtol` saturation machinery** — faithful parity needs
  the `value out of range` stderr line and platform-`long` saturation for inputs
  no corpus/cpp produces (largest corpus literal < 7 digits). Add only the cheap
  `as i32` truncation (matches C's `(int) nr` storage) + a TODO comment citing
  `spinlex.c:1582` if desired; skip the diagnostic path.
- **B6 "port do_directive's strict grammar / raw filename"** — the malformed-
  directive `fatal`s and `#ident` path are unreachable (cpp-clean input), and
  removing canonicalize would *break* `corpus_sim`. The claim is wrong in its
  framing; do not implement it. (Comment-only, in step 1.)
- **Removing `read_word`'s "missing" backslash branch / adding one** — Missed-2:
  the C branch is dead for identifiers; the current `read_word` is correct. No
  change.

# Global validation checklist (run after every change)

- `cargo test -p spin-lexer` — `tests.rs` 12/12 (+ any new unit tests),
  `corpus_lex` 3/3.
- `cargo test -p spin-pp --test corpus_pp` — **78/78**, and specifically the 6
  error goldens must still match (mobile1.pml, mobile2.pml, life.pml,
  Exercises/ex_6.pml, Exercises/ex_3b.pml, werkplaats.pml).
- `cargo test -p spin-parser --test corpus_parse` — ratchet stays green.
- `cargo test -p spin-sim --test corpus_sim` — **78/78** (filename/`file:line`
  parity guard for anything touching `skip_hash_line`/`Token.file`).
- For B1/B2/B3/B4/B5 edges: capture expected behavior with
  `spin-oracle -pp < <model>` (reads STDIN) and pin it as a `tests.rs` unit
  assertion; never hand-write expected oracle output.
- `cargo clippy -p spin-lexer` — keep clean.
