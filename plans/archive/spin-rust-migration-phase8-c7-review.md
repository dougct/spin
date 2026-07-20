# Phase 8 C7 review — commits cebeee5, 87a28d3 (Stage G/C7)

Adversarial correctness + faithfulness review. Verdict up front:

| # | Change | Verdict |
|---|--------|---------|
| 1 | poll-recv bare guard line = channel HEAD (`expr_from_varref`) | **FAITHFUL** |
| 2 | `build_select` line pinning across the do-loop expansion | **FAITHFUL** |
| 3 | `Step::head_line` + if/do-join HEAD-line lookahead | **FAITHFUL** |
| 4 | `doforward` putskip for merge-chain-internal Nop/Break/Goto | **FAITHFUL** |

Method: for each change I derived the C mechanism from Src/*.c, drove the prebuilt
oracle `Src/spin -a` on hand-built ADVERSARIAL models (not the corpus), drove the
Rust generator via a throwaway `spin_lexer::preprocess -> spin_parser::parse_program
-> spin_pangen::generate` test (now deleted), and byte-compared the `short src_ln0[]`
/ `uchar reached0[]` arrays. For change #4 I also built an INSTRUMENTED COPY of the
oracle in /tmp/spincopy (Src/ never touched — confirmed clean) whose `putskip` prints
the calling site, to prove which C site skips which state.

---

## Change 1 — poll-recv guard line = channel HEAD

C mechanism: `varref RCV '[' rargs ']'` -> `nn($1,'R',$1,$5)` (spin.y ~845). In
`nn` (main.c:1345) `s` (=$1, the channel head) is checked FIRST, so the node line =
the channel head line. As a bare statement guard it is wrapped `nn(ZN,'c',poll,ZN)`
(spin.y:712) which inherits ll = the poll's line. A following infix operator makes it
the rl of a binary, which overrides (rl checked before ll).

Rust: `expr_from_varref` now takes `head_line` and sets `self.nn_line = head_line`
before `led_loop` — mirroring the already-correct operand path `name_or_recv_poll`
(expr.rs:298). The bare guard keeps the head; a binary's rl overrides it via `led_loop`.

Latency note: the walker gates poll-recv out (`Expr::Recv => false`, pant.rs:210), so
NO pan.c C7 is emitted for a poll-recv model today. Verified: `pan.c` for a poll-recv
model has no `src_ln`. So this change is LATENT — it cannot be validated through pan.c;
it is a parser-level mechanism fix, judged at `Step.line`.

Oracle ground truth (what C intends), driven on adversarial split-line models:
- pA `ch??`(l5) / `[x]`(l7): STATE 1 = pA.pml:5 (head). `src_ln0[1]=5`.
- pB `ch?[x] &&`(l5) / `b`(l6): STATE 1 = pB.pml:6 (RIGHT operand overrides head).
- pC `chs?`(l5) / `[x]`(l6): STATE 1 = pC.pml:5 (head, bracket on a different line).
- pD `(ch?`(l5) / `[x])`(l6) — operand-in-parens path: STATE 1 = pD.pml:5 (head).
  (`ch?` on its OWN line after the varref is a syntax error in C too — ASI matches.)

Rust parser unit test `guard_line_follows_nn_origin` asserts exactly these relative
offsets: `{\nch?\n[x]\n}`->2 (head), `{\nch??\n[x]\n}`->2 (head), `{\nch?[x] &&\nc\n}`
->3 (right operand). Matches the oracle's head/right-operand split.

VERDICT: FAITHFUL. Ordering mirrors `name_or_recv_poll`; head kept for bare, rl
overrides for binary; parenthesised operand path unchanged and correct.

---

## Change 2 — select-line pinning

C mechanism: EXPRESSION-bound select (`select(v:lo..hi)` where a bound is not a pure
integer, e.g. `(N-1)`) is NOT lexer-pre-expanded (spinlex.c:1610 `scan_to(')',isdigit,
..)` fails on `(`, `goto not_expanded`), so the SELECT token reaches the grammar and
`sel_index`/`for_body` (flow.c:1079/1047) build the `v=lo; do :: v<hi -> v++ :: break
od` expansion. Every node is built either from the select tokens (`nn(a3,ASGN,a3,a5)`,
`nn(a3,LT,a3,a7)` -> s=a3 -> select line) or `nn(ZN,..)` (GOTO/DO/`.` wrappers ->
`lineno` = the select KEYWORD's physical line). So the WHOLE expansion carries the
select-keyword line. (Integer-literal bounds are lexer-pre-expanded to an `if`/`do`
text and take the ordinary parser path — a different mechanism, not this one.)

Rust: `build_select` pins `cur_line/cur_file` = the select step's line (= select
keyword line, since select parses to `Stmt::Select`, not an expr/assert guard, so
`step()` keeps `line = peek_line()`), builds every synthetic Step via
`Step::new_at(line,file,..)`, and pins `next_line/next_file = line` across the
inner-do `build_branch` (so the loop-back join = select line, not the following stmt).

Adversarial oracle-vs-Rust byte compare of `src_ln0`:
- s1 (salesman-style `select(dest:0..(N-1))` in a do-loop): states 1..8 all = 5
  (select line); index 9 = 6 (`::break`), 10 = 4 (outer do). Rust IDENTICAL.
- s4 (`::` on line 4 via `\`-continuation, `select` on line 5): expansion states all
  = 5 = the select KEYWORD line, NOT the `::` line 4. Proves it pins to the keyword
  line, not the option marker. Rust IDENTICAL.
- s5 (salesman-FAITHFUL: select in a do-option -> inline `travel2(dest)`, following
  `dest=0` moved far away on line 13): `src_ln0 = 0,8,8,8,8,8,8,8,2,1,9,7,13,7,13,14,
  0` — loop-back join (index 12=13? no: 7) and break-target all = select line 8
  despite the distant following stmt. Rust `src_ln0` and `src_file0` IDENTICAL
  (only diff in full pan.c is the embedded source path — a harness artifact from the
  absolute vs relative model path — and the not-yet-emitted runtime engine tail).

Not corpus-fitted: I moved the following statement far away and used a `\`-continued
`::` on a different line; both still matched.

VERDICT: FAITHFUL.

---

## Change 3 — Step::head_line + if/do-join HEAD line

C mechanism: `if_seq` (flow.c:390) builds the join `t = new_el(nn(ZN,'.',ZN,ZN))`;
all-null -> `lineno`. `if_seq` runs from `add_seq` at PARSE time when the IF/DO is
appended to its enclosing sequence — after the parser has already lexed the separator
following `fi`/`od` and started the NEXT statement, so `lineno` = the next statement's
HEAD (first-token) line. This differs from the next statement's own state line
(`->ln`) only when that statement is a multi-line expr/assert guard (whose state line
is the deeper `nn` origin).

Rust: new `Step::head_line` (defaults to `line`; `step()` sets it to the first-token
`peek_line`, so it differs from `line` only for a multi-line expr/assert guard).
`build_seq` lookahead uses `next.head_line` (was `next.line`); `build_branch`'s
option-join lookahead uses `s.opt_marker.unwrap_or(s.head_line)`. `inline.rs`
propagates head_line.

Adversarial oracle-vs-Rust byte compare of `src_ln0` (all IDENTICAL):
- j1: `if/fi;` then a multi-line `assert(a &&\nb)` (assert on l8, `b` on l9). Join
  state 6 = **8** (assert HEAD), assert's own state 7 = **9** (nn line). The two
  differ (8 vs 9) precisely because assert is multi-line. reached0 also IDENTICAL.
- j2: `if/fi;` then a plain `x=1` (head==nn on l9): join state 6 = 9. Unaffected
  (head==nn) — the required "plain next statement" case.
- j3: `do/od;` then multi-line bare guard `(a &&\nb)` (l8/l9): join state 6 = 8
  (guard HEAD), guard's own state 8 = 9 (nn). Works for `do` join too.
- j4: `if/fi` as the LAST statement: join = enclosing end line 7.
- mc3 (nested if): the inner if-join takes the head line of the following step; whole
  `src_ln0` + `reached0` IDENTICAL.

Design note: `next_file` still uses `s.file` (no `head_file`). A head-vs-nn *file*
split (a multi-line guard crossing a cpp `#line` boundary mid-expression) is not
exercised by any corpus model and is vanishingly rare; not a hack, a minor untested
asymmetry. Storing `head_line` on Step is the minimal faithful representation — the
flow builder cannot recompute the head line from the built Expr (token positions are
gone), and it mirrors C's node having both `->ln` and the advancing parser `lineno`.

VERDICT: FAITHFUL.

---

## Change 4 — doforward putskip (merge-chain-internal control state)

C mechanism: putstmnt's `.`/BREAK/GOTO case (pangen2.c:3293) calls `putskip(m)`.
put_el's GENERIC case (pangen2.c:1904 ELSE / 1910 `.`/GOTO/BREAK / 1926 skip-true)
also putskips — but ONLY for a NON-merged state (`if (e->merge_start||e->merge) goto
non_generic;` guards the generic switch, pangen2.c:1898). A MERGED control state goes
non_generic -> case_cache -> `doforward` -> putstmnt -> putskip:3293. The two sites
are mutually exclusive by the merge guard; `putskip` is idempotent (ordered-list
dedup, pangen3.c:78) so a double-call is harmless. `reached%d[j]=1` iff j is in the
skip list (dumpskip, pangen3.c:163). The nominally-unreachable merge `.`/GOTO
"mhs/pakula" case (pangen2.c:1700 `goto haveit`) does NOT call putstmnt, so is NOT
putskip'd.

Rust: `doforward` (pant.rs:934) now calls `self.srcmap.putskip(seqno)` for
Nop/Break/Goto after putstmnt. The generic path (pant.rs:721) putskips only when
`generic.is_some()` (= `!merged && generic_casenr(node)`), i.e. the non-merged control
state. The two paths are mutually exclusive: a non-merged `.`/goto/break takes the
generic branch and never reaches case_cache/doforward; only merged ones reach
doforward. The mhs/pakula case returns Some(1) at case_cache (pant.rs:749) BEFORE
doforward, so no over-skip. `putstmnt` (free fn) is called ONLY from `doforward`, and
`doforward` is called ONLY from case_cache (793, 817) — so hoisting the putskip to
`doforward` is a behaviorally faithful placement for the non-d_step path. (d_step
uses a separate GenCode path — dstep.rs does not call the `putstmnt` fn; life.pml's
d_step inner-control putskip + dstep.c:310 unskip remain a documented gap.)

INSTRUMENTED-ORACLE proof (Src/ never modified; /tmp/spincopy `putskip` prints its
caller):
- sat: `PUTSKIP state=12 from pangen2.c:3293` TWICE (per c=0/c=1 chain) — never from
  the generic path. States 4,8 from 1910 (generic), 1,2,5,6,9,10 from 2034 (option
  first-state, pant.rs:366). Matches the commit's claim exactly.
- mc1 (merge chain through an if-join): state 7 from 3293 (x2).
- mc2 (explicit goto + break, non-merged): states 3,5,7,8 from 1910 (generic),
  state 3 ALSO from 3293 (both paths hit it; dedup -> one skip). state 4 from 1904
  (else).
- mc3 (nested-if merge chain): states 8, 13 from 3293 (x2/x4 idempotent).

Byte-exact oracle-vs-Rust `reached0` AND `src_ln0` on all of: sat, sort, werkplaats
(full multi-array compare `cmp -s` — all MATCH), mc1, mc2, mc3. No over-skip, no
under-skip, no double-count. The panc_section ratchet already asserts full pan.c
byte-prefix (incl. all reached/src_ln arrays) for the 37 C1-C7 models.

VERDICT: FAITHFUL.

---

## Simplicity / elegance

- `Step::head_line` — right representation. Cannot be derived post-parse (token
  positions gone); mirrors C's node having both `->ln` (state) and the parser's
  advancing `lineno` (head). Defaults to `line`, differs only for a multi-line
  expr/assert guard. Minimal and honest.
- `doforward` putskip placement — acceptable faithful equivalent. C has it inside
  `putstmnt`; the Rust `putstmnt` is a free fn with no srcmap access, and `doforward`
  is its sole caller, invoked immediately. Documented. Only fragility: a future direct
  `putstmnt` call bypassing `doforward` would miss the skip — the comment flags this,
  and d_step (the one other conceptual putstmnt user) uses a separate GenCode path.
- `build_select` pinning — reads `cur_line` (already the select-keyword line) and
  restores next_line/file around the inner-do; clean save/restore, no special-cases.
- No corpus-fitted smells found. Each change tracks a specific C source line and was
  proven on adversarial (non-corpus) models that would diverge under a coincidental
  match (multi-line splits, distant following statements, `\`-continued `::`, nested
  merge chains).

Minor / non-blocking:
- `next_file` uses `s.file` not a `head_file` (change #3) — untested head/nn file
  split; theoretical only.

## gpt-5.5 second opinion

UNREACHABLE. The `codex` CLI (/usr/local/bin/codex, "Codex CLI at Meta") is present
but `codex exec` hangs at startup in this subagent environment ("Reading additional
input from stdin..." then no output within 200s; killed by timeout). Tried: prompt as
arg with `</dev/null`; prompt via stdin pipe; foreground and nohup background. It does
not run non-interactively here (likely an interactive auth/session gate a background
subagent cannot satisfy). Proceeded with my own analysis, which is comprehensive
(instrumented oracle + byte-exact differential on hand-built adversarial models).

## run-tests.sh

ALL CHECKS PASSED:
- rustfmt clean; clippy no warnings; 42 test binaries green
- sim corpus 78/78; pp corpus match; pan.p 78/78; gen.txt 77/78
- pan.t/m/b 36/30/32; pan.c C1-C6 78/78; pan.c C1-C7 37/78
- LTL fuzz 2498/2498 match (2 skipped: timeout/blowup)

Working tree and Src/ verified clean after the review (throwaway test deleted;
instrumented oracle copy lives only in /tmp/spincopy).
