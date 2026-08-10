//! The statement-merge / dead-variable analysis — a port of `Src/pangen5.c`
//! (`ana_src`: `ana_seq`/`FSM_EDGE`/`ana_stmnt`/`ana_var` build a per-proctype FSM
//! over state numbers; `FSM_ANA` is the dead-variable dataflow; `FSM_MERGER` finds
//! safely-mergeable `(cond) -> stmt` chains).
//!
//! The result is per-element [`ElFacts`] the Stage E walker consumes: the merge
//! linkage (`merge`/`merge_start`/`merge_single`/`merge_in`) and the `dead` list
//! (locals that die at the step, so the verifier resets them to 0 with a backup —
//! the state-space compression that makes merged cases look the way they do).
//!
//! Scope: `build_fsm`/`ana_seq` is recursive and `DONE`-tracked (like C's
//! `ana_seq`), so branch option bodies and `do` loop-backs are covered — a branch
//! state fans out one edge per live option, a leaf takes a single `huntele` edge.
//! `unless` escapes are modelled but unexercised (gated out of the walker). Labels
//! (`has_lab`) make a step merge-ineligible (built into the flow element); remote-ref
//! (`CHECK2`) targets are passed in as a set so `eligible`/`canfill_in` refuse to
//! merge them (pangen5.c:133/169), matching `fix_dest`'s `l->e->status |= CHECK2`.

use std::collections::{HashMap, HashSet};

use spin_ast::{Expr, Stmt};
use spin_flow::{ElId, ElNode, FlowGraph, SeqId, ATOM, L_ATOM};
use spin_sym::{SymbolTable, CHAN, STRUCT};

use crate::globals;

const RVAL: usize = 0; // read use (`Val[0]`)
const LVAL: usize = 1; // write use (`Val[1]`)

/// A variable use (`FSM_use`): the resolved symbol identity (name + owning
/// context), its type, and the dead-after-use code `special` (1 = dead after read,
/// 2 = dead after write).
#[derive(Clone)]
struct UseVar {
    name: String,
    owner: Option<String>,
    type_code: i32,
    special: u8,
}

impl UseVar {
    fn same(&self, other: &UseVar) -> bool {
        self.name == other.name && self.owner == other.owner
    }
}

/// One FSM edge (`FSM_trans`): the successor state, the element it executes, and
/// the read/write variable sets `Val[0]`/`Val[1]`. `step` is `None` for an
/// `unless` escape edge (C's `FSM_EDGE(From, To, ZE)`, pangen5.c:876) — it exists
/// only to give the escape's start state an incoming count; the merger skips it
/// (`if (!t->step) continue`, pangen5.c:268/319).
struct Edge {
    to: i32,
    step: Option<ElId>,
    val: [Vec<UseVar>; 2],
}

/// An FSM state (`FSM_state`): its outgoing edges and incoming-edge count.
struct FsmState {
    edges: Vec<Edge>,
    incoming: i32,
    seen: bool,
}

/// Per-element merge/dead facts the walker reads.
#[derive(Default, Clone)]
pub(crate) struct ElFacts {
    /// `merge`: end-of-chain state for a step inside a merge chain.
    pub merge: i32,
    /// `merge_start`: a blocking guard that opens a merge chain (its target).
    pub merge_start: i32,
    /// `merge_single`: an isolated eligible step (a one-step chain).
    pub merge_single: i32,
    /// `merge_in`: the incoming-edge count of the step's state (1 for the start).
    pub merge_in: i32,
    /// Locals that die at this step (`e->dead`), with `special` 1/2.
    pub dead: Vec<DeadVar>,
}

/// A dead local to reset after the step (`FSM_use` moved to `e->dead`).
#[derive(Clone)]
pub(crate) struct DeadVar {
    pub name: String,
    pub special: u8,
}

/// The whole-model result: per-element facts + the `merger` flag (off when the
/// model has a `provided` clause, D7b).
pub(crate) struct MergeFacts {
    per_el: HashMap<ElId, ElFacts>,
    pub merger: bool,
}

impl MergeFacts {
    /// `ana_src(dataflow=1, merger)` (pangen5.c:713): analyse each proctype's FSM.
    /// `meta` supplies `proc_is_safe` for `has_global` of a `run` target (the same
    /// classification `putproc` uses for the settr `g` flag — they must agree).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn analyze(
        g: &FlowGraph,
        syms: &SymbolTable,
        meta: &globals::ProcMeta,
        merger: bool,
        dataflow: bool,
        u_sync: i32,
        // `fix_dest`'s `l->e->status |= CHECK2` set (flow.c:768): elements that are the
        // target of a remote `proc@label` reference. C "treats them as if global" so
        // `eligible`/`canfill_in` (pangen5.c:133/169) refuse to merge them. Tracked as a
        // set here (Rust does not carry the status bit on the flow element).
        check2: &HashSet<ElId>,
    ) -> Self {
        let mut per_el: HashMap<ElId, ElFacts> = HashMap::new();
        // Default facts for every element (so `get` always succeeds).
        for (eid, _) in g.els.iter().enumerate() {
            per_el.insert(eid, ElFacts::default());
        }

        for p in &g.procs {
            let ctx = Some(p.name.as_str());
            let all_global = p.provided.is_some();
            let mut fsm = build_fsm(g, syms, ctx, p.body);

            // FSM_ANA: dead-variable dataflow (on by default; off when the model has a
            // remote-var ref, main.c:1449).
            if dataflow {
                fsm_ana(&mut fsm, g, &mut per_el);
            }

            if merger {
                fsm_merger(
                    &fsm,
                    g,
                    syms,
                    ctx,
                    all_global,
                    meta,
                    u_sync,
                    check2,
                    &mut per_el,
                );
                // ana_src (pangen5.c:737): the start state is always reachable
                // (merge_in = 1), OVERRIDING FSM_MERGER's `f->in` count. C resolves
                // the body's first element with `huntele` (which FOLLOWS gotos), so a
                // body that opens with `goto S` sets the merge_in of S's real step —
                // not the goto's. `huntstart` (used elsewhere) does not follow gotos,
                // which left the resolved step's over-counted `f->in` in place (Bug A).
                if let Some(f) = g.seq(p.body).frst {
                    let start = huntele(g, f, g.el(f).status, -1);
                    per_el.get_mut(&start).unwrap().merge_in = 1;
                }
            }
        }

        MergeFacts { per_el, merger }
    }

    pub(crate) fn get(&self, eid: ElId) -> &ElFacts {
        &self.per_el[&eid]
    }
}

/// `huntstart` (pangen1.c:1207): skip leading `.` joins (`Nop` with a successor) and
/// dive into `unless` bodies to find the real first element. A `do` break-target
/// (`Break`) is NOT skipped (C skips `'.'` but not `BREAK`).
pub(crate) fn huntstart(g: &FlowGraph, f: ElId) -> ElId {
    let mut e = f;
    for _ in 0..200 {
        let prev = e;
        match &g.el(e).node {
            ElNode::Nop if g.el(e).nxt.is_some() => e = g.el(e).nxt.unwrap(),
            ElNode::Unless { normal, .. } => {
                if let Some(fr) = g.seq(*normal).frst {
                    e = fr;
                }
            }
            _ => {}
        }
        if e == prev {
            break;
        }
    }
    e
}

/// `huntele` (pangen1.c:1229): follow `goto`/`.`/`break` chains to the next real
/// executable element (the edge target). Stops at `stopat` (a seqno, or -1 = none),
/// at an atomic boundary when `o & ATOM`, or at a leaf/branch/atomic/stop element.
pub(crate) fn huntele(g: &FlowGraph, f: ElId, o: u32, stopat: i32) -> ElId {
    let mut e = f;
    for _ in 0..500 {
        if g.el(e).seqno == stopat {
            break;
        }
        let next = match &g.el(e).node {
            // a `goto`/`break` statement: follow its resolved label target.
            ElNode::Goto {
                target: Some(t), ..
            } => *t,
            ElNode::Goto { target: None, .. } => return e,
            // `.` join and the `do` break-target both follow `nxt`.
            ElNode::Nop | ElNode::Break => match g.el(e).nxt {
                Some(n) => n,
                None => return e,
            },
            ElNode::Unless { normal, .. } => {
                return match g.seq(*normal).frst {
                    Some(fr) => huntele(g, fr, o, stopat),
                    None => e,
                };
            }
            // leaf / branch / seq-wrapper / stop are real stopping points.
            _ => return e,
        };
        if (o & ATOM != 0) && (g.el(next).status & ATOM == 0) {
            return e;
        }
        e = next;
    }
    e
}

/// C's `huntele` goto-chain fatals (pangen1.c:1240-1272), surfaced as a pre-generation
/// reject so the port emits NO artifacts on the invalid input the oracle `fatal()`s on
/// (C1) — instead of the plausible-but-wrong pan.* it used to emit. `huntele` follows
/// GOTO/`.`/`break`/`unless` chains to the next real element; each time it lands on a
/// GOTO, `e == g` — `get_lab` resolved the goto's label to the goto element itself — is
/// an "infinite goto loop" (pangen1.c:1244, e.g. `L: goto L`). The walk itself is bounded:
/// a chain that never reaches a real element within 500 steps (a non-self goto cycle,
/// `L0: goto L1; L1: goto L0`) is a "confusing control structure" (pangen1.c:1272). Every
/// valid model resolves each goto to a real element far under 500, so this never
/// false-rejects a valid model.
///
/// Started from every GOTO element (in C every goto is reached by some `ana_seq` huntele
/// call); the first failing goto in element (≈ source) order wins, mirroring C's
/// first-fatal-aborts. Cross-fatal precedence for multiple distinct goto faults is not gated.
///
/// Also carries `cross_dsteps` (flow.c:86-96), which C calls from inside this very walk
/// (pangen1.c:1246). Its companion `Rjumpslocal` (flow.c:216) runs far earlier, in
/// `close_seq(4)` — see `spin_flow`'s `Builder::check_rjumpslocal`. Both are driven by the
/// real `indstep` identity C stamps on every node, NOT by a blanket `D_ATOM`-membership
/// test: the latter would FALSE-REJECT valid Promela, since a `d_step` nested in a `{…}`
/// keeps its own identity and `unrem_Seq` clears the enclosing one.
pub(crate) fn check_goto_fatals(g: &FlowGraph, model_path: &str) -> Result<(), crate::Error> {
    let checked = spin_flow::cross_dstep_checked(g);
    for (start, sel) in g.els.iter().enumerate() {
        if !matches!(
            sel.node,
            ElNode::Goto {
                target: Some(_),
                ..
            }
        ) {
            continue;
        }
        // `o` = the calling context's status (C passes the element's status), driving
        // huntele's atomic-boundary early-stop.
        let o = sel.status;
        let mut e = start;
        let mut cnt = 0u32;
        // `true` once the walk reaches a real element / boundary (C's `return e`); `false`
        // if it exhausts 500 iterations without terminating (C's `cnt >= 500`).
        let terminated = loop {
            if cnt >= 500 {
                break false;
            }
            cnt += 1;
            match &g.el(e).node {
                ElNode::Goto {
                    target: Some(t), ..
                } => {
                    let t = *t;
                    // e == g (self-loop): infinite goto loop, at the goto's line.
                    if t == e {
                        return Err(crate::Error::fatal_at(
                            "infinite goto loop",
                            model_path,
                            sel.line,
                        ));
                    }
                    // `cross_dsteps` sits immediately after the self-loop test in C's
                    // `huntele` (pangen1.c:1246), so a `L: goto L` inside a `d_step`
                    // reports `infinite goto loop`, not the boundary crossing.
                    if checked[e] && g.el(e).indstep != g.el(t).indstep {
                        return Err(crate::Error::fatal_at(
                            "jump into d_step sequence",
                            model_path,
                            g.el(e).line,
                        ));
                    }
                    if (o & ATOM != 0) && (g.el(t).status & ATOM == 0) {
                        break true;
                    }
                    e = t;
                }
                ElNode::Goto { target: None, .. } => break true, // unresolved (handled upstream)
                ElNode::Nop | ElNode::Break => match g.el(e).nxt {
                    Some(n) => {
                        if (o & ATOM != 0) && (g.el(n).status & ATOM == 0) {
                            break true;
                        }
                        e = n;
                    }
                    None => break true,
                },
                ElNode::Unless { normal, .. } => match g.seq(*normal).frst {
                    Some(fr) => e = fr,
                    None => break true,
                },
                // leaf / branch / seq-wrapper / stop: a real element — chain terminates.
                _ => break true,
            }
        };
        if !terminated {
            // C's `cnt >= 500` overrun uses `f->n->ln` — the STARTING element's line.
            return Err(crate::Error::fatal_at(
                "confusing control structure",
                model_path,
                sel.line,
            ));
        }
    }
    Ok(())
}

/// An option whose guard is a constant-false `(0)` with no escape — C skips the FSM
/// edge to it (`ana_seq` dead-link check, mirrored in `put_seq`).
fn is_dead_link(g: &FlowGraph, gel: ElId) -> bool {
    let e = g.el(gel);
    e.esc.is_empty()
        && matches!(&e.node, ElNode::Stmt(Stmt::Expr(c)) if matches!(**c, Expr::Const(0)))
}

/// Build the per-proctype FSM (`ana_seq` + `FSM_EDGE` + `ana_stmnt`): a recursive,
/// `DONE`-tracked walk so branch option bodies and `do` loop-backs are covered. A
/// branch state has one edge per (live) option; a leaf has one edge to its
/// `huntele` successor.
fn build_fsm(
    g: &FlowGraph,
    syms: &SymbolTable,
    ctx: Option<&str>,
    body: SeqId,
) -> HashMap<i32, FsmState> {
    let mut fsm: HashMap<i32, FsmState> = HashMap::new();
    let mut done: std::collections::HashSet<ElId> = std::collections::HashSet::new();
    ana_seq(g, syms, ctx, body, &mut fsm, &mut done);
    // incoming counts (`mkstate(to)->in++`).
    let tos: Vec<i32> = fsm
        .values()
        .flat_map(|s| s.edges.iter().map(|t| t.to))
        .collect();
    for to in tos {
        if to != 0 {
            if let Some(s) = fsm.get_mut(&to) {
                s.incoming += 1;
            }
        }
    }
    fsm
}

/// `ana_seq` (pangen5.c:810): walk a sequence (frst→nxt, stop after `last`, skip
/// `DONE`), emitting FSM states/edges. Branch nodes fan out one edge per option
/// (then recurse the options); leaves/`goto` take a single `huntele` edge.
fn ana_seq(
    g: &FlowGraph,
    syms: &SymbolTable,
    ctx: Option<&str>,
    seq: SeqId,
    fsm: &mut HashMap<i32, FsmState>,
    done: &mut std::collections::HashSet<ElId>,
) {
    let last = g.seq(seq).last;
    let mut cur = g.seq(seq).frst;
    while let Some(eid) = cur {
        if done.contains(&eid) {
            if Some(eid) == last {
                break;
            }
            cur = g.el(eid).nxt;
            continue;
        }
        done.insert(eid);
        let e = g.el(eid);
        let from = e.seqno;

        match &e.node {
            ElNode::Unless { normal, .. } => {
                ana_seq(g, syms, ctx, *normal, fsm, done);
            }
            ElNode::Branch { options, .. } => {
                let mut edges = Vec::new();
                for &os in options {
                    if let Some(f) = g.seq(os).frst {
                        let gel = huntstart(g, f);
                        if !is_dead_link(g, gel) {
                            edges.push(Edge {
                                to: g.el(gel).seqno,
                                step: Some(eid),
                                val: [Vec::new(), Vec::new()],
                            });
                        }
                    }
                }
                fsm.insert(from, mkstate(edges));
                for &os in options {
                    ana_seq(g, syms, ctx, os, fsm, done);
                }
            }
            ElNode::Seq { body, .. } => {
                // atomic/d_step/{}: edge to the body's start, then recurse the body.
                let to = g
                    .seq(*body)
                    .frst
                    .map(|f| g.el(huntele(g, huntstart(g, f), e.status, -1)).seqno)
                    .unwrap_or(0);
                fsm.insert(
                    from,
                    mkstate(vec![Edge {
                        to,
                        step: Some(eid),
                        val: [Vec::new(), Vec::new()],
                    }]),
                );
                ana_seq(g, syms, ctx, *body, fsm, done);
            }
            _ => {
                // leaf / goto / break / nop / stop: one edge to the huntele target.
                let to = match &e.node {
                    ElNode::Goto {
                        target: Some(t), ..
                    } => g.el(huntele(g, *t, e.status, -1)).seqno,
                    ElNode::Goto { target: None, .. } => 0,
                    _ => e
                        .nxt
                        .map(|n| g.el(huntele(g, n, e.status, -1)).seqno)
                        .unwrap_or(0),
                };
                let mut val = [Vec::new(), Vec::new()];
                if let ElNode::Stmt(s) = &e.node {
                    ana_stmt(syms, ctx, s, &mut val);
                }
                let mut edges = vec![Edge {
                    to,
                    step: Some(eid),
                    val,
                }];
                // `unless` escapes (pangen5.c:870-878): a non-goto/non-`.` leaf with
                // escapes gets an extra `From -> escape_start` edge (null step) per
                // escape, then each escape sequence is analysed. The edge gives the
                // escape's start state an incoming count (so it is not treated as a
                // nominally-unreachable merge state); the merger skips the null step.
                let esc = e.esc.clone();
                let is_goto_or_nop = matches!(e.node, ElNode::Goto { .. } | ElNode::Nop);
                if !esc.is_empty() && !is_goto_or_nop {
                    for &s in &esc {
                        if let Some(f) = g.seq(s).frst {
                            let to = g.el(huntstart(g, f)).seqno;
                            // PREPEND (C's `FSM_EDGE` links `t->nxt = f->t; f->t = t`,
                            // pangen5.c:508): escape edges precede the normal edge, so the
                            // dataflow DFS (`fsm_dfs`) sees an escape's downstream *read*
                            // before this step's own *write* — otherwise a variable read
                            // only by the escape is wrongly marked dead-after-write.
                            edges.insert(
                                0,
                                Edge {
                                    to,
                                    step: None,
                                    val: [Vec::new(), Vec::new()],
                                },
                            );
                        }
                    }
                }
                fsm.insert(from, mkstate(edges));
                for &s in &esc {
                    if !is_goto_or_nop {
                        ana_seq(g, syms, ctx, s, fsm, done);
                    }
                }
            }
        }

        if Some(eid) == last {
            break;
        }
        cur = g.el(eid).nxt;
    }
}

fn mkstate(edges: Vec<Edge>) -> FsmState {
    FsmState {
        edges,
        incoming: 0,
        seen: false,
    }
}

// ---- ana_stmnt / ana_var: read/write variable classification ----

fn ana_stmt(syms: &SymbolTable, ctx: Option<&str>, s: &Stmt, val: &mut [Vec<UseVar>; 2]) {
    match s {
        Stmt::Expr(e) => ana_expr(syms, ctx, e, RVAL, val), // 'c'
        Stmt::Assign(lhs, rhs) => {
            ana_var(syms, ctx, lhs, LVAL, val);
            ana_expr(syms, ctx, rhs, RVAL, val);
        }
        // `i++`/`i--` lower to `i = (i ± 1)`: write then read the var.
        Stmt::Incr(v) | Stmt::Decr(v) => {
            ana_var(syms, ctx, v, LVAL, val);
            ana_var(syms, ctx, v, RVAL, val);
        }
        Stmt::Print { args, .. } => {
            for a in args {
                ana_expr(syms, ctx, a, RVAL, val);
            }
        }
        Stmt::Printm(e) => ana_expr(syms, ctx, e, RVAL, val),
        // assert reads its expression (pangen5.c ana_stmnt ASSERT -> RVAL).
        Stmt::Assert(e) => ana_expr(syms, ctx, e, RVAL, val),
        // send reads the channel and every message arg (pangen5.c ana_stmnt 's').
        Stmt::Send { chan, args, .. } => {
            ana_var(syms, ctx, chan, RVAL, val);
            for a in args {
                ana_expr(syms, ctx, a, RVAL, val);
            }
        }
        // recv reads the channel; store vars are written (LVAL), eval/const read
        // (pangen5.c ana_stmnt 'r').
        Stmt::Recv { chan, args, .. } => {
            ana_var(syms, ctx, chan, RVAL, val);
            for a in args {
                match a {
                    spin_ast::RecvArg::Var(v) => ana_var(syms, ctx, v, LVAL, val),
                    spin_ast::RecvArg::Eval(e) => ana_expr(syms, ctx, e, RVAL, val),
                    // A struct eval analyses only its FIRST leaf: `ana_stmnt(t,
                    // v->lft->lft->lft, RVAL)` (pangen5.c:673-675) takes the head of the
                    // `,`-chain and never walks the tail.
                    spin_ast::RecvArg::EvalList(es) => ana_expr(syms, ctx, &es[0], RVAL, val),
                    spin_ast::RecvArg::Const(_) => {}
                }
            }
        }
        // else/goto/break/'.'/@ etc. -> no variables.
        _ => {}
    }
}

fn ana_expr(
    syms: &SymbolTable,
    ctx: Option<&str>,
    e: &Expr,
    usage: usize,
    val: &mut [Vec<UseVar>; 2],
) {
    match e {
        Expr::Var(v) => ana_var(syms, ctx, v, usage, val),
        // Operators are always read references (C passes RVAL regardless of usage).
        Expr::Bin(_, l, r) => {
            ana_expr(syms, ctx, l, RVAL, val);
            ana_expr(syms, ctx, r, RVAL, val);
        }
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::GetPriority(x) | Expr::PcValue(x) => {
            ana_expr(syms, ctx, x, RVAL, val)
        }
        Expr::Cond(c, t, f) => {
            ana_expr(syms, ctx, c, RVAL, val);
            ana_expr(syms, ctx, t, RVAL, val);
            ana_expr(syms, ctx, f, RVAL, val);
        }
        Expr::Run { args, .. } => {
            for a in args {
                ana_expr(syms, ctx, a, RVAL, val);
            }
        }
        // CONST/mtype/timeout/np_ -> no variables; channel/remote gated out.
        _ => {}
    }
}

/// `ana_var` (pangen5.c:529): record a variable reference in `Val[usage]`. Array
/// element refs record only the index (as a read), not the array itself; struct
/// refs record the base then recurse into the field.
fn ana_var(
    syms: &SymbolTable,
    ctx: Option<&str>,
    v: &spin_ast::VarRef,
    usage: usize,
    val: &mut [Vec<UseVar>; 2],
) {
    if matches!(v.name.as_str(), "_" | "_pid" | "_priority" | "_last") {
        return;
    }
    let Some(sym) = syms.lookup(ctx, &v.name) else {
        return; // no symbol -> ana_var returns (C requires now->sym)
    };
    let owner = sym.context.clone();
    let type_code = sym.type_code;

    match &v.index {
        None => {
            let u = UseVar {
                name: v.name.clone(),
                owner: owner.clone(),
                type_code,
                special: 0,
            };
            // Prepend (C `u->nxt = Val[usage]; Val[usage] = u`): `Val` is reverse
            // encounter order, and `FSM_ANA` prepends to `dead` while iterating it,
            // so `dead` ends up in *forward* encounter order — the order that fixes
            // the `bup.ovals[]` slot each dead var gets (C5).
            if !val[usage].iter().any(|x| x.same(&u)) {
                val[usage].insert(0, u);
            }
        }
        // Array element: its index is a read; the array var itself is not tracked
        // (the index could differ between lval and rval refs — pangen5.c:548).
        Some(ix) => ana_expr(syms, ctx, ix, RVAL, val),
    }

    // Struct field: record it too (pangen5.c:565-568, `ana_var(now->rgt->lft)`). C keys
    // the field on its own *member* symbol (owner = the struct type), which is a distinct
    // identity from any same-named top-level variable — so `foo.i` must NOT resolve `i`
    // through the symbol table (which would find, and falsely kill, a top-level `int i`).
    // We resolve the field through the struct layout and record it under a path-qualified
    // name (`foo.i`), keeping it distinct from top-level vars and self-consistent between
    // this write and later reads (a per-var identity rather than C's per-member-type one —
    // a no-corpus-impact refinement, since same-type struct vars are never merged).
    if type_code == STRUCT {
        if let Some(f) = &v.field {
            ana_field(
                syms,
                &v.name,
                sym.user_type.as_deref(),
                f,
                owner,
                usage,
                val,
            );
        }
    }
}

/// Record a struct-field reference (`base.field[.field…]`) for the dead-var analysis
/// under a path-qualified identity, resolving each field's type through the struct layout
/// so channel/struct fields are skipped by `FSM_ANA` exactly as top-level ones are.
fn ana_field(
    syms: &SymbolTable,
    path: &str,
    struct_type: Option<&str>,
    v: &spin_ast::VarRef,
    owner: Option<String>,
    usage: usize,
    val: &mut [Vec<UseVar>; 2],
) {
    let Some(field) = struct_type
        .and_then(|st| syms.struct_def(st))
        .and_then(|sd| sd.fields.iter().find(|x| x.name == v.name))
    else {
        return; // unresolved field: nothing to record
    };
    let full = format!("{path}.{}", v.name);
    match &v.index {
        // A field array element records only its index (a read), like a top-level array.
        Some(ix) => ana_expr(syms, owner.as_deref(), ix, RVAL, val),
        None => {
            // C keys the field on its *member* symbol, whose `context` is NULL (a global
            // typedef member, not a proctype local) — so `FSM_ANA` skips it as "global"
            // (`!u->var->context`, pangen5.c:375) and never dead-resets a struct field.
            // `owner = None` reproduces that skip (and still avoids colliding with a
            // same-named top-level local, the original bug).
            let u = UseVar {
                name: full.clone(),
                owner: None,
                type_code: field.type_code,
                special: 0,
            };
            if !val[usage].iter().any(|x| x.same(&u)) {
                val[usage].insert(0, u);
            }
        }
    }
    if field.type_code == STRUCT {
        if let Some(f) = &v.field {
            ana_field(
                syms,
                &full,
                field.user_type.as_deref(),
                f,
                owner,
                usage,
                val,
            );
        }
    }
}

// ---- FSM_ANA: dead-variable dataflow ----

fn fsm_ana(fsm: &mut HashMap<i32, FsmState>, g: &FlowGraph, per_el: &mut HashMap<ElId, ElFacts>) {
    // 1st pass: mark each use `special` if no read of it is reachable downstream.
    let froms: Vec<i32> = fsm.keys().copied().collect();
    for from in &froms {
        let nedges = fsm[from].edges.len();
        for ei in 0..nedges {
            for n in 0..2 {
                let nuses = fsm[from].edges[ei].val[n].len();
                for ui in 0..nuses {
                    let u = fsm[from].edges[ei].val[n][ui].clone();
                    // Only locals (owner set), non-chan, non-struct (pangen5.c:375).
                    if u.owner.is_none() || u.type_code == CHAN || u.type_code == STRUCT {
                        continue;
                    }
                    let to = fsm[from].edges[ei].to;
                    new_dfs(fsm);
                    if fsm_dfs(fsm, to, &u) != 0 {
                        fsm.get_mut(from).unwrap().edges[ei].val[n][ui].special = (n + 1) as u8;
                    }
                }
            }
        }
    }

    // 2nd pass: remove special'd uses from Val and move the "good" ones to dead.
    for from in &froms {
        let nedges = fsm[from].edges.len();
        for ei in 0..nedges {
            // Escape edges (null step) carry no uses, so the inner loop never runs;
            // a real step is guaranteed whenever `val` is non-empty.
            let step = fsm[from].edges[ei].step;
            for n in 0..2 {
                let uses = std::mem::take(&mut fsm.get_mut(from).unwrap().edges[ei].val[n]);
                let mut keep = Vec::new();
                for u in uses {
                    if u.special != 0 {
                        let step = step.expect("edge with uses has a real step");
                        if good_dead(g, step, &u) {
                            // C prepends (`u->nxt = dead; dead = u`).
                            per_el.get_mut(&step).unwrap().dead.insert(
                                0,
                                DeadVar {
                                    name: u.name.clone(),
                                    special: u.special,
                                },
                            );
                        }
                        // dropped from Val whether or not it became dead
                    } else {
                        keep.push(u);
                    }
                }
                fsm.get_mut(from).unwrap().edges[ei].val[n] = keep;
            }
        }
    }
}

fn new_dfs(fsm: &mut HashMap<i32, FsmState>) {
    for s in fsm.values_mut() {
        s.seen = false;
    }
}

/// `FSM_DFS` (pangen5.c:56): returns 0 iff a *read* of `u` is reachable from
/// `from` before any write; non-zero otherwise (so the use is dead after here).
fn fsm_dfs(fsm: &mut HashMap<i32, FsmState>, from: i32, u: &UseVar) -> i32 {
    if from == 0 {
        return 1;
    }
    let Some(f) = fsm.get_mut(&from) else {
        return 1; // unknown state: treat as no read reachable
    };
    if f.seen {
        return 1;
    }
    f.seen = true;

    // Snapshot this state's edges (to + matched usage) so we can recurse with a
    // fresh borrow.
    let edges: Vec<(i32, Option<usize>)> = fsm[&from]
        .edges
        .iter()
        .map(|t| {
            let mut found = None;
            for n in 0..2 {
                if t.val[n].iter().any(|v| v.same(u)) {
                    found = Some(n);
                    break;
                }
            }
            (t.to, found)
        })
        .collect();

    for (to, found) in edges {
        if let Some(n) = found {
            return n as i32; // a use on this edge: read (0) or write (1)
        }
        if fsm_dfs(fsm, to, u) == 0 {
            return 0;
        }
    }
    1
}

/// `good_dead` (pangen5.c:99): may this dead use actually be reset to 0?
fn good_dead(g: &FlowGraph, step: ElId, u: &UseVar) -> bool {
    let node = &g.el(step).node;
    match u.special {
        2 => {
            // dead after write: skip if it's `x = 0` already (nothing to reset).
            if let ElNode::Stmt(Stmt::Assign(_, rhs)) = node {
                if matches!(**rhs, Expr::Const(0)) {
                    return false;
                }
            }
            true
        }
        1 => {
            // dead after read: only a 'c' guard or 'r' receive can carry the oval.
            matches!(
                node,
                ElNode::Stmt(Stmt::Expr(_)) | ElNode::Stmt(Stmt::Recv { .. })
            )
        }
        _ => true,
    }
}

// ---- FSM_MERGER: merge-chain discovery ----

#[allow(clippy::too_many_arguments)]
fn fsm_merger(
    fsm: &HashMap<i32, FsmState>,
    g: &FlowGraph,
    syms: &SymbolTable,
    ctx: Option<&str>,
    all_global: bool,
    meta: &globals::ProcMeta,
    u_sync: i32,
    check2: &HashSet<ElId>,
    per_el: &mut HashMap<ElId, ElFacts>,
) {
    // Deterministic order (the per-element result is order-independent: merge_in /
    // merge_single are local, build_step is idempotent, and the 2nd scan runs only
    // after the 1st completes).
    let mut froms: Vec<i32> = fsm.keys().copied().collect();
    froms.sort_unstable();

    // 1st scan: per-edge merge_in, isolated merge_single, and merge chains.
    for from in &froms {
        let st = &fsm[from];
        for t in &st.edges {
            // `if (!t->step) continue` (pangen5.c:268) — skip `unless` escape edges.
            let Some(step) = t.step else { continue };
            per_el.get_mut(&step).unwrap().merge_in = st.incoming;
            if per_el[&step].merge != 0 {
                continue;
            }
            let lt = &g.el(step).node;
            if is_blocking(lt) {
                continue; // 'c'/'r'/'s' handled in the 2nd scan
            }
            if !eligible(fsm, g, syms, ctx, all_global, meta, check2, *from) {
                continue;
            }
            let g_ok = fsm
                .get(&t.to)
                .is_some_and(|_| eligible(fsm, g, syms, ctx, all_global, meta, check2, t.to));
            if !g_ok {
                per_el.get_mut(&step).unwrap().merge_single = t.to;
                continue;
            }
            let mut stack = Vec::new();
            build_step(
                fsm, g, syms, ctx, all_global, meta, check2, *from, &mut stack, per_el,
            );
        }
    }

    // 2nd scan: a blocking guard becomes a merge_start onto the following chain.
    for from in &froms {
        let st = &fsm[from];
        for t in &st.edges {
            // `if (!t->step || t->step->merge) continue` (pangen5.c:319).
            let Some(step) = t.step else { continue };
            if per_el[&step].merge != 0 {
                continue;
            }
            let lt = &g.el(step).node;
            let opens = match lt {
                ElNode::Stmt(Stmt::Expr(e)) => !globals::expr_has_run(e), // 'c' && !run (6.2.2)
                ElNode::Stmt(Stmt::Recv { .. }) => true,                  // 'r'
                // 's' opens a chain only when all channels are async (pangen5.c:337
                // `lt->ntyp == 's' && u_sync == 0`); an rv send loses atomicity (4.1.3).
                // No-op for non-xu sends — they are global so `canfill_in` rejects them.
                ElNode::Stmt(Stmt::Send { .. }) => u_sync == 0,
                _ => false,
            };
            if !opens {
                continue;
            }
            if !canfill_in(fsm, g, syms, ctx, all_global, meta, check2, *from) {
                continue;
            }
            let Some(gstate) = fsm.get(&t.to) else {
                continue;
            };
            let Some(gedge) = gstate.edges.first() else {
                continue;
            };
            // C: `if (!g || !g->t || !g->t->step) continue` (pangen5.c:325).
            let Some(gstep) = gedge.step else { continue };
            let gf = &per_el[&gstep];
            let start = if gf.merge != 0 {
                gf.merge
            } else if gf.merge_single != 0 {
                gf.merge_single
            } else {
                0
            };
            if start != 0 {
                per_el.get_mut(&step).unwrap().merge_start = start;
            }
        }
    }
}

/// `build_step` (pangen5.c:209): follow an eligible chain, recording each step's
/// `merge` as the end-of-chain state.
#[allow(clippy::too_many_arguments)]
fn build_step(
    fsm: &HashMap<i32, FsmState>,
    g: &FlowGraph,
    syms: &SymbolTable,
    ctx: Option<&str>,
    all_global: bool,
    meta: &globals::ProcMeta,
    check2: &HashSet<ElId>,
    st: i32,
    stack: &mut Vec<i32>,
    per_el: &mut HashMap<ElId, ElFacts>,
) -> i32 {
    let Some(state) = fsm.get(&st) else { return -1 };
    let Some(edge) = state.edges.first() else {
        return -1;
    };
    // The first edge of a state is always a real step (escape edges are appended
    // after the normal edge); guard defensively to mirror C's null-step checks.
    let Some(step) = edge.step else { return -1 };
    let to = edge.to;
    if per_el[&step].merge != 0 {
        return per_el[&step].merge;
    }
    if !eligible(fsm, g, syms, ctx, all_global, meta, check2, st) {
        return -1;
    }
    if stack.contains(&st) {
        return -1; // cycle (pushbuild)
    }
    stack.push(st);
    let r = build_step(
        fsm, g, syms, ctx, all_global, meta, check2, to, stack, per_el,
    );
    let m = if r == -1 { to } else { r };
    per_el.get_mut(&step).unwrap().merge = m;
    stack.pop();
    m
}

/// `eligible` (pangen5.c:122): may this step be merged into a following one?
#[allow(clippy::too_many_arguments)]
fn eligible(
    fsm: &HashMap<i32, FsmState>,
    g: &FlowGraph,
    syms: &SymbolTable,
    ctx: Option<&str>,
    all_global: bool,
    meta: &globals::ProcMeta,
    check2: &HashSet<ElId>,
    st: i32,
) -> bool {
    let Some(state) = fsm.get(&st) else {
        return false;
    };
    let Some(edge) = state.edges.first() else {
        return false;
    };
    if state.edges.len() > 1 {
        return false; // has alternatives (v->nxt) — incl. an escaped leaf's edges
    }
    let Some(step_id) = edge.step else {
        return false; // C's `!lt` — a dead end / escape edge
    };
    let el = g.el(step_id);
    if !el.esc.is_empty() {
        return false; // has an escape
    }
    // `el->status & CHECK2` (pangen5.c:133): a remotely-referenced step (`proc@label`)
    // is "treated as if global" and is never merge-eligible. Its seqno must survive so
    // the `@label` comparison resolves to a real state.
    if check2.contains(&step_id) {
        return false;
    }
    // `has_lab(el, 0)` (pangen5.c:139): a user-labelled step is never eligible — e.g.
    // `progress:`/`accept:` on a leaf keeps a preceding guard from merging onto it.
    if el.has_lab {
        return false;
    }
    if !node_mergeable(&el.node) {
        return false;
    }
    // Not inside an atomic chain -> must be safe (no global reference).
    if el.status & (ATOM | L_ATOM) == 0
        && globals::has_global_node(syms, ctx, all_global, meta, &el.node)
    {
        return false;
    }
    true
}

/// `canfill_in` (pangen5.c:161): like `eligible` but without the node-kind veto —
/// a blocking guard can *precede* a chain even though it cannot be merged into one.
#[allow(clippy::too_many_arguments)]
fn canfill_in(
    fsm: &HashMap<i32, FsmState>,
    g: &FlowGraph,
    syms: &SymbolTable,
    ctx: Option<&str>,
    all_global: bool,
    meta: &globals::ProcMeta,
    check2: &HashSet<ElId>,
    st: i32,
) -> bool {
    let Some(state) = fsm.get(&st) else {
        return false;
    };
    let Some(edge) = state.edges.first() else {
        return false;
    };
    // C order (pangen5.c:166-170): `!lt || v->nxt || el->esc || CHECK2`. A `None` step
    // (an `unless` escape edge) is C's `!lt`; a multi-edge state is `v->nxt`. Both bail
    // before the step is dereferenced.
    if state.edges.len() > 1 {
        return false;
    }
    let Some(step_id) = edge.step else {
        return false;
    };
    if !g.el(step_id).esc.is_empty() {
        return false;
    }
    // `el->status & CHECK2` (pangen5.c:169): a remotely-referenced step cannot be the
    // `merge_start` guard of a chain either — its seqno must be preserved.
    if check2.contains(&step_id) {
        return false;
    }
    let el = g.el(step_id);
    if el.status & (ATOM | L_ATOM) == 0
        && globals::has_global_node(syms, ctx, all_global, meta, &el.node)
    {
        return false;
    }
    true
}

/// The node-kind veto inside `eligible` (pangen5.c:130-149): atomic/branch/unless/
/// `@` and the blocking/control statements cannot be merged into a successor.
fn node_mergeable(node: &ElNode) -> bool {
    match node {
        ElNode::Seq { .. } | ElNode::Branch { .. } | ElNode::Unless { .. } | ElNode::Stop => false,
        ElNode::Stmt(s) => !matches!(
            s,
            Stmt::Expr(_) // 'c'
                | Stmt::Else
                | Stmt::Send { .. }
                | Stmt::Recv { .. }
                | Stmt::SetPriority(..)
                | Stmt::CCode { .. } // C_CODE / C_EXPR (pangen5.c:135-136)
        ),
        ElNode::Goto { .. } | ElNode::Nop | ElNode::Break => true,
    }
}

/// `'c'`/`'r'`/`'s'` blocking statements (handled by the 2nd merger scan).
fn is_blocking(node: &ElNode) -> bool {
    matches!(
        node,
        ElNode::Stmt(Stmt::Expr(_))
            | ElNode::Stmt(Stmt::Recv { .. })
            | ElNode::Stmt(Stmt::Send { .. })
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts_for(src: &str) -> (FlowGraph, SymbolTable, MergeFacts) {
        let prog = spin_parser::parse_program(src).expect("parse");
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let merger = !facts_has_provided(&prog);
        let meta = globals::ProcMeta::build(&prog, &g, &syms, false, true);
        let mf = MergeFacts::analyze(&g, &syms, &meta, merger, true, 0, &HashSet::new());
        (g, syms, mf)
    }

    fn facts_has_provided(prog: &spin_ast::Program) -> bool {
        prog.0
            .iter()
            .any(|u| matches!(u, spin_ast::Unit::Proc(p) if p.provided.is_some()))
    }

    /// Find the element id of the first statement matching a predicate in proctype
    /// `pname`'s body (linear walk).
    fn find_el(g: &FlowGraph, pname: &str, pred: impl Fn(&ElNode) -> bool) -> ElId {
        let p = g.procs.iter().find(|p| p.name == pname).expect("proc");
        let mut cur = g.seq(p.body).frst;
        while let Some(eid) = cur {
            if pred(&g.el(eid).node) {
                return eid;
            }
            cur = g.el(eid).nxt;
        }
        panic!("no matching element in {pname}");
    }

    const P95_2: &str =
        "proctype A(byte state; short set)\n{\t(state == 1) -> state = set\n}\n\ninit { run A(1, 3) }\n";

    #[test]
    fn p95_2_local_chain_merges_with_dead_resets() {
        let (g, _s, mf) = facts_for(P95_2);
        let guard = find_el(&g, "A", |n| matches!(n, ElNode::Stmt(Stmt::Expr(_))));
        let asgn = find_el(&g, "A", |n| matches!(n, ElNode::Stmt(Stmt::Assign(..))));
        let end = find_el(&g, "A", |n| matches!(n, ElNode::Stop));

        // The guard opens a merge chain that ends at the @ state (seqno 3); the
        // asgn is an isolated eligible step (merge_single = 3).
        let gf = mf.get(guard);
        assert_eq!(gf.merge_start, 3, "guard merge_start");
        assert_eq!(gf.merge, 0);
        assert_eq!(gf.merge_in, 1, "guard is the start state");
        // guard reads local `state`, which is dead after (next use is the write).
        assert_eq!(gf.dead.len(), 1);
        assert_eq!(gf.dead[0].name, "state");
        assert_eq!(gf.dead[0].special, 1);

        let af = mf.get(asgn);
        assert_eq!(af.merge_single, 3, "asgn merge_single");
        assert_eq!(af.merge, 0);
        // asgn writes local `state`, dead after (no later read) -> special 2.
        // `set` is read-dead but an ASGN can't carry its oval, so it is dropped.
        assert_eq!(af.dead.len(), 1);
        assert_eq!(af.dead[0].name, "state");
        assert_eq!(af.dead[0].special, 2);

        // The @ end state never merges.
        let ef = mf.get(end);
        assert_eq!(ef.merge, 0);
        assert_eq!(ef.merge_start, 0);
        assert_eq!(ef.merge_single, 0);
    }

    #[test]
    fn dead_var_order_is_forward_encounter() {
        // C5: a guard reading two locals that both die. C's `dead` is in *forward*
        // encounter order (`a` then `b`), which fixes the `bup.ovals[]` slot each
        // dead var is assigned. (`a` dies — its next use is the write; `b` dies — it
        // is never read again.) Both are dead-after-read (special 1) on the guard.
        let src =
            "proctype P(byte a; byte b) { (a == 1 && b == 2) -> a = 3 }\ninit { run P(1, 2) }\n";
        let (g, _s, mf) = facts_for(src);
        let guard = find_el(&g, "P", |n| matches!(n, ElNode::Stmt(Stmt::Expr(_))));
        let dead = &mf.get(guard).dead;
        let names: Vec<&str> = dead.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["a", "b"], "dead vars in forward encounter order");
        assert!(dead.iter().all(|d| d.special == 1));
    }

    #[test]
    fn p94_global_chain_does_not_merge_and_has_no_dead() {
        // GLOBAL `state`: has_global makes the guard/asgn ineligible, and FSM_ANA
        // skips globals -> no merge linkage, no dead resets anywhere.
        let src = "byte state = 2;\nproctype A() { (state == 1) -> state = 3 }\ninit { run A() }\n";
        let (g, _s, mf) = facts_for(src);
        for pname in ["A"] {
            let p = g.procs.iter().find(|p| p.name == pname).unwrap();
            let mut cur = g.seq(p.body).frst;
            while let Some(eid) = cur {
                let f = mf.get(eid);
                assert_eq!(f.merge, 0, "no merge for global model");
                assert_eq!(f.merge_start, 0, "no merge_start for global model");
                assert!(f.dead.is_empty(), "no dead resets for global vars");
                cur = g.el(eid).nxt;
            }
        }
    }

    /// B.0 characterization: the merge-chain analysis already computes life's
    /// `:init:` facts byte-correctly — *including* the goto/`.`/break control-flow
    /// targets that sub-issue #1 was thought to break. Each `(seqno, merge_start,
    /// merge)` below is hand-derived from the golden pan.t `/* m: a -> ms,m */`
    /// annotations (pangen2.c:1949-1952); the symptom #1 fixes lives in the
    /// `case_cache` *consumer* (pant.rs), not here. This guards the merge build
    /// against regression while that consumer fix is in place.
    #[test]
    fn life_init_control_flow_merge_facts_match_golden() {
        use std::path::Path;
        let root = {
            // Normalized, so the path handed to `preprocess` is the SAME one the oracle was
            // invoked with. cpp echoes it verbatim into its `#` line markers and the port now
            // keeps it verbatim (as C's `Fname` does), so a `..`-carrying root would put
            // `crates/spin-pangen/../../Examples/x.pml` into pan.c's `S_F_MAP` and every
            // `file:line` the goldens pin.
            let raw = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
            std::fs::canonicalize(&raw)
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or(raw)
        };
        let model = format!("{root}/Examples/life.pml");
        let pre = spin_lexer::preprocess(Path::new(&model), &[]).expect("preprocess");
        let prog = spin_parser::parse_program(&pre).expect("parse");
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = globals::ProcMeta::build(&prog, &g, &syms, false, true);
        let mf = MergeFacts::analyze(&g, &syms, &meta, true, true, 0, &HashSet::new());

        let p = g.procs.iter().find(|p| p.name == ":init:").expect("init");
        let mut seen = std::collections::HashSet::new();
        let mut order = Vec::new();
        collect(&g, p.body, &mut seen, &mut order);
        let by_seqno: std::collections::HashMap<i32, ElId> =
            order.iter().map(|&e| (g.el(e).seqno, e)).collect();

        // (seqno, expected merge_start, expected merge) — the 8 elements whose golden
        // pan.t line carries a `/* m: */` annotation, incl. `goto :b4`/`goto :b7`/
        // `.(goto)` (the control-flow targets #1 claimed Rust drops).
        let expected = [
            (5, 12, 0),  // ((x<5)) guard opens chain -> 12
            (11, 0, 18), // goto :b4 merged -> 18
            (25, 39, 0), // ((x<5)) guard opens chain -> 39
            (30, 0, 39), // printf("+") merged -> 39
            (34, 0, 39), // .(goto) join merged -> 39
            (32, 0, 39), // printf(".") merged -> 39
            (37, 0, 46), // printf("|\n") merged -> 46
            (38, 0, 46), // goto :b7 merged -> 46
        ];
        for (seqno, ms, m) in expected {
            let eid = by_seqno[&seqno];
            let f = mf.get(eid);
            assert_eq!(
                (f.merge_start, f.merge),
                (ms, m),
                "life :init: seqno {seqno} merge facts"
            );
        }
    }

    #[cfg(test)]
    fn collect(
        g: &FlowGraph,
        seq: SeqId,
        seen: &mut std::collections::HashSet<ElId>,
        order: &mut Vec<ElId>,
    ) {
        let mut cur = g.seq(seq).frst;
        let last = g.seq(seq).last;
        while let Some(eid) = cur {
            if !seen.insert(eid) {
                if Some(eid) == last {
                    break;
                }
                cur = g.el(eid).nxt;
                continue;
            }
            order.push(eid);
            match &g.el(eid).node {
                ElNode::Branch { options, .. } => {
                    for &os in options {
                        collect(g, os, seen, order);
                    }
                }
                ElNode::Seq { body, .. } => collect(g, *body, seen, order),
                ElNode::Unless { normal, escape } => {
                    collect(g, *normal, seen, order);
                    collect(g, *escape, seen, order);
                }
                _ => {}
            }
            if Some(eid) == last {
                break;
            }
            cur = g.el(eid).nxt;
        }
    }

    #[test]
    fn provided_clause_disables_merger() {
        // merger=false -> no merge linkage is computed (D7b).
        let src = "byte g;\nproctype A() provided (g) { (g==1) -> g = 2 }\ninit { run A() }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = globals::ProcMeta::build(&prog, &g, &syms, false, true);
        let mf = MergeFacts::analyze(&g, &syms, &meta, false, true, 0, &HashSet::new());
        for (eid, _) in g.els.iter().enumerate() {
            assert_eq!(mf.get(eid).merge_start, 0);
            assert_eq!(mf.get(eid).merge, 0);
        }
    }
}
