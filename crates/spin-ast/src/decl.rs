//! Declaration AST — `spin.y`'s `one_decl`/`var_list`/`ivar`/`vardcl`/`ch_init`
//! (362-537) and `basetype`/`typ_list` (931-950).
//!
//! Scope: the `vis TYPE osubt var_list` form (built-in types) and the `vis
//! UNAME var_list` form (a typedef'd type, classified via the symbol table and
//! modelled by `TypeSpec::User`). The `mtype = {...}` value list is a top-level
//! unit (`ast/unit.rs`), not a variable declaration.

use crate::Expr;

/// Optional visibility prefix (`spin.y` `vis`, 378-383).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vis {
    None,
    Hidden, // hidden
    Show,   // show
    Local,  // local
}

/// A base type (`basetype`): a built-in `TYPE` (with the `spin.h` width/kind
/// code, e.g. `BYTE`/`CHAN`/`MTYPE`) and optional `: name` subtype, or a
/// user-defined typedef name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeSpec {
    Builtin { code: i32, subtype: Option<String> },
    User(String),
}

/// A variable initialiser (`ivar`'s right-hand side).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Init {
    /// `= expr`
    Scalar(Box<Expr>),
    /// `= { c0, c1, ... }` array initialiser (a list of constants).
    Array(Vec<i64>),
    /// `= [len] of { types }` channel initialiser.
    Chan(ChanInit),
}

/// A channel initialiser `[ len ] of { msg-field-types }` (`ch_init`, 495).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChanInit {
    pub len: Box<Expr>,
    pub msg: Vec<TypeSpec>,
}

/// One declared variable (`ivar` = `vardcl` + optional initialiser).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarDecl {
    pub name: String,
    /// `name : CONST` bit-field width.
    pub width: Option<i64>,
    /// `name [ const_expr ]` array length.
    pub array: Option<Box<Expr>>,
    pub init: Option<Init>,
}

/// A declaration of one or more like-typed variables (`one_decl`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decl {
    pub vis: Vis,
    pub typ: TypeSpec,
    pub vars: Vec<VarDecl>,
}
