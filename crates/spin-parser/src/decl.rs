//! Declaration parsing — `spin.y`'s `one_decl` (393) and friends. Handles the
//! `vis TYPE osubt var_list` form (built-in types) and the `vis UNAME var_list`
//! form (typedef'd type names classified via the symbol table). The `mtype =
//! {...}` value list is parsed as a top-level unit (`unit.rs`), not here.

use spin_ast::{BinOp, ChanInit, Decl, Expr, Init, TypeSpec, UnOp, VarDecl, Vis};
use spin_lexer::{Tok, MTYPE, UNSIGNED};

use crate::Parser;

/// Parse a single variable/channel declaration from source text.
pub fn parse_decl(src: &str) -> Result<Decl, String> {
    let mut p = Parser::new(src);
    let d = p.one_decl()?;
    p.finish()?;
    Ok(d)
}

impl Parser {
    /// `one_decl : vis TYPE osubt var_list | vis UNAME var_list`.
    pub(crate) fn one_decl(&mut self) -> Result<Decl, String> {
        let vis = match self.peek() {
            Tok::Hidden => {
                self.bump();
                Vis::Hidden
            }
            Tok::Show => {
                self.bump();
                Vis::Show
            }
            Tok::IsLocal => {
                self.bump();
                Vis::Local
            }
            _ => Vis::None,
        };
        // A built-in `TYPE` (with optional `: subtype`), or a typedef name
        // (`UNAME`) classified via the symbol table.
        let typ = match self.peek().clone() {
            Tok::Type(code) => {
                self.bump();
                let subtype = if *self.peek() == Tok::Char(':') {
                    self.bump();
                    Some(self.name()?)
                } else {
                    None
                };
                TypeSpec::Builtin { code, subtype }
            }
            Tok::Name(n) if self.is_kind(&n, crate::NameKind::Typedef) => {
                self.bump();
                TypeSpec::User(n)
            }
            other => return Err(format!("expected a type, found {other:?}")),
        };
        let mut vars = self.var_list()?;
        self.validate_decl_shape(&typ, &mut vars)?;
        Ok(Decl { vis, typ, vars })
    }

    /// `setptype` validation (`sym.c:268-279`, `spin.y:244`): a `: subtype` is only
    /// legal on `mtype` (else a fatal "missing semi-colon"); width-fields are only
    /// meaningful on `unsigned`, where `0 < w < 32` (a bare `unsigned` defaults to
    /// 16). C only *warns* (non-fatal) on a width attached to a non-`unsigned`
    /// type, so we accept and leave it (it is ignored downstream).
    fn validate_decl_shape(&self, typ: &TypeSpec, vars: &mut [VarDecl]) -> Result<(), String> {
        let TypeSpec::Builtin { code, subtype } = typ else {
            return Ok(());
        };
        if let Some(name) = subtype {
            if *code != MTYPE {
                return Err(format!("missing semi-colon after '{name}'?"));
            }
        }
        for v in vars.iter_mut() {
            match v.width {
                Some(w) if *code == UNSIGNED && !(0 < w && w < 32) => {
                    return Err(format!("({}) has invalid width-field", v.name));
                }
                None if *code == UNSIGNED => v.width = Some(16), // bare unsigned -> 16
                _ => {}
            }
        }
        Ok(())
    }

    /// `var_list : ivar (',' ivar)*`.
    fn var_list(&mut self) -> Result<Vec<VarDecl>, String> {
        let mut out = vec![self.ivar()?];
        while *self.peek() == Tok::Char(',') {
            self.bump();
            out.push(self.ivar()?);
        }
        Ok(out)
    }

    /// `ivar : vardcl [ ASGN initialiser ]`.
    fn ivar(&mut self) -> Result<VarDecl, String> {
        let mut v = self.vardcl()?;
        if *self.peek() == Tok::Asgn {
            self.bump();
            v.init = Some(self.init()?);
        }
        Ok(v)
    }

    /// `vardcl : NAME | NAME ':' CONST | NAME '[' const_expr ']'`.
    fn vardcl(&mut self) -> Result<VarDecl, String> {
        // A declaration in a nested block is renamed `<cur_scope><name>` (`disambiguate`,
        // sym.c:50); a top-level local / global keeps its name. Records the mapping so
        // in-scope references resolve (`resolve_scoped`).
        let raw = self.name()?;
        let name = self.declare_scoped(raw);
        let mut width = None;
        let mut array = None;
        match self.peek() {
            Tok::Char(':') => {
                self.bump();
                width = Some(self.const_value()?);
            }
            Tok::Char('[') => {
                self.bump();
                let len = self.const_expr()?; // spin.y:519: NAME '[' const_expr ']'
                self.expect_char(']')?;
                array = Some(Box::new(len));
            }
            _ => {}
        }
        Ok(VarDecl {
            name,
            width,
            array,
            init: None,
        })
    }

    /// The right-hand side of an initialiser: `{ c_list }`, `[..] of {..}`, or a
    /// scalar `expr`.
    fn init(&mut self) -> Result<Init, String> {
        match self.peek() {
            Tok::Char('[') => Ok(Init::Chan(self.ch_init()?)),
            Tok::Char('{') => {
                self.bump();
                let vals = self.c_list()?;
                self.expect_char('}')?;
                Ok(Init::Array(vals))
            }
            _ => Ok(Init::Scalar(Box::new(self.expr(0)?))),
        }
    }

    /// `ch_init : '[' const_expr ']' OF '{' typ_list '}'`.
    fn ch_init(&mut self) -> Result<ChanInit, String> {
        self.expect_char('[')?;
        let len = self.const_expr()?; // spin.y:495: '[' const_expr ']' OF ...
        self.expect_char(']')?;
        if *self.peek() != Tok::Of {
            return Err(format!("expected 'of', found {:?}", self.peek()));
        }
        self.bump();
        self.expect_char('{')?;
        let msg = self.typ_list()?;
        self.expect_char('}')?;
        Ok(ChanInit {
            len: Box::new(len),
            msg,
        })
    }

    /// `typ_list : basetype (',' basetype)*`.
    fn typ_list(&mut self) -> Result<Vec<TypeSpec>, String> {
        let mut out = vec![self.basetype()?];
        while *self.peek() == Tok::Char(',') {
            self.bump();
            out.push(self.basetype()?);
        }
        Ok(out)
    }

    /// `basetype : TYPE oname | UNAME` (`spin.y:931-939`). A bare name is a
    /// (deferred — see the type checker) typedef message type. `unsigned` cannot
    /// be a message type, and a `: subtype` is only legal on `mtype`.
    fn basetype(&mut self) -> Result<TypeSpec, String> {
        match self.bump() {
            Tok::Type(code) => {
                if code == UNSIGNED {
                    return Err("unsigned cannot be used as mesg type".to_string());
                }
                let subtype = if *self.peek() == Tok::Char(':') {
                    self.bump();
                    let name = self.name()?;
                    if code != MTYPE {
                        return Err(format!("unexpected type: '{name}'"));
                    }
                    Some(name)
                } else {
                    None
                };
                Ok(TypeSpec::Builtin { code, subtype })
            }
            Tok::Name(s) => Ok(TypeSpec::User(s)),
            other => Err(format!("expected a message type, found {other:?}")),
        }
    }

    /// `const_expr` (`spin.y:782-800`): only `CONST`, unary `-`, parentheses, and
    /// `+ - * / %`. Used for array bounds and channel lengths, so a runtime form
    /// like `a[i+1]` or `[len(x)]` is a syntax error (matching the oracle). Kept as
    /// an `Expr` (folded later by `fold_const`); cpp has already turned `#define`d
    /// bounds into `CONST`/`CONST op CONST`.
    fn const_expr(&mut self) -> Result<Expr, String> {
        let mut lhs = self.const_term()?;
        while let Some(op) = match self.peek() {
            Tok::Char('+') => Some(BinOp::Add),
            Tok::Char('-') => Some(BinOp::Sub),
            _ => None,
        } {
            self.bump();
            let rhs = self.const_term()?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn const_term(&mut self) -> Result<Expr, String> {
        let mut lhs = self.const_factor()?;
        while let Some(op) = match self.peek() {
            Tok::Char('*') => Some(BinOp::Mul),
            Tok::Char('/') => Some(BinOp::Div),
            Tok::Char('%') => Some(BinOp::Mod),
            _ => None,
        } {
            self.bump();
            let rhs = self.const_factor()?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn const_factor(&mut self) -> Result<Expr, String> {
        match self.peek().clone() {
            Tok::Char('-') => {
                self.bump();
                Ok(Expr::Un(UnOp::Neg, Box::new(self.const_factor()?)))
            }
            Tok::Char('(') => {
                self.bump();
                let e = self.const_expr()?;
                self.expect_char(')')?;
                Ok(e)
            }
            Tok::Const(v) => {
                self.bump();
                Ok(Expr::Const(v))
            }
            other => Err(format!("expected a constant expression, found {other:?}")),
        }
    }

    /// `c_list : CONST (',' CONST)*` — array-initialiser constants.
    fn c_list(&mut self) -> Result<Vec<i64>, String> {
        let mut out = vec![self.const_value()?];
        while *self.peek() == Tok::Char(',') {
            self.bump();
            out.push(self.const_value()?);
        }
        Ok(out)
    }

    /// Consume a `NAME`, returning its text.
    pub(crate) fn name(&mut self) -> Result<String, String> {
        match self.bump() {
            Tok::Name(s) => Ok(s),
            other => Err(format!("expected a name, found {other:?}")),
        }
    }

    /// Consume a `CONST`, returning its value.
    fn const_value(&mut self) -> Result<i64, String> {
        match self.bump() {
            Tok::Const(v) => Ok(v),
            other => Err(format!("expected a constant, found {other:?}")),
        }
    }
}
