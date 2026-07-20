//! ProMeLa parser — hand-written recursive descent + Pratt expressions
//! (architecture decision D2 in `plans/archive/spin-rust-migration-phase4.md`).
//!
//! The parser pulls tokens from [`spin_lexer::Lexer`] on demand so it can drive
//! the lexer ↔ parser feedback loop ("the lexer hack"):
//!
//! * **Automatic semicolon insertion.** A newline that follows a
//!   statement-ending token, while inside a sequence (`in_seq > 0`) and outside
//!   parentheses (`par_cnt == 0`), is turned into a synthetic `SEMI`
//!   ([`follows_token`] mirrors Spin's `specials[]`; the `} unless` pair is
//!   exempt). `par_cnt` is maintained as `(`/`)` are consumed and `in_seq` is
//!   raised while parsing a sequence (see `stmt::sequence`).
//!
//! Identifier classification (`NAME` → `UNAME`/`PNAME`/`INAME`/mtype-`CONST`) is
//! the remaining half of the loop and lands with the symbol table.

#![allow(dead_code)]

mod decl;
mod diag;
mod expr;
mod inline;
mod stmt;
mod unit;

#[cfg(test)]
mod tests;

pub use decl::parse_decl;
pub use stmt::{parse_body, parse_stmt};
pub use unit::{
    parse_program, parse_program_with_origin, parse_program_with_origin_seeded, parse_unit,
};

use std::collections::{HashMap, VecDeque};

use spin_ast::Expr;
use spin_lexer::{Lexer, Tok, Token};

/// How a declared name should be classified when later referenced — the
/// symbol-table half of `check_name` (`spinlex.c`). Populated as declarations are
/// parsed (one pass, so a name is classified by what precedes it).
#[derive(Clone, Copy, PartialEq, Eq)]
enum NameKind {
    /// An `mtype` value → a constant.
    Mtype,
    /// A `typedef` name → `UNAME` (a user type).
    Typedef,
    /// A `proctype` name → `PNAME` (for remote references).
    Proctype,
    /// An `inline` name → `INAME` (for inline calls).
    Inline,
}

/// Parse a single ProMeLa expression from source text.
pub fn parse_expr(src: &str) -> Result<Expr, String> {
    let mut p = Parser::new(src);
    let e = p.expr(0)?;
    p.finish()?;
    Ok(e)
}

/// Parse an `ltl { }` formula body into an [`Ltl`] tree (for the `ltl <name>:`
/// echo). The lexer runs in `ltl_mode` so `[]`/`<>`/`U`/`->` lex as temporal
/// operators.
pub fn parse_ltl(src: &str) -> Result<spin_ast::Ltl, String> {
    parse_ltl_seeded(src, &[])
}

/// Like [`parse_ltl`], but pre-classifies `proctypes` as proctype names so a remote
/// variable reference `P[i]:v` inside the formula is recognized (spin.y `rem_var`,
/// main.c:1444). C parses `ltl {}` bodies with the full program symbol table; the
/// generator threads the model's proctype names in here for the same effect (an
/// unseeded `P:v` would parse the `:` as a ternary else-branch and fail).
pub fn parse_ltl_seeded(src: &str, proctypes: &[String]) -> Result<spin_ast::Ltl, String> {
    let mut p = Parser::new(src);
    p.lx.ltl_mode = true;
    for name in proctypes {
        p.declare(name, NameKind::Proctype);
    }
    let f = p.ltl_bp(0)?;
    p.finish()?;
    Ok(f)
}

/// A pull-based token cursor over the lexer, with a small lookahead buffer.
struct Parser {
    lx: Lexer,
    /// Lookahead buffer, lazily filled by [`Parser::ensure`].
    buf: VecDeque<Token>,
    /// The most recently consumed token (drives `follows_token` for ASI).
    last: Tok,
    /// Open-parenthesis depth (`(`..`)`); ASI is suppressed while `> 0`.
    par_cnt: i32,
    /// Sequence-nesting depth; ASI is active while `> 0`.
    in_seq: i32,
    /// First lexer error encountered (surfaced by [`Parser::finish`]).
    lex_err: Option<String>,
    /// Identifier classification table (the lexer-hack's symbol-table half).
    syms: HashMap<String, NameKind>,
    /// Number of `never`/claim units seen so far (`spin.y`'s `nclaims`). Read by
    /// an anonymous claim to synthesize its `never_<n>` name, then incremented —
    /// for every claim, named or not.
    nclaims: u32,
    /// The C `nn` origin line of the most-recently-parsed expression — the line C's
    /// `nn(s, t, ll, rl)` (main.c:1344-1356) would stamp: the first non-null of
    /// `s`/`rl`/`ll`. A bare-expression guard (`c`) and `assert` take this line
    /// (`nn(ZN, t, expr, ZN)`, spin.y:685/712), not the statement's start. Set by the
    /// expression parser at each leaf/head; binary inherits its right operand (rl),
    /// prefix/paren/ternary/`enabled`-family their operand (ll).
    nn_line: u32,
    /// C's lexer block-scope counter (`scope_seq`/`scope_level`, spinlex.c:54/1708):
    /// each `{` does `scope_seq[scope_level++]++`, each `}` does `scope_level--`.
    /// Monotonic per level across the whole file (never reset). Tracked as tokens are
    /// consumed (in [`Parser::bump`]) so it matches C's lex-time counting; read by
    /// [`Parser::cur_scope`] to name for-in-channel temps.
    scope_seq: Vec<i32>,
    scope_level: usize,
    /// Block-scope symbol frames for `disambiguate` (sym.c:50): one map per open `{`
    /// (pushed/popped in [`Parser::bump`]), recording each nested-block declaration's
    /// original→mangled (`_seq_..._name`) name so later references in the same or an
    /// inner scope resolve to the mangled name. Only NESTED declarations (at
    /// `scope_level` above 1) are recorded; top-level proctype locals and globals stay
    /// unmangled, so a reference to them falls through unchanged. Empty unless a model
    /// declares a variable inside a `{}`/atomic/d_step block (no corpus model does).
    scope_frames: Vec<std::collections::HashMap<String, String>>,
    /// `prep_inline`'s running `c_code` counter (spinlex.c:1188, `static int c_code
    /// = 1`): every `c_code`/`c_decl`/`c_expr` block (global fragment, statement, or
    /// expression) is named `c_code<N>` in parse order, from a single shared
    /// counter. Read by [`Parser::next_c_code_name`].
    c_code_count: u32,
    /// Parse-time diagnostics (`spin -a` stdout warnings/errors, M7.5d), recorded in
    /// source order as each offending construct reduces, then moved onto `Program.2`
    /// by [`Parser::program`]. Empty on every corpus/valid model.
    diags: Vec<spin_ast::Diagnostic>,
}

impl Parser {
    fn new(src: &str) -> Self {
        Self::with_lexer(Lexer::new(src))
    }

    /// A parser whose lexer starts at an explicit line/file — for re-parsing a
    /// generated file the way C does (`lineno = N; Fname = file`).
    fn with_origin(src: &str, line: u32, file: Option<String>) -> Self {
        Self::with_lexer(Lexer::with_origin(src, line, file))
    }

    fn with_lexer(lx: Lexer) -> Self {
        Parser {
            lx,
            buf: VecDeque::new(),
            last: Tok::Eof,
            par_cnt: 0,
            in_seq: 0,
            lex_err: None,
            syms: HashMap::new(),
            nclaims: 0,
            nn_line: 0,
            scope_seq: Vec::new(),
            scope_level: 0,
            scope_frames: Vec::new(),
            c_code_count: 1,
            diags: Vec::new(),
        }
    }

    /// `prep_inline`'s `sprintf(s->name, "c_code%d", c_code++)` (spinlex.c:1200):
    /// the next `c_code<N>` name, in parse order, from the shared counter.
    fn next_c_code_name(&mut self) -> String {
        let n = self.c_code_count;
        self.c_code_count += 1;
        format!("c_code{n}")
    }

    /// `disambiguate` (sym.c:60-81) at declaration time: a variable declared in a NESTED
    /// block (scope_level > 1 — inside a `{}`/atomic/d_step within a proctype body, whose
    /// own top-level is level 1) is renamed `<cur_scope><name>` (`_seq0_seq1_..._name`).
    /// The original→mangled mapping is recorded in the innermost scope frame so later
    /// references resolve ([`Parser::resolve_scoped`]). A top-level local (level 1) or a
    /// global (level 0) is returned unchanged and not recorded.
    fn declare_scoped(&mut self, name: String) -> String {
        if self.scope_level <= 1 {
            return name;
        }
        let mangled = format!("{}{name}", self.cur_scope());
        if let Some(frame) = self.scope_frames.last_mut() {
            frame.insert(name, mangled.clone());
        }
        mangled
    }

    /// Resolve a reference's base name against the open block-scope frames (innermost
    /// first): a name declared in an enclosing nested block resolves to its mangled name;
    /// anything else (global, top-level local, field) is returned unchanged.
    fn resolve_scoped(&self, name: &str) -> String {
        for frame in self.scope_frames.iter().rev() {
            if let Some(m) = frame.get(name) {
                return m.clone();
            }
        }
        name.to_string()
    }

    /// C's `set_cur_scope` (spinlex.c:1319): `_` followed by `scope_seq[i]_` for each
    /// active level. Callers use it only inside a proctype body (C guards on `context`),
    /// which is where every for-in temp is created, so the guard is implicit here.
    fn cur_scope(&self) -> String {
        let mut s = String::from("_");
        for i in 0..self.scope_level {
            s.push_str(&self.scope_seq.get(i).copied().unwrap_or(0).to_string());
            s.push('_');
        }
        s
    }

    /// Record a declared name's classification.
    fn declare(&mut self, name: &str, kind: NameKind) {
        self.syms.insert(name.to_string(), kind);
    }

    /// Whether `name` was declared with the given classification.
    fn is_kind(&self, name: &str, kind: NameKind) -> bool {
        self.syms.get(name) == Some(&kind)
    }

    /// Fill the lookahead buffer to at least `n` tokens, applying automatic
    /// semicolon insertion as each token is pulled.
    fn ensure(&mut self, n: usize) {
        while self.buf.len() < n {
            // The token preceding the one we are about to pull, for ASI.
            let prev = self
                .buf
                .back()
                .map(|t| t.tok.clone())
                .unwrap_or_else(|| self.last.clone());
            let (tok, nl) = match self.lx.pull() {
                Ok(x) => x,
                Err(e) => {
                    self.lex_err.get_or_insert(e);
                    (
                        Token {
                            tok: Tok::Eof,
                            line: 0,
                            file: None,
                        },
                        false,
                    )
                }
            };
            // (a) newline-based implied semi (spinlex.c:1504-1530, in `lex`): a
            // newline after a statement-ender, inside a sequence and outside parens.
            let insert_nl = nl
                && self.in_seq > 0
                && self.par_cnt == 0
                && follows_token(&prev)
                && !(prev == Tok::Char('}') && tok.tok == Tok::Unless);
            // (b),(c) the two SAME-LINE implied-semi rules in `yylex` (spinlex.c:1919
            // & 1928): after `else`, or after `}`, insert a SEMI unless the next token
            // is one that must abut. These fire regardless of a newline. They mirror
            // C's layering: the newline SEMI is produced first (by `lex`), so `yylex`
            // sees the follower as SEMI and does not double-insert — hence the
            // `!insert_nl` guard (when the newline rule fired, the token after `prev`
            // is the SEMI we are about to push, not `tok`).
            let insert_else = !insert_nl
                && prev == Tok::Else
                && !matches!(tok.tok, Tok::Semi | Tok::Arrow | Tok::Fi);
            let insert_brace = !insert_nl
                && prev == Tok::Char('}')
                && !matches!(
                    tok.tok,
                    Tok::Proctype
                        | Tok::Init
                        | Tok::Claim
                        | Tok::Sep
                        | Tok::Fi
                        | Tok::Od
                        | Tok::Char('}')
                        | Tok::Unless
                        | Tok::Semi
                        | Tok::Arrow
                        | Tok::Eof
                );
            if insert_nl || insert_else || insert_brace {
                let line = tok.line;
                self.buf.push_back(Token {
                    tok: Tok::Semi,
                    line,
                    file: tok.file.clone(),
                });
            }
            self.buf.push_back(tok);
        }
    }

    /// The current token (`Eof` past the end).
    fn peek(&mut self) -> &Tok {
        self.ensure(1);
        &self.buf[0].tok
    }

    /// The source line of the current token (cpp-mapped; 0 past the end).
    fn peek_line(&mut self) -> u32 {
        self.ensure(1);
        self.buf[0].line
    }

    fn peek_file(&mut self) -> Option<String> {
        self.ensure(1);
        self.buf[0].file.clone()
    }

    /// The token `n` positions ahead.
    fn peek_at(&mut self, n: usize) -> &Tok {
        self.ensure(n + 1);
        &self.buf[n].tok
    }

    /// The source line of the token `n` positions ahead (0 past the end).
    fn peek_at_line(&mut self, n: usize) -> u32 {
        self.ensure(n + 1);
        self.buf[n].line
    }

    /// The source file of the token `n` positions ahead.
    fn peek_at_file(&mut self, n: usize) -> Option<String> {
        self.ensure(n + 1);
        self.buf[n].file.clone()
    }

    /// Advance, returning the consumed token, and update ASI state.
    fn bump(&mut self) -> Tok {
        self.ensure(1);
        let t = self.buf.pop_front().map(|t| t.tok).unwrap_or(Tok::Eof);
        match t {
            Tok::Char('(') => self.par_cnt += 1,
            Tok::Char(')') => self.par_cnt -= 1,
            // C's lexer scope counting (spinlex.c:1708): `{` bumps this level's counter
            // then descends; `}` ascends. Counted at consume-time (not lookahead) so the
            // for-in head's `cur_scope` excludes the not-yet-consumed body `{`, matching
            // C's mid-rule `for_index` (which runs before the body is lexed).
            Tok::Char('{') => {
                if self.scope_seq.len() <= self.scope_level {
                    self.scope_seq.resize(self.scope_level + 1, 0);
                }
                self.scope_seq[self.scope_level] += 1;
                self.scope_level += 1;
                self.scope_frames.push(std::collections::HashMap::new());
            }
            Tok::Char('}') => {
                self.scope_level = self.scope_level.saturating_sub(1);
                self.scope_frames.pop();
            }
            _ => {}
        }
        self.last = t.clone();
        t
    }

    /// Consume the single-char token `c`, or error.
    fn expect_char(&mut self, c: char) -> Result<(), String> {
        if *self.peek() == Tok::Char(c) {
            self.bump();
            Ok(())
        } else {
            Err(format!("expected '{c}', found {:?}", self.peek()))
        }
    }

    /// Consume a specific token, erroring (rather than silently skipping) if the
    /// next token is something else.
    fn expect_tok(&mut self, t: Tok) -> Result<(), String> {
        if *self.peek() == t {
            self.bump();
            Ok(())
        } else {
            Err(format!("expected {t:?}, found {:?}", self.peek()))
        }
    }

    fn expect_eof(&mut self) -> Result<(), String> {
        if *self.peek() == Tok::Eof {
            Ok(())
        } else {
            Err(format!("unexpected trailing token {:?}", self.peek()))
        }
    }

    /// End of parse: surface any lexer error, then require end of input.
    fn finish(&mut self) -> Result<(), String> {
        if let Some(e) = self.lex_err.take() {
            return Err(e);
        }
        self.expect_eof()
    }
}

/// `follows_token` (`spinlex.c`'s `specials[]`): the tokens after which a newline
/// is turned into a `SEMI`.
fn follows_token(t: &Tok) -> bool {
    matches!(
        t,
        Tok::Char('}')
            | Tok::Char(')')
            | Tok::Char(']')
            | Tok::Od
            | Tok::Fi
            | Tok::Else
            | Tok::Break
            | Tok::CCode(_)
            | Tok::CExpr(_)
            | Tok::CDecl(_)
            | Tok::Name(_)
            | Tok::Const(_)
            | Tok::Incr
            | Tok::Decr
    )
}
