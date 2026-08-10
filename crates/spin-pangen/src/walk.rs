//! A generic visitor over the statement/expression AST. Used to compute pangen
//! analysis flags by visiting every expression in a process body (e.g.
//! `runstmnts`, `Etimeouts`, `has_enabled`).
//!
//! An `ltl { }` formula is held as raw text on its `Unit::Ltl`, so it reaches these
//! visitors only once [`crate::facts::ModelFacts::scan_formula`] has parsed it back
//! into a [`spin_ast::Ltl`] — walk it with [`ltl_visit`], the entry C's `ltl_body:
//! '{' full_expr OS '}'` (spin.y:207) corresponds to.

use spin_ast::{Expr, ForRange, RecvArg, Sequence, StepKind, Stmt, VarRef};

/// Call `visit` on every expression reachable from `seq` (pre-order).
pub fn seq_visit(seq: &Sequence, visit: &mut impl FnMut(&Expr)) {
    for step in &seq.0 {
        if let StepKind::Stmt(s) = &step.kind {
            stmt_visit(s, visit);
        }
    }
}

/// Call `visit` on every *statement* reachable from `seq` (pre-order, recursing into
/// branch options, atomic/d_step/blocks, `unless`, `for`, and label bodies). Used for
/// parse-time-style statement counters (`set_priority` / lvalue `_priority`) that the
/// expression visitor cannot see.
pub fn seq_visit_stmts(seq: &Sequence, visit: &mut impl FnMut(&Stmt)) {
    for step in &seq.0 {
        if let StepKind::Stmt(s) = &step.kind {
            stmt_visit_stmts(s, visit);
        }
    }
}

fn stmt_visit_stmts(s: &Stmt, visit: &mut impl FnMut(&Stmt)) {
    visit(s);
    match s {
        Stmt::Label { body: Some(b), .. } => stmt_visit_stmts(b, visit),
        Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
            opts.iter().for_each(|o| seq_visit_stmts(o, visit))
        }
        Stmt::Atomic(seq, ..) | Stmt::DStep(seq, ..) | Stmt::Block(seq, ..) => {
            seq_visit_stmts(seq, visit)
        }
        Stmt::Unless { body, escape } => {
            stmt_visit_stmts(body, visit);
            stmt_visit_stmts(escape, visit);
        }
        Stmt::For { body, .. } => seq_visit_stmts(body, visit),
        _ => {}
    }
}

/// `has_chanref` (flow.c:304): does this (guard) statement reference a channel — a
/// send/recv statement, or a `full`/`nfull`/`empty`/`nempty` probe anywhere in its
/// expression tree? C excludes the poll `ch?[…]` and `len(ch)` (the `#if 0` cases), so
/// `Expr::Recv`/`Expr::Len` do NOT count. Used for the "bad else" analysis (an `else`
/// combined with channel i/o, `if_seq` flow.c:424).
pub(crate) fn stmt_has_chanref(s: &Stmt) -> bool {
    // Delegate to the shared AST query so the `has_badelse` (`n->val = 1`, pan.*)
    // effect and the parser's M7.5d `else`+i/o diagnostic key off one implementation.
    spin_ast::has_chanref(s)
}

fn stmt_visit(s: &Stmt, visit: &mut impl FnMut(&Expr)) {
    match s {
        Stmt::Assign(v, e) => {
            vref_visit(v, visit);
            expr_visit(e, visit);
        }
        Stmt::Incr(v) | Stmt::Decr(v) => vref_visit(v, visit),
        Stmt::Send { chan, args, .. } => {
            vref_visit(chan, visit);
            args.iter().for_each(|a| expr_visit(a, visit));
        }
        Stmt::Recv { chan, args, .. } => {
            vref_visit(chan, visit);
            args.iter().for_each(|a| rarg_visit(a, visit));
        }
        Stmt::Assert(e) | Stmt::Printm(e) | Stmt::Expr(e) => expr_visit(e, visit),
        Stmt::Print { args, .. } => args.iter().for_each(|a| expr_visit(a, visit)),
        Stmt::SetPriority(a, b) => {
            expr_visit(a, visit);
            expr_visit(b, visit);
        }
        Stmt::Else | Stmt::Break | Stmt::Goto(_) => {}
        Stmt::Label { body, .. } => {
            if let Some(b) = body {
                stmt_visit(b, visit);
            }
        }
        Stmt::If(opts, ..) | Stmt::Do(opts, ..) => opts.iter().for_each(|o| seq_visit(o, visit)),
        Stmt::Atomic(seq, ..) | Stmt::DStep(seq, ..) | Stmt::Block(seq, ..) => {
            seq_visit(seq, visit)
        }
        Stmt::Unless { body, escape } => {
            stmt_visit(body, visit);
            stmt_visit(escape, visit);
        }
        Stmt::For {
            var, range, body, ..
        } => {
            vref_visit(var, visit);
            match range {
                ForRange::Range(a, b) => {
                    expr_visit(a, visit);
                    expr_visit(b, visit);
                }
                ForRange::In(v, _) => vref_visit(v, visit),
            }
            seq_visit(body, visit);
        }
        Stmt::Select { var, from, to } => {
            vref_visit(var, visit);
            expr_visit(from, visit);
            expr_visit(to, visit);
        }
        // A c_code statement is opaque raw C — no ProMeLa sub-expressions.
        Stmt::CCode { .. } => {}
    }
}

pub fn expr_visit(e: &Expr, visit: &mut impl FnMut(&Expr)) {
    visit(e);
    match e {
        Expr::Bin(_, l, r) => {
            expr_visit(l, visit);
            expr_visit(r, visit);
        }
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
            expr_visit(x, visit)
        }
        Expr::Cond(a, b, c) => {
            expr_visit(a, visit);
            expr_visit(b, visit);
            expr_visit(c, visit);
        }
        Expr::Len(v) | Expr::Probe(_, v) => vref_visit(v, visit),
        Expr::Run { args, .. } => args.iter().for_each(|a| expr_visit(a, visit)),
        Expr::Recv { chan, args, .. } => {
            vref_visit(chan, visit);
            args.iter().for_each(|a| rarg_visit(a, visit));
        }
        Expr::RemoteLabel { index, .. } | Expr::RemotePc { index, .. } => {
            if let Some(i) = index {
                expr_visit(i, visit);
            }
        }
        Expr::RemoteVar {
            index, var_index, ..
        } => {
            if let Some(i) = index {
                expr_visit(i, visit);
            }
            if let Some(vi) = var_index {
                expr_visit(vi, visit);
            }
        }
        Expr::Var(v) => vref_visit(v, visit),
        // A temporal sub-formula embedded in an ltl-echo expression: keep visiting
        // its leaves so a fact that scans the parsed formula (e.g. remote-ref
        // counting) sees references inside it, matching C's parse-time accounting
        // (the echo render drops the subtree, but the count does not).
        Expr::Ltl(l) => ltl_visit(l, visit),
        // A c_expr is opaque raw C — no ProMeLa sub-expressions to visit.
        Expr::Const(_)
        | Expr::Mtype(_)
        | Expr::Timeout
        | Expr::Nonprogress
        | Expr::CommaList(_)
        | Expr::CExpr { .. }
        | Expr::RemoteLabelNum { .. } => {}
    }
}

/// Call `visit` on every expression reachable from a parsed ltl formula's
/// propositional leaves (pre-order).
pub(crate) fn ltl_visit(l: &spin_ast::Ltl, visit: &mut impl FnMut(&Expr)) {
    use spin_ast::Ltl;
    match l {
        Ltl::Leaf(e) => expr_visit(e, visit),
        Ltl::Un(_, x) => ltl_visit(x, visit),
        Ltl::Bin(_, a, b) => {
            ltl_visit(a, visit);
            ltl_visit(b, visit);
        }
    }
}

fn vref_visit(v: &VarRef, visit: &mut impl FnMut(&Expr)) {
    if let Some(i) = &v.index {
        expr_visit(i, visit);
    }
    if let Some(f) = &v.field {
        vref_visit(f, visit);
    }
}

fn rarg_visit(a: &RecvArg, visit: &mut impl FnMut(&Expr)) {
    match a {
        RecvArg::Eval(e) => expr_visit(e, visit),
        RecvArg::EvalList(es) => es.iter().for_each(|e| expr_visit(e, visit)),
        RecvArg::Var(v) => vref_visit(v, visit),
        RecvArg::Const(_) => {}
    }
}
