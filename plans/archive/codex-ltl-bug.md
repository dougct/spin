# Task: make spin-rs LTL→never-claim output BYTE-IDENTICAL to the C oracle

## Goal
`crates/spin-ltl` reimplements Spin's `spin -f '<LTL>'` (LTL → Büchi never claim) in
Rust. It must produce output **byte-for-byte identical** to the frozen C oracle at
`tools/oracle/spin-oracle`. The C source it ports is in `Src/tl_*.c`
(`tl_lex.c`, `tl_parse.c`, `tl_rewrt.c`, `tl_cache.c`, `tl_trans.c`, `tl_buchi.c`,
`tl_main.c`). The oracle is GROUND TRUTH.

## Current status
- 25/25 curated golden formulas pass: `cargo test -p spin-ltl --test golden`
- Differential fuzz: **589/600** pass: `bash tools/oracle/ltl_fuzz.sh 200 1 2 3`
- The 11 failures are ALL deeply-nested EQUIV (`<->`) / boolean formulas.

## How to test
- Build helper: `cargo build -p spin-ltl --example ltl`
- One formula: `./target/debug/examples/ltl '<formula>'`  vs  `tools/oracle/spin-oracle -f '<formula>' </dev/null`
- Fuzz: `bash tools/oracle/ltl_fuzz.sh 200 1 2 3`
- Golden gate (must stay green): `cargo test -p spin-ltl`
- Keep it clean: `cargo fmt -p spin-ltl && cargo clippy -p spin-ltl --all-targets -- -D warnings`

## Minimal reproducers (debug these)
1. `(p <-> <>q) U r`  — diff is PURELY state-numbering. The automaton is isomorphic
   but the oracle's `S<n>` numbers are a consistent +7 higher. So the oracle's
   tableau makes 7 more `ng()` calls (creates 7 more transient/merged-away nodes).
2. `(p <-> q) <-> r`  — single state; the transition condition is an OR of 6
   conjunction-disjuncts. SAME 6 disjuncts as the oracle, but in a DIFFERENT order.

## Root cause analysis already done (start here, verify/extend)
- The Rust AST (`crates/spin-ltl/src/ast.rs`) is a `Node` struct with `Box`ed
  children, manipulated by CLONING (deep copies). The C uses raw pointers with
  SHARING (`getnode` shares children; `tl_cache.c` `in_cache` can return the same
  physical node). I believe the divergence is that our clone-based canonical
  produces a *semantically-equivalent but structurally-different* canonical form
  than C for formulas where the same boolean sub-expression recurs.
- `do_dump`/`sdump` (in `norm.rs`) is the canonical prefix string used to (a) sort
  AND/OR operands in `canonical_node` (= C `Canonical`/`addcan`) and (b) dedup
  tableau nodes (`not_new` in `translate.rs`, via `oldstring`/`nxtstring`).
- I verified: the oracle DOES sort simple ORs by `do_dump` (`z||a||m` → `a,m,z`).
  But for `(p<->q)<->r` it does NOT put the disjuncts in `do_dump` order — the
  5-conjunct disjunct `p&&q&&r&&...` (sdump starts `&&&&`, which sorts BEFORE the
  4-conjunct `&&&|...` ones) is emitted LAST by the oracle. Our code sorts it 2nd.
  I could not reconcile this with the C `addcan` (which is a sorted insertion).
  This strongly implies the oracle's STORED disjunct structure differs from ours
  (so its `do_dump` differs), i.e. a canonical-structure divergence upstream.
- `rewrite` is idempotent in our impl (verified: STORED == REWRITE). The cache
  (`rewrite.rs`) is implemented and output-neutral (589 with and without).
- The standalone EQUIV expansions match the oracle (`p<->q`, `p<->q<->...` wait:
  `p<->q` and `p <-> <>q` MATCH as standalone formulas). Only when wrapped (e.g.
  under `U`, or as the lhs of another `<->`) does the divergence appear.

## Likely fix direction (hypothesis — verify)
Port the C node model FAITHFULLY w.r.t. pointer sharing so that `canonical`/the
cache produce byte-identical structures. Options:
- Use an arena (`Vec<NodeData>` + indices) or `Rc<RefCell<Node>>` so `getnode`
  shares children and the cache returns shared nodes, matching C's physical
  identity — which is what drives `addcan` order and `not_new` dedup counts.
- OR find the specific divergence in `canonical_node` / `not_new` / `expand_g`
  ordering that makes our tableau create fewer nodes and our OR sort differently.

The key files: `crates/spin-ltl/src/{norm.rs,rewrite.rs,translate.rs,parser.rs,ast.rs}`.
The C references: `Src/tl_cache.c` (cache/isequal/Canonical helpers — note `Canonical`
is in `tl_rewrt.c`), `Src/tl_trans.c` (`expand_g`/`not_new`/`addcan` is in tl_rewrt),
`Src/tl_buchi.c` (mergetrans/fsm_print/dump_cond), `Src/tl_rewrt.c`
(`push_negation`/`right_linked`/`canonical`/`Canonical`/`addcan`).

## Constraints
- Do NOT change the oracle or the golden files. Match the oracle.
- `cargo test -p spin-ltl` (incl. the golden gate) must stay green.
- Keep `cargo clippy -p spin-ltl --all-targets -- -D warnings` clean.
- The fix must reach **600/600** on `bash tools/oracle/ltl_fuzz.sh 200 1 2 3`
  (and ideally generalize — try more seeds).

Please debug and implement the fix.
