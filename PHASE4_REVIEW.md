# Phase 4 Parser + AST Review

## BUGS

1. `crates/spin-parser/src/expr.rs:242` / `crates/spin-ast/src/expr.rs:99` - remote references only model `proc[index]@label`, and they do not require the left-hand name to be a declared proctype. `spin.y:866-871` also supports remote variable references (`PNAME[index]:pfld` and `PNAME:pfld`) and only accepts these forms for `PNAME`. Today `worker:x` is rejected, while `x@y` is accepted as a remote label even when `x` is just a variable. Suggested change: add an `Expr::RemoteVar { proc, index, field }` AST form, parse both `@` and `:` remote-reference suffixes only when `chan.name` is `NameKind::Proctype`, and let ordinary `name@label` fail unless the name was declared as a proctype. [gate-risk]

2. `crates/spin-parser/src/expr.rs:85` - the LTL Pratt parser gives `[]`/`<>` operands a floor that still consumes `U`/`V`/`W`, so `[] p U q` parses as `[] (p U q)`. In `spin.y:892-894`, `ALWAYS`/`EVENTUALLY` use `%prec NEG`, so the C parser reduces them as tight unary operators: `([] p) U q`. Suggested change: parse all LTL unary operators as factor-level operators, or call `ltl_bp` with a binding floor above the `UNTIL`/`RELEASE`/`WEAK_UNTIL` level; add tests for `[] p U q`, `<> p V q`, and `X p U q`. [gate-risk]

3. `crates/spin-parser/src/stmt.rs:417` - non-destructive receive syntax does not require the closing `>`. `recv_stmt` consumes `? < rargs` and only bumps `>` if present, so `ch ? < x` becomes a valid receive-poll statement. `spin.y:693-700` requires `LT rargs GT`. Suggested change: replace the conditional bump with `self.expect` for `Tok::Gt` when `poll` is true. [gate-risk]

4. `crates/spin-parser/src/stmt.rs:357` / `crates/spin-parser/src/inline.rs:118` - inline calls with return targets are not represented. C Spin supports `varref = INAME(args)` and wires `return expr` in the inline body to an assignment to that `varref` (`spin.y:745-751`, `spinlex.c:299-309`). The Rust parser treats `x = f(...)` as an assignment to a normal expression and cannot parse it once `f` is classified as an inline; it also accepts `return expr` outside inline context. Suggested change: add a distinct inline-call statement carrying an optional return target, expand `return expr` to `target = expr` only for that call form, and reject `return` when no inline return target is active. [gate-risk]

5. `crates/spin-parser/src/unit.rs:139` / `crates/spin-flow/src/build.rs:38` - `active [NAME]` with a constant initializer is parsed but later instantiated incorrectly. `spin.y:177-187` resolves `active [NAME]` through the symbol's constant initializer; the Rust AST stores `Expr::Var(name)`, and `spin-flow` falls back to active count `1` when `fold_const` fails. A model with `byte N = 2; active [N] proctype P() { ... }` should create two instances, but the current AST path creates one. Suggested change: either resolve `active` counts during parsing with the declaration table or preserve enough initializer metadata for a later resolver before flow construction. [gate-risk]

6. `crates/spin-parser/src/decl.rs:80` / `crates/spin-parser/src/decl.rs:121` - declaration sites that are `const_expr` in `spin.y` accept arbitrary runtime expressions. Array bounds (`spin.y:519`) and channel lengths (`spin.y:495`) are parsed with `expr(0)`, so inputs like `byte a[i + 1]` and `chan q = [len(x)] of { byte }` get ASTs even though C Spin requires constant expressions or the special initialized-name array-bound case. Suggested change: introduce a dedicated `const_expr` parser/evaluator for these sites, including the C special case for initialized scalar names if parity is required. [gate-risk]

7. `crates/spin-parser/src/unit.rs:56` - visible `mtype` value declarations are routed to normal declarations and rejected. `spin.y:401-407` accepts `vis TYPE asgn '{' nlst '}'` for `mtype` values and emits a non-fatal "cannot hidden/show/local mtype (ignored)" warning. The current top-level dispatch sees `hidden`/`show`/`local` first and calls `one_decl`, which expects a variable list after `mtype`. Suggested change: make `is_mtype_value_decl` understand an optional visibility prefix, or parse the third `one_decl` alternative in `decl.rs` and return a top-level `Unit::Mtype` plus warning metadata if warnings are modeled. [gate-risk]

8. `crates/spin-ast/src/expr.rs:137` - `fold_const` uses ordinary `i32` arithmetic after unchecked `i64 -> i32` casts. In debug builds, overflowing constant expressions can panic during downstream flow construction; in release builds they silently wrap in Rust's release semantics. C's `const_expr` evaluator mutates integer values and reports division/modulo by zero without panicking (`spin.y:782-800`). Suggested change: choose an explicit policy (`wrapping_*` for C-like behavior, or checked arithmetic with a parse error) and apply it consistently before downstream gates consume the AST. [gate-risk]

## SIMPLICITY

1. `crates/spin-parser/src/inline.rs:156` - `subst_stmt` handles `Stmt::For` in two separated places: the main match substitutes the body, then a trailing `if let` substitutes the range. This makes `For` the only statement whose substitution is split across the function. Suggested change: give `Stmt::For { var, range, body }` its own match arm that substitutes `var`, `range`, and `body` together; remove the post-match `if let`. [gate-safe]

2. `crates/spin-parser/src/expr.rs:270`, `crates/spin-parser/src/decl.rs:59`, `crates/spin-parser/src/decl.rs:138`, `crates/spin-parser/src/expr.rs:232`, `crates/spin-parser/src/unit.rs:250` - comma-list parsing is open-coded in several forms with slightly different empty/trailing-comma behavior. That makes grammar differences harder to audit. Suggested change: add small local helpers for "non-empty comma list", "possibly empty comma list until `)`", and "mtype name list with optional commas", then keep the grammar exceptions explicit at call sites. [gate-safe]

3. `crates/spin-parser/src/unit.rs:13` vs `crates/spin-parser/src/unit.rs:24` - public parse helpers have inconsistent post-processing: `parse_program` expands inlines, but `parse_unit` returns unexpanded inline calls. That is surprising for tests and small consumers. Suggested change: centralize parser finalization into one function, and make the API names explicit about whether they return raw parsed AST or the post-parse AST used by downstream phases. [gate-risk]

4. `crates/spin-parser/src/lib.rs:101` - `declare/is_kind` are a minimal symbol table embedded directly in the parser, but the parser now relies on symbol side effects for typedefs, proctypes, mtypes, and inlines. Suggested change: wrap this in a tiny `NameTable` with methods like `declare_mtype_values`, `is_typedef`, and `is_proctype`; that keeps grammar code from carrying `NameKind` comparisons and makes future scoping rules easier to add. [gate-safe]

## READABILITY

1. `crates/spin-parser/src/expr.rs:1`, `crates/spin-parser/src/stmt.rs:1`, `crates/spin-parser/src/unit.rs:1`, `crates/spin-parser/src/decl.rs:1`, `crates/spin-ast/src/stmt.rs:4`, `crates/spin-ast/src/unit.rs:4`, `crates/spin-ast/src/decl.rs:4` - several module comments still describe features as "later batch" or "deferred" even though they are implemented (`ltl`, `inline`, `trace`, ASI, typedef classification, mtype declarations, control flow). Suggested change: refresh these comments to state current scope and remaining gaps only. [gate-safe]

2. `crates/spin-parser/src/expr.rs:26` - the LTL precedence comment says `[]`/`<>` are looser than `U`/`W`/`V`, which conflicts with the grammar actions that give `ALWAYS`/`EVENTUALLY` `%prec NEG` (`spin.y:892-894`). Suggested change: after fixing the parser behavior, document the effective unary precedence rather than the raw `%left ALWAYS EVENTUALLY` table entry. [gate-safe]

3. `crates/spin-ast/src/stmt.rs:50` - `Stmt::Label(String, u32, Option<Box<Stmt>>)` is a positional tuple with a non-obvious middle field. Suggested change: make it a struct variant (`Label { name, body_line, body }`) so call sites do not need comments to remember what the `u32` means. [gate-safe]

4. `crates/spin-parser/src/stmt.rs:320` - `at_in` accepts both `Tok::In` and `Tok::Name("in")` because the parser does not set `lexer.in_for`. The comment explains the workaround, but it leaves a permanent-looking parser exception. Suggested change: set `self.lx.in_for = true` only while parsing the `for` header and then remove the `Name("in")` fallback if the corpus gates stay green. [gate-risk]

## NITS

1. `crates/spin-parser/src/unit.rs:250` - `nlst` allows `mtype = { }` by returning an empty list. `spin.y:1014` requires at least one `NAME`. Suggested change: parse the first name before the loop and error on an empty list. [gate-risk]

2. `crates/spin-parser/src/decl.rs:148` - `basetype` accepts any `Name` as a user type inside channel message types, even if it was never declared as a typedef. That may be intentional until full typing lands, but it differs from the stricter classification used by `one_decl`. Suggested change: either require `NameKind::Typedef` here or add a comment that this is intentionally postponed to the type checker. [gate-risk]

3. `crates/spin-parser/src/stmt.rs:160` - `printm` accepts any expression, but `spin.y:683-684` only accepts `varref` or `CONST`. Suggested change: parse `printm` with the same restricted forms as the C grammar unless later phases intentionally normalize broader expressions. [gate-risk]

4. `crates/spin-parser/src/unit.rs:160` / `crates/spin-parser/src/decl.rs:69` - proctype parameter lists currently reuse full declarations, including initializers, while `spin.y:138-140` rejects initializers in parameter lists via `has_ini`. Suggested change: add a parameter-list mode that rejects `ivar` initializers, or validate immediately after `decl_lst`. [gate-risk]

5. `crates/spin-parser/src/inline.rs:125` - cyclic or over-deep inline expansion silently leaves the `InlineCall` in the AST. C Spin reports a fatal cyclic/too-deep inline error (`spinlex.c:1081-1110`). Suggested change: return `Result` from inline expansion and surface these as parse/finalization errors instead of preserving an unexpanded call. [gate-risk]

## Verification

Read-only checks run during review:

- `cargo test -p spin-parser --test corpus_parse` passed.
- `cargo test -p spin-parser` passed.
- `cargo clippy -p spin-parser --all-targets -- -D warnings` passed.

## Second pass (extra-thorough)

Precedence audit against `Src/spin.y:79-97`, in order: `%right ASGN`; `%left SND O_SND RCV R_RCV`; `%left IMPLIES EQUIV`; `%left OR`; `%left AND`; `%left ALWAYS EVENTUALLY`; `%left UNTIL WEAK_UNTIL RELEASE`; `%right NEXT`; `%left '|'`; `%left '^'`; `%left '&'`; `%left EQ NE`; `%left GT LT GE LE`; `%left LSHIFT RSHIFT`; `%left '+' '-'`; `%left '*' '/' '%'`; `%left INCR DECR`; `%right '~' UMIN NEG`; `%left DOT`. The non-LTL expression ladder in `expr.rs` matches the ordinary binary order and left associativity (`||`, `&&`, bit-or/xor/and, equality, comparisons, shifts, add/sub, mul/div/mod) and parses prefix `~`, unary `-`, and `!` tighter than multiplicative operators. I did not find a new non-LTL precedence mismatch beyond findings already listed in the first pass; the first-pass LTL `[]`/`<>` `%prec NEG` issue remains valid and is not repeated here.

### BUGS

1. `crates/spin-parser/src/inline.rs:295` - inline substitution loses trailing fields when the actual argument is itself a compound reference. For `inline f(x) { x.y = 1 }` called as `f(a.b)`, C's textual expansion in `spinlex.c` produces `a.b.y = 1`, but `subst_varref` sets `vr.field = arg.field.clone().or(orig_field)`, so the original `.y` is dropped and the AST becomes `a.b = 1`. Suggested change: when both `arg.field` and `orig_field` exist, append the original field chain to the tail of the argument field chain; do the same kind of composition deliberately for index/field combinations and add tests for `f(a.b)`, `f(a[i].b)`, and body references like `x.y[z].w`. [gate-risk]

2. `crates/spin-parser/src/inline.rs:142` - inline parameter substitution skips declarations entirely. C expands inline text before parsing the call-site body, so parameters inside declaration names, initializer expressions, array bounds, and channel initializers are substituted (`inline f(v) { byte x = v }` called as `f(3)` should initialize with `3`). The Rust path leaves `StepKind::Decl(_)` untouched, so declaration initializers can retain an unbound parameter name or declare the formal name instead of the actual argument. Suggested change: substitute through `Decl`/`VarDecl` fields (`name`, `array`, `init`, channel length/types where applicable) or reject inline bodies that require declaration-token substitution until textual parity is implemented. [gate-risk]

3. `crates/spin-parser/src/unit.rs:67` / `crates/spin-parser/src/stmt.rs:220` / `crates/spin-parser/src/expr.rs:179` - embedded C forms are still rejected or unmodeled in all parser positions. `spin.y` has top-level `c_fcts`/`cstate`, statement `ccode`, and expression `cexpr`; this parser returns an error for top-level `c_code`/`c_decl`/`c_state`/`c_track`, and statement/expression positions fall through to "expected an expression." Suggested change: add AST nodes for `c_code`/`c_decl`/`c_state`/`c_track`/`c_expr` that preserve the raw body and strings, then route `unit`, `stmt`, and `expr` through those productions. [gate-risk]

4. `crates/spin-parser/src/decl.rs:38` / `crates/spin-parser/src/decl.rs:80` - width and subtype validation from `setptype` is missing. C Spin only permits `name : N` bit widths on `unsigned`, defaults bare `unsigned` to width 16 with a warning, rejects invalid widths (`<= 0` or `>= 32`), and treats `byte:foo x` as an error because typed sub-mtypes only apply to `mtype`. The AST currently accepts widths on any base type, leaves bare `unsigned` as `width: None`, and accepts a `subtype` on any `TYPE`, which can feed wrong masking downstream. Suggested change: validate `TypeSpec` plus each `VarDecl.width` after parsing `one_decl`, set the C-compatible unsigned default if warnings are not modeled separately, and reject non-`mtype` subtypes. [gate-risk]

5. `crates/spin-parser/src/decl.rs:149` - channel message type lists accept `unsigned`, but `spin.y:931-939` explicitly rejects `unsigned` as a message field type (`fatal("unsigned cannot be used as mesg type")`). This means `chan q = [1] of { unsigned }` parses to a `TypeSpec::Builtin` even though C Spin rejects it. Suggested change: make `basetype` error when `code == UNSIGNED`, and add a negative parser test for this channel initializer. [gate-risk]

6. `crates/spin-parser/src/expr.rs:202` - `run` is accepted anywhere an expression is parsed, but `spin.y:828-836` fatals when `run` is used outside a proctype context. This allows invalid top-level/global initializer expressions such as `byte x = run P()` to enter the AST, and also makes the standalone `parse_expr` helper more permissive than the grammar context it models. Suggested change: track parser context (`in proctype/init/never`) and reject `run_expr` outside it; keep a separate test-only expression parser mode if needed. [gate-risk]

7. `crates/spin-parser/src/unit.rs:305` - `provided (...)` accepts any expression, but C Spin runs `proper_enabler` and drops invalid enablers after a warning. In particular, constructs such as `provided (run P())` or local-only references should not survive as a process enabler. Suggested change: port `proper_enabler`'s whitelist (`nempty`/`full`/`len`/polls, globals, `_pid`, `_priority`, constants, `timeout`, `enabled`, `pc_value`, `get_priority`, and safe unary/binary composition) and reject or warn-and-clear invalid clauses. [gate-risk]

8. `crates/spin-parser/src/stmt.rs:258` - empty `if`/`do` options are accepted. `spin.y:754-768` requires each `option` to contain a `sequence`, and `sequence` requires at least one `step`; the current `sequence()` returns an empty `Sequence` when it sees `fi`, `od`, or another `::`, so `if :: fi` and `do :: :: break od` parse. Suggested change: make `options` require every parsed option sequence to contain at least one step, or add a `sequence_nonempty` helper for grammar sites that require it. [gate-risk]

9. `crates/spin-ast/src/stmt.rs:75` / `crates/spin-parser/src/stmt.rs:291` - `Stmt::For` does not carry the closing-brace line/file of its `for_post` body. Other compound statements preserve closing delimiter locations for downstream lookahead/state-line parity, but `for_post` calls `body()` and discards `body_end_loc()`. Flow construction then has to use the following statement's line for the synthetic loop body/join context, which can produce wrong `(state N)` source locations for range/in loops whose body ends on a different line. Suggested change: store `end_line`/`end_file` on `Stmt::For` and parse it through `body_end_loc`, matching `Atomic`, `DStep`, and `Block`. [gate-risk]

10. `crates/spin-parser/src/expr.rs:247` - malformed remote-label expressions with a compound left side silently drop the field chain. `a.b@L` is not a valid `spin.y` remote reference (`PNAME '@' NAME` or `PNAME '[' expr ']' '@' NAME`), but the parser first parses `a.b` as `cmpnd`, then constructs `RemoteLabel { proc: "a", index: None, label: "L" }`, losing `.b`. Suggested change: when handling `@`, reject any `VarRef` with `field.is_some()` and, as noted in the first pass, require the leading name to be a proctype. [gate-risk]

11. `crates/spin-parser/src/expr.rs:300` - receive typed-message arguments accept a trailing comma-list after the parenthesized group. `spin.y:1002-1008` has `rarg '(' rargs ')'` as a complete `rargs` alternative; `ch ? tag(x), y` should not parse as the flattened fields `[tag, x, y]`. The current loop continues after the typed group and consumes `, y`. Suggested change: after consuming the `rarg '(' rargs ')'` form, either return that flattened list or only continue in contexts that the C grammar permits; add negative tests for `ch ? tag(x), y` and `ch ?? tag(x), y`. [gate-risk]

### SIMPLICITY

1. `crates/spin-parser/src/decl.rs:38` - declaration parsing records raw subtype/width facts before knowing whether the base type allows them, leaving validity to downstream consumers that do not have the original grammar context. Suggested change: add a small `validate_decl_shape(&mut Decl)` immediately after `var_list` so unsigned width defaults, non-unsigned width warnings/errors, and typed-mtype restrictions live next to the grammar production. [gate-safe]

2. `crates/spin-parser/src/inline.rs:295` - composing substituted `VarRef`s is subtle enough to deserve a helper rather than inline `Option::or` logic. Suggested change: add `append_field_chain(base: VarRef, suffix: VarRef) -> VarRef` or `VarRef::with_suffix`, then use it from expression, receive-argument, and lvalue substitution paths. [gate-safe]

### READABILITY

1. `crates/spin-ast/src/stmt.rs:118` - the comment says `Step` equality ignores `line`, but the implementation ignores both `line` and `file`. That behavior is probably intentional for structural tests, but the comment is now incomplete and makes source-file parity easier to overlook. Suggested change: update the comment to say equality ignores source location (`line` and `file`) and add explicit location assertions where line/file behavior matters. [gate-safe]

2. `crates/spin-parser/src/tests.rs:1` - the test module says precedence and associativity are pinned to `spin.y`, but coverage only samples a few binary levels and does not enumerate every precedence row (`==` vs `<`, shifts vs comparisons, bit xor, modulo, conditional nesting, receive-poll with surrounding operators, or LTL associativity). Suggested change: add table-driven precedence tests generated from the `spin.y:79-97` order so future Pratt edits fail at the exact operator row that regresses. [gate-safe]

### NITS

1. `crates/spin-parser/src/tests.rs:920` - inline tests only cover scalar expression substitution. They do not cover declaration substitution, compound actuals (`f(a.b)`), receive arguments, nested inline calls with compound arguments, labels inside expanded inlines, or the recursion cap behavior. Suggested change: add focused tests for these expansion cases before changing `subst_varref`, because small-looking field-chain fixes can easily alter lvalue and receive-binding semantics. [gate-safe]

2. `crates/spin-parser/src/tests.rs:338` / `crates/spin-parser/src/tests.rs:590` - parser tests cover positive channel initializer and `for` parsing cases, but not the negative/line-sensitive cases found above (`unsigned` message fields, invalid typed subtypes, empty options, `for` closing-brace line/file). Suggested change: add negative tests for rejected grammar forms and direct AST location assertions for every compound statement variant. [gate-safe]

### Verification

Second-pass checks run during review:

- `cargo test -p spin-parser` passed.
