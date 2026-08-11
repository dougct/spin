//! Statement & sequence parsing — `spin.y`'s `stmnt`/`Stmnt`/`Special` and
//! `sequence`/`step`/`body`. Covers both linear statements and control flow
//! (`if`/`do`/`atomic`/`d_step`/`unless`/`for`/`select`, labels, inline calls).
//!
//! Sequences accept explicit `;`/`->` separators as well as the lexer's
//! synthesised `SEMI` (automatic semicolon insertion, see `lib.rs`), so real
//! source parses directly. Embedded-C statements (`c_code`/`c_expr`) are not
//! yet modelled.

use spin_ast::{Expr, ForRange, Sequence, Step, StepKind, Stmt, VarRef};
use spin_lexer::Tok;

use crate::Parser;

/// Parse a single statement from source text. A statement never stands alone in
/// C — it is always a one-step sequence, which allows a trailing `OS` separator —
/// so skip a trailing implied semi (e.g. the one `yylex` inserts after a bare
/// `else`, spinlex.c:1919) before requiring end of input.
pub fn parse_stmt(src: &str) -> Result<Stmt, String> {
    let mut p = Parser::new(src);
    let s = p.stmt()?;
    while matches!(p.peek(), Tok::Semi | Tok::Arrow) {
        p.bump();
    }
    p.finish()?;
    Ok(s)
}

/// Parse a `{ ... }` body (a brace-delimited sequence) from source text.
pub fn parse_body(src: &str) -> Result<Sequence, String> {
    let mut p = Parser::new(src);
    let seq = p.body()?;
    p.finish()?;
    Ok(seq)
}

impl Parser {
    /// `body : '{' sequence OS '}'`.
    pub(crate) fn body(&mut self) -> Result<Sequence, String> {
        Ok(self.body_end()?.0)
    }

    /// Like [`Parser::body`] but also returns the source line of the closing
    /// `}` (the terminal `@` state's line).
    pub(crate) fn body_end(&mut self) -> Result<(Sequence, u32), String> {
        self.body_end_loc().map(|(seq, line, _)| (seq, line))
    }

    pub(crate) fn body_end_loc(&mut self) -> Result<(Sequence, u32, Option<String>), String> {
        self.expect_char('{')?;
        let seq = self.sequence()?;
        // C's grammar has NO empty-sequence production (`sequence : step | sequence
        // MS step`, spin.y): an empty brace body `{ }` — a proctype/init/never/trace
        // body, a nested block, or an `atomic`/`d_step`/`for` body — is a syntax
        // error: the parser expects a `step` but sees the closing `}`
        // (`syntax error\tsaw ''}' = 125'` — note the TAB, then `aborting
        // (ana_stmnt)`). This is the single choke point for every brace-delimited
        // body, so reject it here to match the oracle (which emits no artifacts).
        // §3.16 / M7.5c.
        if seq.0.is_empty() {
            return Err("syntax error\tsaw ''}' = 125'".to_string());
        }
        let end = self.peek_line();
        let file = self.peek_file();
        self.expect_char('}')?;
        Ok((seq, end, file))
    }

    /// `sequence : step (MS step)*` with an optional trailing separator (`OS`).
    /// `MS`/`OS` are `;` or `->`. Raises `in_seq` so automatic-semicolon
    /// insertion is active for the steps (a newline becomes a step separator).
    pub(crate) fn sequence(&mut self) -> Result<Sequence, String> {
        self.in_seq += 1;
        let r = self.sequence_inner();
        self.in_seq -= 1;
        r
    }

    fn sequence_inner(&mut self) -> Result<Sequence, String> {
        // C's `open_seq(top)` (flow.c:44-49): `initialization_ok = top`. `top` is set
        // only by a unit's `body`; every nested sequence — a block, an `if`/`do` option,
        // an `atomic`/`d_step`/`for` body — opens with 0. (B34)
        self.init_ok = std::mem::take(&mut self.top_body_pending);
        let mut steps = Vec::new();
        loop {
            // stop at a sequence terminator: block end `}`, an option separator
            // `::`, the `fi`/`od` that close an if/do, or end of input.
            if matches!(
                self.peek(),
                Tok::Char('}') | Tok::Sep | Tok::Fi | Tok::Od | Tok::Eof
            ) {
                break;
            }
            let mut step = self.step()?;
            // C's `lineno`/`Fname` once bison has read the lookahead that ends this step
            // — the `MS`/`OS` separator, or the `}`/`fi`/`od`/`::` that closes the
            // sequence. Captured HERE, before the separator is consumed, because that is
            // where C is when the step's own rule reduces and when `add_seq` runs; a
            // later `nn(ZN, …, ZN, ZN)` inherits it (main.c:1353). [`Parser::peek`]
            // reports the state `yylex` delivers a token with, so a separator that
            // survived the lookahead names the token AFTER it, and one the lookahead
            // collapsed names itself ([`Parser::delivered_sep`]).
            step.after = Some((self.peek_line(), self.peek_file()));
            steps.push(step);
            // consume separators (one or more `;`/`->`)
            if matches!(self.peek(), Tok::Semi | Tok::Arrow) {
                while matches!(self.peek(), Tok::Semi | Tok::Arrow) {
                    self.bump();
                }
            } else {
                break;
            }
        }
        Ok(Sequence(steps))
    }

    /// `step : one_decl | XU vref_lst | stmnt | stmnt UNLESS stmnt`.
    fn step(&mut self) -> Result<Step, String> {
        let line = self.peek_line();
        let file = self.peek_file();
        if self.starts_decl() {
            return Ok(Step::new_at(line, file, StepKind::Decl(self.one_decl()?)));
        }
        // `xr`/`xs` exclusive-channel-access assertion.
        if let &Tok::Xu(code) = self.peek() {
            // C's `has_xu++` (spin.y, the `XU vref_lst` production) — a running global
            // read later by `if_seq` (flow.c:429).
            self.has_xu = true;
            self.bump();
            let chans = self.vref_lst()?;
            return Ok(Step::new_at(
                line,
                file,
                StepKind::Xu {
                    is_send: code == spin_lexer::XS,
                    chans,
                },
            ));
        }
        let st = self.stmt()?;
        // `stmnt : Special { initialization_ok = 0; } | Stmnt { initialization_ok = 0; }`
        // (spin.y:572-573) — every statement ends the body's leading declaration run,
        // whichever alternative it took. A `one_decl` or `xr`/`xs` step returned above
        // without reaching here, which is exactly why they do not. (B34)
        self.init_ok = false;
        // A `return e` just rewritten to `x = e` (A3) is stamped at `x`'s CALL SITE, not
        // the re-lexed body's def line captured above (C's `nn(h, ASGN, …)`). Overrides
        // `line`/`file` for this one statement; consumed so it never leaks to the next.
        let return_loc = self.pending_return_loc.take();
        // A bare-expression guard (`c`), `assert`, `printf`, `printm`, and `set_priority`
        // take their line from the `nn` first-arg, not the statement head — C's
        // `nn(ZN, t, expr, ZN)` (spin.y:685/712) uses the expr's origin, `nn($3=STRING,
        // PRINT, …)` (spin.y:682) the format string's line, `nn(ZN, PRINTM, $3, ZN)`
        // (spin.y:683-684) the arg (varref/CONST) line, and `nn(ZN, SET_P, $3, ZN)`
        // (spin.y:680) where `$3 = two_args = nn(ZN, ',', $1, $3)` (spin.y:951) — `nn`
        // prefers `rl`, so `two_args` (and thus SET_P) takes the SECOND (value) arg's
        // line (`Parser::nn_line`, which after `set_priority` parsing is the value arg's,
        // parsed last). An assignment/send/recv keeps its head (LHS/channel) line (C's
        // `nn($1, …, $1, …)`). Differs only for a statement whose `nn` arg sits on a
        // different source line than the leading keyword.
        let nn_headed = matches!(
            st,
            Stmt::Expr(_)
                | Stmt::Assert(_)
                | Stmt::Print { .. }
                | Stmt::Printm(_)
                | Stmt::SetPriority(..)
        );
        let stmt_line = if nn_headed { self.nn_line } else { line };
        // finding-005#2: an expanded inline call recorded its def line/file in
        // `inline_wrapper_loc`. Take it now (before an unless's second `stmt()`); the
        // wrapper element's `line`/`file` become the def's, its `head_*` stay the call
        // site (`line`/`file`).
        let wrapper = self.inline_wrapper_loc.take();
        if *self.peek() == Tok::Unless {
            self.bump();
            let escape = self.stmt()?;
            self.inline_wrapper_loc = None; // an inline *escape*'s stamp is unhandled (rare); don't leak
            let mut step = Step::new_at(
                line,
                file,
                StepKind::Stmt(Stmt::Unless {
                    body: Box::new(st),
                    escape: Box::new(escape),
                }),
            );
            if let Some((dsl, dsf)) = wrapper {
                step.line = dsl;
                step.file = dsf;
            }
            return Ok(step);
        }
        // `line` is the state line (nn for an expr/assert guard); `head_line` is the
        // first-token line, which C's parser lookahead stamps on a *preceding*
        // if/do's join target. They differ only for a multi-line expr/assert guard.
        let mut step = Step::new_at(stmt_line, file, StepKind::Stmt(st));
        step.head_line = line;
        if let Some((dsl, dsf)) = wrapper {
            step.line = dsl;
            step.file = dsf;
        }
        // A3: a `return`-rewritten assign takes the call site's line/file (C's
        // `nn(h, ASGN, …)`), overriding the re-lexed body's def line. `head_line` too, so a
        // preceding if/do in the body joins at the call site (one line per node in C).
        if let Some((rl, rf)) = return_loc {
            step.line = rl;
            step.head_line = rl;
            step.file = rf;
        }
        Ok(step)
    }

    /// A declaration begins with a visibility keyword, a `TYPE` token, or a
    /// typedef'd type name (`UNAME`).
    fn starts_decl(&mut self) -> bool {
        if matches!(
            self.peek(),
            Tok::Hidden | Tok::Show | Tok::IsLocal | Tok::Type(_)
        ) {
            return true;
        }
        if let Tok::Name(n) = self.peek() {
            let n = n.clone();
            return self.is_kind(&n, crate::NameKind::Typedef);
        }
        false
    }

    /// `stmnt` — dispatch on the leading token.
    pub(crate) fn stmt(&mut self) -> Result<Stmt, String> {
        // label : NAME ':' [stmt]. A *proctype* name before `:` is a remote-variable
        // reference (`PNAME ':' pfld`, spin.y:868), NOT a label — C's separate NAME/PNAME
        // token classes disambiguate; here we must reject a declared proctype so the
        // remote-var guard `P:x` is parsed as an expression, not a `P:` label.
        let head_name = match self.peek() {
            Tok::Name(n) => Some(n.clone()),
            _ => None,
        };
        let label_head = head_name
            .as_deref()
            .is_some_and(|n| !self.is_kind(n, crate::NameKind::Proctype));
        if label_head && *self.peek_at(1) == Tok::Char(':') {
            // C's `set_lab` keys the redeclare check on the label's block scope
            // (`s->bscp` = `CurScope`), captured HERE before the body opens any nested `{`
            // block. `set_cur_scope`'s `if (context)` guard applies (a source never's label
            // gets `_`), so use `dump_scope`, not raw `cur_scope`. W23 / dumplabels.
            let label_scope = self.dump_scope();
            let name = self.name()?;
            self.bump(); // ':'
                         // a bare `label:` is allowed (guards skip); else a statement follows
            let inner_line = self.peek_line();
            let inner_file = self.peek_file();
            let body = if matches!(
                self.peek(),
                Tok::Char('}') | Tok::Semi | Tok::Arrow | Tok::Eof
            ) {
                None
            } else {
                Some(Box::new(self.stmt()?))
            };
            // finding-005#2 labelled case: if the body is an inline call, its wrapper
            // block takes the DEF line/file (diskhead `progress_N: Serve_client(N)` is
            // the inline's `{`); otherwise the label's own line + its cpp-mapped file
            // (C's `Fname` — needed for the W18 `error: (file:line)` render under a
            // `#line`/included-file label; equals the model path for a single-file model).
            let (body_line, body_file) = match self.inline_wrapper_loc.take() {
                Some((dsl, dsf)) => (dsl, dsf),
                // A label whose body is a `return e` just rewritten to `x = e` (A3): C
                // stamps the assign at the CALL SITE (`nn(h, ASGN, …)`), and its `close_seq`
                // W18 fatal follows that line — not the def line the re-lexed body carries.
                // `pending_return_loc` (peeked, `step` consumes it) holds that call site.
                // A plain-call inline body's label (`inline g(){ L: skip }`) has no rewrite,
                // so it keeps the def line, matching C (C7). `body_line` feeds only the W18
                // fatal, so this never affects valid codegen.
                None => match &self.pending_return_loc {
                    Some((rl, rf)) => (*rl, rf.clone()),
                    None => (inner_line, inner_file),
                },
            };
            // C's `set_lab` reduces here (after the labeled statement), so the lookahead
            // for the redeclare diagnostic's `saw`/`near` suffix is now in `peek()`. W23.
            self.note_label_decl(&name, label_scope);
            return Ok(Stmt::Label {
                name,
                body_line,
                body_file,
                body,
            });
        }

        match self.peek().clone() {
            Tok::Assert => {
                self.bump();
                // `ASSERT full_expr` (spin.y:685) — a `full_expr`, so `assert(empty(q))`
                // is legal where `printf("%d", empty(q))` is not (an `expr` arg).
                Ok(Stmt::Assert(Box::new(self.full_expr()?)))
            }
            Tok::Print => self.print_stmt(),
            Tok::Printm => {
                // `PRINTM '(' varref ')'` or `PRINTM '(' CONST ')'` only
                // (spin.y:683-684) — an mtype name lexes to a leaf here. An
                // arbitrary expression like `printm(1+2)` is a C syntax error.
                self.bump();
                self.expect_char('(')?;
                let e = self.expr(0)?;
                if !matches!(e, Expr::Var(_) | Expr::Const(_) | Expr::Mtype(_)) {
                    return Err(format!(
                        "printm expects a variable or constant, found {e:?}"
                    ));
                }
                self.expect_char(')')?;
                Ok(Stmt::Printm(Box::new(e)))
            }
            Tok::SetP => {
                self.bump();
                self.expect_char('(')?;
                let pid = self.expr(0)?;
                self.expect_char(',')?;
                let val = self.expr(0)?;
                self.expect_char(')')?;
                Ok(Stmt::SetPriority(Box::new(pid), Box::new(val)))
            }
            Tok::Else => {
                self.bump();
                Ok(Stmt::Else)
            }
            Tok::Break => {
                self.bump();
                Ok(Stmt::Break)
            }
            Tok::Goto => {
                self.bump();
                Ok(Stmt::Goto(self.name()?))
            }

            // ---- control flow ----
            Tok::If => self.if_do(true),
            Tok::Do => self.if_do(false),
            Tok::Atomic => {
                self.bump();
                let (body, end_line, end_file) = self.body_end_loc()?;
                Ok(Stmt::Atomic(body, end_line, end_file))
            }
            Tok::DStep => {
                self.bump();
                let (body, end_line, end_file) = self.body_end_loc()?;
                Ok(Stmt::DStep(body, end_line, end_file))
            }
            Tok::Char('{') => {
                let (body, end_line, end_file) = self.body_end_loc()?;
                Ok(Stmt::Block(body, end_line, end_file))
            }
            Tok::Return => {
                // C's `return_statement` (spinlex.c:298): `return e` is NOT control flow —
                // inside an inline called as `x = f(...)` it rewrites to the assignment
                // `x = e` (the call's r-value target), so code after it still runs and the
                // generated code is a plain assignment. Outside such a context (a plain-call
                // inline, or top level) C raises `return statement outside inline` (A3/C4;
                // for the top-level case the oracle actually segfaults on a null stub — the
                // port rejects cleanly instead of crashing).
                self.bump();
                let e = self.full_expr()?; // `RETURN full_expr` (spin.y:751)
                match self.inline_rval.last() {
                    Some(Some((target, line, file))) => {
                        // Stamp the assign at the call site (C's `nn(h, ASGN, …)`), not the
                        // re-lexed body's def line — `step` consumes `pending_return_loc`.
                        self.pending_return_loc = Some((*line, file.clone()));
                        // C's `lookup("rv_")` (spinlex.c:304) registers a type-0 `rv_` local
                        // in the enclosing body context — record it so the generator's `k`
                        // gate emits that proctype's empty `#ifdef VAR_RANGES` block (A3).
                        if let Some(ctx) = &self.cur_ctx {
                            self.return_inline_ctxs.insert(ctx.clone());
                        }
                        Ok(Stmt::Assign(target.clone(), Box::new(e)))
                    }
                    _ => Err("return statement outside inline".to_string()),
                }
            }
            Tok::For => self.for_stmt(),
            Tok::Select => self.select_stmt(),

            // `c_code { ... }` embedded-C statement (the lexer captured the body).
            Tok::CCode(_) => {
                let cb = match self.bump() {
                    Tok::CCode(cb) => cb,
                    _ => unreachable!(),
                };
                let name = self.next_c_code_name();
                Ok(Stmt::CCode {
                    name,
                    body: cb.body,
                    prec: cb.prec,
                    line: cb.dln,
                })
            }

            // an inline call `name(args)` (name classified as an inline) — a plain call,
            // no r-value target (C's `pickup_inline(..., ZN)`, spin.y:740).
            Tok::Name(n)
                if self.is_kind(&n, crate::NameKind::Inline)
                    && *self.peek_at(1) == Tok::Char('(') =>
            {
                self.inline_call(None)
            }
            Tok::Name(_) => self.varref_led_stmt(),
            // run / constants / probes / (expr) / !expr ... used as a guard.
            // `Stmnt : full_expr { nn(ZN,'c',$1,ZN) }` (spin.y:712) — the widest of C's
            // six `full_expr` slots, and the one that makes a bare `empty(q)` an option
            // guard while `!empty(q)` is a syntax error.
            _ => Ok(Stmt::Expr(Box::new(self.full_expr()?))),
        }
    }

    /// `INAME l_par args r_par` — a call to an inline definition, expanded AT PARSE
    /// TIME (C's `pickup_inline`/`getinline`, spinlex.c:1076/313): parse the actuals,
    /// then redirect the live lexer into `{ raw_body }` with each formal textually
    /// replaced by its actual and parse the body block IN THE LIVE PARSER. Parsing
    /// in-scope is what makes W19 (per-call scope) / W21 (declaration-order symbols) fall
    /// out; the raw IArg token-text splice (not AST re-rendering) makes W22 (inner parens
    /// kept, no auto-parenthesizing) fall out; and the retained actuals drive W20 call-site
    /// feature accounting. See `plans/INLINE-PARSETIME-PLAN.md` (M3-M8).
    fn inline_call(&mut self, rval: Option<(VarRef, u32, Option<String>)>) -> Result<Stmt, String> {
        let name = self.name()?;
        // Capture each actual's raw token text (C's `IArg_cont`, spinlex.c:1965): begin
        // BEFORE the `(` so the outer call paren is the nest-0 opener (reset + dropped);
        // inner parens are KEPT and CONSTs render decimal (C's `%d`). `args` is still the
        // parsed expr list — needed for arity, finding-017 var reads, and the W20 feature
        // scan; the substitution text now comes from the raw capture (M5), not the AST.
        self.begin_iarg();
        self.expect_char('(')?;
        let args = self.arg_list()?;
        self.expect_char(')')?;
        let iarg_text = self.end_iarg();

        // C `find_inline` + arity check (spinlex.c:1079/1087). The def must be declared
        // before the call (declaration order); a forward call finds nothing → reject.
        let def = self
            .inline_defs
            .get(&name)
            .cloned()
            .ok_or_else(|| format!("undefined inline: {name}"))?;
        if args.len() != def.params.len() {
            return Err(format!("wrong nr of params on call of '{name}'"));
        }
        // C's cyclic check + MAXINL depth cap (spinlex.c:1107-1110 / 1081).
        if self.lx.inline_stack_active(&name) {
            return Err(format!("cyclic inline attempt on: {name}"));
        }
        if self.lx.inline_stack_depth() >= 32 {
            return Err("inlines nested too deeply".to_string());
        }
        // finding-017: vars read in an actual are accessed at the call site (C
        // `trapwonly`) so NOT auto-hidden. Nested-call actuals already carry the outer
        // caller's vars (the lexer substituted them).
        for a in &args {
            crate::inline::collect_actual_vars(a, &mut self.inline_reads);
        }
        // (#2/W20, M6) C runs each actual's parse-time accounting at the call site
        // (`enabled`/`get_priority`/`_priority`/`_last`/remote — spin.y:841 / main.c:1420 /
        // spinlex.c:1846-1849) regardless of whether the body uses the parameter, and a
        // remote ref there also marks the label + interns `_p` in the CALLER's context.
        // Retain the parsed actuals tagged with the enclosing context so `facts`/codegen
        // reproduce those once-per-call effects. No bail — the accounting is now ported.
        let ctx = self.cur_ctx.clone().unwrap_or_default();
        self.inline_actuals.push((ctx, args));
        // Actual text for the formal→actual splice (C's `anms[j] = IArg_cont[j]`,
        // spinlex.c:1094): the RAW captured token text, not re-rendered from the AST. This
        // keeps inner parens (`f((y))`→`(y) = 1`, a body-parse syntax error — W22) and
        // never auto-parenthesizes (`g(a+b)` into `x = p * 2` splices `x = a+b * 2` =
        // `x=(a+(b*2))`, matching C — AST re-rendering would fold to `(a+b)*2`, the
        // §0.5 latent precedence bug). C copies params-count slots in order; IArg splits on
        // EVERY comma so `iarg_text.len() >= args.len() == params.len()` (arity checked
        // above), and `zip` takes exactly params.len() slots — mirroring `IArg_cont[0..j]`.
        let subst: Vec<(String, String)> = def.params.iter().cloned().zip(iarg_text).collect();

        // Redirect the live lexer into `{ raw_body }` at the def origin. The buf must be
        // empty (we just consumed `)`); C sets `last_token = SEMI` so no ASI fires at the
        // boundary.
        debug_assert!(
            self.buf.is_empty(),
            "inline redirect with buffered lookahead"
        );
        self.last = Tok::Semi;
        let body_src: Vec<char> = std::iter::once('{')
            .chain(def.raw_body.chars())
            .chain(std::iter::once('}'))
            .collect();
        self.lx.push_inline_source(
            body_src,
            subst,
            name.clone(),
            def.start_line,
            def.start_file.clone(),
        );
        // While the body is re-lexed, C's `is_inline()` returns this inline's `uiid`
        // (spinlex.c:353); a label declared in the body keys its redeclare check on it
        // (W23), so it never collides with the caller's labels or another inline's.
        let saved_uiid = self.cur_uiid;
        self.cur_uiid = self.inline_uiids.get(&name).copied().unwrap_or(0);
        // C's `Inline_stub[Inlining]->rval` (spinlex.c:301): while this body is re-lexed, a
        // `return e` inside it rewrites to `rval = e` (`return_statement`). Push the target
        // (Some for `x = f(...)`, None for a plain call) so nested calls see their own.
        self.inline_rval.push(rval);
        // Parse the `{ … }` block (drives live scope via `bump`; rejects an empty
        // spliced body `{ }` exactly as C does). Use the def's own closing line/file for
        // the wrapper (as the old expander did), not the computed one.
        let body_result = self.body_end_loc();
        self.inline_rval.pop();
        self.cur_uiid = saved_uiid; // restore on every path (incl. the errors below)
                                    // A substitution fatal (cyclic / formal-as-struct-field, `inline_actual_for`)
                                    // raised while re-lexing the body is deferred into the lexer error slot
                                    // (`ensure` turns a lex `Err` into `Eof` + `lex_err`) — which would otherwise
                                    // surface only at `finish()`, after body_end_loc's empty-body error masks it.
                                    // Surface it first (before `body_end_loc`'s empty-body error can mask it).
        if let Some(e) = self.lex_err.take() {
            return Err(e);
        }
        let (seq, _end_line, _end_file) = body_result?;
        // (#1/W19, M4) a body-declared local is scope-mangled per call site by C: the body
        // is parsed IN the live parser, so `bump`'s block-scope counter (`scope_seq`,
        // spinlex.c:1708) + `declare_scoped` already rename it `_1_1_t`/`_1_2_t` per call.
        // No bail needed — the live in-scope parse reproduces C's lex-order scope counting.
        // finding-005#2 stamping: the wrapper element takes the DEF line/file (its `{`),
        // while a preceding if/do join lookahead takes the CALL SITE (the Step's head_*).
        // Recorded for `step()` / the labelled-call path.
        self.inline_wrapper_loc = Some((def.start_line, def.start_file.clone()));
        Ok(Stmt::Block(seq, def.end_line, def.end_file))
    }

    /// Test-only (M2): capture the raw `IArg_cont` token text of an inline-style arg
    /// list `( … )` at the current position, exactly how M3's `inline_call` will drive
    /// it — begin BEFORE the `(` (so the outer paren is the nest-0 opener, dropped),
    /// parse the actuals, end AFTER the `)`. Returns one string per actual.
    #[cfg(test)]
    pub(crate) fn capture_arg_list(&mut self) -> Result<Vec<String>, String> {
        self.begin_iarg();
        self.expect_char('(')?;
        let _ = self.arg_list()?;
        self.expect_char(')')?;
        Ok(self.end_iarg())
    }

    /// `IF options FI` / `DO options OD`.
    fn if_do(&mut self, is_if: bool) -> Result<Stmt, String> {
        self.bump(); // if / do
        let opts = self.options()?;
        let (close, name) = if is_if {
            (Tok::Fi, "fi")
        } else {
            (Tok::Od, "od")
        };
        if *self.peek() != close {
            return Err(format!("expected '{name}', found {:?}", self.peek()));
        }
        let end_line = self.peek_line();
        let end_file = self.peek_file();
        self.bump();
        // `else`+i/o diagnostic (`if_seq`, flow.c:424, M7.5d): an `if`/`do` with an
        // `else` option AND some non-else option whose first (guard) statement
        // references a channel is a `non_fatal` "dubious use of 'else' combined with
        // i/o,". C's `lineno`/`yychar`/`yytext` at that reduction are the LOOKAHEAD
        // just consumed past `fi`/`od` — here `peek()` — so the suffix and line match
        // for the common followers (`}`, `;`, `od`/`fi`, `::` via ASI). pan.* is
        // unchanged (the sibling `n->val = 1` is applied downstream by `has_badelse`).
        self.check_else_io(&opts);
        Ok(if is_if {
            Stmt::If(opts, end_line, end_file)
        } else {
            Stmt::Do(opts, end_line, end_file)
        })
    }

    /// Port of `if_seq`'s bad-else check (flow.c:424): record the M7.5d `else`+i/o
    /// diagnostic when `opts` has an `else` option and some other option's first
    /// statement references a channel. Mirrors `spin_pangen`'s `opts_are_bad_else`
    /// (both call the shared `spin_ast::has_chanref`), so the diagnostic fires exactly
    /// when the `n->val = 1` (pan.*) effect does.
    fn check_else_io(&mut self, opts: &[Sequence]) {
        let mut has_else = false;
        let mut ref_chans = false;
        for opt in opts {
            match opt.0.first().and_then(|st| match &st.kind {
                StepKind::Stmt(s) => Some(s),
                _ => None,
            }) {
                Some(Stmt::Else) => has_else = true,
                Some(s) => ref_chans |= spin_ast::has_chanref(s),
                None => {}
            }
        }
        if !(has_else && ref_chans) {
            return;
        }
        // C's `non_fatal` uses `yychar` (the parser lookahead) for the ` statement
        // separator` / `\tsaw '…'` part and `yytext`/`lineno` (the LEXER's state) for the
        // ` near '…'` part and the reported line. Both come off the SAME buffered token
        // here, because `Parser::delivered_sep` stamps a separator that `yylex` KEEPS with
        // the state of the token it is holding (`hold = lex()`, spinlex.c:1954) — and a
        // separator the lookahead COLLAPSES (spinlex.c:1955-1960) is never delivered at
        // all, so whatever `self.peek()` returns is `yychar`, whichever arm C took.
        //
        // That is why `if … fi` followed by a newline and `}` reports `saw ''}' = 125'`
        // and not ` statement separator` (the one-newline pair that pins ROADMAP 1.5),
        // while `fi;;` and a newline report ` statement separator` at the SECOND `;`'s OWN
        // line — the collapsed token, for which C has no `hold` to take a line from.
        let yychar = self.peek().clone();
        let (yytext, line, file) = (self.peek_at_text(0), self.peek_line(), self.peek_file());
        let suffix = crate::diag::nn_suffix(&yychar, &yytext);
        // flow.c:429-436 — the SAME site is a `fatal` when an `xr`/`xs` assertion has
        // been seen and a `non_fatal` (immediately undone by `nr_errs--`) otherwise:
        //     if (has_xu) fatal("invalid use of 'else' combined with i/o and xr/xs
        //                        assertions,", 0);
        //     else        non_fatal("dubious use of 'else' combined with i/o,", 0);
        //     nr_errs--;
        // The port only ever took the second arm, so a model the oracle REJECTS (exit 1,
        // no artifacts) generated a full verifier and exited 0.
        self.diags.push(if self.has_xu {
            spin_ast::Diagnostic::Fatal {
                line,
                file,
                msg: format!(
                    "invalid use of 'else' combined with i/o and xr/xs assertions,{suffix}"
                ),
            }
        } else {
            spin_ast::Diagnostic::NonFatal {
                line,
                file,
                msg: format!("dubious use of 'else' combined with i/o,{suffix}"),
                // The `nr_errs--` applies only to this arm; `fatal` exits with 1 anyway.
                counts: false,
            }
        });
    }

    /// `options : (SEP sequence)+` — one or more `:: ...` option sequences.
    fn options(&mut self) -> Result<Vec<Sequence>, String> {
        let mut opts = Vec::new();
        while *self.peek() == Tok::Sep {
            let marker = self.peek_line(); // the option's `::` (SEP) line
            self.bump(); // ::
            let mut seq = self.sequence()?;
            // Every `::` arm must contain at least one step (spin.y:766: an
            // `option` is `SEP sequence`, and `sequence` is non-empty) — so
            // `if :: fi` and `do :: :: break od` are syntax errors. (Empty `{ }`
            // bodies are parsed by `body`, not here, so they stay legal.)
            if seq.0.is_empty() {
                return Err(format!("empty option sequence, found {:?}", self.peek()));
            }
            // Record the `::` marker line on the option's first step (its C `lineno`
            // after the previous option, for a trailing nested if/do's join target).
            seq.0[0].opt_marker = Some(marker);
            // C's `close_seq(6)` label-placement warning is NOT decided here: its test is
            // `has_lab(s->frst, 0)` on the BUILT option sequence (flow.c:161), and the
            // built sequence does not always start with the labelled statement — a `do`
            // puts its loop-back target upfront (flow.c:445) and a `for`/`select` its
            // init assignment, so `:: L: do … od` is legal. `spin_flow`'s
            // `check_close_seq` makes the call, on `FlowGraph::parse_diags`.
            opts.push(seq);
        }
        if opts.is_empty() {
            return Err(format!("expected '::' option, found {:?}", self.peek()));
        }
        Ok(opts)
    }

    /// `for_pre (':' expr DOTDOT expr | IN varref) r_par for_post`.
    fn for_stmt(&mut self) -> Result<Stmt, String> {
        self.bump(); // for
        self.expect_char('(')?;
        let var = self.cmpnd()?;
        // For `in`, the src is parsed now but the `CurScope` (for the temp name) is
        // captured only after `)` — matching C's mid-rule `for_index`, which runs after
        // `r_par` and before the body `{` is lexed (so the body brace is not counted).
        let in_src = if *self.peek() == Tok::Char(':') {
            self.bump();
            let lo = self.expr(0)?;
            self.expect_dotdot()?;
            let hi = self.expr(0)?;
            Err(ForRange::Range(Box::new(lo), Box::new(hi)))
        } else if self.at_in() {
            self.bump(); // in
            Ok(self.cmpnd()?)
        } else {
            return Err(format!(
                "expected ':' or 'in' in for, found {:?}",
                self.peek()
            ));
        };
        self.expect_char(')')?;
        let range = match in_src {
            Ok(src) => ForRange::In(src, self.cur_scope()),
            Err(range) => range,
        };
        // -d: `for (x in chan)` creates the `_f0r_t3mp<scope>` counter in `all_names` at the
        // for-head (C's `for_index`, flow.c:966, runs after `)` and before the body `{` — so
        // its `{scope}` excludes the body brace). The renderer sizes it BYTE/SHORT off the
        // channel's buffer (flow.c:1002). A for-RANGE reuses its own loop variable (no temp).
        if let ForRange::In(src, scope) = &range {
            self.record_for_temp(src.name.clone(), scope.clone());
        }
        let (body, end_line, end_file) = self.for_post()?;
        Ok(Stmt::For {
            var,
            range,
            body,
            end_line,
            end_file,
        })
    }

    /// Record a `for (x in chan)` counter `_f0r_t3mp<scope>` in the `-d` dump (E5-d). The
    /// name suffix and `{scope}` are both the for-head `cur_scope`; `for_temp_chan` lets the
    /// renderer size it BYTE/SHORT off `chan`'s buffer. Type left BYTE here as a base.
    fn record_for_temp(&mut self, chan: String, scope: String) {
        let context = self.dump_ctx.clone();
        let bscp = self.dump_scope();
        self.dump_syms.push(spin_ast::DumpSym {
            type_code: spin_lexer::BYTE,
            name: format!("_f0r_t3mp{scope}"),
            owner: None,
            context,
            nel: 1,
            is_array: false,
            val: 0,
            struct_name: None,
            param_pos: 0,
            chan_fields: Vec::new(),
            bscp,
            for_temp_chan: Some(chan),
        });
    }

    /// `for_post : ['; '] '{' sequence '}'`, returning the body's closing `}` line/file.
    fn for_post(&mut self) -> Result<(Sequence, u32, Option<String>), String> {
        if *self.peek() == Tok::Semi {
            self.bump();
        }
        self.body_end_loc()
    }

    /// `SELECT l_par varref ':' expr DOTDOT expr r_par`.
    fn select_stmt(&mut self) -> Result<Stmt, String> {
        self.bump(); // select
        self.expect_char('(')?;
        let var = self.cmpnd()?;
        self.expect_char(':')?;
        let from = self.expr(0)?;
        self.expect_dotdot()?;
        let to = self.expr(0)?;
        self.expect_char(')')?;
        Ok(Stmt::Select {
            var,
            from: Box::new(from),
            to: Box::new(to),
        })
    }

    /// `in` keyword. NB: until the lexer feedback loop sets `in_for`, the lexer
    /// emits `in` as a plain `NAME`, so accept either form here.
    fn at_in(&mut self) -> bool {
        matches!(self.peek(), Tok::In) || matches!(self.peek(), Tok::Name(n) if n == "in")
    }

    fn expect_dotdot(&mut self) -> Result<(), String> {
        if *self.peek() == Tok::DotDot {
            self.bump();
            Ok(())
        } else {
            Err(format!("expected '..', found {:?}", self.peek()))
        }
    }

    /// `PRINT l_par STRING prargs r_par` — `printf("fmt", args)`.
    fn print_stmt(&mut self) -> Result<Stmt, String> {
        self.bump(); // printf
        self.expect_char('(')?;
        // C's `nn($3, PRINT, $5, ZN)` (spin.y:682) takes the node's line from its first
        // arg `$3` = the STRING token (`nn`'s `s && s->fn` branch, main.c:1344). So a
        // print's line is the FORMAT STRING's line, not the `printf` keyword's — they
        // differ for a printf whose `(` and string sit on different source lines. Capture
        // it here and publish via `nn_line` AFTER the args are parsed (the arg `expr()`
        // calls overwrite `nn_line`, so setting it last is what makes it stick).
        let str_line = self.peek_line();
        let fmt = match self.bump() {
            Tok::Str(s) => s,
            other => return Err(format!("expected a format string, found {other:?}")),
        };
        let mut args = Vec::new();
        while *self.peek() == Tok::Char(',') {
            self.bump();
            args.push(self.expr(0)?);
        }
        self.expect_char(')')?;
        self.nn_line = str_line;
        Ok(Stmt::Print { fmt, args })
    }

    /// A statement that begins with a `varref`: assignment, incr/decr, send,
    /// receive, or (falling through) a guard expression.
    fn varref_led_stmt(&mut self) -> Result<Stmt, String> {
        let head_line = self.peek_line();
        let vr = self.cmpnd()?;
        // A remote-variable guard `P[i]:x` (proctype name + `:`) is an expression
        // statement, not an assignment/send/recv (mirrors `name_or_recv_poll`).
        if *self.peek() == Tok::Char(':')
            && vr.field.is_none()
            && self.is_kind(&vr.name, crate::NameKind::Proctype)
        {
            self.bump();
            let idx_line = self.vr_index_nn_line;
            let rv = self.remote_var_suffix(vr.name, vr.index, idx_line)?;
            let e = self.led_loop(rv, 0)?;
            return Ok(Stmt::Expr(Box::new(e)));
        }
        match self.peek().clone() {
            Tok::Asgn => {
                self.bump();
                // `x = f(...)` where `f` is an inline: the inline-call-as-r-value form
                // (C's `varref ASGN INAME l_par args r_par`, spin.y:745). Expand the body
                // in-scope with `x` as the r-value target so each `return e` inside becomes
                // `x = e` (`pickup_inline(sym, args, $1)` → `return_statement`). The result
                // is the inlined body block, NOT a `Stmt::Assign` of the whole call. Carry
                // `x`'s call-site line/file so the rewritten assign is stamped there (C's
                // `nn(h, ASGN, …)`), not at the re-lexed body's def line.
                if let Tok::Name(n) = self.peek().clone() {
                    if self.is_kind(&n, crate::NameKind::Inline)
                        && *self.peek_at(1) == Tok::Char('(')
                    {
                        let head_file = self.peek_file();
                        return self.inline_call(Some((vr, head_line, head_file)));
                    }
                }
                // `Stmnt : varref ASGN full_expr` (spin.y:659), so `x = empty(q)` is
                // legal — verified against the oracle.
                Ok(Stmt::Assign(vr, Box::new(self.full_expr()?)))
            }
            Tok::Incr => {
                self.bump();
                Ok(Stmt::Incr(vr))
            }
            Tok::Decr => {
                self.bump();
                Ok(Stmt::Decr(vr))
            }
            Tok::Snd => self.send_stmt(vr, false),
            Tok::OSnd => self.send_stmt(vr, true),
            Tok::Rcv => self.recv_stmt(vr, false, head_line),
            Tok::RRcv => self.recv_stmt(vr, true, head_line),
            // otherwise it is the start of a guard expression. This `varref`-led path
            // bypasses `nud`, so seed the C `nn` origin with the varref's head line
            // (`nn(ZN,'c',varref,ZN)` → the varref's line); `led_loop` overrides it with
            // the right operand's line if an infix operator follows.
            _ => {
                self.nn_line = head_line;
                let e = self.led_loop(Expr::Var(vr), 0)?;
                Ok(Stmt::Expr(Box::new(e)))
            }
        }
    }

    /// `varref (SND|O_SND) margs` — send statement. `margs` is a comma list, or
    /// the typed-message form `tag(field, ...)` (`expr '(' arg ')'`) which is
    /// flattened into the field list.
    fn send_stmt(&mut self, chan: VarRef, sorted: bool) -> Result<Stmt, String> {
        self.bump(); // ! or !!
        let mut args = vec![self.expr(0)?];
        if *self.peek() == Tok::Char('(') {
            // typed message: tag(f1, f2, ...)
            self.bump();
            args.extend(self.arg_list()?);
            self.expect_char(')')?;
        } else {
            while *self.peek() == Tok::Char(',') {
                self.bump();
                args.push(self.expr(0)?);
            }
        }
        Ok(Stmt::Send { chan, args, sorted })
    }

    /// `varref (RCV|R_RCV) [ '<' ] rargs [ '>' ]` — receive statement. The
    /// `ch?[..]` bracketed form is a *poll expression* handled in `varref_led`'s
    /// fallthrough (it is parsed as a guard), not here. `head_line` is the
    /// channel varref's HEAD line, threaded through for the poll path's `nn`.
    fn recv_stmt(&mut self, chan: VarRef, random: bool, head_line: u32) -> Result<Stmt, String> {
        // a bracketed `?[` is the poll *expression* — treat the whole thing as a
        // guard rather than a receive statement.
        if *self.peek_at(1) == Tok::Char('[') {
            let e = self.expr_from_varref(chan, head_line)?;
            return Ok(Stmt::Expr(Box::new(e)));
        }
        self.bump(); // ? or ??
        let poll = *self.peek() == Tok::Lt; // ch?<rargs> non-destructive poll
        if poll {
            self.bump();
        }
        let args = self.recv_args()?;
        if poll {
            // `varref ? < rargs >` — the closing `>` is mandatory (spin.y:693).
            self.expect_tok(Tok::Gt)?;
        }
        Ok(Stmt::Recv {
            chan,
            args,
            random,
            poll,
        })
    }
}

impl Parser {
    /// Resume expression parsing from an already-consumed `varref` (its HEAD line
    /// is `head_line`) that turned out to begin a receive-poll expression
    /// (`ch?[..]`).
    fn expr_from_varref(&mut self, chan: VarRef, head_line: u32) -> Result<Expr, String> {
        let random = *self.peek() == Tok::RRcv;
        self.bump(); // ? or ??
        self.expect_char('[')?;
        let args = self.recv_args()?;
        self.expect_char(']')?;
        let poll = Expr::Recv { chan, args, random };
        // `nn($1,'R',$1,$5)` -> s = the channel HEAD line. Seed it before `led_loop`
        // so a bare `ch?[x]` keeps the head and a `ch?[x] && b` is overridden by the
        // right operand (mirrors `name_or_recv_poll`'s ordering).
        self.nn_line = head_line;
        self.led_loop(poll, 0)
    }
}
