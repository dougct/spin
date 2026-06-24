## BUGS

- `crates/spin-ltl/src/tl.rs:1457` / `mk_red`, `mk_grn`, `choueka`: accepting-set labels are stored as `u8` (`isred`/`isgrn`) while `red_cnt`/`max_red` are `i32`. Spin explicitly aborts when a graph state reaches 63 red labels (`tl_trans.c:197`); this port silently casts with `self.red_cnt as u8`, and `choueka` casts each queried class back to `u8`. Large formulas with many `U` obligations can therefore produce a different automaton instead of the oracle error, and labels past 255 will wrap. Change `isred`/`isgrn` to an integer type matching `red_cnt`, and add the Spin limit check before pushing a red label; ideally make `translate` return an error rather than continuing. `[gate-risk]`

- `crates/spin-ltl/src/lexer.rs:193` / `translate`: the Phase 2 API does not port `tl_balanced()` from `tl_main.c`, so `translate("(p")` emits a never claim while `spin -f '(p'` rejects it with `parentheses not balanced`. The tests currently document this as a future CLI concern, but the crate is already the public LTL translator and ports `tl_main.c` state. Add a pre-lex parenthesis balance check that matches `tl_balanced()`'s quote exceptions, and pin `"(p"`/`"p)"` behavior against the oracle. `[gate-risk]`

- `crates/spin-ltl/src/lexer.rs:193` and `crates/spin-ltl/src/lexer.rs:256`: parenthesized/braced predicates are unbounded in Rust, while Spin's `is_predicate`/`read_upto_closing` operate with the 2048-byte `yytext` limit and fatal on overlong names. This is another edge where Rust can accept and translate input the oracle rejects. Enforce the same maximum while scanning lookahead and predicate text, returning an error when it is exceeded. `[gate-risk]`

## SIMPLICITY

- `crates/spin-ltl/src/lib.rs:1`, `crates/spin-ltl/src/tl.rs:86`, `crates/spin-ltl/src/tl.rs:90`, `crates/spin-ltl/src/tl.rs:124`: the crate-level `#![allow(dead_code)]` is hiding genuinely dead implementation state. `Transition::merged` and `Transition::marked` are C debug/matching remnants but the Rust matcher uses local `bmark`; `Tl::base` and `Tl::total` are written as stats counters but never read. Remove those fields and assignments, then replace the blanket allow with targeted allows only if a parity stub is deliberately kept. This cannot change emitted claims. `[gate-safe]`

- `crates/spin-ltl/src/tl.rs` / module layout: the single 2500-line file contains five separable ports: arena/cache, rewrite, parser, tableau, and Büchi emission. The current section comments help, but splitting those impl blocks into sibling modules would make review and future oracle diffs much easier without changing data structures or iteration order. Keep the shared `Tl` state and the existing helper names, just move code along the C-file boundaries already named in comments. `[gate-safe]`

- `crates/spin-ltl/src/tl.rs:1221` / `expand_g`: the port is faithful, but accidental complexity comes from repeating "clone rest lists, prepend obligations, flatten, push/ng" in the `V_OPER`, `U_OPER`, and `OR` arms. Introduce small order-preserving helpers such as `prepend_all`, `flatten_into_new`, and `spawn_successor` so the three GPVW cases read as the algorithm's cases. Because obligation order is observable in the oracle output, re-run the LTL gates after this. `[gate-risk]`

- `crates/spin-ltl/src/tl.rs:1732` and `crates/spin-ltl/src/tl.rs:1835`: `all_trans_match` and `all_bucky` duplicate the same two-way transition multiset walk with slightly different predicates. Factor the common "all non-redundant transitions in A have a marked partner in B, and vice versa" traversal into one helper parameterized by the match predicate. Preserve first-match behavior for duplicate transitions. `[gate-risk]`

## READABILITY

- `crates/spin-ltl/src/tl.rs:21`: raw `i16` node tags are necessary for `MARKED = -1`, but the code pays for that everywhere with broad `match` arms and comments. A `#[repr(i16)]` enum plus a small `NodeKind::from_i16`/`is_temporal` layer would make invalid states harder to express while still allowing the transient marked value. This is a wide internal change, so gate it carefully. `[gate-risk]`

- `crates/spin-ltl/src/tl.rs:1999` / `dump_cond`: returning `first` as a boolean means "nothing emitted yet", which makes the `OR` case hard to audit. Rename the variable/return contract to `emitted_any` or wrap it in a tiny enum, and split the `OR` branch into a helper. This should be output-neutral if the emitted strings are left byte-identical. `[gate-safe]`

- `crates/spin-ltl/src/tl.rs:105` / `Graph`: `new`, `old`, `other`, and `next` mirror the C fields, but `other` in particular is only understandable after reading `not_new`. Add a type alias like `type Obligations = Vec<NodeId>` and one field-level comment explaining that `other` is the non-normalized copy of `old` used for acceptance labeling. `[gate-safe]`

- `crates/spin-ltl/src/tl.rs:1169`: the comment says the tableau/Büchi code was "Ported from the working Box translator", which is stale context now that this is the Phase 2 crate. Replace it with a current note: this block mirrors `tl_trans.c`/`tl_buchi.c`, and the Vec insertion order is intentionally chosen to emulate C linked-list prepends. `[gate-safe]`

## NITS

- `crates/spin-ltl/src/lib.rs:13`: the smoke test only asserts that the crate builds, which Cargo already does. Remove it once the blanket `dead_code` allow is gone. `[gate-safe]`

- `crates/spin-ltl/src/tl.rs:864`: `level` accepts an `i32` only to index `PREC` as `usize`. Use `usize` and handle the base case explicitly, or split the two precedence levels into named parser functions. `[gate-safe]`

- `crates/spin-ltl/src/tl.rs:204`: `lookup` clones the same string twice on insertion. Use an `Entry`-style insertion or clone once into a local before pushing/inserting. The `HashMap` is only used for lookup, not iteration, so this does not affect deterministic output. `[gate-safe]`

- `crates/spin-ltl/src/lexer.rs:180`: `follow` calls `ungetchar()` even when the failed read hit EOF; because `getchar()` does not advance on EOF, this backs up over the operator character. The current callers immediately return an error, so it is not observable, but making `getchar` report whether it advanced or only ungetting on `Some(_)` would remove a footgun for future error recovery. `[gate-safe]`
