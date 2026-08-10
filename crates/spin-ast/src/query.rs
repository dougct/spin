//! Small structural queries over the AST shared across crates.

use crate::{Expr, ForRange, Program, RecvArg, Sequence, StepKind, Stmt, Unit, VarRef};

/// Source line of the first `np_` (NONPROGRESS) used OUTSIDE a never claim, or `None`.
/// C's `nn()` `fatal("spin: Error, using np_ outside never claim")` (main.c:1413) fires
/// as the np_ node is reduced — np_ is only valid inside a never claim. Scans units in
/// source order, and within a body the steps in order (recursing into nested sequences),
/// returning the line of the STEP whose OWN expression contains np_ (matching C's `lineno`
/// at the reduction — e.g. the option-guard line in a multi-line `do`). Used by
/// `spin_flow` to set the shared parse-time fatal (rejects both `spin -a` and `spin -n`).
pub fn first_nonprogress_outside_claim(prog: &Program) -> Option<u32> {
    prog.0.iter().find_map(unit_nonprogress_line)
}

/// [`first_nonprogress_outside_claim`] restricted to ONE unit, so a caller walking the
/// units in order can tell WHERE in the parse the fatal fires (which decides how many
/// `creates proc` lines precede it).
pub fn unit_nonprogress_line(u: &Unit) -> Option<u32> {
    let body = match u {
        Unit::Proc(p) => &p.body,
        Unit::Init(i) => &i.body,
        Unit::Trace(t) => &t.body,
        // A never claim is the intended context for np_ (no fatal). Non-body units
        // (decls, typedefs, mtype, inline, ltl) carry no np_.
        _ => return None,
    };
    seq_first_np_line(body)
}

fn seq_first_np_line(seq: &Sequence) -> Option<u32> {
    for step in &seq.0 {
        if let StepKind::Stmt(s) = &step.kind {
            if let Some(l) = stmt_first_np_line(s, step.line) {
                return Some(l);
            }
        }
    }
    None
}

/// np_ in `s`, preferring the deepest (correct-line) occurrence: a statement's OWN
/// (non-nested) expressions take `line`; a nested sequence recurses to its own step line.
fn stmt_first_np_line(s: &Stmt, line: u32) -> Option<u32> {
    let mut direct = false;
    stmt_direct_exprs(s, &mut |e| {
        if expr_has_np(e) {
            direct = true;
        }
    });
    if direct {
        return Some(line);
    }
    match s {
        Stmt::If(opts, ..) | Stmt::Do(opts, ..) => opts.iter().find_map(seq_first_np_line),
        Stmt::Atomic(seq, ..) | Stmt::DStep(seq, ..) | Stmt::Block(seq, ..) => {
            seq_first_np_line(seq)
        }
        Stmt::For { body, .. } => seq_first_np_line(body),
        Stmt::Unless { body, escape } => {
            stmt_first_np_line(body, line).or_else(|| stmt_first_np_line(escape, line))
        }
        Stmt::Label { body: Some(b), .. } => stmt_first_np_line(b, line),
        _ => None,
    }
}

fn expr_has_np(e: &Expr) -> bool {
    let mut hit = false;
    expr_scan(e, &mut |x| {
        if matches!(x, Expr::Nonprogress) {
            hit = true;
        }
    });
    hit
}

/// Visit a statement's OWN immediate expressions only — NOT recursing into nested
/// sequences (option/atomic/d_step/block/for/unless/label bodies), which the caller
/// recurses into separately so it can attribute np_ to its own step line.
fn stmt_direct_exprs(s: &Stmt, f: &mut impl FnMut(&Expr)) {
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
        Stmt::Assert(e) | Stmt::Printm(e) | Stmt::Expr(e) => expr_scan(e, f),
        Stmt::Print { args, .. } => args.iter().for_each(|a| expr_scan(a, f)),
        Stmt::SetPriority(a, b) => {
            expr_scan(a, f);
            expr_scan(b, f);
        }
        // `for`/`select` carry a range/bound in their OWN step (the body recurses).
        Stmt::For { var, range, .. } => {
            vref_scan(var, f);
            if let ForRange::Range(a, b) = range {
                expr_scan(a, f);
                expr_scan(b, f);
            }
        }
        Stmt::Select { var, from, to } => {
            vref_scan(var, f);
            expr_scan(from, f);
            expr_scan(to, f);
        }
        // Nested-container / expr-less statements: no OWN expression.
        Stmt::If(..)
        | Stmt::Do(..)
        | Stmt::Atomic(..)
        | Stmt::DStep(..)
        | Stmt::Block(..)
        | Stmt::Unless { .. }
        | Stmt::Label { .. }
        | Stmt::Else
        | Stmt::Break
        | Stmt::Goto(_)
        | Stmt::CCode { .. } => {}
    }
}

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
        Stmt::Assert(e) | Stmt::Printm(e) | Stmt::Expr(e) => expr_scan(e, f),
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
        RecvArg::EvalList(xs) => xs.iter().for_each(|x| expr_scan(x, f)),
    }
}

fn vref_scan(v: &VarRef, f: &mut impl FnMut(&Expr)) {
    if let Some(ix) = &v.index {
        expr_scan(ix, f);
    }
}
