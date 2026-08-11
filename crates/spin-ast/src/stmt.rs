//! Statement & sequence AST — `spin.y`'s `stmnt`/`Stmnt`/`Special` (572-753) and
//! `body`/`sequence`/`step` (352-377).
//!
//! Covers the linear statements (assignment, send/receive, the print/assert
//! family, guards, labels, goto/break), control flow (`if`/`do`/`atomic`/
//! `d_step`/`unless`/`for`/`select`/`return`), and inline calls, plus the
//! sequence model. Embedded-C statements (`c_code`/`c_expr`) ARE codegen-modelled
//! (§3.5); only their runtime *semantic execution* is absent (they are printed,
//! not interpreted, matching C's simulator — SPIN-RS-REMAINING-GAPS.md E6).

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
    /// `label: stmt` (or a bare `label:`, which guards `skip`). `body_line` is the
    /// source line of the labelled statement itself (which can differ from the
    /// label's line, e.g. `CS:` on its own line), used for `file:line` output.
    /// `body_file` overrides the enclosing file for that line — `None` means "same
    /// file as the label"; it is `Some(inline def file)` for a labelled inline call
    /// `L: inline(...)`, whose wrapper element takes the inline body's line AND file
    /// (C switches both `lineno` and `Fname` when splicing the inline, spinlex.c).
    Label {
        name: String,
        body_line: u32,
        body_file: Option<String>,
        body: Option<Box<Stmt>>,
    },
    /// A `c_code { ... }` embedded-C statement (`spin.y`'s `ccode` used as a
    /// `Stmnt`, C's `C_CODE` node). `name` is its `c_code<N>` name; `body`/`prec`
    /// the raw C text (C's `plunk_inline`). Executed as one transition. `line` is C's
    /// `IType.dln` (the body `{`'s line, spinlex.c:1230), which `plunk_inline` prints
    /// in the precondition-failure `uerror` (spinlex.c:1002).
    CCode {
        name: String,
        body: String,
        prec: Option<String>,
        line: u32,
    },

    // ---- control flow ----
    /// `if :: opt1 :: opt2 ... fi` — each option is a sequence. The line is
    /// the closing `fi`, used as C Spin's lookahead while building options.
    If(Vec<Sequence>, u32, Option<String>),
    /// `do :: opt1 :: opt2 ... od`. The line is the closing `od`.
    Do(Vec<Sequence>, u32, Option<String>),
    /// `atomic { ... }`. The line is the closing `}`.
    Atomic(Sequence, u32, Option<String>),
    /// `d_step { ... }`. The line is the closing `}`.
    DStep(Sequence, u32, Option<String>),
    /// A bare `{ ... }` sub-sequence (NON_ATOMIC). The line is the closing `}`.
    Block(Sequence, u32, Option<String>),
    /// `stmt unless stmt` — `escape` interrupts `body`.
    Unless { body: Box<Stmt>, escape: Box<Stmt> },
    /// `for (var : lo .. hi) { ... }` or `for (var in array) { ... }`. `end_line`/
    /// `end_file` are the for-body's closing `}` — C's `for_body` runs there (`lineno` at
    /// the `}`), stamping the synthesized `do`/join/`else`/`break` structural elements.
    For {
        var: VarRef,
        range: ForRange,
        body: Sequence,
        end_line: u32,
        end_file: Option<String>,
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
    /// `in array` / `in channel`. The `String` is C's `CurScope` (spinlex.c:
    /// `set_cur_scope`) captured when the `for (var in src)` head was parsed — the
    /// block-scope path (`_2_`, `_2_4_`, …) that names the synthetic `_f0r_t3mp`
    /// counter for the for-in-*channel* lowering (flow.c:1000). Unused by the
    /// for-in-array lowering, which reuses the user's index variable.
    In(VarRef, String),
}

/// One element of a sequence: a declaration, a statement, or an `xr`/`xs`
/// exclusive-channel-access assertion (`step : XU vref_lst`, which has no runtime
/// effect — `is_send` distinguishes `xs` from `xr`).
#[derive(Debug, Clone)]
pub struct Step {
    /// The step's *state* line (1-based, cpp-mapped) — C's node `->ln`, i.e. the
    /// `nn` origin for an expr/assert guard, else the step's first-token line. Used
    /// for the simulator's `file:line (state N)` and pan.c `src_ln`. `0` = unknown.
    pub line: u32,
    /// The step's HEAD (first-token) line. Equals `line` except for a multi-line
    /// expr/assert guard, whose state line is the deeper `nn` origin. C's `lineno`
    /// after the *previous* construct — the value it stamps on that construct's
    /// `if`/`do` join target (`nn(ZN,'.',ZN,ZN)`, flow.c:394) — is the next
    /// statement's HEAD line, so the flow builder reads this for join lookahead.
    pub head_line: u32,
    /// Source file of the step's STATE token (paired with `line`) after cpp `#line`
    /// mapping. For an ordinary statement this equals [`Self::head_file`]; they diverge
    /// only for an EXPANDED inline call, whose block-wrapper element lives at the inline
    /// DEFINITION file/line (its `line`/`file`) while a *preceding* if/do join must see
    /// the CALL SITE (its `head_line`/`head_file`) — C splices the `{` at the def but
    /// the join's lookahead runs at the call site before `pickup_inline`.
    pub file: Option<String>,
    /// Source file of the step's HEAD (first-token) position — the file C's `lineno`/
    /// `Fname` hold after the *previous* construct, which it stamps on that construct's
    /// if/do join target (paired with [`Self::head_line`]). Equals `file` for every
    /// step except an expanded inline-call wrapper (see `file`). The flow builder reads
    /// this (not `file`) for join-target lookahead.
    pub head_file: Option<String>,
    pub kind: StepKind,
    /// For the FIRST step of an `if`/`do` option only: the option's `::` (SEP) marker
    /// line. C's `lineno` after that option (used to number a trailing nested `if`/`do`'s
    /// join target, flow `if_seq`) is the *next* option's `::`, which can differ from
    /// its first statement's line when a comment/blank follows the `::`. `None` for any
    /// other step.
    pub opt_marker: Option<u32>,
    /// C's `(lineno, Fname)` once bison has read the lookahead that ENDS this step —
    /// recorded by the parser at the step boundary, before the `MS`/`OS` separator is
    /// consumed. This is the state a following `nn(ZN, …, ZN, ZN)` picks up
    /// (main.c:1353), so it is what an `if`/`do` join target and `lineno_after` want.
    ///
    /// [`Self::head_line`] of the NEXT step is only a proxy for it, and a wrong one when
    /// `yylex`'s separator lookahead collapses a run of separators (`c = hold; hold = 0;`,
    /// spinlex.c:1955-1960): C then stops at the SECOND separator and has not scanned the
    /// next statement at all.
    ///
    /// `None` for a step the flow builder synthesizes (the `for` guard and increment),
    /// which never had a boundary — those keep the proxy.
    pub after: Option<(u32, Option<String>)>,
}

/// The content of a [`Step`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepKind {
    Decl(Decl),
    Stmt(Stmt),
    Xu { is_send: bool, chans: Vec<VarRef> },
}

// Equality ignores the source location (`line` and `file`) so structural
// comparisons (and tests) are unaffected by source positions.
impl PartialEq for Step {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind
    }
}
impl Eq for Step {}

impl Step {
    pub fn new(line: u32, kind: StepKind) -> Self {
        Step {
            line,
            head_line: line,
            file: None,
            head_file: None,
            kind,
            opt_marker: None,
            after: None,
        }
    }
    pub fn new_at(line: u32, file: Option<String>, kind: StepKind) -> Self {
        Step {
            line,
            head_line: line,
            head_file: file.clone(),
            file,
            kind,
            opt_marker: None,
            after: None,
        }
    }
    /// A statement step at unknown line (test/construction convenience).
    pub fn stmt(s: Stmt) -> Self {
        Step::new(0, StepKind::Stmt(s))
    }
    /// A declaration step at unknown line.
    pub fn decl(d: Decl) -> Self {
        Step::new(0, StepKind::Decl(d))
    }
}

/// A `{ ... }` sequence of steps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sequence(pub Vec<Step>);
