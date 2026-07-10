# Harness findings — real bugs surfaced by the differential test framework

Bugs in the Rust `spin -a` port found by running the C oracle (Spin 6.5.2) as the
source of truth against real-world / fuzzed models. These are **not** the no-corpus
§3.14–3.17 corners (those are in `REMAINING-WORK-PLAN.md`); they are genuine
divergences on valid input, each reproducible with a real model. None is fixed yet
— this is the prioritized backlog. The 78-model corpus is byte-exact, so every bug
here is a *shape the corpus does not cover*.

## Source: third-party HSF-SPIN corpus (`tests/thirdparty/albl`)

Baseline (`manifest.tsv`, vs the frozen 6.5.2 oracle): **18 MATCH, 8 MISMATCH,
1 RUST-BAIL, 8 ORACLE-REJECT** (the 8 ORACLE-REJECTs are genuinely invalid vanilla
Spin 6.5.2 input — uncommented prose headers, `atomic` inside `atomic`, `var in
multiple msg fields`, HSF-SPIN-specific syntax — so they are excluded, not bugs).
Reproduce any one with `tools/oracle/thirdparty_diff.sh <model> [-DN=.. -DM=..]`;
the ratchet gate is `THIRDPARTY_GEN=1 cargo test -p spin-pangen --test thirdparty_gen`.

### Bug A — `merge_in` (FSM incoming-edge count) wrong on a receive
- **Model:** `assertion.barlett.prm` (`-DN=2`), artifact **pan.m**.
- **Symptom:** the STATE comment `(merge_start:merge:nrbups - merge_in)` for
  `in?mr,ar` reads `(0:0:2 - 1)` in the oracle but `(0:0:2 - 5)` in Rust.
- **Root cause:** `merge_in = f->in` = the incoming-edge count of the state the step
  *departs from* (C `pangen5.c:270`; Rust `fsm.rs:729` `= st.incoming`). The Rust
  FSM over-counts incoming edges for that state (a do-loop/back-edge FSM-construction
  divergence). `merge_in` also feeds functional merge decisions (`pangen2.c:1690`,
  `:1820` `merge_mark`), so this is a latent functional bug, not just a comment.
- **C refs:** `Src/pangen5.c:266-270`, `Src/pangen2.c:1734-1736`. **Rust:** `fsm.rs`
  incoming-count construction + `fsm_merger`.

### Bug B — struct argument not expanded in a channel POLL `?[...]`
- **Models:** `deadlock.giop.prm`, `ltl.giop.prm`, `assertion.giop.prm`
  (`-DN=2 -DM=3`), artifacts **pan.t + pan.m**.
- **Symptom:** oracle expands a struct poll arg into its scalar leaves —
  `savedmsg?[...,msg.mhdr.request_id,msg.mhdr.object_key,msg.mhdr.reply_status,
  msg.mhdr.forward_port]` — while Rust emits the bare struct name
  `savedmsg?[...,msg]`. (Send/recv struct-arg expansion is already ported; the
  *poll* `?[...]` path is not.)
- **Root cause:** C's `Expand_Ok`/`mk_explicit` struct-message expansion
  (`spin.y`, `structs.c:576`) is not applied to the poll-expression arg list.
- **Rust:** the poll `?[...]`/`??[...]` arg lowering in `structexp` / `putstmnt` recv-poll.

### Bug C — merge rendering diverges on large boolean expressions
- **Model:** `deadlock.plc.prm`, artifacts **pan.t + pan.m**.
- **Symptom:** a merged transition's `postcon`/`precon` (huge `&&`/`||` trees over
  `i,j,B1,B3,…`) renders differently between oracle and Rust (diff deep inside the
  expression string). Needs a minimal reduction to pin whether it is
  parenthesization/precedence or a merge-chain grouping difference.
- **Rust:** merge chain (`fsm.rs`/`pant.rs`) + expr rendering (`putstmnt`/`comment`).

### Bug D — `logval` field-name leading-`_` not stripped for struct fields
- **Models:** `ltl.invariant.pots2.prm`, `ltl.invariant.pots-connect.prm`,
  `ltl.invariant.pots-error.prm`, artifact **pan.c**.
- **Symptom:** oracle logs `logval("PhoneHandler:UserToSwitch_msg.id", …)`; Rust
  logs `"...UserToSwitch_msg._id"` — the leading `_` on the *field* display name is
  not stripped. C `do_var` LOGV strips a leading `_`/digit run from the printed name
  (`pangen1.c` `while (*ptr=='_'||isdigit(*ptr)) ptr++`, non-`old_scope_rules`); Rust
  applies the strip to the base var but not to struct-field leaf names.
- **Rust:** `pang.rs` `walk_struct_logv` / `do_var_logv` field-name emission.

### Bug E — `#if 0 /* dead link: */ #endif` blocks not emitted
- **Models:** the same `ltl.invariant.pots*` trio, artifact **pan.t**.
- **Symptom:** oracle emits `#if 0\n\t/* dead link: */\n#endif` placeholder blocks
  for dead transitions in the transition table; Rust omits them.
- **C refs:** the `settr` dead-link path in `Src/pangen2.c`. **Rust:** `pant.rs` settr emission.

### Bug F (RUST-BAIL) — `panic` on `fi;;` empty statement inside `d_step`
- **Model:** `needham.prm` (no defines) — Rust `dump_def` panics (exit 101) where
  the oracle produces full artifacts.
- **Symptom:** a doubled statement separator (`fi;;` — an empty statement between two
  nested `if` blocks) inside a `d_step`. The Rust parser/flow does not tolerate the
  empty statement and panics.
- **Rust:** empty-statement handling in `spin-parser` / `spin-flow` (a bare `;`
  between statements should be a no-op step, as in C's grammar).

## Notes
- Bugs B and D/E cluster by model family (GIOP, POTS), so a single fix each likely
  clears three MISMATCH rows.
- When a bug is fixed, its manifest row flips MISMATCH→MATCH; update
  `tests/thirdparty/albl/manifest.tsv` in a SEPARATE signed-off commit (ratchet).
