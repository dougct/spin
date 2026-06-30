# Phase 8 — C7 line/origin-attribution arc: review

Reviewer: Opus-4.8 (primary) + gpt-5.5 (codex, second opinion, reachable ✅).
Scope: 5 commits on `spin-rs-migration` closing pan.c C7 (`src_ln`/`src_file`/`reached`)
line-attribution gaps (C1-C7 17 → 31). Method: read each commit, verify against the C
oracle (`Src/*.c`, `spin.y`, prebuilt `Src/spin`), and **drive `Src/spin -a` on
hand-built models, diffing `pan.c src_ln` against the Rust output** (a throwaway
`spin-pangen` example calling `spin_pangen::generate`; removed after — tree clean).

## Verdict table

| Commit | Mechanism | Severity | Decision |
|---|---|---|---|
| `94e747a` | C7 review fixes (src_claim once, putsrc keep-first, comment) | LOW | **ACCEPT** |
| `cc3f2b7` | do break-target carries the do's own line | LOW | **ACCEPT** |
| `c983f80` | claim re-read at `lineno 0` + `_spin_nvr.tmp` | LOW | **ACCEPT** |
| `462de27` | bare condition/assert takes `last_line` | **HIGH** | **REJECT** (faithfulness) |
| `678ae30` | option last-stmt looks at next option's `first()` line | **HIGH** | **REJECT** (faithfulness) |

Both reviewers (Opus-4.8 and gpt-5.5) reached the **same verdict independently**, with
matching empirical divergences. The two REJECTs are NO-HACKS faithfulness defects that
are **MISS-only on the gate today** (a wrong byte breaks `starts_with`, so they cannot
false-match) — but they reproduce C's OUTPUT for ex_6 by COINCIDENCE, not C's MECHANISM,
which is exactly the failure mode the review directive forbids. They do not block the
green gate, but they should not be considered faithful ports.

## Ruling on the two equivalence approximations

### Approximation (1): "last consumed token line == nn rightmost-leaf line" — **REFUTED**

C's expression origin is the structural `nn()` rule (main.c:1337-1356): `nn(s,t,ll,rl)`
takes `ln/fn` from `s` if `s->fn`, else `rl`, else `ll`, else current `lineno/Fname`.
A bare guard is `nn(ZN,'c',expr,ZN)` (spin.y:712) and assert `nn(ZN,ASSERT,expr,ZN)`
(685): s=ZN, rl=ZN → line comes from `ll=expr` (its own `nn` line). The Rust uses
`Parser::last_line` (the last *consumed* token), which is **not** the expression's
`nn` line in general. Empirically driven divergences (all: C vs Rust `src_ln`):

| Construct (as a bare condition/assert) | C `src_ln` | Rust `src_ln` | Why |
|---|---|---|---|
| `(a &&` ⏎ `b` ⏎ `)` parenthesised | **5** (leaf `b`) | 6 (the `)`) | `(expr)→$2` keeps inner nn-line; `)` doesn't move it |
| `(a -> b` ⏎ `: cc` ⏎ `)` ternary | **5** (`cc`, via spin.y:825) | 6 (the `)`) | ternary nn rl = the OR-node = `cc`'s line |
| `run Q(` ⏎ `5` ⏎ `)` | **4** (proctype name `Q`) | 6 (the `)`) | `nn($2,RUN,…)` uses the HEAD ($2), not the tail |
| `assert(a==1 &&` ⏎ `c==3` ⏎ `)` | **4** (leaf `c==3`) | 5 (the `)`) | assert expr is `(…)`→inner; `)` on own line diverges |

The first three I drove directly; gpt-5.5 independently reproduced all three with the
same conclusion. The `run` case is the most decisive: C uses the *head* line (s-branch
of nn), so "rightmost leaf == last token" is doubly wrong there (not even a leaf at all).

The intended cases DO match (both correct):
* bare `a==1 &&` ⏎ `b==2` → state line **4** in both (leaf `b==2` line == last token).
* `assert(a==1 &&` ⏎ `c==3)` (closing `)` on the SAME line as `c==3`) → **6** in both.

**Why ex_6 matches (the coincidence):** ex_6's only multi-line guard is the inner `do`
condition (lines 48-50), a left-assoc `X || Y || Z` whose rightmost leaf `AckExp` AND
the closing `)` are BOTH on line 50. So `last_line (50) == nn-leaf (50)` by accident of
layout. Move that `)` to its own line and the Rust would emit the wrong `src_ln`. The
commit message's stated justification — "rightmost leaf = the expression's last token" —
is **factually false** and is the crux of the NO-HACKS concern.

### Approximation (2): "next option's first-step line == C's lineno after the prev option" — **REFUTED**

C numbers a trailing nested `if`/`do`'s `.` join / loop-back via the global `lineno` at
`if_seq` time, which after an option's last token is the **next option's `::` marker**
(not its first statement). The Rust uses `opts.get(i+1).first().line` — the next option's
first STEP line. These differ whenever the `::` marker and its first statement are on
different physical lines (a comment or blank line after `::`). Driven divergence (a `do`
whose first option ends in a nested `if`, next `::` on line 8, first statement on line 10):

```
C   src_ln0: … 4,  8, 10,10, … (nested-if join = 8, the :: marker line)
Rust src_ln0: … 4, 10, 10,10, … (nested-if join = 10, the first-statement line)
```

gpt-5.5 independently reproduced this exact divergence with a near-identical model and
the same conclusion (C uses 11 the marker, Rust uses 13 the first step). When `::` and
the first statement share a line (the common case, incl. ex_6) they coincide — again a
layout coincidence, not the mechanism. ex_6 matches only because every `::` sits on the
same line as its first statement.

## Per-commit detail

### 94e747a — C7 review fixes — ACCEPT (LOW)
* `src_claim` emit-once: `did_claim` file-static flag, emit `short *src_claim;` after the
  first claim proctype's `src_file` — matches pangen3.c:203/246-249. `is_claim` threaded
  from `p.kind == Never`. Persists across proctypes; reset per `SrcMap`. Faithful.
* `putsrc` keep-first via `entry().or_insert` — matches C's return-on-match (pangen3.c:131);
  inert (unique seqno, visited once) but exact. Faithful.
* Comment fidelity fixes — accurate (see Q4 below).
* Unit test `dump_emits_src_claim_once_for_claims` added. Clean, simple addition.

### cc3f2b7 — do break-target line — ACCEPT (LOW)
flow.c:447 `t = new_el(nn(n, BREAK, ZN, ZN))`; `nn(n,…)` s-branch copies `n->ln/fn`
(main.c:1344) = the do's own line. The Rust captures `line`/`file` up front (the do's
guard line) and re-stamps `cur_line/cur_file` immediately before `new_el(ElNode::Break)`
(build.rs:682-684). Faithful. Correctly scoped: the break-target is a generic state
(no pan.m case, no settr blurb; H5 uses Seqno) — verified pan.t/m/b unchanged (36/30/32).
gpt-5.5 empirically confirmed (`do_break_target.pml` matched C, break target = do line).

### c983f80 — claim `_spin_nvr.tmp` origin — ACCEPT (LOW)
main.c:1171-1172: `oFname = Fname = lookup("_spin_nvr.tmp"); lineno = 0;` then re-`yyparse()`
the generated claim. The lexer increments `lineno` per `\n`, so the first physical line is
line 0 (physical-1). The Rust adds `Lexer::with_origin` / `parse_program_with_origin` and
parses the claim at `(0, "_spin_nvr.tmp")`. Verified: `ltl_claims = "_spin_nvr.tmp"` is the
bare filename (main.c:1209); the Rust lexer starts at the given `line` and increments on
`\n` (lib.rs:113, 219/329/409/434/498), so line-0 truly yields physical-minus-1. **Not a
blind −1** — it ports C's exact re-read setup. gpt-5.5 empirically confirmed (claim proc
`src_ln1`/`src_file1` byte-identical, `_spin_nvr.tmp` present). Clean API addition.

### 462de27 — bare condition/assert `last_line` — REJECT (HIGH)
Part (a) is correct: assignment/send/recv keep their head line — C `nn($1,ASGN,…)` /
`nn($1,'s',…)` / `nn($1,'r',…)` all use s=$1 (spin.y:659/674/689/695/701/707), and the
Rust gates `expr_headed` to only `Stmt::Expr | Stmt::Assert`, leaving those on `line`.
Part (b) is **wrong**: `last_line` ≠ nn-rightmost-leaf for parenthesised tails, ternary
tails, `run` (head), and poll-recv `R` (head) — see Approximation (1). Part (c) holds
(single-line: start == last). Net: the fix is faithful for left-assoc binary chains whose
close happens to land on the rightmost-leaf line, and unfaithful otherwise. It closes ex_6
coincidentally. **No parser unit test covers any of these paths** (the only coverage is the
coincidental ex_6 gate match).

### 678ae30 — option last-stmt next-line lookahead — REJECT (HIGH)
See Approximation (2). Uses `first()` step line; C uses the `::` marker line (the token
after the previous option). Coincides only when `::` shares a line with its first statement.
Closes ex_6 coincidentally. Only affects a generic `.`/loop-back state (pan.t/m/b unchanged).

## Q2 — No mechanism regression for single-line / non-claim models
Confirmed by `./run-tests.sh` (FUZZ_N=0): sim 78/78, pan.t 36, pan.m 30, pan.b 32, pan.p
78, gen.txt 77, **pan.c C1-C6 78/78**, clippy/fmt clean. These changes move only generic
join/break states (pan.c `src_ln` only), claim states, and multi-line condition/assert
states — none of which feed pan.t/m/b — so the unchanged 36/30/32 is expected and correct.

## Q3 — Floor discipline
C6 = **78** in every commit (never lowered). C7 rises monotonically 17 → 29 → 30 → 31,
each in a SEPARATE commit from its logic:
* cc3f2b7 (logic) → 96118b9 (17→29); c983f80 (logic) → 9dec949 (29→30);
  462de27 + 678ae30 (logic, both at C7=30) → e42d8b1 (30→31, batched as both are needed
  together to close ex_6); 4680d6f (doc only). 94e747a keeps C7=17 (inert). Clean. ✅

## Q4 — `panc_section` FLOOR_C7 limiter comment (4680d6f)
The 8 walked-but-miss models (driven enumeration): **life, ltl_gen, patterns, salesman1,
salesman2, sat, sort, werkplaats**. The comment lists:
* reached/putskip: ltl_gen, sort, werkplaats; life (d_step) — ✅ matches 4 of 8.
* `src_ln` subtleties: salesman1, sat — ✅, but **omits `salesman2`**. salesman1 and
  salesman2 are byte-identical models (`diff` = empty), so salesman2 has the same cause;
  the comment should say "salesman1/2" (NIT, doc accuracy).
* patterns: pc10 untranslatable / claim not injected — plausible (pre-existing LTL limiter,
  not introduced by this arc; not re-verified deeply).
Otherwise the comment is accurate and the MISS-only claim is correct.

## Q5 — Simplicity / elegance
* `Lexer::with_origin` / `parse_program_with_origin` — clean, well-documented, minimal. ✅
* `did_claim` / `is_claim` threading — clean, faithful to the C file-static. ✅
* `last_line` tracking + the `Stmt::Expr|Assert` special-case in `step()` — **not** the
  faithful structure. The faithful port is C's `nn` rule, which needs the expression's
  own origin (`ln/fn`), but `spin-ast::Expr` carries NO line metadata (only `Step.line`).
  The shortcut substitutes "last consumed token" for "expr nn-line", which is the source of
  both the HIGH faithfulness defects. A faithful fix carries `ln/fn` on `Expr` nodes (or at
  least computes the nn-origin from the parsed `Expr` per C's s/rl/ll precedence).

## Q6 — NO-HACKS concerns
* 462de27 and 678ae30 are the two NO-HACKS violations: each reproduces C's OUTPUT for the
  one corpus model (ex_6) that exercises the path, by a mechanism that is correct only for
  ex_6's specific source layout (closing `)` / `::` on the leaf/statement line). The
  462de27 commit message asserts a FALSE equivalence ("rightmost leaf = the expression's
  last token") as its justification — the canonical "matches by coincidence" hack.
* The other three commits (94e747a, cc3f2b7, c983f80) are faithful mechanism ports.

## Cross-check of the two reviewers
Opus-4.8 and gpt-5.5 agree on all five verdicts and on both approximation refutations,
with independently constructed models producing the same divergences (parenthesised tail,
ternary, `run` head; and the `::`-marker-vs-first-statement split). No disagreement.
gpt-5.5 graded 462de27/678ae30 as HIGH-REJECT; Opus-4.8 concurs.
