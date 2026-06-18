//! Expression parsing — a Pratt parser whose binding powers reproduce `spin.y`'s
//! `%left/%right` precedence table (lines 79-97). Only the non-LTL operators
//! appear at expression level (the LTL operators `IMPLIES/EQUIV/ALWAYS/...` are
//! handled in `ltl_mode`, a later batch).
//!
//! Binding powers (looser → tighter), matching the table order:
//! `||` < `&&` < `|` < `^` < `&` < `== !=` < `> < >= <=` < `<< >>` < `+ -` <
//! `* / %` < prefix `~ - !`. All binary operators are left-associative, so a
//! left binding power `bp` parses its right operand at `bp + 1`.

use spin_ast::{BinOp, Expr, UnOp, VarRef};
use spin_lexer::Tok;

use crate::Parser;

/// Binding power of prefix `~`, unary `-`, and `!` — tighter than `* / %`.
const UNARY_BP: u8 = 110;

impl Parser {
    /// Parse an expression whose operators bind at least as tightly as `min_bp`.
    pub(crate) fn expr(&mut self, min_bp: u8) -> Result<Expr, String> {
        let mut lhs = self.nud()?;
        while let Some((op, lbp)) = bin_op(self.peek()) {
            if lbp < min_bp {
                break;
            }
            self.bump(); // consume the operator
            let rhs = self.expr(lbp + 1)?; // left-associative
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    /// Null-denotation: leaves and prefix operators.
    fn nud(&mut self) -> Result<Expr, String> {
        match self.peek().clone() {
            // parenthesised expression, or the conditional `( c -> a : b )`
            Tok::Char('(') => {
                self.bump();
                let cond = self.expr(0)?;
                if *self.peek() == Tok::Arrow {
                    self.bump();
                    let then = self.expr(0)?;
                    self.expect_char(':')?;
                    let els = self.expr(0)?;
                    self.expect_char(')')?;
                    Ok(Expr::Cond(Box::new(cond), Box::new(then), Box::new(els)))
                } else {
                    self.expect_char(')')?;
                    Ok(cond)
                }
            }
            Tok::Char('~') => self.prefix(UnOp::BitNot),
            Tok::Char('-') => self.prefix(UnOp::Neg), // UMIN
            Tok::Snd => self.prefix(UnOp::Not),       // '!' as boolean negation (NEG)
            Tok::Const(v) => {
                self.bump();
                Ok(Expr::Const(v))
            }
            Tok::Name(_) => Ok(Expr::Var(self.cmpnd()?)),
            other => Err(format!("expected an expression, found {other:?}")),
        }
    }

    fn prefix(&mut self, op: UnOp) -> Result<Expr, String> {
        self.bump();
        let operand = self.expr(UNARY_BP)?;
        Ok(Expr::Un(op, Box::new(operand)))
    }

    /// `cmpnd : pfld sfld` — a name, an optional `[index]`, and an optional
    /// `.field` subreference (recursively another `cmpnd`).
    fn cmpnd(&mut self) -> Result<VarRef, String> {
        let name = match self.bump() {
            Tok::Name(s) => s,
            other => return Err(format!("expected a name, found {other:?}")),
        };
        let index = if *self.peek() == Tok::Char('[') {
            self.bump();
            let idx = self.expr(0)?;
            self.expect_char(']')?;
            Some(Box::new(idx))
        } else {
            None
        };
        let field = if *self.peek() == Tok::Char('.') {
            self.bump();
            Some(Box::new(self.cmpnd()?))
        } else {
            None
        };
        Ok(VarRef { name, index, field })
    }
}

/// Map the current token to its binary operator and left binding power, or `None`
/// if it does not start an infix operator.
fn bin_op(t: &Tok) -> Option<(BinOp, u8)> {
    let r = match t {
        Tok::Or => (BinOp::Or, 10),
        Tok::And => (BinOp::And, 20),
        Tok::Char('|') => (BinOp::BitOr, 30),
        Tok::Char('^') => (BinOp::BitXor, 40),
        Tok::Char('&') => (BinOp::BitAnd, 50),
        Tok::Eq => (BinOp::Eq, 60),
        Tok::Ne => (BinOp::Ne, 60),
        Tok::Gt => (BinOp::Gt, 70),
        Tok::Lt => (BinOp::Lt, 70),
        Tok::Ge => (BinOp::Ge, 70),
        Tok::Le => (BinOp::Le, 70),
        Tok::Lshift => (BinOp::Shl, 80),
        Tok::Rshift => (BinOp::Shr, 80),
        Tok::Char('+') => (BinOp::Add, 90),
        Tok::Char('-') => (BinOp::Sub, 90),
        Tok::Char('*') => (BinOp::Mul, 100),
        Tok::Char('/') => (BinOp::Div, 100),
        Tok::Char('%') => (BinOp::Mod, 100),
        _ => return None,
    };
    Some(r)
}
