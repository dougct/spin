## BUGS

- `crates/spin-pp/src/lib.rs:83` - `Tok::Preproc` updates `last` before `continue`, unlike `reprosrc.c::pretty_print`, whose `PREPROC` branch continues before `lastc = c`. This can change later indentation/adjacency decisions when a `#` line appears between `if`/`do` and the next real token; for example, after `do\n#define X\nx = 1`, C still sees the previous token as `DO` and applies the non-`::` indent rollback, while Rust sees `Preproc` and keeps the extra indent. Concrete change: remove `last = c` from the preprocessor branch so preprocessor passthrough preserves the previous non-preprocessor token, matching the C control flow. Add a focused golden/oracle case with `#` immediately after `if` or `do`. `[gate-risk]`

- `crates/spin-pp/tests/corpus_pp.rs:33` - The corpus gate counts matches but only asserts `ok >= FLOOR`, so a regression can pass as long as at least 78 models still match. With the current corpus size also 78, this is effectively exact today, but it stops being exact as soon as new goldens are added; `unwrap_or_default()` also turns missing files and formatter errors into empty strings that can accidentally match empty goldens. Concrete change: assert `total >= FLOOR` and `ok == total`, and use explicit `expect(...)` messages for golden/source reads and `pretty_print`. `[gate-safe]`

## SIMPLICITY

- `crates/spin-pp/src/lib.rs:131` - `purge` temporarily mutates `self.indent` to outdent `::` lines, then restores it. This mirrors C mechanically, but it makes the state transition harder to audit because formatting a line has side effects on indentation state. Concrete change: compute an `effective_indent` (`self.indent - 1` for `::`, otherwise `self.indent`) and pass that to an indent-writing helper without mutating `self.indent`. Re-run the full pp corpus because this is on the emitted-byte path. `[gate-risk]`

- `crates/spin-pp/src/lib.rs:164` - `space_between` is faithful but encoded as a long sequence of negative conditions, which makes future token additions easy to misplace. Concrete change: keep the same oracle rules but split them into named predicates such as `no_space_before(c)`, `no_space_after(last)`, and `no_space_pair(last, c)`, with a comment that `Snd` covers both send and boolean `!`. This keeps the C behavior visible while making each exception auditable. `[gate-risk]`

- `crates/spin-pp/src/lib.rs:201` - `tok_text` allocates a fresh `String` for every token, even for static spellings. The pretty-printer is small enough that performance is not the issue; the clarity issue is that literal tokens, dynamic tokens, and oracle fallback spellings are all mixed in one allocation-returning function. Concrete change: either write directly into `self.buf` from `blip`, or return `Cow<'_, str>` for static spellings and owned strings only for `Name`, `Preproc`, `Str`, `Const`, and `Char`. Revalidate the gate because every token spelling flows through this path. `[gate-risk]`

- `crates/spin-pp/src/lib.rs:17` - `pretty_print` returns `Result<String, String>`, but `Pp::run` converts lexer errors into oracle-formatted output and always returns `Ok`. That makes the `Err` arm in callers look meaningful when it is currently unreachable. Concrete change: either return `String` from this crate-level API, or document explicitly that lexer errors are part of the returned oracle output rather than Rust errors. `[gate-safe]`

## READABILITY

- `crates/spin-pp/src/lib.rs:52` - The comment calls the `if`/`do` rollback a "c_code-style `if`" case, but the condition is broader: it undoes the optimistic indent for any token immediately after `if`/`do` that is not `::`. Concrete change: reword the comment to describe the exact token-level rule from `reprosrc.c`, and mention the preprocessor nuance so the `PREPROC` branch does not regress again. `[gate-safe]`

- `crates/spin-pp/src/lib.rs:58` - The main loop has several independent "flush before", "emit", and "flush after" decisions interleaved with state mutations. It is faithful, but the phases are not named, so a future cleanup could reorder a flush across `blip` and change bytes. Concrete change: extract tiny predicates (`starts_new_line`, `opens_inline_brace_after`, `closes_block`, `ends_line_after`) or add phase comments that map each block to the corresponding `reprosrc.c::pretty_print` paragraph. `[gate-safe]` if comments only, `[gate-risk]` if predicates are extracted.

- `crates/spin-pp/src/lib.rs:282` - The hard-coded `<292?>` and `<289?>` fallback spellings are intentionally oracle-faithful, but the magic yacc token numbers are not self-contained. Concrete change: introduce named constants such as `C_DOTDOT_TOKEN_ID` and `C_SELECT_TOKEN_ID`, or expand the comment with the source of the values. `[gate-safe]`

- `crates/spin-pp/src/lib.rs:274` - `Trace | Notrace => "trace"` is a non-obvious oracle quirk, and it is good that the comment exists. Concrete change: keep this near other lexer-compatibility quirks or add a short reference to the C `TRACE` token behavior so it is not "fixed" later to print `notrace`. `[gate-safe]`

## NITS

- `crates/spin-pp/src/lib.rs:11` - `#![allow(dead_code)]` hides stale helpers in a crate whose value is a compact, auditable port. Concrete change: remove the crate-level allowance and either delete or use anything the compiler reports. `[gate-safe]`

- `crates/spin-pp/src/lib.rs:359` - The `timeout_is_parenthesised` unit test uses `contains`, while the rest of this crate depends on exact byte output, including trailing spaces. Concrete change: make the unit assertion exact for that small sample, leaving the corpus gate as the broad oracle check. `[gate-safe]`

- `crates/spin-pp/examples/pp.rs:2` - The example takes a path argument even though `spin -pp` reads stdin, and Phase 6's public behavior is stdin-driven. Concrete change: either rename the example intent ("pretty-print a file") or read stdin by default with an optional path for convenience. `[gate-safe]`
