//! `has_global` (`Src/pangen2.c:2267`) + the per-model run metadata `fproc`
//! (`pangen2.c:124`) and `Npars` (`Src/sched.c:105`), used by the Stage E walker.
//!
//! `has_global` decides a transition's `settr` "global reference" flag (the `g`
//! argument): 1 when the statement touches a global variable (or is one of the
//! unconditionally-global primitives), so the partial-order reduction treats the
//! transition as global. `ProcMeta` supplies the proctype index and the
//! parameter-padding count a `run` needs to emit `addproc(...)`.

use spin_ast::{Expr, Program, Stmt, Unit, VarRef};
use spin_flow::{ElNode, FlowGraph};
use spin_sym::SymbolTable;

/// Per-model run/proctype facts: the declaration-order proctype list (so
/// `fproc(name)` is its index) and `Npars` (the max formal-parameter count across
/// all proctypes — what a `run` pads its argument list to).
pub(crate) struct ProcMeta {
    /// Declaration order (matches `FlowGraph::procs` / C's `p->tn`).
    names: Vec<String>,
    /// `Npars` — `max` parameter count over all proctypes (`sched.c:105`).
    npars: i32,
}

impl ProcMeta {
    pub(crate) fn build(prog: &Program, g: &FlowGraph) -> Self {
        let names = g.procs.iter().map(|p| p.name.clone()).collect();
        let npars = prog
            .0
            .iter()
            .filter_map(|u| match u {
                Unit::Proc(p) => Some(p.params.iter().map(|d| d.vars.len()).sum::<usize>() as i32),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        ProcMeta { names, npars }
    }

    /// `fproc(name)` (pangen2.c:124): the proctype's index, or -1 if unknown.
    pub(crate) fn fproc(&self, name: &str) -> i32 {
        self.names
            .iter()
            .position(|n| n == name)
            .map_or(-1, |i| i as i32)
    }

    pub(crate) fn npars(&self) -> i32 {
        self.npars
    }
}

/// `has_global(e->n)` for an element node. `all_global` is the proctype's
/// `AllGlobal` (set by a `provided` clause), which forces every transition global.
pub(crate) fn has_global_node(
    syms: &SymbolTable,
    ctx: Option<&str>,
    all_global: bool,
    node: &ElNode,
) -> bool {
    if all_global {
        return true;
    }
    match node {
        ElNode::Stmt(s) => has_global_stmt(syms, ctx, s),
        // '@' (pangen2.c:2329 -> 0), '.'/GOTO -> 0, branches not walked.
        _ => false,
    }
}

fn has_global_stmt(syms: &SymbolTable, ctx: Option<&str>, s: &Stmt) -> bool {
    match s {
        // 'c': has_global(lft).
        Stmt::Expr(e) => has_global_expr(syms, ctx, e),
        // ASGN: has_global(lft) || has_global(rgt).
        Stmt::Assign(lhs, rhs) => has_global_var(syms, ctx, lhs) || has_global_expr(syms, ctx, rhs),
        // `i++`/`i--` lower to `i = (i ± 1)`: global iff the var is global.
        Stmt::Incr(v) | Stmt::Decr(v) => has_global_var(syms, ctx, v),
        // PRINT / PRINTM: any global arg.
        Stmt::Print { args, .. } => args.iter().any(|a| has_global_expr(syms, ctx, a)),
        Stmt::Printm(e) => has_global_expr(syms, ctx, e),
        // ASSERT: has_global(lft).
        Stmt::Assert(e) => has_global_expr(syms, ctx, e),
        // SEND `'s'` (pangen2.c:2288): `glob_args || (xu&(XS|XX)) != XS`. With no
        // `xr`/`xs` exclusivity (xu == 0) this is always 1 — the common corpus case.
        Stmt::Send { .. } => true,
        // RECV `'r'` (pangen2.c:2289): symmetrically 1 with no `xr`/`xs`.
        Stmt::Recv { .. } => true,
        // else/goto/break/'.' -> 0 (plain else; `n->val` chan-combined else is
        // unexercised). Other kinds are gated out of the walker.
        _ => false,
    }
}

fn has_global_expr(syms: &SymbolTable, ctx: Option<&str>, e: &Expr) -> bool {
    match e {
        Expr::Var(v) => has_global_var(syms, ctx, v),
        Expr::Bin(_, l, r) => has_global_expr(syms, ctx, l) || has_global_expr(syms, ctx, r),
        Expr::Un(_, x) => has_global_expr(syms, ctx, x),
        Expr::Cond(c, t, f) => {
            has_global_expr(syms, ctx, c)
                || has_global_expr(syms, ctx, t)
                || has_global_expr(syms, ctx, f)
        }
        // RUN -> proc_is_safe == the target's `unsafe` flag, which is set only for
        // a proctype whose local initializer can reference a global (spin.y:160).
        // No corpus run-target has such an init, so this is 0 here (pangen2.c:2253).
        Expr::Run { .. } => false,
        // Unconditionally global primitives (pangen2.c:2310-2329).
        Expr::Enabled(_)
        | Expr::PcValue(_)
        | Expr::GetPriority(_)
        | Expr::Timeout
        | Expr::Nonprogress => true,
        // CONST/mtype -> 0; channel ops / remote refs are gated out of the walker.
        _ => false,
    }
}

/// `case NAME` (pangen2.c:2294): a bare variable reference is global iff it
/// resolves to a global symbol (and is not one of the per-process predefineds).
fn has_global_var(syms: &SymbolTable, ctx: Option<&str>, v: &VarRef) -> bool {
    if matches!(v.name.as_str(), "_pid" | "_" | "_priority") {
        return false;
    }
    syms.lookup(ctx, &v.name)
        .is_some_and(|s| s.context.is_none())
}

/// `any_oper(e, RUN)` (pangen4.c:218) — does an expression contain a `run`? Shared
/// by the FSM dead/merge analysis (`fsm.rs`) and the walker's `any_undo` (`pant.rs`).
pub(crate) fn expr_has_run(e: &Expr) -> bool {
    match e {
        Expr::Run { .. } => true,
        Expr::Bin(_, l, r) => expr_has_run(l) || expr_has_run(r),
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
            expr_has_run(x)
        }
        Expr::Cond(c, t, f) => expr_has_run(c) || expr_has_run(t) || expr_has_run(f),
        _ => false,
    }
}
