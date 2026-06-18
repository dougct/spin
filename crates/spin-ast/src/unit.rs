//! Top-level program units — `spin.y`'s `program`/`units`/`unit` (102-128) and
//! `proc`/`init`/`claim`/`utype` (129-293).
//!
//! Scope: proctypes, `init`, `never` claims, `typedef`s, and global declarations.
//! Deferred (need `ltl_mode` lexing, the symbol table, or embedded-C capture):
//! `ltl { }` properties, `trace`/`notrace` event assertions, `inline`
//! definitions, and `c_code`/`c_state` units.

use crate::{Decl, Expr, Sequence};

/// A whole ProMeLa program: a sequence of top-level units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program(pub Vec<Unit>);

/// One top-level unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unit {
    Proc(Proctype),
    Init(InitProc),
    Never(Never),
    Typedef(Typedef),
    /// A global variable/channel declaration.
    Decl(Decl),
}

/// A `proctype` (or `D_proctype`) definition (`proc`, 129).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proctype {
    /// `None` = passive; `Some(n)` = `active [n]` (a bare `active` is `Some(1)`).
    pub active: Option<Box<Expr>>,
    /// `true` for `D_proctype` (deterministic).
    pub deterministic: bool,
    pub name: String,
    /// Formal-parameter declarations (`( decl )`).
    pub params: Vec<Decl>,
    /// `priority N` (`Opt_priority`), 0 if unspecified.
    pub priority: i64,
    /// `provided ( expr )` enabler (`Opt_enabler`).
    pub provided: Option<Box<Expr>>,
    pub body: Sequence,
}

/// The `init { ... }` process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitProc {
    pub priority: i64,
    pub body: Sequence,
}

/// A `never { ... }` claim (`claim`), with its optional name (`optname`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Never {
    pub name: Option<String>,
    pub body: Sequence,
}

/// A `typedef NAME { fields }` user struct (`utype`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typedef {
    pub name: String,
    pub fields: Vec<Decl>,
}
