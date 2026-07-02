//! ProMeLa parser — hand-written recursive descent + Pratt expressions
//! (architecture decision D2 in `plans/spin-rust-migration-phase4.md`).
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
    let mut p = Parser::new(src);
    p.lx.ltl_mode = true;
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
        }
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
            if nl
                && self.in_seq > 0
                && self.par_cnt == 0
                && follows_token(&prev)
                && !(prev == Tok::Char('}') && tok.tok == Tok::Unless)
            {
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

    /// Advance, returning the consumed token, and update ASI state.
    fn bump(&mut self) -> Tok {
        self.ensure(1);
        let t = self.buf.pop_front().map(|t| t.tok).unwrap_or(Tok::Eof);
        match t {
            Tok::Char('(') => self.par_cnt += 1,
            Tok::Char(')') => self.par_cnt -= 1,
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
            | Tok::CCode
            | Tok::CExpr
            | Tok::CDecl
            | Tok::Name(_)
            | Tok::Const(_)
            | Tok::Incr
            | Tok::Decr
    )
}
