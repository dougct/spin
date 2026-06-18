//! Statement & sequence AST — `spin.y`'s `stmnt`/`Stmnt`/`Special` (572-753) and
//! `body`/`sequence`/`step` (352-377).
//!
//! This batch covers the *linear* statements (assignment, send/receive, the
//! print/assert family, guards, labels, goto/break) and the sequence model.
//! Control flow (`if`/`do`/`atomic`/`d_step`/`unless`/`for`/`select`/`return`),
//! inline calls, and embedded C are added in the next batch.

use crate::{Decl, Expr, RecvArg, VarRef};

/// A ProMeLa statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stmt {
    /// `varref = expr`
    Assign(VarRef, Box<Expr>),
    /// `varref++`
    Incr(VarRef),
    /// `varref--`
    Decr(VarRef),
    /// `ch ! args` (`sorted` for the `!!` form).
    Send {
        chan: VarRef,
        args: Vec<Expr>,
        sorted: bool,
    },
    /// `ch ? args` receive statement. `random` for `??`; `poll` for the
    /// non-destructive `ch?<args>` / `ch??<args>` form.
    Recv {
        chan: VarRef,
        args: Vec<RecvArg>,
        random: bool,
        poll: bool,
    },
    /// `assert(expr)`
    Assert(Box<Expr>),
    /// `printf("fmt", args)`
    Print { fmt: String, args: Vec<Expr> },
    /// `printm(expr)`
    Printm(Box<Expr>),
    /// `set_priority(pid, value)`
    SetPriority(Box<Expr>, Box<Expr>),
    /// A bare expression used as a guard/condition (`full_expr`, wrapped 'c').
    Expr(Box<Expr>),
    /// `else` guard.
    Else,
    /// `break` (lowered to a goto of the loop's break target).
    Break,
    /// `goto label`
    Goto(String),
    /// `label: stmt` (or a bare `label:`, which guards `skip`).
    Label(String, Option<Box<Stmt>>),
    /// A call to an `inline` definition: `name(args)` (classified once the name
    /// is known to be an inline). Expansion/substitution is a later concern.
    InlineCall { name: String, args: Vec<Expr> },

    // ---- control flow ----
    /// `if :: opt1 :: opt2 ... fi` — each option is a sequence.
    If(Vec<Sequence>),
    /// `do :: opt1 :: opt2 ... od`.
    Do(Vec<Sequence>),
    /// `atomic { ... }`.
    Atomic(Sequence),
    /// `d_step { ... }`.
    DStep(Sequence),
    /// A bare `{ ... }` sub-sequence (NON_ATOMIC).
    Block(Sequence),
    /// `return expr`.
    Return(Box<Expr>),
    /// `stmt unless stmt` — `escape` interrupts `body`.
    Unless { body: Box<Stmt>, escape: Box<Stmt> },
    /// `for (var : lo .. hi) { ... }` or `for (var in array) { ... }`.
    For {
        var: VarRef,
        range: ForRange,
        body: Sequence,
    },
    /// `select (var : lo .. hi)`.
    Select {
        var: VarRef,
        from: Box<Expr>,
        to: Box<Expr>,
    },
}

/// The iteration domain of a `for` loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForRange {
    /// `: lo .. hi`
    Range(Box<Expr>, Box<Expr>),
    /// `in array`
    In(VarRef),
}

/// One element of a sequence: a declaration, a statement, or an `xr`/`xs`
/// exclusive-channel-access assertion (`step : XU vref_lst`, which has no runtime
/// effect — `is_send` distinguishes `xs` from `xr`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Decl(Decl),
    Stmt(Stmt),
    Xu { is_send: bool, chans: Vec<VarRef> },
}

/// A `{ ... }` sequence of steps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sequence(pub Vec<Step>);
