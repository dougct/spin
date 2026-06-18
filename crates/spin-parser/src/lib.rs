//! ProMeLa parser — hand-written recursive descent + Pratt expressions
//! (architecture decision D2 in `plans/spin-rust-migration-phase4.md`).
//!
//! This first slice parses **expressions** (`spin.y`'s `expr`/`varref`). It reads
//! a `Vec<Token>` from [`spin_lexer::lex`]; the parser↔lexer↔symbol-table feedback
//! loop (ltl_mode/in_for/automatic-semicolons/identifier classification) is wired
//! when statements and declarations arrive in later batches.

#![allow(dead_code)]

mod decl;
mod expr;
mod stmt;
mod unit;

#[cfg(test)]
mod tests;

pub use decl::parse_decl;
pub use stmt::{parse_body, parse_stmt};
pub use unit::{parse_program, parse_unit};

use spin_ast::Expr;
use spin_lexer::{Tok, Token};

/// Parse a single ProMeLa expression from source text.
pub fn parse_expr(src: &str) -> Result<Expr, String> {
    let toks = spin_lexer::lex(src)?;
    let mut p = Parser::new(toks);
    let e = p.expr(0)?;
    p.expect_eof()?;
    Ok(e)
}

/// A token cursor over a lexed fragment.
struct Parser {
    toks: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(toks: Vec<Token>) -> Self {
        Parser { toks, pos: 0 }
    }

    /// The current token (`Eof` past the end).
    fn peek(&self) -> &Tok {
        self.toks.get(self.pos).map(|t| &t.tok).unwrap_or(&Tok::Eof)
    }

    /// The token `n` positions ahead (`Eof` past the end).
    fn peek_at(&self, n: usize) -> &Tok {
        self.toks
            .get(self.pos + n)
            .map(|t| &t.tok)
            .unwrap_or(&Tok::Eof)
    }

    /// Advance, returning the consumed token.
    fn bump(&mut self) -> Tok {
        let t = self.peek().clone();
        if self.pos < self.toks.len() {
            self.pos += 1;
        }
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

    fn expect_eof(&self) -> Result<(), String> {
        if *self.peek() == Tok::Eof {
            Ok(())
        } else {
            Err(format!("unexpected trailing token {:?}", self.peek()))
        }
    }
}
