//! Decompose remote label references `proc[i]@label` into the C-literal form
//! `EQ(RemotePc, RemoteLabelNum)` — exactly as C's `rem_lab` (spin.y:867,
//! main.c:1420) does at parse time. Run on the *lowered* program before flow
//! build, so the flow's `ElNode`s carry the decomposed expression the settr
//! `"txt"` / `//STATE` / assert-src renderers need.
//!
//! The gen.txt LTL echo keeps the source `@` form because `generate()` echoes the
//! ORIGINAL program (this pass only rewrites the `lowered` copy), and `spin_flow`
//! ignores `Unit::Ltl` — so the two forms stay separate exactly as in C.
//!
//! An undecomposed `RemoteLabel` that this pass misses (e.g. nested in a varref
//! index — absurd for a pid) is not a correctness hazard: `expr_supported` gates it
//! out, so the model bails rather than emitting wrong bytes.

use spin_ast::{BinOp, Expr, ForRange, Program, RecvArg, Sequence, StepKind, Stmt, Unit};

/// Scan the lowered program for the `proc@label` remote reference whose label does
/// not resolve — C's `remotelab` "unknown labelname" fatal (sched.c:1133), the
/// sibling of the plain-goto undefined-label fatal. The refs were already decomposed
/// to `EQ(RemotePc, RemoteLabelNum { proc, label })`; a remote *variable* uses
/// `RemoteVar` (resolved separately). C's fatal fires during codegen, which walks the
/// `ready` list built LIFO by `mk_rdy` (sched.c:98), so the LAST-declared body's first
/// unknown ref is reported — hence the reverse unit iteration (forward within a body).
/// Returns `None` when every ref is valid (the corpus case). M7.5c.
pub(crate) fn first_unknown_label(
    prog: &Program,
    meta: &crate::globals::ProcMeta,
) -> Option<(String, String, u32)> {
    for unit in prog.0.iter().rev() {
        let body = match unit {
            Unit::Proc(p) => &p.body,
            Unit::Init(i) => &i.body,
            Unit::Never(n) => &n.body,
            Unit::Trace(t) => &t.body,
            _ => continue,
        };
        let mut found: Option<(String, String, u32)> = None;
        crate::walk::seq_visit(body, &mut |e| {
            if found.is_none() {
                if let Expr::RemoteLabelNum { proc, label, line } = e {
                    if !meta.remote_label_defined(proc, label) {
                        // `remotelab` republishes the node's own `ln` as the global
                        // `lineno` before it fatals (sched.c:1122, `lineno = n->ln`).
                        found = Some((proc.clone(), label.clone(), *line));
                    }
                }
            }
        });
        if found.is_some() {
            return found;
        }
    }
    None
}

/// Rewrite every `proc[i]@label` in the flowed units (proctypes/init/never/trace) to
/// the decomposed `_p == seqno` form.
pub(crate) fn decompose(mut prog: Program) -> Program {
    for unit in &mut prog.0 {
        match unit {
            Unit::Proc(p) => decompose_seq(&mut p.body),
            Unit::Init(i) => decompose_seq(&mut i.body),
            Unit::Never(n) => decompose_seq(&mut n.body),
            // A trace is a ready process too (spin.y:244), so a `proc@label` in a trace
            // must decompose like any other body — keeps `collect_check2`/`ModelFacts`
            // (which already scan trace bodies) consistent. No corpus trace uses a remote
            // ref, so this is faithfulness-only. (codex review #2/B.)
            Unit::Trace(t) => decompose_seq(&mut t.body),
            _ => {}
        }
    }
    prog
}

fn decompose_seq(seq: &mut Sequence) {
    for step in &mut seq.0 {
        if let StepKind::Stmt(s) = &mut step.kind {
            decompose_stmt(s);
        }
    }
}

fn decompose_stmt(s: &mut Stmt) {
    match s {
        Stmt::Assign(_, e) | Stmt::Assert(e) | Stmt::Expr(e) | Stmt::Printm(e) => decompose_expr(e),
        Stmt::SetPriority(a, b) => {
            decompose_expr(a);
            decompose_expr(b);
        }
        Stmt::Send { args, .. } | Stmt::Print { args, .. } => {
            args.iter_mut().for_each(decompose_expr)
        }
        Stmt::Recv { args, .. } => args.iter_mut().for_each(decompose_rarg),
        Stmt::Label {
            body: Some(inner), ..
        } => decompose_stmt(inner),
        Stmt::If(opts, ..) | Stmt::Do(opts, ..) => opts.iter_mut().for_each(decompose_seq),
        Stmt::Atomic(seq, ..) | Stmt::DStep(seq, ..) | Stmt::Block(seq, ..) => decompose_seq(seq),
        Stmt::Unless { body, escape } => {
            decompose_stmt(body);
            decompose_stmt(escape);
        }
        Stmt::For { range, body, .. } => {
            // A remote label can sit in a `1 .. (Q[i]@L)` bound (§3.9, M7.5e) — decompose
            // it like the `Select` bounds below. The `In` form has no expr bound.
            if let ForRange::Range(lo, hi) = range {
                decompose_expr(lo);
                decompose_expr(hi);
            }
            decompose_seq(body);
        }
        Stmt::Select { from, to, .. } => {
            decompose_expr(from);
            decompose_expr(to);
        }
        _ => {}
    }
}

fn decompose_rarg(a: &mut RecvArg) {
    match a {
        RecvArg::Eval(e) | RecvArg::Const(e) => decompose_expr(e),
        RecvArg::EvalList(es) => es.iter_mut().for_each(decompose_expr),
        RecvArg::Var(_) => {}
    }
}

fn decompose_expr(e: &mut Expr) {
    match e {
        Expr::Bin(_, l, r) => {
            decompose_expr(l);
            decompose_expr(r);
        }
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
            decompose_expr(x)
        }
        Expr::Cond(c, t, f) => {
            decompose_expr(c);
            decompose_expr(t);
            decompose_expr(f);
        }
        Expr::Run { args, .. } => args.iter_mut().for_each(decompose_expr),
        Expr::Recv { args, .. } => args.iter_mut().for_each(decompose_rarg),
        Expr::RemoteLabel { .. } => {
            // Decompose the pid index first (in place), then split the node into
            // `EQ(RemotePc{proc,index}, RemoteLabelNum{proc,label})`.
            if let Expr::RemoteLabel { index: Some(i), .. } = e {
                decompose_expr(i);
            }
            if let Expr::RemoteLabel {
                proc,
                index,
                label,
                line,
            } = std::mem::replace(e, Expr::Const(0))
            {
                *e = Expr::Bin(
                    BinOp::Eq,
                    Box::new(Expr::RemotePc {
                        proc: proc.clone(),
                        index,
                    }),
                    // `rem_lab` gives the `'q'` node and the enclosing `EQ` the SAME
                    // `ln` — both come from the all-null `nn`s at main.c:1429-1431 — so
                    // the decomposed label node inherits the source node's line.
                    Box::new(Expr::RemoteLabelNum { proc, label, line }),
                );
            }
        }
        // A remote var renders directly (no decomposition), but its pid index and target
        // array index may themselves contain a remote ref to decompose.
        Expr::RemoteVar {
            index, var_index, ..
        } => {
            if let Some(i) = index {
                decompose_expr(i);
            }
            if let Some(vi) = var_index {
                decompose_expr(vi);
            }
        }
        _ => {}
    }
}
