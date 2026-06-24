//! A generic predicate walker over the statement/expression AST. Used to compute
//! pangen analysis flags by scanning a process body for any expression matching a
//! predicate (e.g. `runstmnts` = "any `run` expression", and later `timeout` /
//! remote-ref scans).

use spin_ast::{Expr, ForRange, RecvArg, Sequence, StepKind, Stmt, VarRef};

/// True if any expression reachable from `seq` satisfies `pred`.
pub fn seq_any(seq: &Sequence, pred: &impl Fn(&Expr) -> bool) -> bool {
    seq.0.iter().any(|step| match &step.kind {
        StepKind::Stmt(s) => stmt_any(s, pred),
        StepKind::Decl(_) | StepKind::Xu { .. } => false,
    })
}

fn stmt_any(s: &Stmt, pred: &impl Fn(&Expr) -> bool) -> bool {
    match s {
        Stmt::Assign(v, e) => vref_any(v, pred) || expr_any(e, pred),
        Stmt::Incr(v) | Stmt::Decr(v) => vref_any(v, pred),
        Stmt::Send { chan, args, .. } => {
            vref_any(chan, pred) || args.iter().any(|a| expr_any(a, pred))
        }
        Stmt::Recv { chan, args, .. } => {
            vref_any(chan, pred) || args.iter().any(|a| rarg_any(a, pred))
        }
        Stmt::Assert(e) | Stmt::Printm(e) | Stmt::Expr(e) | Stmt::Return(e) => expr_any(e, pred),
        Stmt::Print { args, .. } => args.iter().any(|a| expr_any(a, pred)),
        Stmt::SetPriority(a, b) => expr_any(a, pred) || expr_any(b, pred),
        Stmt::Else | Stmt::Break | Stmt::Goto(_) => false,
        Stmt::Label { body, .. } => body.as_deref().is_some_and(|b| stmt_any(b, pred)),
        Stmt::InlineCall { args, .. } => args.iter().any(|a| expr_any(a, pred)),
        Stmt::If(opts, ..) | Stmt::Do(opts, ..) => opts.iter().any(|o| seq_any(o, pred)),
        Stmt::Atomic(seq, ..) | Stmt::DStep(seq, ..) | Stmt::Block(seq, ..) => seq_any(seq, pred),
        Stmt::Unless { body, escape } => stmt_any(body, pred) || stmt_any(escape, pred),
        Stmt::For { var, range, body } => {
            vref_any(var, pred)
                || match range {
                    ForRange::Range(a, b) => expr_any(a, pred) || expr_any(b, pred),
                    ForRange::In(v) => vref_any(v, pred),
                }
                || seq_any(body, pred)
        }
        Stmt::Select { var, from, to } => {
            vref_any(var, pred) || expr_any(from, pred) || expr_any(to, pred)
        }
    }
}

fn expr_any(e: &Expr, pred: &impl Fn(&Expr) -> bool) -> bool {
    if pred(e) {
        return true;
    }
    match e {
        Expr::Bin(_, l, r) => expr_any(l, pred) || expr_any(r, pred),
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
            expr_any(x, pred)
        }
        Expr::Cond(a, b, c) => expr_any(a, pred) || expr_any(b, pred) || expr_any(c, pred),
        Expr::Len(v) | Expr::Probe(_, v) => vref_any(v, pred),
        Expr::Run { args, .. } => args.iter().any(|a| expr_any(a, pred)),
        Expr::Recv { chan, args, .. } => {
            vref_any(chan, pred) || args.iter().any(|a| rarg_any(a, pred))
        }
        Expr::RemoteLabel { index, .. } => index.as_deref().is_some_and(|i| expr_any(i, pred)),
        Expr::Var(v) => vref_any(v, pred),
        Expr::Const(_) | Expr::Mtype(_) | Expr::Timeout | Expr::Nonprogress => false,
    }
}

fn vref_any(v: &VarRef, pred: &impl Fn(&Expr) -> bool) -> bool {
    v.index.as_deref().is_some_and(|i| expr_any(i, pred))
        || v.field.as_deref().is_some_and(|f| vref_any(f, pred))
}

fn rarg_any(a: &RecvArg, pred: &impl Fn(&Expr) -> bool) -> bool {
    match a {
        RecvArg::Eval(e) => expr_any(e, pred),
        RecvArg::Var(v) => vref_any(v, pred),
        RecvArg::Const(_) => false,
    }
}
