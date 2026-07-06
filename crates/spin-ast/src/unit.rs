//! Top-level program units — `spin.y`'s `program`/`units`/`unit` (102-128) and
//! `proc`/`init`/`claim`/`utype` (129-293).
//!
//! Scope: proctypes, `init`, `never` claims, `typedef`s, `mtype` value lists,
//! `inline` definitions, `ltl { }` properties, `trace`/`notrace` event
//! assertions, and global declarations. Only `c_code`/`c_state` embedded-C
//! units remain unmodelled.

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
    /// An `mtype` value declaration.
    Mtype(Mtype),
    /// An `inline name(params) { body }` definition.
    Inline(InlineDef),
    /// An `ltl [name] { formula }` property.
    Ltl(LtlProp),
    /// A `trace`/`notrace` event assertion.
    Trace(TraceDecl),
    /// A global variable/channel declaration.
    Decl(Decl),
}

/// A `trace { ... }` / `notrace { ... }` event-sequence assertion (`spin.y`'s
/// `events`). `notrace` negates the asserted event ordering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceDecl {
    pub notrace: bool,
    pub body: Sequence,
    /// Source line/file of the body's closing `}` — the terminal `@` state's line.
    pub end_line: u32,
    pub end_file: Option<String>,
}

/// An `ltl` property (`spin.y`'s `ltl`). The formula is captured as raw text (the
/// `spin-ltl` translator parses formula strings); the C renders it via
/// `ltl_to_string` for codegen, which is a later concern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LtlProp {
    pub name: Option<String>,
    pub formula: String,
}

/// An `inline` macro definition (`spin.y`'s `ns`). The body is parsed as a
/// sequence here (the C raw-scans it for later textual expansion; for the AST we
/// keep it structured). Parameter substitution at call sites is deferred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineDef {
    pub name: String,
    pub params: Vec<String>,
    pub body: Sequence,
    /// Source line of the inline body's opening `{`. Textual expansion makes
    /// the synthetic non-atomic wrapper element carry this line.
    pub start_line: u32,
    pub start_file: Option<String>,
    /// Source line of the body's closing `}`. When the inline is spliced in, a
    /// trailing `do`/`if` join target's lookahead line is this brace (matching
    /// C's textual expansion), not the call site's continuation.
    pub end_line: u32,
    pub end_file: Option<String>,
}

/// An `mtype` value declaration: `mtype [: name] [=] { n0, n1, ... }`
/// (`spin.y`'s `vis TYPE asgn '{' nlst '}'` alternative of `one_decl`). `name`
/// is the optional typed-mtype subtype. The symbol-table effects (each name
/// becoming a `CONST` later) are part of identifier classification, deferred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mtype {
    pub name: Option<String>,
    pub names: Vec<String>,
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
    /// Source line of the body's closing `}` — the terminal `@` state's line.
    pub end_line: u32,
    pub end_file: Option<String>,
}

/// The `init { ... }` process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitProc {
    pub priority: i64,
    pub body: Sequence,
    pub end_line: u32,
    pub end_file: Option<String>,
}

/// A `never { ... }` claim (`claim`). The parser always assigns a name (`optname`):
/// the given name, or `never_<nclaims>` synthesized for an anonymous claim — exactly
/// as `spin.y` does, so the name is never absent post-parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Never {
    pub name: String,
    pub body: Sequence,
    pub end_line: u32,
    pub end_file: Option<String>,
}

/// A `typedef NAME { fields }` user struct (`utype`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typedef {
    pub name: String,
    pub fields: Vec<Decl>,
}
