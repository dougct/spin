//! Declaration parsing — `spin.y`'s `one_decl` (393) and friends. Handles the
//! `vis TYPE osubt var_list` form with built-in types; `vis UNAME var_list` and
//! `mtype = {...}` need the symbol table and are a later batch.

use spin_ast::{ChanInit, Decl, Init, TypeSpec, VarDecl, Vis};
use spin_lexer::Tok;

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
        let vars = self.var_list()?;
        Ok(Decl { vis, typ, vars })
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
        let name = self.name()?;
        let mut width = None;
        let mut array = None;
        match self.peek() {
            Tok::Char(':') => {
                self.bump();
                width = Some(self.const_value()?);
            }
            Tok::Char('[') => {
                self.bump();
                let len = self.expr(0)?;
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
        let len = self.expr(0)?;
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

    /// `basetype : TYPE oname | UNAME`. A bare name is a (deferred) typedef type.
    fn basetype(&mut self) -> Result<TypeSpec, String> {
        match self.bump() {
            Tok::Type(code) => {
                let subtype = if *self.peek() == Tok::Char(':') {
                    self.bump();
                    Some(self.name()?)
                } else {
                    None
                };
                Ok(TypeSpec::Builtin { code, subtype })
            }
            Tok::Name(s) => Ok(TypeSpec::User(s)),
            other => Err(format!("expected a message type, found {other:?}")),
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
