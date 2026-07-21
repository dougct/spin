//! Small structural queries over the AST shared across crates.

use crate::{Expr, ForRange, RecvArg, Stmt, VarRef};

/// `has_chanref` (`flow.c:304`): does this (guard) statement reference a channel — a
/// top-level send/recv statement, or a `full`/`nfull`/`empty`/`nempty` probe anywhere
/// in its expression tree? C excludes the poll `ch?[…]` and `len(ch)` (its `#if 0`
/// cases), so a poll receive and `len` do NOT count. Used by the "bad else" analysis
/// (an `else` combined with channel i/o, `if_seq` flow.c:424) — both `spin_pangen`'s
/// `has_badelse` (`n->val = 1`) and the parser's `else`+i/o diagnostic (M7.5d) key off
/// it, so it lives here as the single source of truth.
pub fn has_chanref(s: &Stmt) -> bool {
    if matches!(s, Stmt::Send { .. } | Stmt::Recv { .. }) {
        return true;
    }
    let mut found = false;
    stmt_scan_exprs(s, &mut |e| {
        if matches!(e, Expr::Probe(..)) {
            found = true;
        }
    });
    found
}

/// Does the statement subtree contain a remote-LABEL reference (`proc@label`)? That
/// is C's `'p'`/`_p` operator — the raw `RemoteLabel`, or its decomposed
/// `RemotePc`/`RemoteLabelNum` form (`proc[i]._p == seqno`). A remote *variable*
/// reference (`proc:var` → `RemoteVar`) is deliberately NOT matched: C's `filterbad`
/// (dstep.c:130) rejects only a remote LABEL ref inside a `d_step`
/// (`any_oper(.., 'p')`); a remote var in a d_step is allowed. Used by the
/// remote-ref-in-d_step reject (W7 in plans/PENDING-WORK.md).
pub fn has_remote_label(s: &Stmt) -> bool {
    let mut found = false;
    stmt_scan_exprs(s, &mut |e| {
        if matches!(
            e,
            Expr::RemoteLabel { .. } | Expr::RemotePc { .. } | Expr::RemoteLabelNum { .. }
        ) {
            found = true;
        }
    });
    found
}

/// Does the expression subtree contain a remote-VARIABLE reference (`proc:var` →
/// `RemoteVar`)? In C both `rem_var` and `rem_lab` build an `ntyp=='p'` node, so
/// `filterbad`'s `any_oper(.., 'p')` (dstep.c:130) rejects a remote var too — but only
/// in a CONDITION context (assert / print / guard / bound), never an assignment rhs or
/// send arg. The caller (W7's d_step reject) applies this only to condition-context
/// exprs; a remote LABEL is matched separately by [`has_remote_label`] (rejected in
/// any context).
pub fn expr_has_remote_var(e: &Expr) -> bool {
    let mut found = false;
    expr_scan(e, &mut |x| {
        if matches!(x, Expr::RemoteVar { .. }) {
            found = true;
        }
    });
    found
}

/// True if `e` contains a `run` operator anywhere (C `any_oper(e, RUN)`,
/// pangen4.c:226). Used by the `run operator in d_step` filter (`filterbad`,
/// dstep.c:118): `run` cannot be undone by the d_step `sv_save`/`sv_restor`.
pub fn expr_has_run(e: &Expr) -> bool {
    let mut found = false;
    expr_scan(e, &mut |x| {
        if matches!(x, Expr::Run { .. }) {
            found = true;
        }
    });
    found
}

/// Visit every expression reachable from `s` (recursing into nested sequences and
/// sub-statements), calling `f` on each. Mirrors `spin_pangen::walk::stmt_visit`'s
/// expression coverage so `has_chanref` sees the same tree C's recursion does.
fn stmt_scan_exprs(s: &Stmt, f: &mut impl FnMut(&Expr)) {
    match s {
        Stmt::Assign(v, e) => {
            vref_scan(v, f);
            expr_scan(e, f);
        }
        Stmt::Incr(v) | Stmt::Decr(v) => vref_scan(v, f),
        Stmt::Send { chan, args, .. } => {
            vref_scan(chan, f);
            args.iter().for_each(|a| expr_scan(a, f));
        }
        Stmt::Recv { chan, args, .. } => {
            vref_scan(chan, f);
            args.iter().for_each(|a| rarg_scan(a, f));
        }
        Stmt::Assert(e) | Stmt::Printm(e) | Stmt::Expr(e) | Stmt::Return(e) => expr_scan(e, f),
        Stmt::Print { args, .. } => args.iter().for_each(|a| expr_scan(a, f)),
        Stmt::SetPriority(a, b) => {
            expr_scan(a, f);
            expr_scan(b, f);
        }
        Stmt::Else | Stmt::Break | Stmt::Goto(_) | Stmt::CCode { .. } => {}
        Stmt::Label { body, .. } => {
            if let Some(b) = body {
                stmt_scan_exprs(b, f);
            }
        }
        Stmt::InlineCall { args, .. } => args.iter().for_each(|a| expr_scan(a, f)),
        Stmt::If(opts, ..) | Stmt::Do(opts, ..) => opts
            .iter()
            .for_each(|o| o.0.iter().for_each(|st| step_scan(st, f))),
        Stmt::Atomic(seq, ..) | Stmt::DStep(seq, ..) | Stmt::Block(seq, ..) => {
            seq.0.iter().for_each(|st| step_scan(st, f))
        }
        Stmt::Unless { body, escape } => {
            stmt_scan_exprs(body, f);
            stmt_scan_exprs(escape, f);
        }
        Stmt::For {
            var, range, body, ..
        } => {
            vref_scan(var, f);
            match range {
                ForRange::Range(a, b) => {
                    expr_scan(a, f);
                    expr_scan(b, f);
                }
                ForRange::In(v, _) => vref_scan(v, f),
            }
            body.0.iter().for_each(|st| step_scan(st, f));
        }
        Stmt::Select { var, from, to } => {
            vref_scan(var, f);
            expr_scan(from, f);
            expr_scan(to, f);
        }
    }
}

fn step_scan(st: &crate::Step, f: &mut impl FnMut(&Expr)) {
    if let crate::StepKind::Stmt(s) = &st.kind {
        stmt_scan_exprs(s, f);
    }
}

/// Visit every sub-expression of `e` in pre-order (the node itself, then its
/// operands / arg lists / varref-index subexpressions). A general-purpose walk for
/// feature detection (e.g. the inline expander scanning an actual argument).
pub fn visit_expr(e: &Expr, f: &mut impl FnMut(&Expr)) {
    expr_scan(e, f);
}

fn expr_scan(e: &Expr, f: &mut impl FnMut(&Expr)) {
    f(e);
    match e {
        Expr::Bin(_, l, r) => {
            expr_scan(l, f);
            expr_scan(r, f);
        }
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
            expr_scan(x, f)
        }
        Expr::Cond(a, b, c) => {
            expr_scan(a, f);
            expr_scan(b, f);
            expr_scan(c, f);
        }
        Expr::Len(v) | Expr::Probe(_, v) => vref_scan(v, f),
        Expr::Recv { chan, args, .. } => {
            vref_scan(chan, f);
            args.iter().for_each(|a| rarg_scan(a, f));
        }
        Expr::Var(v) => vref_scan(v, f),
        _ => {}
    }
}

fn rarg_scan(a: &RecvArg, f: &mut impl FnMut(&Expr)) {
    match a {
        RecvArg::Var(v) => vref_scan(v, f),
        RecvArg::Eval(x) | RecvArg::Const(x) => expr_scan(x, f),
    }
}

fn vref_scan(v: &VarRef, f: &mut impl FnMut(&Expr)) {
    if let Some(ix) = &v.index {
        expr_scan(ix, f);
    }
}
