//! Expression AST — `spin.y`'s `expr` (802-874) and `varref`/`cmpnd`/`pfld`/`sfld`
//! (538-572). The C builds these as `Lextok` nodes whose `ntyp` is the operator's
//! char code or token constant; here each is a typed variant.

/// Binary operators, with the `spin.y` `ntyp` they correspond to in comments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,    // '+'
    Sub,    // '-'
    Mul,    // '*'
    Div,    // '/'
    Mod,    // '%'
    BitAnd, // '&'
    BitXor, // '^'
    BitOr,  // '|'
    Eq,     // EQ
    Ne,     // NE
    Gt,     // GT
    Lt,     // LT
    Ge,     // GE
    Le,     // LE
    And,    // AND (&&)
    Or,     // OR  (||)
    Shl,    // LSHIFT
    Shr,    // RSHIFT
}

/// Prefix unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    BitNot, // '~'
    Neg,    // unary '-' (UMIN)
    Not,    // '!'  (NEG; the SND token doubles as boolean negation)
}

/// Channel-status probe operator (`spin.y` `Probe`, 908-913).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeKind {
    Full,   // full(ch)
    Nfull,  // nfull(ch)
    Empty,  // empty(ch)
    Nempty, // nempty(ch)
}

/// An element of a receive argument list (`spin.y` `rarg`, 982-995): a variable
/// to bind, an `eval(expr)` to match, or a constant to match.
///
/// `Const` mirrors C's single `CONST` rarg node (`spin.y:986`): the lexer classifies
/// a numeric literal *and* a bare mtype name as `CONST` (spinlex.c:1837 sets `ismtyp`
/// for the latter), so both are const-*matches* here — `Const(Expr::Const(n))` for a
/// number, `Const(Expr::Mtype(name))` for an mtype. The two render differently only in
/// the human-readable comment (`comment()`/`symbolic`, pangen3.c:293/381): a numeric
/// const prints its value, an mtype const its name — exactly what rendering the inner
/// `Expr` reproduces. This is distinct from `Eval`, which the comment wraps as
/// `eval(...)`.
/// [`RecvArg::EvalList`] is the SAME `rarg` after C's parse-time struct expansion has
/// rewritten its operand: `varref: cmpnd { mk_explicit($1, Expand_Ok, NAME) }`
/// (`spin.y:538`) turns a struct-typed operand into a `,`-chain of scalar leaf fields
/// (`structs.c:596`), and `Expand_Ok` is raised by the enclosing `varref RCV`/`varref
/// R_RCV` rule (`spin.y:588/687`) that the `eval` sits inside. C keeps that chain
/// *under* the single `EVAL` node, so `eval(<struct>)` stays ONE receive argument
/// spanning several message fields — which is exactly why every consumer has its own
/// `if (v->lft->lft->ntyp == ',')` walk (`pangen2.c:2728` usertype1, `:2822` usertype2,
/// `:2936` usertype9, `:2995` usertype4, `:3069`, `:3089` usertype3; `pangen4.c:99`;
/// `pangen3.c:415`; `mesg.c:388` usertype7). Produced only by `spin_pangen`'s
/// `structexp` pass, never by the parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecvArg {
    Var(VarRef),
    Eval(Box<Expr>),
    EvalList(Vec<Expr>),
    Const(Box<Expr>),
}

/// A ProMeLa expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    /// `CONST` integer (also `true`/`false`/`skip`/char literals after lexing).
    Const(i64),
    /// An `mtype` value used as a constant (classified from a `NAME` once the
    /// symbol table knows it was declared in an `mtype = {...}`). The name is
    /// kept (pretty-print emits it; codegen maps it to its mtype number).
    Mtype(String),
    /// A variable reference (`varref`).
    Var(VarRef),
    /// Binary operation (precedence handled by the parser).
    Bin(BinOp, Box<Expr>, Box<Expr>),
    /// Prefix unary operation.
    Un(UnOp, Box<Expr>),
    /// Conditional expression `( cond -> then : else )` (`spin.y:826`).
    Cond(Box<Expr>, Box<Expr>, Box<Expr>),

    /// `timeout` — the system-wide deadlock guard.
    Timeout,
    /// `np_` — the non-progress system variable (`NONPROGRESS`).
    Nonprogress,
    /// `len(ch)` — number of messages queued in a channel.
    Len(VarRef),
    /// `enabled(expr)` — is the process with this pid executable?
    Enabled(Box<Expr>),
    /// `pc_value(expr)` — control state of a process.
    PcValue(Box<Expr>),
    /// `get_priority(expr)`.
    GetPriority(Box<Expr>),
    /// A channel-status probe `full/nfull/empty/nempty(ch)`.
    Probe(ProbeKind, VarRef),
    /// `run name(args)` with an optional `priority` clause.
    ///
    /// `None` = no clause, `Some(v)` = `priority v` — and the two are NOT the same
    /// even when `v == 0`. C's `Opt_priority` bumps `has_priority` on the clause's
    /// PRESENCE (`spin.y:875-876`, `| PRIORITY CONST { $$ = $2; has_priority++; }`),
    /// while the RUN production folds absence and `0` together for the *value*
    /// (`spin.y:837`, `$$->val = ($7) ? $7->val : 0;`). Storing a bare `0` therefore
    /// loses the counter bump for `run X() priority 0`. (B4)
    ///
    /// `line` is C's `Lextok->ln`. Every `Lextok` carries an `ln`/`fn` pair that `nn()`
    /// stamps at CONSTRUCTION (`main.c:1344-1356`) — the first non-null of `s`, `rl`,
    /// `ll`, else the lexer's current `lineno`. The RUN production is
    /// `nn($2, RUN, $5, ZN)` (`spin.y:836`), so `s = $2 = aname` and arm 1 applies: the
    /// line is the PROCTYPE NAME token's, not the `run` keyword's and not the enclosing
    /// statement's. Read by `putstmnt`'s RUN-arm priority-range fatal, which reports
    /// `lineno = now->ln` (`pangen2.c:2394`, fatal at `:2468-2470`).
    Run {
        name: String,
        args: Vec<Expr>,
        priority: Option<i64>,
        line: u32,
    },
    /// A receive *poll* expression `ch?[args]` / `ch??[args]` (`random` set for
    /// `??`). The non-bracketed receive *statement* form lives with statements.
    Recv {
        chan: VarRef,
        args: Vec<RecvArg>,
        random: bool,
    },
    /// A remote label reference `proc[index]@label` (`PNAME [..] '@' NAME`): true
    /// when process `proc` (instance `index`) is at control point `label`. The
    /// `proc:var` remote *variable* form needs PNAME classification and is
    /// deferred.
    ///
    /// This is the *source* form, kept for the gen.txt LTL echo (`@`). For codegen
    /// it is decomposed — exactly as C's `rem_lab` (spin.y:867/main.c:1420) does at
    /// parse time — into `Bin(Eq, RemotePc, RemoteLabelNum)` by the
    /// `spin_pangen` remote-decomposition pass before flow build.
    ///
    /// `line` is C's `Lextok->ln` for the `EQ` node `rem_lab` returns
    /// (`nn(ZN, EQ, tmp1, tmp3)`, main.c:1431): `s` is null, so `nn` arm 2 takes `rl`
    /// = `tmp3`, the `'q'` node, whose own line came from `tmp2 = nn(ZN, NAME, ZN, ZN)`
    /// — all-null, so arm 4, the lexer's `lineno` at the reduction. The production
    /// `PNAME '[' expr ']' '@' NAME` (spin.y:866) ends in a state with no shift, so
    /// bison takes a DEFAULT reduction and never pulls a lookahead: `lineno` is still
    /// the LABEL NAME token's line. Measured (`(Q[0]@` / `NOSUCH` / `)` on lines 2/3/4
    /// → oracle reports 3; label on 2 with `)` on 5 → oracle reports 2).
    RemoteLabel {
        proc: String,
        index: Option<Box<Expr>>,
        label: String,
        line: u32,
    },
    /// The `_p` (control state) of remote process `proc[index]` — C's `'p'` node
    /// with `sym == _p` (main.c:1426-1428). Renders `((int)((P<fproc> *)Pptr(
    /// BASE+<index> | f_pid(<fproc>)))->_p)` (pangen2.c:3461 `putremote`), terse
    /// `proc[index]._p`. Produced only by the remote-label decomposition; never
    /// parsed directly.
    ///
    /// Deliberately carries NO `line`, unlike its `EQ`/`'q'` siblings. Its only
    /// would-be consumer is the `remote reference in d_step` fatal, and that fatal's
    /// `lineno` is NOT this node's: `illegal()` (`dstep.c:102-107`) prints the offending
    /// element through `comment()`, whose `'p'` arm calls `putremote` (`pangen3.c:496`
    /// → `pangen2.c:3461`), and `putremote`'s `putstmnt` calls on the PID and on a
    /// remote var's array index each re-stamp the global `lineno` (`pangen2.c:2394`).
    /// So the reported line is the LAST subexpression the comment rendered — the array
    /// index when there is one, else the pid, else a leftover from a previous element.
    /// Measured: pid on line 5 → 5; array index on line 7 → 7; no pid at all → line 2,
    /// the previous element's. A line on this node reproduces only the middle case.
    RemotePc {
        proc: String,
        index: Option<Box<Expr>>,
    },
    /// The state number of `label` in proctype `proc` — C's `'q'` node (main.c:1430,
    /// resolved by `remotelab`/`find_lab`). Renders the integer `seqno` (pangen2.c:
    /// 3246), terse the label name. Produced only by the remote-label decomposition.
    ///
    /// `line` is the `'q'` node's `Lextok->ln`, which `rem_lab` builds from an all-null
    /// `nn` (main.c:1429-1430) and so equals the lexer `lineno` at the reduction — the
    /// same LABEL NAME line the enclosing `EQ` inherits. `remotelab` re-publishes it as
    /// the global `lineno` (`sched.c:1122`, `lineno = n->ln`) before its
    /// `unknown labelname` fatal (`:1133`).
    RemoteLabelNum {
        proc: String,
        label: String,
        line: u32,
    },
    /// A remote *variable* reference `proc[index]:var` — C's `'p'` node whose `sym` is
    /// the referenced variable (main.c:1426). Reads process `proc`'s (instance `index`)
    /// local `var`. Renders via `putremote` (pangen2.c:3461): executable
    /// `((int)((P<fproc> *)Pptr(BASE+<index> | f_pid(<fproc>)))-><var>)` (a remote var's
    /// type is unresolved cross-proctype, so it always takes the `((int)` cast); terse
    /// `proc[index].var` (or `proc[index]:var` in `ltl_mode`). A remote reference is
    /// always global (pangen2.c:2320 `case 'p': return 1`).
    ///
    /// A remote var inside an `ltl {}` formula (`P[i]:x`) is also handled (§3.3, closed):
    /// the LTL parse is seeded with the model's proctype names so `P` classifies as a
    /// `PNAME` (else the `:` is a ternary), and `comwork_ltl`'s `ltl_mode` renders the
    /// echo/claim-text `:` form so the claim re-parse recovers this node. See
    /// `spin_parser::parse_ltl_seeded` and `comment::comwork_ltl`.
    RemoteVar {
        proc: String,
        index: Option<Box<Expr>>,
        var: String,
        /// Optional array index on the *target* variable (`proc[i]:var[j]`) — C's `pfld`
        /// allows `NAME '[' expr ']'` after the `:` (spin.y:868, rendered by the `n->rgt`
        /// tail in putremote, pangen2.c:3492). `None` for a scalar remote var.
        var_index: Option<Box<Expr>>,
    },

    /// A temporal sub-formula appearing as an operand *inside* a ProMeLa expression
    /// — C's `ltl_expr` reached through `expr` (`spin.y:872`, `| ltl_expr`). One
    /// node type (`Lextok`) in C carries both worlds; here [`Expr`] and
    /// [`crate::Ltl`] are split, so a temporal operator used where a ProMeLa
    /// expression is expected is wrapped here (produced only by the `ltl {}` body
    /// parser, never by ordinary statement/expression parsing).
    ///
    /// It exists to reproduce C's LTL-echo *leak*: `spin.y::recursive` renders
    /// temporal/logical operators, but delegates any other node (a bitwise `&`, say)
    /// to `comment()`/`comwork` (`pangen3.c`), which has no temporal case and so
    /// prints the operator's raw bison token number without recursing
    /// (`pangen3.c:530-534`, `default:`). E.g. `!R & X(!R U (T && !R))` echoes as
    /// `(!(R)&337)` — `337` is `NEXT`'s token ([`crate::LtlUn::token`]). The dropped
    /// operand is kept in the [`crate::Ltl`] here (not discarded) so that fact
    /// passes that walk the parsed formula — e.g. remote-ref counting
    /// (`spin_pangen::facts`) — still see references inside it, exactly as C's
    /// parse-time accounting does.
    Ltl(Box<crate::Ltl>),

    /// A `c_expr { ... }` embedded-C expression (`spin.y`'s `cexpr`, C's `C_EXPR`
    /// node). Used as a guard/condition; renders `( body )` (C's `plunk_expr`,
    /// pangen2.c:3249). `name` is its `c_code<N>` name; `body`/`prec` the raw C;
    /// `line` the `c_expr` keyword's source line (C's `dln`, for the `preruse`
    /// precondition-failure `uerror`).
    CExpr {
        name: String,
        body: String,
        prec: Option<String>,
        line: u32,
    },

    /// An array-list initializer `{ c0, c1, ... }` used as the RHS of an inline
    /// array-decl assignment reached with `!initialization_ok` (C's `,`-node,
    /// spin.y:447 `add_seq(nn(zx, ASGN, zx, $4))`). C keeps the whole `,`-list on
    /// the ASGN's rgt but only ever emits its FIRST element: codegen renders
    /// `now->rgt->lft` (pangen2.c:3168) + a `non_fatal` "cannot use an array list
    /// initializer here", while the comment (`comwork`) has no `,` case and falls
    /// to `default: '%c'` → `','` (pangen3.c). So this variant renders as its
    /// first element in executable code and as `','` in a comment. Produced only
    /// by the inline-decl builder for `byte a[N] = {..}` after the first
    /// statement / in a nested scope — never parsed as a general expression.
    CommaList(Vec<i64>),
}

/// Visit every [`VarRef`] referenced anywhere in `e` (base of each `Var`/`Len`/
/// `Probe`/`Recv`-chan, plus recursively through binary/unary/conditional operands,
/// `run`/`recv` arg lists, remote-ref indices, and array-index subexpressions). The
/// callback receives each varref; the base name is `vr.name`. Field subrefs are not
/// revisited (a `.field` name is not a standalone variable). Used by the inline
/// expander to mark actual-argument variables accessed (finding 017).
pub fn visit_expr_vars(e: &Expr, f: &mut impl FnMut(&VarRef)) {
    match e {
        Expr::Var(v) | Expr::Len(v) | Expr::Probe(_, v) => visit_varref_vars(v, f),
        Expr::Bin(_, a, b) => {
            visit_expr_vars(a, f);
            visit_expr_vars(b, f);
        }
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
            visit_expr_vars(x, f)
        }
        Expr::Cond(c, t, e2) => {
            visit_expr_vars(c, f);
            visit_expr_vars(t, f);
            visit_expr_vars(e2, f);
        }
        Expr::Run { args, .. } => args.iter().for_each(|a| visit_expr_vars(a, f)),
        Expr::Recv { chan, args, .. } => {
            visit_varref_vars(chan, f);
            for a in args {
                match a {
                    RecvArg::Var(v) => visit_varref_vars(v, f),
                    RecvArg::Eval(x) | RecvArg::Const(x) => visit_expr_vars(x, f),
                    RecvArg::EvalList(xs) => xs.iter().for_each(|x| visit_expr_vars(x, f)),
                }
            }
        }
        Expr::RemoteVar {
            index, var_index, ..
        } => {
            if let Some(i) = index {
                visit_expr_vars(i, f);
            }
            if let Some(j) = var_index {
                visit_expr_vars(j, f);
            }
        }
        Expr::RemoteLabel { index: Some(i), .. } | Expr::RemotePc { index: Some(i), .. } => {
            visit_expr_vars(i, f)
        }
        _ => {}
    }
}

/// Visit a [`VarRef`]'s base (via `f`) and every variable in its `[index]` expressions
/// — the base's own index AND each `.field`'s index down the chain (`s.a[g]` visits the
/// base `s` and the index `g`). Field NAMES are not standalone variables and are not
/// emitted; their index subexpressions are reads C's `trapwonly` marks.
fn visit_varref_vars(v: &VarRef, f: &mut impl FnMut(&VarRef)) {
    f(v);
    if let Some(i) = &v.index {
        visit_expr_vars(i, f);
    }
    let mut cur = v.field.as_deref();
    while let Some(fld) = cur {
        if let Some(i) = &fld.index {
            visit_expr_vars(i, f);
        }
        cur = fld.field.as_deref();
    }
}

/// A variable reference: a `name`, an optional `[index]`, and an optional
/// `.field` subreference. Mirrors `cmpnd : pfld sfld` where `pfld` is `NAME` or
/// `NAME '[' expr ']'` and `sfld` is `'.' cmpnd`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarRef {
    pub name: String,
    pub index: Option<Box<Expr>>,
    pub field: Option<Box<VarRef>>,
}

impl VarRef {
    /// A plain scalar reference `name`.
    pub fn scalar(name: impl Into<String>) -> Self {
        VarRef {
            name: name.into(),
            index: None,
            field: None,
        }
    }
}

/// Fold a compile-time-constant expression to its `i32` value, or `None` if it
/// references anything non-constant. Used for array sizes, `active [n]` counts,
/// channel lengths, and literal initializers (cpp has already substituted
/// `#define`d names, so `N*N`-style sizes arrive as `Bin` nodes of constants).
/// C's `eval` (run.c) applied to a dump-time initializer for `spin -d`'s `symvar`
/// (sym.c:545 `eval(sp->ini)`): fold the expression, resolving an mtype constant to its
/// number and every variable to `0` (the value it holds before any process runs — dump
/// time). Unlike [`fold_const`] this never fails; an unresolvable leaf is `0`. Used only
/// by the `-d` symbol dump.
pub fn eval_ini(e: &Expr, mtypes: &crate::MtypeTable) -> i32 {
    match e {
        Expr::Const(n) => *n as i32,
        Expr::Mtype(name) => mtypes.value_of(name).unwrap_or(0),
        Expr::Un(op, x) => {
            let v = eval_ini(x, mtypes);
            match op {
                UnOp::Neg => v.wrapping_neg(),
                UnOp::BitNot => !v,
                UnOp::Not => (v == 0) as i32,
            }
        }
        Expr::Bin(op, l, r) => {
            let a = eval_ini(l, mtypes);
            let b = eval_ini(r, mtypes);
            match op {
                BinOp::Add => a.wrapping_add(b),
                BinOp::Sub => a.wrapping_sub(b),
                BinOp::Mul => a.wrapping_mul(b),
                BinOp::Div => a.checked_div(b).unwrap_or(0),
                BinOp::Mod => a.checked_rem(b).unwrap_or(0),
                BinOp::Shl => a.wrapping_shl(b as u32),
                BinOp::Shr => a.wrapping_shr(b as u32),
                BinOp::BitAnd => a & b,
                BinOp::BitXor => a ^ b,
                BinOp::BitOr => a | b,
                BinOp::Eq => (a == b) as i32,
                BinOp::Ne => (a != b) as i32,
                BinOp::Gt => (a > b) as i32,
                BinOp::Lt => (a < b) as i32,
                BinOp::Ge => (a >= b) as i32,
                BinOp::Le => (a <= b) as i32,
                BinOp::And => ((a != 0) && (b != 0)) as i32,
                BinOp::Or => ((a != 0) || (b != 0)) as i32,
            }
        }
        _ => 0, // Var/other leaf: its dump-time value is 0
    }
}

/// Deliberately limited to the integer/bitwise operators — not a general
/// evaluator.
pub fn fold_const(e: &Expr) -> Option<i32> {
    match e {
        Expr::Const(n) => Some(*n as i32),
        Expr::Un(op, x) => {
            let v = fold_const(x)?;
            Some(match op {
                UnOp::Neg => v.wrapping_neg(),
                UnOp::BitNot => !v,
                UnOp::Not => (v == 0) as i32,
            })
        }
        Expr::Bin(op, l, r) => {
            let a = fold_const(l)?;
            let b = fold_const(r)?;
            // C `const_expr` does plain two's-complement `int` arithmetic
            // (`spin.y:782-800`); use wrapping ops so an overflow wraps like C
            // instead of panicking in a debug build.
            Some(match op {
                BinOp::Add => a.wrapping_add(b),
                BinOp::Sub => a.wrapping_sub(b),
                BinOp::Mul => a.wrapping_mul(b),
                BinOp::Div if b != 0 => a.wrapping_div(b),
                BinOp::Mod if b != 0 => a.wrapping_rem(b),
                BinOp::Shl => a.wrapping_shl(b as u32),
                BinOp::Shr => a.wrapping_shr(b as u32),
                BinOp::BitAnd => a & b,
                BinOp::BitXor => a ^ b,
                BinOp::BitOr => a | b,
                _ => return None,
            })
        }
        _ => None,
    }
}
