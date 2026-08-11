//! Build the control-flow graph from a parsed `Program`, reproducing C
//! `flow.c`'s element numbering exactly.
//!
//! In C, numbering happens at parse time inside `new_el` (`flow.c:297`), driven
//! by Bison's bottom-up reduction order. We reproduce that order with an AST
//! walk whose key invariant (validated against `spin -p`) is:
//!
//! * `Elcnt` (per-proctype `seqno`) resets to **1** at each proctype body and
//!   counts up across all nested constructs; `Unique` (global `Seqno`) never
//!   resets.
//! * a statement is numbered when first reached; **declarations consume no
//!   seqno** (their initializers run at process startup).
//! * for `if`/`do`, the option branches are numbered **first** (in source
//!   order), then the branch/guard element, then the `.` join target, then —
//!   for `do` only — the break-target element.
//! * each body ends with a terminal `@` (`Stop`) element, which is numbered.

use std::collections::HashMap;

use spin_ast::{
    BinOp, Expr, ForRange, Program, RecvArg, Sequence as AstSeq, Step, StepKind, Stmt, Unit, VarRef,
};

use crate::model::*;

/// Build the whole-program flow graph.
pub fn build(prog: &Program) -> FlowGraph {
    let mut b = Builder {
        syms: spin_sym::build(prog),
        // C's `DstepStart` starts at -1 (flow.c:19), NOT 0 — 0 is a legal `d_step`
        // identity (the first `d_step` in the program opens at `Unique == 0`).
        dstep_start: -1,
        ..Default::default()
    };
    // One boundary per unit (in source order) so the `gensrc` array-list warnings can be
    // reordered to C's ready-list LIFO below (B3).
    let mut seg_bounds: Vec<usize> = Vec::with_capacity(prog.0.len() + 1);
    for unit in &prog.0 {
        seg_bounds.push(b.g.warnings.len());
        // Whether this unit inherited a fatal from an earlier one — used below to keep
        // the within-unit `np_` ordering source-accurate without letting `np_` jump ahead
        // of a fatal C had already raised in a PREVIOUS unit.
        let fatal_before_unit = b.g.fatal.clone();
        match unit {
            Unit::Proc(p) => {
                let t0 = b.for_temp;
                let body = b.build_body(&p.name, &p.body, p.end_line, p.end_file.clone());
                let active_start = b.start_pc(body);
                let active = match &p.active {
                    // C `inst` (spin.y:171-188): fold the count, resolving a NAME to
                    // its global const initializer (`active [Z]`). Shared with the
                    // `no runable process` fatal so the Addproc count agrees.
                    Some(e) => spin_ast::active_count(e, prog),
                    None => 0,
                };
                b.g.procs.push(ProcEntry {
                    name: p.name.clone(),
                    kind: ProcKind::Proctype,
                    det: p.deterministic,
                    body,
                    active_start,
                    active,
                    // C `mk_rdy` zeroes `ProcList->priority`; only an *active*
                    // proctype's parse-time auto-start calls `runnable(rl,
                    // $9?$9->val:1, 1)` (spin.y:149), which sets it to the header
                    // priority. A non-active proctype never has `runnable` called
                    // at generation time, so its `ProcList->priority` stays 0 and
                    // every use site clamps it to 1 (`(P->priority<1)?1:` at
                    // pangen1.c:1148; run-weight `m->val` clamp at sched.c:233).
                    // The header `priority N` on a non-active proctype is dead for
                    // codegen — its `run` statement's weight (default 1) governs.
                    // `$9?$9->val:1` is `unwrap_or(1)` on the CLAUSE, so a written
                    // `priority 0` is weight 0 and an absent clause is weight 1 (B4);
                    // both codegen use sites clamp `<1` back to 1, so this is byte-
                    // neutral, and sched.c:70's range fatal is what actually sees the 0.
                    priority: if active > 0 {
                        p.priority.unwrap_or(1)
                    } else {
                        1
                    },
                    provided: p.provided.as_deref().cloned(),
                    synth_locals: synth_local_names(t0, b.for_temp),
                    labels: b.labels.clone(),
                });
                // `runnable`'s start-weight range check, raised at the same point C
                // raises it: the `runnable(rl, $9?$9->val:1, 1)` call the line above
                // models (spin.y:149). See [`Builder::start_weight_fatal`]. (B5)
                if active > 0 {
                    b.start_weight_fatal(p.priority.unwrap_or(1), p.end_line);
                }
            }
            Unit::Init(i) => {
                let t0 = b.for_temp;
                let body = b.build_body(":init:", &i.body, i.end_line, i.end_file.clone());
                let active_start = b.start_pc(body);
                b.g.procs.push(ProcEntry {
                    name: ":init:".into(),
                    kind: ProcKind::Init,
                    det: false,
                    body,
                    active_start,
                    active: 1,
                    // `runnable(rl, $3?$3->val:1, 1)` (spin.y:195) — same clause-vs-value
                    // distinction as the proctype header above. (B4)
                    priority: i.priority.unwrap_or(1),
                    provided: None,
                    synth_locals: synth_local_names(t0, b.for_temp),
                    labels: b.labels.clone(),
                });
                b.start_weight_fatal(i.priority.unwrap_or(1), i.end_line);
            }
            Unit::Never(n) => {
                // C's `claim: CLAIM optname` action sets `claimproc = $1->sym->name`
                // (spin.y:219) at the HEADER reduction — before the body is parsed — and
                // never clears it, so from here on `claimproc` names the most recent claim.
                // `prune_opts` (flow.c:145) compares it against `context->name`, which is
                // what suppresses pruning inside this body. Set it before `build_body`,
                // which is what sets `cur_proc` (C's `context`, spin.y:215).
                b.claimproc = Some(n.name.clone());
                // C's `-S1` no-claim `_:never_template:_` (pangen2.c:318-324) is injected
                // as a bare `Sequence` with `minel = -1` — an EMPTY claim that bypasses the
                // normal `close_seq` (no `-end-`/`@` element), so `maxel == 0` and
                // `last == NULL` (→ `_nstates 0`/`_endstate 0`). Build it directly as an
                // empty sequence rather than through `build_body` (which appends a `Stop`).
                // The parser rejects a real `never {}`, so an empty body is uniquely this
                // synthetic template — no user claim reaches here empty.
                let (body, synth_locals, labels) = if n.body.0.is_empty() {
                    (b.g.add_seq(Sequence::default()), Vec::new(), HashMap::new())
                } else {
                    let t0 = b.for_temp;
                    let body = b.build_body(&n.name, &n.body, n.end_line, n.end_file.clone());
                    (body, synth_local_names(t0, b.for_temp), b.labels.clone())
                };
                b.g.procs.push(ProcEntry {
                    name: n.name.clone(),
                    kind: ProcKind::Never,
                    det: false,
                    body,
                    active_start: None,
                    active: 0,
                    priority: 1,
                    provided: None,
                    synth_locals,
                    labels,
                });
            }
            // A `trace`/`notrace` block is a monitor process (`mk_rdy`, spin.y:252):
            // it is `ready` in source order like any process (so it takes a proctype
            // number — the first-declared `:notrace:` in leader_trace becomes tn 0),
            // but it is passive (`active=0`, never instantiated by the simulator).
            Unit::Trace(t) => {
                let t0 = b.for_temp;
                let tname = if t.notrace { ":notrace:" } else { ":trace:" };
                let body = b.build_body(tname, &t.body, t.end_line, t.end_file.clone());
                b.g.procs.push(ProcEntry {
                    name: if t.notrace { ":notrace:" } else { ":trace:" }.into(),
                    kind: if t.notrace {
                        ProcKind::NTrace
                    } else {
                        ProcKind::ETrace
                    },
                    det: false,
                    body,
                    active_start: None,
                    active: 0,
                    priority: 1,
                    provided: None,
                    synth_locals: synth_local_names(t0, b.for_temp),
                    labels: b.labels.clone(),
                });
            }
            _ => {}
        }
        // `np_` used OUTSIDE a never claim is a PARSE-time fatal raised by `nn` as the
        // token is reduced (main.c:1413). Checked per unit, in source order, so it can
        // neither be clobbered by nor clobber a fatal from a different unit; within a
        // unit the earlier source line wins. The message is C's literal `fatal()` argument
        // (which itself begins `spin: Error, ` and ends `\n`, main.c:1414) plus
        // `non_fatal`'s ` near '<yytext>'` suffix — `yytext` is the just-reduced `np_` —
        // so `spin -n` byte-matches. The shared `fatal` rejects `spin -a` (no artifacts)
        // and `spin -n` (prints it, no scheduling) alike.
        if let Some(line) = spin_ast::unit_nonprogress_line(unit) {
            let beaten_in_this_unit = b.g.fatal.is_some()
                && b.g.fatal != fatal_before_unit
                && b.g.fatal.as_ref().is_some_and(|f| f.line() <= line);
            if fatal_before_unit.is_none() && !beaten_in_this_unit {
                b.g.fatal = None; // let `set_fatal` install it over a later same-unit fatal
                b.set_fatal(Fatal::NonFatal {
                    line,
                    msg: "spin: Error, using np_ outside never claim\n near 'np_'".to_string(),
                });
            }
        }
        // C announces each initial process at the END of its declaration's reduction
        // (`runnable(); announce(":root:")` per instance, spin.y:148-151; once for `init`,
        // spin.y:195-196) — so a fatal raised while parsing the NEXT unit's body follows
        // these lines, and one raised inside THIS body precedes them.
        b.announced += match unit {
            Unit::Proc(p) => p
                .active
                .as_deref()
                .map_or(0, |e| spin_ast::active_count(e, prog).max(0) as usize),
            Unit::Init(_) => 1,
            _ => 0,
        };
    }
    // C emits the `gensrc` array-list `= {list}` warnings (pangen2.c:3170) while walking
    // the READY list, which `mk_rdy` builds LIFO (each prepends → reverse declaration
    // order). So reverse the per-unit warning SEGMENTS here (within a unit they stay
    // forward). The within-unit and re-emit cases were already byte-exact; only this
    // cross-unit order diverged (B3). A single unit with warnings → one segment → no-op.
    if b.g.warnings.len() > 1 {
        seg_bounds.push(b.g.warnings.len());
        let all = std::mem::take(&mut b.g.warnings);
        for i in (0..seg_bounds.len() - 1).rev() {
            b.g.warnings
                .extend_from_slice(&all[seg_bounds[i]..seg_bounds[i + 1]]);
        }
    }
    b.g
}

/// Canonical name of the `for (x in …)` counter temp numbered `n`.
fn for_temp_name(n: i32) -> String {
    format!("_f0r_t3mp{n}")
}

/// Names of the synthetic locals created while building one body — the
/// `for (x in …)` counter temps allocated in `[t0, t1)`.
fn synth_local_names(t0: i32, t1: i32) -> Vec<String> {
    (t0..t1).map(for_temp_name).collect()
}

/// One remote-label reference: `(proctype, label, line)`. `line` is the node's C
/// `Lextok->ln` — for both the source `RemoteLabel` and the decomposed `RemoteLabelNum`
/// that is the LABEL token's line (main.c:1429-1431) — which `fix_dest`'s `non_fatal`
/// reports and which orders all three of its output lines.
type RemoteRef = (String, String, u32);

/// Collect the decomposed remote-label refs `RemoteLabelNum { proc, label }` that
/// appear directly in a *leaf* statement's own expressions, in traversal order. C
/// fires `rem_lab`/`fix_dest` (main.c:1425) as each `proc[i]@label` expression
/// reduces — before the enclosing element is created — so the goto split it performs
/// takes a late `Unique` mid-claim (see [`Builder::fix_dest`]). Only leaf statements
/// are scanned; compound statements build their nested leaves separately, and those
/// leaves fire `fix_dest` themselves at the right point in the numbering.
fn stmt_remote_refs(s: &Stmt, out: &mut Vec<RemoteRef>) {
    match s {
        Stmt::Assign(v, e) => {
            varref_remote_refs(v, out);
            expr_remote_refs(e, out);
        }
        Stmt::Incr(v) | Stmt::Decr(v) => varref_remote_refs(v, out),
        Stmt::Send { chan, args, .. } => {
            varref_remote_refs(chan, out);
            for e in args {
                expr_remote_refs(e, out);
            }
        }
        Stmt::Recv { chan, args, .. } => {
            varref_remote_refs(chan, out);
            for a in args {
                recv_arg_remote_refs(a, out);
            }
        }
        Stmt::Assert(e) | Stmt::Printm(e) | Stmt::Expr(e) => {
            expr_remote_refs(e, out);
        }
        Stmt::Print { args, .. } => {
            for e in args {
                expr_remote_refs(e, out);
            }
        }
        Stmt::SetPriority(a, b) => {
            expr_remote_refs(a, out);
            expr_remote_refs(b, out);
        }
        // Compound / control statements build their sub-statements separately; a ref
        // inside them is scanned when the nested leaf is built. Break/Goto/Else and
        // bare labels carry no expression.
        _ => {}
    }
}

fn expr_remote_refs(e: &Expr, out: &mut Vec<RemoteRef>) {
    match e {
        Expr::Bin(_, l, r) => {
            expr_remote_refs(l, out);
            expr_remote_refs(r, out);
        }
        Expr::Un(_, e) | Expr::Enabled(e) | Expr::PcValue(e) | Expr::GetPriority(e) => {
            expr_remote_refs(e, out)
        }
        Expr::Cond(c, t, f) => {
            expr_remote_refs(c, out);
            expr_remote_refs(t, out);
            expr_remote_refs(f, out);
        }
        Expr::Var(v) | Expr::Len(v) | Expr::Probe(_, v) => varref_remote_refs(v, out),
        Expr::Run { args, .. } => {
            for e in args {
                expr_remote_refs(e, out);
            }
        }
        Expr::Recv { chan, args, .. } => {
            varref_remote_refs(chan, out);
            for a in args {
                recv_arg_remote_refs(a, out);
            }
        }
        // The `fix_dest` trigger: the decomposed ref (C's `'q'` node) in the codegen
        // build, and the source form `proc[i]@label` in the sim's undecomposed build —
        // both must split a remotely-referenced goto so the label marks a real state.
        Expr::RemoteLabelNum { proc, label, line } => {
            out.push((proc.clone(), label.clone(), *line))
        }
        Expr::RemoteLabel {
            proc,
            index,
            label,
            line,
        } => {
            out.push((proc.clone(), label.clone(), *line));
            if let Some(i) = index {
                expr_remote_refs(i, out);
            }
        }
        Expr::RemotePc { index, .. } => {
            if let Some(i) = index {
                expr_remote_refs(i, out);
            }
        }
        Expr::RemoteVar {
            index, var_index, ..
        } => {
            if let Some(i) = index {
                expr_remote_refs(i, out);
            }
            if let Some(vi) = var_index {
                expr_remote_refs(vi, out);
            }
        }
        // `Expr::Ltl` only appears in a parsed `ltl {}` echo tree; flow never sees it
        // (claims reach flow as re-parsed `never {}` bodies of ordinary statements).
        // `Expr::CExpr` is opaque raw C — no remote refs inside.
        Expr::Const(_)
        | Expr::Mtype(_)
        | Expr::Timeout
        | Expr::Nonprogress
        | Expr::Ltl(_)
        | Expr::CommaList(_)
        | Expr::CExpr { .. } => {}
    }
}

fn recv_arg_remote_refs(a: &RecvArg, out: &mut Vec<RemoteRef>) {
    match a {
        RecvArg::Var(v) => varref_remote_refs(v, out),
        RecvArg::Eval(e) => expr_remote_refs(e, out),
        RecvArg::EvalList(es) => es.iter().for_each(|e| expr_remote_refs(e, out)),
        RecvArg::Const(_) => {}
    }
}

fn varref_remote_refs(v: &VarRef, out: &mut Vec<RemoteRef>) {
    if let Some(e) = &v.index {
        expr_remote_refs(e, out);
    }
    if let Some(f) = &v.field {
        varref_remote_refs(f, out);
    }
}

/// The half-built pieces of an `if`/`do` produced by [`Builder::branch_options`]
/// (options numbered, `do` break label pushed) and consumed by
/// [`Builder::branch_element`] (guard + join created). Lets an `unless` whose normal
/// operand is a direct `if`/`do` number the options before the escape and the branch
/// element after (C's `do_unless` numbering split).
struct BranchParts {
    kind: BranchKind,
    opt_seqs: Vec<SeqId>,
    guard_line: u32,
    guard_file: Option<String>,
    next_line: u32,
    next_file: Option<String>,
}

/// Whether a branch being built is one of the two reductions at which C calls
/// `prune_opts($$)`. `IF options FI` and `DO options OD` (`spin.y:616`, `:623`) do;
/// `for_body`/`sel_index` (`flow.c:1053`, `:1078`) build their `do` by hand and do not,
/// so a `for` body's consecutive skips survive (measured: `for (i : 1..3) { skip; skip;
/// x=1 }` keeps both under `spin -I` and draws no `redundant skip` from `spin -v`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Prune {
    Opts,
    No,
}

/// C's `is_skip` (`flow.c:98-107`) — [`Builder::check_sequence`]'s only caller, so it lives
/// beside it:
///
/// ```c
/// return (n->ntyp == PRINT
/// ||      n->ntyp == PRINTM
/// ||      (n->ntyp == 'c' && n->lft && n->lft->ntyp == CONST && n->lft->val == 1));
/// ```
///
/// Wider than "a `skip`": `printf`/`printm` qualify, which is what lets a print extend a
/// run of skips (see `check_sequence`). `'c'` is the expression-guard wrapper
/// ([`Stmt::Expr`]), and both `skip` and `true` lex to `CONST` with `val == 1`
/// (`spinlex.c:1801`), so the third arm is exactly "a guard whose expression is the literal
/// 1" — `x`, `2` and `1+0` all fail it, the last because its top node is `'+'`, not `CONST`.
fn is_skip(node: &ElNode) -> bool {
    match node {
        ElNode::Stmt(Stmt::Print { .. } | Stmt::Printm(_)) => true,
        ElNode::Stmt(Stmt::Expr(e)) => matches!(**e, Expr::Const(1)),
        _ => false,
    }
}

#[derive(Default)]
struct Builder {
    g: FlowGraph,
    /// Per-proctype element counter — drives `seqno` (resets to 1 per body).
    elcnt: i32,
    /// Global element counter — drives `Seqno` (never resets).
    unique: i32,
    /// Global break-label counter (`:b0`, `:b1`, … — `flow.c` `break_id`).
    break_id: i32,
    /// Active break-target labels (innermost loop last).
    breaks: Vec<String>,
    /// Set once a `break` outside any loop has recorded the `misplaced break
    /// statement` fatal (C's `break_dest`, flow.c:830). C `fatal()`s at the FIRST
    /// such break during parse — which precedes the codegen-time undefined-label
    /// `get_lab` fatal — so this flag makes the break fatal win over (and not be
    /// clobbered by) `resolve_gotos`' undefined-goto fatal, while the first break in
    /// source order wins. W1 in plans/PENDING-WORK.md.
    break_fatal: bool,
    /// Label name → element, for the current proctype.
    labels: HashMap<String, ElId>,
    /// Source line of the step currently being built (stamped onto new elements).
    cur_line: u32,
    cur_file: Option<String>,
    /// Source line of the step *following* the current one in its sequence — the
    /// line C's parser lookahead gives to an `if`/`do` join target (`.`).
    next_line: u32,
    next_file: Option<String>,
    /// The model's symbol table — `flow.c` reads `a3->sym`/`leaf->sym` directly, and
    /// `for_index` (flow.c:965) is the one place this builder needs a RESOLVED type
    /// rather than a syntactic one. Built from the same (lowered) program, so it agrees
    /// with the one the caller builds.
    syms: spin_sym::SymbolTable,
    /// Name of the proctype/init/never/trace body currently being built. Lets
    /// `fix_dest` recognise a remote ref to the *current* (not-yet-`ready`) proctype's
    /// own label (C's `find_maxel` `Elcnt++` fallback, sched.c:161).
    cur_proc: Option<String>,
    /// C's global `claimproc` (`spin.y:55`, assigned at `spin.y:219`): the name of the most
    /// recently reduced `never` claim HEADER, or `None` before the first one. Never cleared
    /// — a proctype declared after a claim still sees it set. Read only by
    /// [`Builder::prune_opts`], whose early return (`flow.c:145`) is
    /// `context && claimproc && strcmp(context->name, claimproc) == 0`.
    claimproc: Option<String>,
    /// Counter for synthetic `_f0r_t3mpN` locals introduced when lowering
    /// `for (x in chan)`; the names are recorded on each `ProcEntry`
    /// (`synth_locals`) so the runtime can register them as INT locals.
    for_temp: i32,
    /// C's `initialization_ok` (flow.c:20): a scalar/array declaration whose
    /// initializer runs at process STARTUP (true) vs INLINE as a body element
    /// (false). Set true at each proctype/init/never/trace body start
    /// (`open_seq(top)`, flow.c:44) and flipped false by the FIRST non-declaration
    /// step or by entering any nested scope (`open_seq(0)` for atomic/d_step/`{}`/
    /// if-do options, and spin.y:572-573 after any statement). So a decl gets an
    /// inline-init element unless it is in the LEADING run of decls at the body's
    /// top level. Monotonic true→false per body (C only re-sets it to 1 at the next
    /// body's `open_seq(top)` / `close_seq`, flow.c:158).
    init_ok: bool,
    /// C's global `DstepStart` (flow.c:19). `-1` outside any `d_step`; on entering one,
    /// `rem_Seq` (flow.c:55, fired from spin.y:723 right after `open_seq`) sets it to the
    /// current element counter, giving each `d_step` a distinct identity. `unrem_Seq`
    /// (flow.c:61, spin.y:730) resets it to `-1` — it does NOT restore an enclosing
    /// `d_step`'s value, so the tail of an outer `d_step` after a nested one reads `-1`.
    /// Stamped onto every element as [`Element::indstep`](crate::Element::indstep) and read
    /// back by `Rjumpslocal` ([`Builder::rjumpslocal`]) and `cross_dsteps`
    /// ([`crate::cross_dsteps_offender`]).
    dstep_start: i32,
    /// How many initial processes C has announced so far (`runnable(); announce(":root:")`
    /// per instance, spin.y:148-151, and once for `init`, spin.y:195-196). Snapshotted by
    /// [`Builder::set_fatal`] so the simulator can cut the `creates proc` block at the
    /// point a parse-time fatal stopped C's parser. See [`FatalStage`].
    announced: usize,
}

impl Builder {
    /// Allocate a numbered element (`new_el`: `seqno=Elcnt++`, `Seqno=Unique++`).
    fn new_el(&mut self, node: ElNode) -> ElId {
        let s = self.elcnt;
        let g = self.unique;
        self.elcnt += 1;
        self.unique += 1;
        let id = self
            .g
            .add_el(node, s, g, self.cur_line, self.cur_file.clone());
        // `nn` stamps `DstepStart` onto every node it builds (main.c:1360). C does that at
        // Lextok-construction time and `new_el` wraps the node immediately afterwards, so
        // stamping the element here is the same instant.
        self.g.els[id].indstep = self.dstep_start;
        id
    }

    /// Record a PARSE-time `fatal()` — the first one wins, because C's `fatal` goes
    /// straight to `alldone(1)` and nothing after it in the parse ever runs. Snapshots
    /// how many initial processes had been announced, which is where the simulator has to
    /// cut its `creates proc` block (see [`FatalStage::Parse`]).
    fn set_fatal(&mut self, f: Fatal) {
        if self.g.fatal.is_some() {
            return;
        }
        self.g.fatal = Some(f);
        self.g.fatal_stage = FatalStage::Parse;
        self.g.fatal_announced = self.announced;
    }

    /// C's start-weight range check (`runnable`, sched.c:69-71):
    ///
    /// ```text
    ///     if (weight < 1 || weight > 255)
    ///     {   fatal("bad process priority, valid range: 1..255", (char *) 0);
    ///     }
    /// ```
    ///
    /// `runnable` is the function the grammar calls to START a process, once per
    /// instance of an `active [n]` proctype (spin.y:149) and once for `init`
    /// (spin.y:195); `weight` is what the `Opt_priority` clause yields there,
    /// `$9?$9->val:1` / `$3?$3->val:1`. Three consequences the check keys on:
    ///
    /// * an ABSENT clause is weight 1, so only a written `priority` can fail — which is
    ///   why [`spin_ast::Proctype::priority`] has to be an `Option` (B4);
    /// * `runnable` is only reached for a process C actually starts, so a PASSIVE
    ///   proctype (`mk_rdy` only) and `active [0]` are exempt whatever they write. Their
    ///   weight is the `run` statement's, checked separately against pangen2.c:2468;
    /// * `lineno` at that reduction is the body's closing `}` (measured: a header on
    ///   line 3 with the body ending on line 8 reports `m.pml:8`) — `end_line`.
    ///
    /// It lives HERE, beside the `ProcEntry::priority` assignment that models the
    /// `runnable` call, rather than in the `-a` generator, because C raises it from the
    /// grammar and therefore in EVERY mode. Routing it through [`Fatal`] is what gets it
    /// into `-a`, `-d`, `-I` and the simulator at once, with `fatal_announced` giving the
    /// simulator C's cut point in the `creates proc` block for free. (`-C` cannot report
    /// any fatal in this port — `chanaccess` returns a `String` — which is a pre-existing
    /// CLI-shape gap that the `undefined label` fatal already has.)
    ///
    /// ORDERING: `set_fatal` keeps the FIRST fatal, so a fault inside the body (misplaced
    /// label, `break`, `np_`) still wins — that is C's order too, since `runnable` runs
    /// after `close_seq`. The one inversion is against the START-CHAIN `huntele` fatal,
    /// which C raises inside `runnable` just BEFORE this check (sched.c:62 vs :69) while
    /// the port raises it later in the simulator; a model with both faults reports this
    /// one first. B5.
    fn start_weight_fatal(&mut self, weight: i64, end_line: u32) {
        // C spells it `weight < 1 || weight > 255`; the inclusive range is the same test.
        if !(1..=255).contains(&weight) {
            self.set_fatal(Fatal::NonFatal {
                line: end_line,
                msg: "bad process priority, valid range: 1..255".to_string(),
            });
        }
    }

    /// C's `set_lab` (flow.c:610): attach label `name` to element `el`. Records it both in
    /// the per-proctype name→element map (used to resolve `goto`/remote references) and,
    /// in interning order, in the whole-program [`FlowGraph::labtab`] that
    /// [`FlowGraph::has_lab`] scans. `has_lab(el, 0)` is also cached as the element's
    /// `has_lab` bit (a labelled step is never merge-eligible, pangen5.c:139), and an
    /// `end…` label marks a valid end state (`has_lab(e, 2)`).
    fn set_lab(&mut self, name: &str, el: ElId) {
        // C's `has_accept` (flow.c:623-626), set in `set_lab` itself: an `accept…` label
        // that is not exactly the `accept_all` prefix. `final_fiddle` (main.c:149) reads it
        // to decide whether `-run` adds `-a` or compiles with `-DSAFETY`.
        if name.starts_with("accept") && !name.starts_with("accept_all") {
            self.g.has_accept = true;
        }
        self.labels.insert(name.to_string(), el);
        self.g.labtab.push((name.to_string(), el));
        self.g.els[el].has_lab = true;
        if name.starts_with("end") {
            self.g.els[el].status |= ENDSTATE;
        }
    }

    /// C's `mov_lab` (flow.c:709-723): move ONE `labtab` entry from element `e` to `y`
    /// — the FIRST match walking C's newest-first list, i.e. the LAST-interned label,
    /// which for a stacked `L1: L2: stmt` is the OUTER `L1`. Note C passes the symbol it
    /// found with `has_lab(e, 1|2|4)` but never compares against it, so the label that
    /// MOVES need not be the special one that triggered the move.
    ///
    /// The cached `has_lab` bit and the `ENDSTATE` status of both elements are then
    /// recomputed from `labtab`, which is C's only source of truth (its `has_lab` is a
    /// live scan, not a cache).
    fn mov_lab(&mut self, e: ElId, y: ElId) {
        let Some(idx) = self.g.labtab.iter().rposition(|(_, l)| *l == e) else {
            // C `fatal("cannot happen - mov_lab %s")` — unreachable: the caller only gets
            // here because `has_lab(e, …)` just matched.
            return;
        };
        let name = self.g.labtab[idx].0.clone();
        self.g.labtab[idx].1 = y;
        // The name -> element map used to resolve `goto`/remote references follows the
        // label (C resolves both through `labtab`).
        self.labels.insert(name, y);
        for el in [e, y] {
            let labs: Vec<&str> = self
                .g
                .labtab
                .iter()
                .filter(|(_, l)| *l == el)
                .map(|(n, _)| n.as_str())
                .collect();
            let has = !labs.is_empty();
            let is_end = labs.iter().any(|n| n.starts_with("end"));
            self.g.els[el].has_lab = has;
            if is_end {
                self.g.els[el].status |= ENDSTATE;
            } else {
                self.g.els[el].status &= !ENDSTATE;
            }
        }
    }

    /// C's `add_el` goto guard (flow.c:559-566), run once per statement after `colons`
    /// has interned the whole label chain:
    ///
    /// ```c
    /// if (e->n->ntyp == GOTO) {
    ///     Symbol *z = has_lab(e, (1|2|4));
    ///     if (z) { Element *y = mk_skip(); mov_lab(z, e, y); add_el(y, s); }
    /// }
    /// ```
    ///
    /// An `accept`/`end`/`progress` label must mark a REAL state, and a bare `goto` is
    /// not one — so C splices a `(1)` skip in FRONT of the goto and moves a label onto
    /// it. Both flow to the goto's target (`huntele`). The skip is created AFTER the goto
    /// (`mk_skip` at `add_el` time), so the goto keeps the lower seqno, and it takes the
    /// enclosing continuation line (C's `lineno` at `add_el`).
    ///
    /// Two things the old AST-level version got wrong, both verified against the oracle:
    /// the test is `has_lab` over the BUILT element, so `end0: L1: goto end0` — where the
    /// special label is not the goto's DIRECT parent — was missed entirely (and `-a` then
    /// FALSE-REJECTED it with `infinite goto loop`); and only ONE label moves, so
    /// `accept: progress: goto L` leaves one marker on the goto instead of putting both
    /// on the skip (which shifted `progstate` and changed a verification verdict).
    ///
    /// A `break` parses AS a goto in C (`spin.y` BREAK -> `nn(…,GOTO,…)`) and builds an
    /// `ElNode::Goto` here too, so it takes the same path. Runs BEFORE the remote-label
    /// branch: `fix_dest` later sees a skip, not a goto, so it only marks CHECK2 and does
    /// no remote split. Returns the element the statement's label chain now fronts.
    fn add_el_goto_skip(&mut self, e: ElId, prev_last: Option<ElId>, seq: &mut Sequence) -> ElId {
        if !matches!(self.g.els[e].node, ElNode::Goto { .. }) {
            return e;
        }
        if !self
            .g
            .labtab
            .iter()
            .rev()
            .any(|(n, l)| *l == e && is_special_label(n))
        {
            return e;
        }
        self.cur_line = self.next_line;
        self.cur_file = self.next_file.clone();
        let skip = self.new_el(ElNode::Stmt(skip_stmt()));
        match prev_last {
            Some(p) => self.g.els[p].nxt = Some(skip),
            None => seq.frst = Some(skip),
        }
        self.g.els[skip].nxt = Some(e);
        self.mov_lab(e, skip);
        skip
    }

    /// Append `el` to the end of `seq`, linking the previous last's `nxt`.
    fn append(&mut self, seq: &mut Sequence, el: ElId) {
        match seq.last {
            None => seq.frst = Some(el),
            Some(l) => self.g.els[l].nxt = Some(el),
        }
        seq.last = Some(el);
    }

    /// C's `fix_dest` (flow.c:726), applied when a `proc[i]@label` remote reference is
    /// parsed. If `label` in proctype `proc` marks a `goto`, C splits it: the original
    /// element becomes a `(1)` skip (keeping its `seqno`/`Seqno`), and a NEW goto is
    /// appended with `find_maxel(proc)` — a local seqno past the proc's `-end-` — and a
    /// LATE `Unique++` — a global Seqno numbered now (mid-claim), so *after* the
    /// referencing claim's own elements. The skip flows to the new goto, which inherits
    /// the original target. `p123` is the only corpus model that hits this.
    ///
    /// The `CHECK2` ("treat as global") marking C also applies here is derived downstream
    /// from `ProcEntry::labels` (`pant::collect_check2`) — the label still resolves to the
    /// now-`(1)` element — so no status bit is set here. If the label is not a goto (or is
    /// unknown, e.g. a forward ref), nothing changes: C only marks it CHECK2.
    fn fix_dest(&mut self, proc: &str, label: &str, ref_line: u32) {
        // Resolve (proc, label) -> the target element and how to allocate the new goto's
        // local seqno (C's `find_maxel`, sched.c:158):
        //  * cross-proctype ref — the target proctype is already built (in `ready`/
        //    `g.procs`); `find_maxel` returns its finalized sequence `maxel` (a local
        //    seqno past the proc's `-end-`). `Maxel(Some(body))`.
        //  * self-ref — the target is the proctype currently being built, not yet in
        //    `ready`; `find_maxel` falls through to `Elcnt++` (the live per-proc counter,
        //    sched.c:161), and the label is in `self.labels` (this body). `Maxel(None)`.
        //    Guarded on the proc name so a forward ref to a *different* not-yet-built
        //    proctype (an unknown label in C — no split) stays a no-op.
        let target = self
            .g
            .procs
            .iter()
            .find(|pe| pe.name == proc)
            .and_then(|pe| pe.labels.get(label).map(|&e| (Some(pe.body), e)))
            .or_else(|| {
                if self.cur_proc.as_deref() == Some(proc) {
                    self.labels.get(label).map(|&e| (None, e))
                } else {
                    None
                }
            });
        let Some((body, elid)) = target else {
            // C's `!l` arm (flow.c:741-747) — the label is not in `labtab` for that
            // proctype. No split, and THREE lines:
            //
            //     printf("spin: label '%s' (proctype %s)\n", c->name, a->name);
            //     non_fatal("unknown label '%s'", c->name);
            //     if (context == a)
            //     printf("spin: cannot remote ref a label inside the same proctype\n");
            //
            // All three go into `parse_diags`, which every mode already merges with the
            // parser's own `Program.2` by source position (`in_source_order`) — so they
            // land in `-a`'s gen.txt, `-d`, `-C`, `-I` and the simulator at once, in C's
            // order, which is the point: `fix_dest` runs from `rem_lab` during the PARSE
            // (spin.y:867 -> main.c:1420), so it precedes anything the later pipeline
            // says. (PD-R)
            //
            // All three share `ref_line` as their ordering key because C emits them at
            // one instant, the `rem_lab` reduction, with a single `lineno` — the LABEL
            // token's line (`Expr::RemoteLabel`/`RemoteLabelNum`'s `line`). Keeping them
            // on one key is also what keeps `parse_diags` sorted for `in_source_order`.
            //
            // The middle one is a real `non_fatal`, so it renders C's
            // `spin: <file>:<line>, Error: ` frame and bumps `nr_errs` — which is why
            // `-d` on such a model exits 1, as the oracle does, and no longer 0.
            //
            // Its suffix carries NO `yychar` part. `PNAME '[' expr ']' '@' NAME` (and the
            // index-less `PNAME '@' NAME`) end in a state with no shift, so bison takes a
            // DEFAULT reduction: it never pulls a lookahead, `yychar` is still `YYEMPTY`
            // (-2), and `main.c:1245`'s `if (yychar > 0)` is false. What survives is
            // `main.c:1253`'s ` near '<yytext>'`, and `yytext` is the label NAME the lexer
            // last scanned — so it appears exactly when the label is longer than one
            // character. Measured: `@NOSUCH` -> ` near 'NOSUCH'`, `@N` -> nothing.
            self.g.parse_diags.push(spin_ast::Diagnostic::Plain {
                line: ref_line,
                text: format!("spin: label '{label}' (proctype {proc})"),
            });
            let near = if label.chars().count() > 1 {
                format!(" near '{label}'")
            } else {
                String::new()
            };
            self.g.parse_diags.push(spin_ast::Diagnostic::NonFatal {
                line: ref_line,
                file: self.cur_file.clone(),
                msg: format!("unknown label '{label}'{near}"),
                counts: true,
            });
            if self.cur_proc.as_deref() == Some(proc) {
                self.g.parse_diags.push(spin_ast::Diagnostic::Plain {
                    line: ref_line,
                    text: "spin: cannot remote ref a label inside the same proctype".to_string(),
                });
            }
            return;
        };
        // Only a `goto` is split (flow.c:750); C calls `find_maxel`/`Unique++` — i.e.
        // consumes a seqno — ONLY inside that branch. A non-goto label is left untouched
        // here (its CHECK2 mark is derived downstream), so it must NOT bump any counter.
        if !matches!(self.g.els[elid].node, ElNode::Goto { .. }) {
            return;
        }
        let y_seqno = match body {
            Some(b) => {
                let s = self.g.seqs[b].maxel;
                self.g.seqs[b].maxel += 1;
                s
            }
            None => {
                let s = self.elcnt;
                self.elcnt += 1;
                s
            }
        };
        self.split_goto(elid, y_seqno);
    }

    /// Fire [`Builder::fix_dest`] for every remote-label ref in a `for`/`select` BOUND
    /// expression, in traversal order — C does this as the bound parses (spin.y:602),
    /// before `for_body`/`sel_index` build any loop element (§3.9, M7.5e). Idempotent,
    /// so a later re-scan of the guard/init leaf that also contains the ref is a no-op.
    fn fire_bound_fix_dest(&mut self, e: &Expr) {
        let mut refs = Vec::new();
        expr_remote_refs(e, &mut refs);
        for (proc, label, line) in refs {
            self.fix_dest(&proc, &label, line);
        }
    }

    /// Perform C's `fix_dest` goto rewrite on element `elid` (flow.c:750-767): turn the
    /// `goto` into a `(1)` skip (keeping its `seqno`/`Seqno`) and append a fresh goto with
    /// local seqno `y_seqno` and a LATE `Unique++` global Seqno, inheriting the original
    /// target/line/file. `elid` is a goto (checked by the caller, which also allocated
    /// `y_seqno`).
    fn split_goto(&mut self, elid: ElId, y_seqno: i32) {
        let (glabel, gtarget) = match &self.g.els[elid].node {
            ElNode::Goto { label, target } => (label.clone(), *target),
            _ => return,
        };
        // The new goto keeps the original goto's source position (flow.c:752-753).
        let line = self.g.els[elid].line;
        let file = self.g.els[elid].file.clone();
        let orig_nxt = self.g.els[elid].nxt;

        // `Unique++` (flow.c:759): a fresh global Seqno assigned now (mid-claim/mid-body).
        let y_global = self.unique;
        self.unique += 1;
        let y = self.g.add_el(
            ElNode::Goto {
                label: glabel,
                target: gtarget,
            },
            y_seqno,
            y_global,
            line,
            file,
        );
        self.g.els[y].nxt = orig_nxt;
        // C reuses the SAME Lextok for the moved goto (`y->n = l->e->n`, flow.c:756), so it
        // keeps the original's `indstep`; the element left behind gets a freshly-`nn`'d
        // `(1)` skip (flow.c:762) and therefore the CURRENT `DstepStart`.
        self.g.els[y].indstep = self.g.els[elid].indstep;
        self.g.els[elid].indstep = self.dstep_start;

        // Turn the original element into the `(1)` skip that flows to the new goto. For a
        // self-ref the sequence is still being built, so the next `append` re-points this
        // skip's `nxt` to the following statement — orphaning the new goto exactly as C
        // does (its `cur_s->last` is unchanged by `fix_dest`, so `add_seq` overwrites the
        // link). For a cross-proctype ref the target sequence is frozen, so `skip -> y`
        // stands.
        self.g.els[elid].node = ElNode::Stmt(skip_stmt());
        self.g.els[elid].nxt = Some(y);
    }

    /// Build a proctype/init/never body: reset `Elcnt`, build the steps, append
    /// the terminal `@`, freeze the sequence, then resolve goto/break targets.
    fn build_body(
        &mut self,
        name: &str,
        steps: &AstSeq,
        end_line: u32,
        end_file: Option<String>,
    ) -> SeqId {
        self.elcnt = 1; // open_seq(top): reset per-proctype counter
        self.init_ok = true; // open_seq(top): decls before the first stmt init at startup
        self.labels.clear();
        self.cur_proc = Some(name.to_string());
        let start = self.g.els.len();

        // The body's last `if`/`do` join target and the terminal `@` carry the
        // closing `}`'s line (C's lookahead).
        self.next_line = end_line;
        self.next_file = end_file.clone();
        let mut seq = self.build_seq(steps);

        // Terminal end state (`add_seq(Stop)`); `runnable` marks it ENDSTATE.
        self.cur_line = end_line;
        self.cur_file = end_file;
        let stop = self.new_el(ElNode::Stop);
        self.append(&mut seq, stop);
        self.g.els[stop].status |= ENDSTATE;

        seq.maxel = self.elcnt;
        seq.extent = seq.last;

        self.resolve_gotos(start);
        self.loose_ends(start);
        self.g.add_seq(seq)
    }

    /// Wire each `atomic`/`d_step`/`{...}` wrapper's body so its last element
    /// continues to the wrapper's successor (C does this lazily in `eval_sub`/
    /// `silent_moves` via `g->nxt = e->nxt`; we precompute it since the graph is
    /// immutable at run time).
    ///
    /// Iterate OUTER-FIRST (reverse element order): wrappers are appended after their
    /// bodies, so an outer wrapper has a higher index than any wrapper nested in it.
    /// C splices top-down (`put_sub` sets `s->last->nxt = e->nxt` before recursing),
    /// so a nested wrapper's continuation must be set on the OUTER wrapper before it is
    /// propagated to the inner body's last. A forward pass set the inner block
    /// wrapper's body-last while the block wrapper's own `nxt` was still unset, leaving
    /// the DEEPEST last of `atomic { … { … } }` dangling (settr `to = 0`).
    fn loose_ends(&mut self, start: usize) {
        for i in (start..self.g.els.len()).rev() {
            if let ElNode::Seq { body, kind } = self.g.els[i].node {
                let cont = self.g.els[i].nxt;
                if let Some(last) = self.g.seqs[body].last {
                    if self.g.els[last].nxt.is_none() {
                        self.g.els[last].nxt = cont;
                        // Mark a SYNTHESIZED nxt on a bare `{…}` BLOCK's inner last only:
                        // C's `put_sub` wires a d_step/atomic body's TOP-LEVEL last
                        // (pangen2.c:1203), but `putCode` never wires a nested block's inner
                        // last — so the d_step `;`-tail (dstep.rs, W9-tail) must ignore a
                        // synthesized nxt on a block-inner last (its real C successor is a
                        // non-DONE2 outer join) while still honouring a d_step body's own
                        // last. Only set when we actually filled a `None`.
                        if cont.is_some() && kind == SeqKind::Block {
                            self.g.els[last].nxt_from_loose_ends = true;
                        }
                    }
                }
            }
        }
    }

    fn start_pc(&self, body: SeqId) -> Option<ElId> {
        let first = self.g.seqs[body].frst?;
        Some(self.huntele(first, self.g.els[first].status))
    }

    fn huntele(&self, mut e: ElId, o: u32) -> ElId {
        for _ in 0..500 {
            let g = match &self.g.els[e].node {
                ElNode::Goto {
                    target: Some(t), ..
                } => *t,
                ElNode::Goto { target: None, .. } => return e,
                ElNode::Nop | ElNode::Break => match self.g.els[e].nxt {
                    Some(n) => n,
                    None => return e,
                },
                ElNode::Unless { normal, .. } => match self.g.seqs[*normal].frst {
                    Some(f) => self.huntele(f, o),
                    None => return e,
                },
                _ => return e,
            };
            if (o & ATOM != 0) && (self.g.els[g].status & ATOM == 0) {
                return e;
            }
            e = g;
        }
        e
    }

    /// Build a fresh sequence from `steps` (a nested `open_seq(0)`).
    fn build_seq(&mut self, steps: &AstSeq) -> Sequence {
        let mut seq = Sequence::default();
        let saved_next = self.next_line;
        let saved_next_file = self.next_file.clone();
        for (i, step) in steps.0.iter().enumerate() {
            // What C's lookahead stamps on join targets (`lineno` at if_seq) is the state
            // the LEXER is in once bison has read the token that ends this step. The
            // parser records exactly that on the step ([`spin_ast::Step::after`]), which
            // is the only source that survives `yylex`'s separator collapse — after
            // `c = hold; hold = 0` (spinlex.c:1955-1960) C is sitting on the second
            // separator and has never scanned the next statement.
            //
            // A step the flow builder SYNTHESIZES has no boundary, so it falls back to
            // the proxy: the next step's HEAD line (the next statement's first token, not
            // its deeper `nn` state line), or, for the last step, the enclosing
            // `next_line`. A step may override the line its PREDECESSOR's join sees via
            // `opt_marker` (like an option's `::` marker) — used by the synthesized
            // for-increment, which C appends only AFTER the for-body is closed, so the
            // last body statement's loop-back join takes the for-body CLOSE line, not the
            // increment's own (for-head) line (finding 005 #2).
            //
            // `head_file` (not `file`) pairs with the proxy line: the file C's `lineno`/
            // `Fname` hold at the join lookahead. They differ only for an expanded
            // inline-call wrapper, whose state file is the inline def but whose head file
            // is the call site — so a join before an inline call is attributed to the
            // caller (finding 005 #2).
            (self.next_line, self.next_file) = match &step.after {
                Some((l, f)) => (*l, f.clone()),
                None => (
                    steps
                        .0
                        .get(i + 1)
                        .map(|s| s.opt_marker.unwrap_or(s.head_line))
                        .unwrap_or(saved_next),
                    steps
                        .0
                        .get(i + 1)
                        .and_then(|s| s.head_file.clone())
                        .or_else(|| saved_next_file.clone()),
                ),
            };
            self.build_step(step, &mut seq);
        }
        self.next_line = saved_next;
        self.next_file = saved_next_file;
        seq
    }

    fn build_seq_with_next(
        &mut self,
        steps: &AstSeq,
        next_line: u32,
        next_file: Option<String>,
    ) -> Sequence {
        let saved_next = self.next_line;
        let saved_next_file = self.next_file.clone();
        self.next_line = next_line;
        self.next_file = next_file;
        let seq = self.build_seq(steps);
        self.next_line = saved_next;
        self.next_file = saved_next_file;
        seq
    }

    /// Build one step into `seq`. A declaration produces no element when its init
    /// runs at startup (`init_ok`), but a SCALAR decl reached with `!init_ok`
    /// (inside a nested scope, or after the first statement) has its initializer
    /// emitted INLINE as a body element (C's `!initialization_ok` path,
    /// spin.y:434-485). `xr`/`xs` never produces an element and — like a decl —
    /// does not end the startup-init prefix (it is a `step`, not a `Stmnt`,
    /// spin.y:367); only a real statement flips `init_ok`.
    fn build_step(&mut self, step: &Step, seq: &mut Sequence) {
        self.cur_line = step.line;
        self.cur_file = step.file.clone();
        match &step.kind {
            StepKind::Decl(d) => {
                if !self.init_ok {
                    self.build_inline_decl(d, seq);
                }
            }
            StepKind::Xu { .. } => {}
            StepKind::Stmt(s) => {
                self.init_ok = false; // spin.y:572-573: a statement ends the init-ok prefix
                self.build_stmt(s, seq);
            }
        }
    }

    /// Emit the inline initializer element(s) for a declaration reached with
    /// `!init_ok` (C's `add_seq(z = <init>)`, spin.y:434-485). One assignment per
    /// SCALAR variable: bare → `z = 0` (spin.y:435 defaults `ini` to `CONST 0`),
    /// `= expr` → `z = expr`. The var name is already the block-scoped
    /// (`disambiguate`) name, so codegen renders `_n_..._z` and the comment renders
    /// `z` (via `simplify_name`). Handled: a bare/`= expr` SCALAR and a BARE ARRAY
    /// (`byte a[N];` → inline `a[0] = 0`, C's bare NAME node rendering element 0).
    /// Not inlined (rarer, distinct mechanisms — documented deferrals, no worse than
    /// before): a CHAN decl (spin.y:489 warns, keeps the startup `addqueue`); an
    /// array `= expr` broadcast (spin.y:474 warns, keeps the startup broadcast — no
    /// element); an array `= {list}` (spin.y:447 — a per-element merge chain); a
    /// STRUCT/typedef decl (`keep_track_off`/`check_track==STRUCT` — a no-code
    /// element).
    fn build_inline_decl(&mut self, d: &spin_ast::Decl, seq: &mut Sequence) {
        use spin_ast::{Init, TypeSpec};
        // A struct/typedef bare decl builds the synthetic `foo = 0` node (bare NAME,
        // no index even for a struct ARRAY), `keep_track_off`s it (spin.y:442), and
        // `add_seq`s it. In codegen `check_track(now) == STRUCT` breaks, so it renders
        // as a NO-CODE element (empty label, empty body). The port keeps it a bare
        // whole-struct `Assign` — the only such shape valid Promela produces — and the
        // pant.rs codegen recognises it structurally (see `is_struct_track`).
        let is_struct = matches!(&d.typ, TypeSpec::User(_));
        let code = match &d.typ {
            TypeSpec::Builtin { code, .. } => *code,
            TypeSpec::User(_) => 0,
        };
        if !is_struct && code == spin_lexer::CHAN {
            return; // chan: no inline element (startup addqueue kept)
        }
        // C's inline `add_seq(nn(zx, ASGN, zx, $3))` node captures `lineno` at the
        // ivar's REDUCTION. For the LAST var in the decl, bison's 1-token lookahead
        // has read into the FOLLOWING statement, so its line is `next_line` (not the
        // decl's own); earlier vars in a `byte a=1, b=2` list reduce on the `,` and
        // keep the decl's own line. `cur_line`/`cur_file` were set to the decl's line
        // by `build_step`.
        let decl_line = self.cur_line;
        let decl_file = self.cur_file.clone();
        let last = d.vars.len().saturating_sub(1);
        for (i, v) in d.vars.iter().enumerate() {
            let is_array = v.array.is_some();
            // Build the inline assignment (varref, rhs) for this var, or skip.
            let (varref, expr) = if is_struct {
                // struct/typedef → synthetic bare `foo = 0` (a NO-CODE element).
                (VarRef::scalar(v.name.clone()), Expr::Const(0))
            } else {
                match (&v.init, is_array) {
                    // bare scalar → `z = 0`; bare array → `a[0] = 0` (C's bare NAME node
                    // renders element 0, spin.y:434-445).
                    (None, false) => (VarRef::scalar(v.name.clone()), Expr::Const(0)),
                    (None, true) => (
                        VarRef {
                            name: v.name.clone(),
                            index: Some(Box::new(Expr::Const(0))),
                            field: None,
                        },
                        Expr::Const(0),
                    ),
                    // scalar `= expr` → `z = expr`.
                    (Some(Init::Scalar(e)), false) => {
                        (VarRef::scalar(v.name.clone()), (**e).clone())
                    }
                    // array `= expr` broadcast: C only WARNS, no inline element — the
                    // startup broadcast is kept (spin.y:474-479; `do_var_iniv`'s `else`
                    // branch emits it).
                    (Some(Init::Scalar(_)), true) => continue,
                    // array `= {list}` at this non-init_ok point: C emits an inline
                    // element `a[0] = ,list` (spin.y:447 `add_seq(nn(zx, ASGN, zx, $4))`),
                    // rendered `a[0] = <first>` in codegen (pangen2.c:3168
                    // `putstmnt(now->rgt->lft)`) + a `non_fatal` (diagnostic-only, the
                    // pan.* stay byte-exact). The single-occurrence warning is ported
                    // (M7.5d); only the multi-occurrence count/LIFO order remains (W16/
                    // SPIN-RS-REMAINING-GAPS.md B3). C's `zx`
                    // is a BARE NAME (no index): `ana_var` records only bare refs
                    // (pangen5.c:548 `!now->lft`), so the write has no matching indexed
                    // read downstream and is UNCONDITIONALLY dead-after-write → C emits a
                    // `/* dead */` reset. `putname` auto-indexes the bare array to `[0]`
                    // in both code and comment (pangen2.c:3331). So we keep the LHS bare
                    // (`index: None`); the startup list-init is ALSO kept (spin.y:447
                    // does not clear `sym->ini`). `CommaList` renders `','` in the merge
                    // comment and the first element in code — C's `,`-node duality.
                    (Some(Init::Array(vals)), true) => {
                        // C's `c_list` is a bare `CONST` for a SINGLE element
                        // (spin.y:430) and a `,`-chain only for 2+ (spin.y:431). Match
                        // that shape: a 1-element `{c}` is a scalar CONST — the comment
                        // renders the value `c` (not `','`) and codegen takes the
                        // non-`,` ASGN path (no `non_fatal`); 2+ is a `,`-node
                        // (`CommaList`: comment `','`, first element in code).
                        let rhs = if vals.len() == 1 {
                            Expr::Const(vals[0])
                        } else {
                            // The `,`-node ASGN hits C's `now->rgt->ntyp == ','` arm in
                            // putstmnt, which `non_fatal`s "cannot use an array list
                            // initializer here" (pangen2.c:3170) — diagnostic-only, at
                            // the decl's line (M7.5d). pan.* stays byte-exact.
                            self.g.warnings.push(spin_ast::Diagnostic::NonFatal {
                                line: decl_line,
                                file: decl_file.clone(),
                                msg: "cannot use an array list initializer here".to_string(),
                                counts: true,
                            });
                            Expr::CommaList(vals.clone())
                        };
                        (
                            VarRef {
                                name: v.name.clone(),
                                index: None,
                                field: None,
                            },
                            rhs,
                        )
                    }
                    (Some(_), _) => continue,
                }
            };
            // An array `= {list}` inline element captures the DECL's own line: C's
            // `add_seq(nn(...))` runs at the `{ c_list }` `}` reduction, whose explicit
            // delimiter means bison's lookahead does NOT advance into the following
            // statement (unlike a scalar `= expr` / bare decl, whose LAST var reduces
            // with a lookahead that reaches `next_line`). Verified byte-exact: the
            // array-list element stays on the decl line even with no following stmt.
            let is_list_init = matches!(&v.init, Some(Init::Array(_))) && is_array;
            if i == last && !is_list_init {
                self.cur_line = self.next_line;
                self.cur_file = self.next_file.clone();
            } else {
                self.cur_line = decl_line;
                self.cur_file = decl_file.clone();
            }
            let asgn = Stmt::Assign(varref, Box::new(expr));
            self.build_stmt(&asgn, seq);
        }
    }

    /// Build a statement into `seq`, returning the element a label/goto should
    /// target (the "entry"), if any.
    fn build_stmt(&mut self, s: &Stmt, seq: &mut Sequence) -> Option<ElId> {
        match s {
            // The two `prune_opts($$)` reductions (spin.y:616, :623).
            Stmt::If(opts, end_line, end_file) => Some(self.build_branch(
                BranchKind::If,
                opts,
                *end_line,
                end_file.clone(),
                Prune::Opts,
                seq,
            )),
            Stmt::Do(opts, end_line, end_file) => Some(self.build_branch(
                BranchKind::Do,
                opts,
                *end_line,
                end_file.clone(),
                Prune::Opts,
                seq,
            )),

            // `atomic`/`d_step`/`{...}` bodies are numbered first, then a single
            // wrapper element (mirrors `new_el(ATOMIC/D_STEP/NON_ATOMIC)`).
            Stmt::Atomic(body, end_line, end_file) => Some(self.build_wrapper(
                SeqKind::Atomic,
                body,
                *end_line,
                end_file.clone(),
                ATOM,
                seq,
            )),
            Stmt::DStep(body, end_line, end_file) => Some(self.build_wrapper(
                SeqKind::DStep,
                body,
                *end_line,
                end_file.clone(),
                ATOM | D_ATOM,
                seq,
            )),
            Stmt::Block(body, end_line, end_file) => {
                Some(self.build_wrapper(SeqKind::Block, body, *end_line, end_file.clone(), 0, seq))
            }

            Stmt::Break => {
                // C's `break_dest()` (flow.c:830) `fatal`s when the break stack is
                // empty — a `break` with no enclosing `do`/`for`. Record it (first
                // one wins) so both `spin -a` (Err) and `spin -n` (stderr + stop)
                // reject, exactly like the oracle. W1.
                if self.breaks.is_empty() && !self.break_fatal {
                    self.break_fatal = true;
                    // C's `non_fatal` (main.c:1253) appends ` near '<yytext>'` when
                    // `strlen(yytext) > 1`. At `break_dest` time `yytext` is still the
                    // just-reduced `break` keyword (no further token lexed), so the
                    // suffix is deterministically ` near 'break'` in every context
                    // (verified vs the oracle) — rendered here so `spin -n` byte-matches.
                    self.set_fatal(Fatal::NonFatal {
                        line: self.cur_line,
                        msg: "misplaced break statement near 'break'".to_string(),
                    });
                }
                let label = self.breaks.last().cloned().unwrap_or_default();
                let e = self.new_el(ElNode::Goto {
                    label,
                    target: None,
                });
                self.append(seq, e);
                Some(e)
            }
            Stmt::Goto(label) => {
                let e = self.new_el(ElNode::Goto {
                    label: label.clone(),
                    target: None,
                });
                self.append(seq, e);
                Some(e)
            }
            Stmt::Label { .. } => {
                // C's `colons` (flow.c:580-592) walks the WHOLE `:` chain down to one
                // statement node, builds that node's element once, and `set_lab`s every
                // label onto it — innermost first, because it recurses into `n->lft`
                // before calling `set_lab`. Only then does `add_seq` call `add_el`, which
                // is where the goto/skip split happens. Peel the chain here rather than
                // recursing through `build_stmt`, so the split sees the whole chain
                // exactly once and in C's order.
                let mut names: Vec<&str> = Vec::new(); // outermost first
                let mut cur = s;
                while let Stmt::Label {
                    name,
                    body_line,
                    body_file,
                    body,
                } = cur
                {
                    names.push(name);
                    // The labelled statement keeps its own source line (the label may sit
                    // on a separate line — `colons` numbers the inner node, not the
                    // colon). A labelled inline call also carries the inline definition's
                    // file, so the element takes both (C switches `lineno` AND `Fname`).
                    // Each level overrides in turn, so the innermost wins.
                    if *body_line != 0 {
                        self.cur_line = *body_line;
                    }
                    if let Some(f) = body_file {
                        self.cur_file = Some(f.clone());
                    }
                    match body {
                        Some(inner) => cur = inner,
                        // A bare label guards a `skip`. C builds that skip with
                        // `nn(ZN, 'c', nn(ZN,CONST,ZN,ZN), ZN)` (spin.y:637-645), and a
                        // `nn` whose operands carry no `fn` falls back to the CURRENT
                        // `lineno` (main.c:1353) — NOT the label's own line, which only
                        // the `':'` node above it takes (`nn($1, ':', ...)`). The
                        // `Special: NAME ':' .` state is a shift/reduce against
                        // `Special: NAME ':' . stmnt`, so bison must read a lookahead
                        // before it reduces, and `lineno`/`Fname` are the lexer state
                        // that comes with THAT token.
                        //
                        // `body_line`/`body_file` are exactly that state: the parser
                        // records `peek()`'s position at the `NAME ':' .` point, and a
                        // delivered separator carries the state `yylex` has while holding
                        // it (`spin_parser::Parser::delivered_sep`). Reading the NEXT
                        // STEP's head instead is wrong whenever the separator run
                        // collapses (`c = hold; hold = 0;`, spinlex.c:1955-1960) — then C
                        // stops at the second separator and never scans the next
                        // statement. `L: ;;` + a blank line + `g=2` measured `src_ln0`
                        // `{0,3,4,6,7,0}` against the port's `{0,3,6,6,7,0}`.
                        None => {
                            self.cur_file = body_file.clone();
                            let e = self.new_el(ElNode::Stmt(skip_stmt()));
                            self.append(seq, e);
                            for name in names.iter().rev() {
                                self.set_lab(name, e);
                            }
                            return Some(e);
                        }
                    }
                }
                let prev_last = seq.last;
                let entry = self.build_stmt(cur, seq);
                if let Some(e) = entry {
                    for name in names.iter().rev() {
                        self.set_lab(name, e);
                    }
                    return Some(self.add_el_goto_skip(e, prev_last, seq));
                }
                entry
            }

            Stmt::Unless { body, escape } => {
                // `L: atomic/d_step {…} unless …` (shape 3): the label-lift discards the
                // inner wrapper, bypasses `make_atomic` on a FRESH outer wrapper, and
                // numbers it LAST — a distinct mechanism from the labeled-BLOCK lift.
                if let Stmt::Label {
                    body: Some(inner), ..
                } = body.as_ref()
                {
                    let kb = match inner.as_ref() {
                        Stmt::Atomic(iseq, el, ef) => Some((SeqKind::Atomic, iseq, *el, ef, ATOM)),
                        Stmt::DStep(iseq, el, ef) => {
                            Some((SeqKind::DStep, iseq, *el, ef, ATOM | D_ATOM))
                        }
                        _ => None,
                    };
                    if let (Stmt::Label { name, .. }, Some((kind, iseq, el, ef, bits))) =
                        (body.as_ref(), kb)
                    {
                        return Some(self.build_labeled_wrapper_unless(
                            name,
                            kind,
                            iseq,
                            el,
                            ef.clone(),
                            bits,
                            escape,
                            seq,
                        ));
                    }
                }
                // `L: {…} unless …` lifts the label to wrap the whole unless (flow.c:247).
                // C stamps the wrapper AND the unless with the LABEL's own line (`No->ln`,
                // main.c:1345) — which is this step's line (the step starts at `L`), i.e.
                // `cur_line`, not the inner block's `{`/`}` line.
                match Self::lift_labeled_unless(body, escape, self.cur_line, self.cur_file.clone())
                {
                    Some(lifted) => self.build_stmt(&lifted, seq),
                    None => Some(self.build_unless(body, escape, seq)),
                }
            }

            // `for (v : lo..hi) BODY` expands to a counting do-loop (`for_setup`
            // + `for_body`); `for (v in ...)` needs the symbol table (array size
            // / channel rotation) and is completed with the simulator (Stage E).
            Stmt::For {
                var,
                range,
                body,
                end_line,
                end_file,
            } => match range {
                ForRange::Range(lo, hi) => {
                    Some(self.build_for_range(var, lo, hi, body, *end_line, end_file.clone(), seq))
                }
                ForRange::In(src, _) => {
                    Some(self.build_for_in(var, src, body, *end_line, end_file.clone(), seq))
                }
            },

            // `select (v : lo..hi)` → `v=lo; do :: v<hi -> v++ :: break od`
            // (`sel_index`; integer selects are already expanded to `if` by the
            // lexer, so this only covers non-integer bounds).
            Stmt::Select { var, from, to } => Some(self.build_select(var, from, to, seq)),

            // Every other statement is a single leaf element.
            other => {
                // C fires `rem_lab`/`fix_dest` as each `proc[i]@label` in this
                // statement's expressions reduces — BEFORE this element is created —
                // so a goto it splits gets a late `Unique` (a global Seqno numbered
                // mid-claim, after the enclosing claim's other elements).
                let mut refs = Vec::new();
                stmt_remote_refs(other, &mut refs);
                for (proc, label, line) in refs {
                    self.fix_dest(&proc, &label, line);
                }
                let e = self.new_el(ElNode::Stmt(other.clone()));
                self.append(seq, e);
                Some(e)
            }
        }
    }

    /// Build an `if`/`do` and return the guard element (`if_seq`).
    ///
    /// `prune` is [`Prune::Opts`] when this branch IS a source `if`/`do` — the two
    /// reductions at which C calls `prune_opts($$)` (`spin.y:616`, `:623`) — and
    /// [`Prune::No`] for the synthesized `do`s that `for_body`/`sel_index` build
    /// (`flow.c:1053`/`:1078`), which call no such thing.
    fn build_branch(
        &mut self,
        kind: BranchKind,
        opts: &[AstSeq],
        end_line: u32,
        end_file: Option<String>,
        prune: Prune,
        seq: &mut Sequence,
    ) -> ElId {
        // The normal path numbers options then immediately creates the guard + join
        // element. The two halves are split so an `unless` whose normal operand is a
        // DIRECT `if`/`do` can number the options at parse (before the escape) and the
        // branch element after (C's `do_unless` else branch, flow.c:269 — the same
        // body/wrapper split `build_wrapper_body`/`wrapper_el` gives an atomic/d_step
        // normal). The composition here is byte-identical to the old single function.
        let parts = self.branch_options(kind, opts, end_line, end_file, prune);
        self.branch_element(parts, seq)
    }

    /// Number an `if`/`do`'s OPTION sub-sequences (in source order, with the option-
    /// boundary line lookahead) and register a `do`'s break label — WITHOUT creating the
    /// branch guard / join element. Returns the pieces [`Builder::branch_element`] needs.
    /// Split out of [`Builder::build_branch`] for the `unless`-direct-`if`/`do` normal
    /// numbering split (see `build_branch`).
    fn branch_options(
        &mut self,
        kind: BranchKind,
        opts: &[AstSeq],
        end_line: u32,
        end_file: Option<String>,
        prune: Prune,
    ) -> BranchParts {
        // The guard carries the `if`/`do`'s own line; the join target carries the
        // *next* statement's line (C's parser lookahead). Building the options
        // moves both counters, so capture them up front.
        let line = self.cur_line;
        let file = self.cur_file.clone();
        let next = self.next_line;
        let next_file = self.next_file.clone();
        // `do` registers a break label before its options so inner `break`s can
        // target it; the break-target element is created afterward.
        if kind == BranchKind::Do {
            let label = format!(":b{}", self.break_id);
            self.break_id += 1;
            self.breaks.push(label);
        }

        // Options numbered first, in source order. An option's last statement looks
        // ahead to the NEXT option's `::` MARKER line (C's `lineno` after an option's
        // last token is the next `::`), or to the construct's close (`end_line`) for the
        // last option — this is the line a trailing nested `if`/`do`'s `.` join /
        // loop-back target takes (C numbers it via `lineno` at `if_seq`). The marker is
        // recorded on each option's first step (`opt_marker`); it differs from the first
        // statement's line only when a comment/blank follows the `::`.
        let mut opt_seqs: Vec<SeqId> = opts
            .iter()
            .enumerate()
            .map(|(i, o)| {
                // `head_file` (not `file`), paired with the head/marker LINE: for an
                // expanded inline-call wrapper the state file is the inline def but the
                // head file is the call site, and this option-boundary lookahead is C's
                // pre-`pickup_inline` `Fname` — the caller's file. (Mirror of the
                // `build_seq` join lookahead; finding 005 #2.)
                let (nl, nf) = opts
                    .get(i + 1)
                    .and_then(|next| next.0.first())
                    .map(|s| (s.opt_marker.unwrap_or(s.head_line), s.head_file.clone()))
                    .unwrap_or((end_line, end_file.clone()));
                let mut s = self.build_seq_with_next(o, nl, nf);
                // C `close_seq(6)` (spin.y:760), fired as each option reduces — so a
                // nested `if`/`do` inside this option has already reported its own
                // options (they reduce first), which the recursion above reproduces.
                self.check_close_seq(&s, 6);
                // The rest of `close_seq`: freeze the option's true body end
                // (`s->extent = s->last`, flow.c:222). `extent` is the boundary the d_step
                // `putCode` recursion stops at before emitting `goto <join>`
                // (dstep.c:403) and the range `attach_escape` walks; it is read by the
                // d_step emitter and the unless path, never by the sim or the merge
                // analysis. Set HERE rather than in `branch_element` because
                // `check_sequence` runs between the two and reads it (`e != s->extent`,
                // flow.c:132) — in C it is already equal to `last` by then, since
                // `if_seq`'s `add_el(t, z->this)` has not yet overwritten `last` with the
                // join target.
                s.extent = s.last;
                self.g.add_seq(s)
            })
            .collect();

        // C's `prune_opts($$)` (`spin.y:616`/`:623`), at the `IF options FI` / `DO options
        // OD` reduction — after every option's `close_seq`, before `add_seq` reaches
        // `if_seq`. Running it here keeps that order: the `else` move below is `if_seq`
        // (flow.c:405), and C prunes first.
        if prune == Prune::Opts {
            self.prune_opts(&opt_seqs);
        }

        // `if_seq` (flow.c:405): an `else` option that is not already last is moved to the
        // END of the option list, so the verifier/sim reaches it only as the fallback
        // (else = "no other option executable"). Element numbering + line markers stay
        // source-order (assigned above); only the branch's option *order* changes.
        if let Some(pos) = opt_seqs.iter().position(|&s| {
            self.g
                .seq(s)
                .frst
                .is_some_and(|f| matches!(self.g.el(f).node, ElNode::Stmt(Stmt::Else)))
        }) {
            if pos + 1 < opt_seqs.len() {
                let e = opt_seqs.remove(pos);
                opt_seqs.push(e);
            }
        }

        BranchParts {
            kind,
            opt_seqs,
            guard_line: line,
            guard_file: file,
            next_line: next,
            next_file,
        }
    }

    /// C's `prune_opts` (`flow.c:138-149`):
    ///
    /// ```c
    /// void prune_opts(Lextok *n)
    /// {   SeqList *l;
    ///     extern Symbol *context;
    ///     extern char *claimproc;
    ///     if (!n
    ///     || (context && claimproc && strcmp(context->name, claimproc) == 0))
    ///         return;
    ///     for (l = n->sl; l; l = l->nxt)  /* find sequences of unlabeled skips */
    ///         check_sequence(l->this);
    /// }
    /// ```
    ///
    /// The early return is the half a naive port drops, and it is the one that matters:
    /// `context` is the body being parsed (`spin.y:133`/`:191`/`:215`) and `claimproc` the
    /// name of the most recent `never` header (`spin.y:219`), so **nothing inside a never
    /// claim is pruned** — nor even reported, since the `verbose&32` `printf` lives inside
    /// `check_sequence`. Measured against the oracle: `never { S: if :: skip; skip; goto S
    /// :: goto S fi }` draws no `redundant skip` line from `spin -v` and keeps both `(1)`s
    /// under `spin -I`, while the identical `if` in a proctype loses one.
    ///
    /// Only the OPTION sequences (`n->sl`) are visited — no recursion. An
    /// `atomic`/`d_step`/`{…}` inside an option is a single element there, and its body is
    /// a different sequence that nothing calls `check_sequence` on, so `if :: atomic {
    /// skip; skip; x=1 } fi` keeps both skips (measured).
    fn prune_opts(&mut self, opt_seqs: &[SeqId]) {
        if self.cur_proc.is_some() && self.cur_proc == self.claimproc {
            return;
        }
        for &s in opt_seqs {
            self.check_sequence(s);
        }
    }

    /// C's `check_sequence` (`flow.c:109-136`), in full:
    ///
    /// ```c
    /// for (e = s->frst; e; le = e, e = e->nxt)
    /// {   n = e->n;
    ///     if (is_skip(n) && !has_lab(e, 0))
    ///     {   cnt++;
    ///         if (cnt > 1 && n->ntyp != PRINT && n->ntyp != PRINTM)
    ///         {   if (verbose&32)
    ///                 printf("spin: %s:%d, redundant skip\n", n->fn->name, n->ln);
    ///             if (e != s->frst && e != s->last && e != s->extent)
    ///             {   e->status |= DONE;  /* not unreachable */
    ///                 le->nxt = e->nxt;   /* remove it */
    ///                 e = le;
    ///     }   }   } else
    ///         cnt = 0;
    /// }
    /// ```
    ///
    /// Four details a shorter reading of it loses:
    ///
    /// * the run is counted with [`is_skip`], which also matches `printf`/`printm`, while
    ///   the removal test excludes those two — so a print EXTENDS a run without ever being
    ///   removed, and `skip; printf("x"); skip` prunes the THIRD element (measured);
    /// * `cnt` is reset only by the `else` arm, never after a removal, so a run of four
    ///   unlabelled skips loses three (measured: three `redundant skip` lines, one `(1)`
    ///   left);
    /// * `e = le` rewinds the cursor so that the loop's own `le = e, e = e->nxt` reads
    ///   `le->nxt` — the element after the one just unlinked — keeping `le` the true
    ///   predecessor across consecutive removals;
    /// * the report is printed OUTSIDE the removal guard, so C reports candidates it
    ///   declines to remove (`if :: skip; skip fi`: the second skip is `s->last`, reported
    ///   and kept).
    ///
    /// The unlinked element keeps its `seqno`/`Seqno` and stays in the element arena, as in
    /// C — which is why `pan.h`'s state counts do not move and the vacated slot shows up as
    /// `src_ln 0` / a `"-"` `src_file` range / `reached 0` in `pan.c`.
    ///
    /// Two of the three removal guards are inert at this call site and are ported anyway
    /// because they are C's: `cnt > 1` cannot hold on `s->frst` (the first element can only
    /// reach `cnt == 1`), and `s->extent == s->last` here, `close_seq` having just set it
    /// and `if_seq` not yet having replaced `last` with the join target.
    fn check_sequence(&mut self, s: SeqId) {
        let (frst, last, extent) = {
            let q = &self.g.seqs[s];
            (q.frst, q.last, q.extent)
        };
        let mut le: Option<ElId> = None;
        let mut cur = frst;
        let mut cnt = 0u32;
        while let Some(mut e) = cur {
            if is_skip(&self.g.els[e].node) && self.g.has_lab(e).is_none() {
                cnt += 1;
                // C's `n->ntyp != PRINT && n->ntyp != PRINTM`.
                let is_print = matches!(
                    self.g.els[e].node,
                    ElNode::Stmt(Stmt::Print { .. } | Stmt::Printm(_))
                );
                if cnt > 1 && !is_print {
                    // C's `verbose&32` printf. Recorded unconditionally; the caller that
                    // holds the flags decides whether to render it.
                    self.g
                        .redundant_skips
                        .push(spin_ast::Diagnostic::RedundantSkip {
                            line: self.g.els[e].line,
                            file: self.g.els[e].file.clone(),
                        });
                    if Some(e) != frst && Some(e) != last && Some(e) != extent {
                        self.g.els[e].status |= DONE;
                        // `e != s->frst` above, so the cursor has passed at least one
                        // element and `le` is set — C dereferences it unchecked.
                        let p = le.expect("e is not s->frst, so a predecessor exists");
                        self.g.els[p].nxt = self.g.els[e].nxt;
                        e = p;
                    }
                }
            } else {
                cnt = 0;
            }
            le = Some(e);
            cur = self.g.els[e].nxt;
        }
    }

    /// Create an `if`/`do`'s guard + `.` join element from pre-built [`BranchParts`],
    /// wire each option to the join, build a `do`'s break target, and append to `seq`.
    /// Returns the guard. The other half of the [`Builder::build_branch`] split.
    fn branch_element(&mut self, parts: BranchParts, seq: &mut Sequence) -> ElId {
        let BranchParts {
            kind,
            opt_seqs,
            guard_line: line,
            guard_file: file,
            next_line: next,
            next_file,
        } = parts;
        // Guard (the `if`/`do` line), then `.` join target (the next line).
        self.cur_line = line;
        self.cur_file = file.clone();
        let guard = self.new_el(ElNode::Branch {
            kind,
            options: opt_seqs.clone(),
        });
        self.cur_line = next;
        self.cur_file = next_file;
        let target = self.new_el(ElNode::Nop);

        // Each option branch flows to the join target when it completes, and the
        // target becomes the option's `last` (C's `add_el(t, z->this)`, flow.c:442) —
        // so the verifier walk (`put_seq`/`ana_seq`) emits the join during the first
        // option's recursion, between the options, not after them all.
        for &os in &opt_seqs {
            if let Some(last) = self.g.seqs[os].last {
                self.g.els[last].nxt = Some(target);
            }
            // `extent` — the option's true body end, before the join becomes its `last`
            // — was already frozen by the `close_seq` in `branch_options`, which is where
            // C sets it (flow.c:222) and where `check_sequence` needs it.
            self.g.seqs[os].last = Some(target);
        }

        match kind {
            BranchKind::If => {
                self.append(seq, guard);
                self.append(seq, target);
            }
            BranchKind::Do => {
                // Loop-back target first (so it links to the guard), then a fresh
                // break-target element, then guard + break-target into the seq.
                self.append(seq, target); // target -> nxt = guard (loop back)
                                          // The break-target carries the `do`'s OWN line/file: C builds it with
                                          // `new_el(nn(n, BREAK, ...))` (flow.c:447) and `nn` copies the source
                                          // node's `ln`/`fn` (main.c:1344) — not the next statement's line. (Only
                                          // observable in pan.c `src_ln`; the break-target is a generic state.)
                self.cur_line = line;
                self.cur_file = file.clone();
                let brk = self.new_el(ElNode::Break);
                let label = self.breaks.pop().unwrap();
                // The break-target carries the generated `:bN` label, so C's
                // `has_lab(el, 0)` is true for it — making it merge-ineligible
                // (pangen5.c:139). This only matters inside an `atomic`/`d_step`,
                // where the global check is skipped and `has_lab` is the sole veto;
                // outside one it is redundant. Codegen-only (the sim ignores it).
                self.set_lab(&label, brk);
                self.append(seq, guard);
                self.append(seq, brk);
            }
        }
        guard
    }

    /// C's `lineno`/`Fname` immediately after statement `s`'s OWN grammar reduction —
    /// the value a later `nn(ZN, …, ZN, ZN)` picks up (main.c:1353).
    ///
    /// Bison reduces without reading a lookahead exactly when the state it is in has a
    /// single (default) action, which for a `stmnt` means its rule ENDS IN A FIXED
    /// TERMINAL: `{…}`/`atomic{…}`/`d_step{…}`/`c_code{…}` end on `}`, `if…fi`/`do…od`
    /// on `fi`/`od`, `printf(…)`/`printm(…)` on `)`, `x++`/`x--` on `++`/`--`. Then
    /// `lineno` is that CLOSING TOKEN's line. Every other rule ends in an open-ended
    /// nonterminal (a bare `full_expr`, `assert full_expr`, an assignment's rhs, a
    /// `q!args`/`q?args` argument list, `goto NAME`), so bison must read one more token
    /// to decide, and `lineno` has advanced to it — `next_line`, which already accounts
    /// for `yylex`'s extra read past a `;`/`->` separator (spinlex.c:1954).
    ///
    /// The AST records the closing token's line for the block/branch shapes
    /// ([`Builder::close_token`]), so those are exact. `printf`/`printm`/`c_code`/`++`/
    /// `--` do not record theirs; their closing terminal is on the element's own line
    /// unless the statement is split across lines, so `cur_line` stands in — the residual
    /// here, and it needs an AST field to close.
    fn lineno_after(&self, s: &Stmt) -> (u32, Option<String>) {
        if let Some(close) = Self::close_token(s) {
            return close;
        }
        match s {
            Stmt::Print { .. }
            | Stmt::Printm(..)
            | Stmt::CCode { .. }
            | Stmt::Incr(..)
            | Stmt::Decr(..) => (self.cur_line, self.cur_file.clone()),
            _ => (self.next_line, self.next_file.clone()),
        }
    }

    /// The source position of `s`'s CLOSING TERMINAL, for the rules that end in one AND
    /// record it in the AST: `}` for `{…}`/`atomic`/`d_step`/`for(…){…}`, `fi`/`od` for
    /// `if`/`do`. `None` means "bison reads a lookahead to reduce this rule, or the
    /// terminal's line is not recorded" — see [`Builder::lineno_after`].
    fn close_token(s: &Stmt) -> Option<(u32, Option<String>)> {
        match s {
            Stmt::Block(_, l, f)
            | Stmt::Atomic(_, l, f)
            | Stmt::DStep(_, l, f)
            | Stmt::If(_, l, f)
            | Stmt::Do(_, l, f) => Some((*l, f.clone())),
            Stmt::For {
                end_line, end_file, ..
            } => Some((*end_line, end_file.clone())),
            _ => None,
        }
    }

    /// `do_unless`'s `open_seq(0); add_seq(Es); close_seq(1)` (flow.c:236-238) — build the
    /// ESCAPE operand's sequence.
    ///
    /// C runs it while `lineno` already sits at [`Builder::lineno_after`] of the escape:
    /// the `stmnt UNLESS stmnt` state has a single (default) action, so bison reduces it
    /// without reading past the escape's last token. Anything `add_seq(Es)` creates with
    /// `nn(ZN, …, ZN, ZN)` therefore takes THAT line — in particular a bare `if…fi` /
    /// `do…od` escape's `.` join target, which `if_seq` builds HERE and not at parse time
    /// (only the escape's OPTIONS were numbered during `IF options FI`). The port's
    /// `next_line` is the line after the whole `unless`, one lookahead too far.
    fn build_escape_seq(&mut self, escape: &Stmt) -> SeqId {
        let saved = (self.next_line, self.next_file.clone());
        // `None` = a rule bison cannot reduce without a lookahead, so `lineno` IS the
        // following token's line and `next_line` already holds it.
        if let Some((line, file)) = Self::close_token(escape) {
            self.next_line = line;
            self.next_file = file;
        }
        let esc = self.build_operand_seq(escape, 1);
        self.next_line = saved.0;
        self.next_file = saved.1;
        esc
    }

    /// Build an `unless` (`unless_seq`): the normal and escape operand sequences
    /// are numbered first, then the guard, then the `.` join target; the escape
    /// is wired into each normal-sequence element's `esc`. Returns the guard.
    fn build_unless(&mut self, body: &Stmt, escape: &Stmt, seq: &mut Sequence) -> ElId {
        // The UNLESS element takes the NORMAL body's line (C's `Re->ln = No->ln`,
        // flow.c:233), which is the `unless` step's line on entry — capture it before
        // building the operands advances `cur_line` past the escape.
        let (guard_line, guard_file) = (self.cur_line, self.cur_file.clone());
        // Numbering order (`do_unless`, flow.c:229-270):
        //  * a `{…}` BLOCK normal body is numbered at its source position, before the
        //    escape (`normal then escape`);
        //  * a BARE (non-block) normal body is numbered *inside* do_unless, AFTER the
        //    (also-then-numbered) escape (`escape then normal`);
        //  * a DIRECT `atomic`/`d_step` normal (`atomic {…} unless …`) has a body/wrapper
        //    SPLIT: its BODY is numbered at parse (before the escape) but its WRAPPER
        //    element is created inside do_unless, AFTER the escape (flow.c:267-269, the
        //    `else` branch's `open_seq(0); add_seq(No)`). So the order is
        //    `body, escape, wrapper`.
        let (normal, esc) = match body {
            Stmt::Atomic(inner, end_line, end_file) | Stmt::DStep(inner, end_line, end_file) => {
                let (kind, bits) = match body {
                    Stmt::DStep(..) => (SeqKind::DStep, ATOM | D_ATOM),
                    _ => (SeqKind::Atomic, ATOM),
                };
                // body (parse-time numbering + make_atomic), then escape, then wrapper el.
                let body_id = self.build_wrapper_body(inner, *end_line, end_file.clone(), bits);
                // The whole D_STEP production — including `unrem_Seq` (spin.y:730) — has
                // already run by the time `do_unless` builds the escape, so escape nodes
                // read `DstepStart == -1`. The wrapper's Lextok was `nn`'d back at spin.y:725
                // though, so it keeps the d_step's own identity: carry it across by hand.
                let ds = self.end_dstep_scope(bits);
                let esc = self.build_escape_seq(escape);
                // The join `.` target keeps the escape's END line (C numbers `t` in
                // unless_seq at the end of the reduction). `wrapper_el` moves `cur_line`
                // to the wrapper's line, so snapshot the escape end first and restore it
                // after, for the shared `after_line`/`after_file` capture below.
                let (esc_line, esc_file) = (self.cur_line, self.cur_file.clone());
                let wrapper = self.wrapper_el(kind, body_id, guard_line, guard_file.clone());
                self.g.els[wrapper].indstep = ds;
                // normal = the one-element sequence [wrapper]; freeze `extent` so
                // `attach_escape` walks just the wrapper (recursing into its body).
                let mut nseq = Sequence::default();
                self.append(&mut nseq, wrapper);
                nseq.extent = nseq.last;
                self.cur_line = esc_line;
                self.cur_file = esc_file;
                (self.g.add_seq(nseq), esc)
            }
            Stmt::Block(..) => {
                let normal = self.build_operand_seq(body, 2);
                let esc = self.build_escape_seq(escape);
                (normal, esc)
            }
            // `L: if …fi unless …` / `L: do …od unless …`. C's `do_unless` label-lift
            // branch only fires for a NON_ATOMIC/ATOMIC/D_STEP operand (flow.c:247-249),
            // so a labelled `if`/`do` falls through to the SAME final `else` as the
            // unlabelled one (flow.c:268-270): `add_seq(No)` runs `colons` → `new_el` →
            // `if_seq`, which creates the guard/join/break AFTER the escape, and then
            // `set_lab`s the label onto the guard. So the numbering split is identical to
            // the arm below; only the label differs. Without this the operand fell to the
            // bare catch-all and numbered the escape FIRST, swapping two state numbers in
            // pan.t/pan.b/pan.c — invisible until `close_seq` stopped false-rejecting the
            // shape.
            Stmt::Label { .. } if peel_labels(body).is_some() => {
                let (names, kind, opts, end_line, end_file, line, file) =
                    peel_labels(body).expect("guarded above");
                // The labelled statement keeps its own source line (`colons` numbers the
                // inner node, not the colon) — as in `build_stmt`'s `Stmt::Label` arm,
                // where each nested label overrides in turn, so the innermost wins.
                if line != 0 {
                    self.cur_line = line;
                }
                if let Some(f) = file {
                    self.cur_file = Some(f);
                }
                // `if …fi unless …` still reduces the `if` through spin.y:616 first, so
                // `prune_opts` has already run by the time `do_unless` sees it.
                let mut parts = self.branch_options(kind, &opts, end_line, end_file, Prune::Opts);
                let esc = self.build_escape_seq(escape);
                let (esc_line, esc_file) = (self.cur_line, self.cur_file.clone());
                // `if_seq` runs inside `do_unless`, so its `.` join takes `lineno` AFTER
                // the escape, not the enclosing lookahead `branch_options` captured.
                (parts.next_line, parts.next_file) = self.lineno_after(escape);
                let mut nseq = Sequence::default();
                let guard_el = self.branch_element(parts, &mut nseq);
                // `colons` recurses into `n->lft` BEFORE calling `set_lab` (flow.c:584-586),
                // so a stacked `L1: L2: stmt` interns L2 first and L1 second — which is why
                // `has_lab` (newest-first) answers L1. Intern innermost-first to match.
                for name in names.iter().rev() {
                    self.set_lab(name, guard_el);
                }
                nseq.extent = nseq.last;
                self.check_close_seq(&nseq, 2);
                self.cur_line = esc_line;
                self.cur_file = esc_file;
                (self.g.add_seq(nseq), esc)
            }
            Stmt::If(opts, end_line, end_file) | Stmt::Do(opts, end_line, end_file) => {
                // A DIRECT `if`/`do` normal (`if …fi unless …`) has the SAME numbering
                // split as an `atomic`/`d_step` normal: C's `if …fi` grammar reduction
                // numbers the OPTIONS at parse (before the escape), and `do_unless`'s else
                // branch `open_seq(0); add_seq(No)` (flow.c:269) creates the `if`/`do`
                // ELEMENT after the escape. So: options, escape, guard+join — matching the
                // oracle's seqno order (options, escape, if-guard, if-join, unless-guard,
                // unless-target). The catch-all `_` below (escape then normal) is only
                // correct for a BARE statement, whose single element C also numbers after
                // the escape but which has no pre-parsed sub-elements.
                let kind = if matches!(body, Stmt::Do(..)) {
                    BranchKind::Do
                } else {
                    BranchKind::If
                };
                // As in the labelled arm above: the `if`/`do` reduction, and therefore
                // `prune_opts` (spin.y:616/:623), precedes `do_unless`.
                let mut parts =
                    self.branch_options(kind, opts, *end_line, end_file.clone(), Prune::Opts);
                let esc = self.build_escape_seq(escape);
                let (esc_line, esc_file) = (self.cur_line, self.cur_file.clone());
                // `if_seq` runs inside `do_unless`, so its `.` join takes `lineno` AFTER
                // the escape, not the enclosing lookahead `branch_options` captured.
                (parts.next_line, parts.next_file) = self.lineno_after(escape);
                let mut nseq = Sequence::default();
                self.branch_element(parts, &mut nseq);
                nseq.extent = nseq.last;
                self.cur_line = esc_line;
                self.cur_file = esc_file;
                (self.g.add_seq(nseq), esc)
            }
            _ => {
                let esc = self.build_escape_seq(escape);
                let (esc_line, esc_file) = (self.cur_line, self.cur_file.clone());
                // C's `add_seq(No)` (flow.c:269) makes the bare normal's element from the
                // NORMAL's own Lextok (`new_el(No)`, `m->n = n`, flow.c:296), so it keeps
                // `No->ln` — the `unless` step's line, which is `guard_line` (flow.c:233
                // takes the UNLESS node's line from the very same `No->ln`). Building the
                // escape first left `cur_line` on the ESCAPE's last element, so a bare
                // normal whose escape ended on a later line was stamped with the escape's
                // line. Restore it, then hand the escape's end back for `lineno_after`.
                self.cur_line = guard_line;
                self.cur_file = guard_file.clone();
                let normal = self.build_operand_seq(body, 2);
                self.cur_line = esc_line;
                self.cur_file = esc_file;
                (normal, esc)
            }
        };
        // C builds the join with `new_el(nn(ZN, '.', ZN, ZN))` (unless_seq, flow.c:510),
        // and a `nn` with no source operands falls back to the CURRENT `lineno`
        // (main.c:1353) — the line the LEXER has reached when `stmt unless stmt`
        // reduces, i.e. [`Builder::lineno_after`] of the ESCAPE operand.
        let (after_line, after_file) = self.lineno_after(escape);

        self.cur_line = guard_line;
        self.cur_file = guard_file;
        let guard = self.new_el(ElNode::Unless {
            normal,
            escape: esc,
        });
        self.cur_line = after_line;
        self.cur_file = after_file;
        let target = self.new_el(ElNode::Nop);

        // Both sequences flow to the join target when they complete. C's `add_el(t,
        // z->this)` (flow.c:527) both links `last->nxt = t` AND makes `t` the new
        // `last` of each sequence, so a later `put_seq`/`ana_seq` walk of the escape
        // includes the join `.` element (it emits the escape's `.(goto)` in-block).
        for &s in &[normal, esc] {
            if let Some(last) = self.g.seqs[s].last {
                self.g.els[last].nxt = Some(target);
            }
            self.g.seqs[s].last = Some(target);
        }
        // Attach the escape to every element of the normal sequence.
        self.attach_escape(normal, esc);

        self.append(seq, guard);
        self.append(seq, target);
        guard
    }

    /// C `do_unless`'s `:` label-lift branch (flow.c:247-266) for a LABELED `atomic`/
    /// `d_step` normal (`L: atomic {…} unless …`). The inner wrapper is DISCARDED — the
    /// unless's normal operand is the inner block's SEQUENCE directly (`Re->sl =
    /// No->lft->sl`, already numbered + `make_atomic`'d at parse), the escape is numbered
    /// next, then the unless guard + `.` target, then a FRESH outer wrapper of the
    /// inner's KIND. That fresh wrapper is built by a manual `nn(tok,…)` + `close_seq(7)`
    /// that BYPASSES `make_atomic`, so the guard/target/escape stay non-atomic — only the
    /// inner body carries the atomic bits — and it is numbered LAST. The label is lifted
    /// onto that wrapper (`Re = nn(No, ':', Re, ZN)`).
    ///
    /// Numbering: `body(parse), escape, guard, target, outer-wrapper` — vs the UNLABELED
    /// split (`body, escape, wrapper, guard, target`, see `build_unless`). Returns the
    /// wrapper (the label targets it).
    #[allow(clippy::too_many_arguments)]
    fn build_labeled_wrapper_unless(
        &mut self,
        name: &str,
        kind: SeqKind,
        inner: &AstSeq,
        inner_end_line: u32,
        inner_end_file: Option<String>,
        bits: u32,
        escape: &Stmt,
        seq: &mut Sequence,
    ) -> ElId {
        // C stamps the UNLESS + fresh wrapper with the LABEL's own line (`Re->ln =
        // No->ln`, flow.c:233/260) — the unless step's line = `cur_line` on entry.
        let (lab_line, lab_file) = (self.cur_line, self.cur_file.clone());
        // 1. normal = the inner block's sequence, made_atomic at parse (no wrapper
        //    element — C uses `No->lft->sl` directly). Numbered first.
        let normal = self.build_wrapper_body(inner, inner_end_line, inner_end_file, bits);
        // The D_STEP production (and its `unrem_Seq`) completed before `do_unless` ran.
        // Unlike the un-labelled split above, the lifted outer wrapper here is a FRESH
        // Lextok built inside `do_unless` (`Re = nn(ZN, tok, ZN, ZN)`, flow.c:258), so it
        // takes the post-reset `DstepStart` — nothing to carry over.
        self.end_dstep_scope(bits);
        // 2. escape.
        let esc = self.build_escape_seq(escape);
        let (after_line, after_file) = self.lineno_after(escape);
        // 3. unless guard (label line) + `.` target, after the escape. The target is
        //    `nn(ZN,'.',ZN,ZN)` (unless_seq, flow.c:510) = `lineno` when the
        //    `stmt unless stmt` reduces = [`Builder::lineno_after`] of the ESCAPE.
        self.cur_line = lab_line;
        self.cur_file = lab_file.clone();
        let guard = self.new_el(ElNode::Unless {
            normal,
            escape: esc,
        });
        self.cur_line = after_line;
        self.cur_file = after_file;
        let target = self.new_el(ElNode::Nop);
        for &s in &[normal, esc] {
            if let Some(last) = self.g.seqs[s].last {
                self.g.els[last].nxt = Some(target);
            }
            self.g.seqs[s].last = Some(target);
        }
        self.attach_escape(normal, esc);
        // 4. wseq = [guard, target] — the fresh outer wrapper's body, NOT make_atomic'd
        //    (the `close_seq(7)` wrap bypasses `make_atomic`).
        let mut wseq = Sequence::default();
        self.append(&mut wseq, guard);
        self.append(&mut wseq, target);
        wseq.extent = wseq.last;
        let wseq_id = self.g.add_seq(wseq);
        // 5. the fresh outer wrapper element (numbered LAST), label line.
        let wrapper = self.wrapper_el(kind, wseq_id, lab_line, lab_file);
        self.append(seq, wrapper);
        // 6. lift the label onto the wrapper (`Re = nn(No, ':', Re, ZN)`); a user label
        //    makes the element merge-ineligible (`has_lab`), `end…` marks an end state.
        self.set_lab(name, wrapper);
        wrapper
    }

    /// C's `do_unless` label-lift (flow.c:247-266): a LABELED block/atomic/d_step normal
    /// body (`L: {…} unless …`) is rewritten so the inner block's SEQUENCE (`No->lft->sl`)
    /// becomes the unless normal, the whole `unless` is wrapped in a FRESH wrapper of the
    /// inner's KIND (`tok = No->lft->ntyp`), and the label is LIFTED onto that wrapper.
    /// The unless's own normal is always a plain `Block` of the inner sequence (C uses the
    /// seqlist directly — the inner atomic/d_step wrapper is discarded; the atomicity comes
    /// from the OUTER wrapper). Equivalent AST:
    /// `Unless{Label{name, K{seq}}, esc}` → `Label{name, K{ [ Unless{Block{seq}, esc} ] }}`.
    /// Returns the lifted `Stmt` when `body` is such a labeled block, else `None`.
    fn lift_labeled_unless(
        body: &Stmt,
        escape: &Stmt,
        label_line: u32,
        label_file: Option<String>,
    ) -> Option<Stmt> {
        let Stmt::Label {
            name,
            body: Some(inner),
            ..
        } = body
        else {
            return None;
        };
        // Only a plain `{…}` block is lifted here. A labeled ATOMIC/D_STEP normal body
        // (`L: atomic {…} unless …`) has a distinct C mechanism (the fresh wrapper
        // bypasses `make_atomic` and is numbered last) handled by the dedicated
        // `build_labeled_wrapper_unless`, routed to from the `Stmt::Unless` dispatch
        // before this lift is consulted.
        let Stmt::Block(inner_seq, end_line, end_file) = inner.as_ref() else {
            return None;
        };
        let unless = Stmt::Unless {
            body: Box::new(Stmt::Block(inner_seq.clone(), *end_line, end_file.clone())),
            escape: Box::new(escape.clone()),
        };
        // C stamps the UNLESS node and the fresh wrapper node with the LABEL's own line
        // (`Re->ln = No->ln`, flow.c:233/260, where `No->ln` is the label NAME's line,
        // main.c:1345) — NOT the inner block's `{`/`}` line. Passing `label_line` (this
        // step's line, = the label) as both the unless step's line AND the lifted label's
        // `body_line` (which drives the wrapper element's line) matches C's `src_ln`.
        let step = Step::new_at(label_line, label_file.clone(), StepKind::Stmt(unless));
        let wrapper = Stmt::Block(AstSeq(vec![step]), *end_line, end_file.clone());
        Some(Stmt::Label {
            name: name.clone(),
            body_line: label_line,
            body_file: label_file,
            body: Some(Box::new(wrapper)),
        })
    }

    /// C `close_seq(nottop)`'s "label placed incorrectly" test (flow.c:161):
    /// `nottop > 0 && s->frst && (z = has_lab(s->frst, 0))`.
    ///
    /// The subject is the **built** sequence's first ELEMENT, not the source's first
    /// statement — and those differ, because `if_seq` inserts elements the source does
    /// not name. For a `do`, the loop-back `.` target is added UPFRONT (`add_el(t,
    /// cur_s->this)` before `add_el(e, …)`, flow.c:445-451), so `s->frst` is that
    /// unlabelled target and `L:` (which `colons` attached to the DO element itself,
    /// flow.c:568) is invisible to the test: C ACCEPTS `{ L: do … od }`. An `if` has no
    /// upfront target, so its guard IS `frst` and C rejects. Testing the AST instead
    /// (`body.0.first()` is a `Stmt::Label`) cannot see that distinction and falsely
    /// rejected every `{ L: do … od }` / `atomic { L: do … od }` / labelled `for`.
    ///
    /// The reported line/file are likewise the first ELEMENT's (`s->frst->n->ln` /
    /// `->fn->name`), and the name is `has_lab`'s — the OUTERMOST of stacked labels,
    /// since `colons` interns inner-first and `labtab` is newest-first.
    ///
    /// `nottop` selects the hint pair: 1 = an `unless` escape operand (flow.c:241),
    /// 2 = a bare `unless` normal (flow.c:269), 3 = `atomic` (spin.y:717), 4 = `d_step`
    /// (spin.y:726), 5 = a `{…}` block (spin.y:734), 6 = a `do`/`if` OPTION (spin.y:760).
    /// `nottop != 6` ends in `alldone(1)` (flow.c:212), rejecting `spin -a` and `spin -n`
    /// alike — first-set wins. `nottop == 6` prints its block and CONTINUES, so it is a
    /// warning that lands in `gen.txt` while `pan.*` stays byte-exact, and C can print
    /// several of them. W5/W6/W18.
    /// C's `Rjumpslocal` (flow.c:64-84) as `close_seq(4)` runs it (flow.c:216-218): no
    /// `goto` inside a `d_step` may leave it. Records `non_local jump in d_step sequence`
    /// at the offending goto's line.
    ///
    /// Two deliberate narrownesses of C's walk, both load-bearing (verified against the
    /// oracle):
    ///  * elements are scanned from `frst` up to but NOT including `last` (`f != stop`),
    ///    so a `d_step` whose FINAL statement jumps out slips past this check and is
    ///    caught later by `cross_dsteps` — with its different `jump into d_step sequence`
    ///    message. That is why `d_step { skip; goto L }` and `d_step { goto L; skip }`
    ///    produce two different errors.
    ///  * the recursion follows `f->sub` ONLY: the `if`/`do` option list (`if_seq`,
    ///    flow.c:441) and the `unless` operands (`unless_seq`, flow.c:519). A nested
    ///    `atomic`/`d_step`/`{…}` hangs its body off `n->sl`, never `sub`, so a goto
    ///    inside one is invisible here and again falls through to `cross_dsteps`.
    ///
    /// Labels resolve against the table as it stands NOW (C's `get_lab(f->n, 0)`, which
    /// does not complain on a miss), so any FORWARD reference fails — including every
    /// `break`, whose `:bN` target is only interned when the enclosing `do` closes.
    fn check_rjumpslocal(&mut self, body: &Sequence) {
        if self.g.fatal.is_some() {
            return;
        }
        let Some(frst) = body.frst else { return };
        if let Some(line) = self.rjumpslocal(frst, body.last) {
            self.set_fatal(Fatal::NonFatal {
                line,
                msg: "non_local jump in d_step sequence".to_string(),
            });
        }
    }

    /// One `Rjumpslocal` frame: walk `q` through `nxt` up to (excluding) `stop`, returning
    /// the source line of the first goto that leaves the enclosing `d_step`.
    fn rjumpslocal(&self, q: ElId, stop: Option<ElId>) -> Option<u32> {
        let mut f = Some(q);
        while let Some(cur) = f {
            if Some(cur) == stop {
                break;
            }
            let el = self.g.el(cur);
            if let ElNode::Goto { label, .. } = &el.node {
                // `!lb || lb->Seqno < DstepStart` — unresolved, or interned before this
                // `d_step` opened, i.e. anywhere outside it.
                let inside = self
                    .labels
                    .get(label)
                    .is_some_and(|&t| self.g.el(t).global >= self.dstep_start);
                if !inside {
                    return Some(el.line);
                }
            }
            for sid in sub_seqs(&el.node) {
                let s = self.g.seq(sid);
                if let Some(sf) = s.frst {
                    if let Some(line) = self.rjumpslocal(sf, s.last) {
                        return Some(line);
                    }
                }
            }
            f = el.nxt;
        }
        None
    }

    fn check_close_seq(&mut self, seq: &Sequence, nottop: u8) {
        // Once a fatal has fired, C is already inside `alldone(1)` — nothing later prints.
        if self.g.fatal.is_some() {
            return;
        }
        let Some(frst) = seq.frst else { return };
        let Some(name) = self.g.has_lab(frst) else {
            return;
        };
        let name = name.to_string();
        let el = self.g.el(frst);
        let (line, file) = (el.line, el.file.clone());
        if nottop == 6 {
            self.g
                .parse_diags
                .push(spin_ast::Diagnostic::LabelOnOption { line, file, name });
        } else {
            self.set_fatal(Fatal::LabelPlaced {
                line,
                file,
                name,
                nottop,
            });
        }
    }

    /// Build an `unless` operand as a sequence: a `{...}` block uses its inner
    /// sequence directly (no wrapper element, per `do_unless`); any other
    /// statement becomes a one-element sequence.
    ///
    /// `nottop_bare` is C's `close_seq` context for a BARE operand — 1 for the escape
    /// (`stmnt unless Label: stmnt`, flow.c:241) or 2 for the normal (`Label: stmnt
    /// unless stmnt`, flow.c:269). A `{…}` block operand is checked as its OWN
    /// `close_seq(5)`, which in C already fired at parse time when the block reduced
    /// (spin.y:734) — `do_unless` then reuses that sequence (`Es->ntyp == NON_ATOMIC →
    /// Sl = Es->sl`) without a second `close_seq`.
    fn build_operand_seq(&mut self, s: &Stmt, nottop_bare: u8) -> SeqId {
        // A `{…}` block operand takes the ordinary block path — same sequence build,
        // same `close_seq(5)`, same frozen `extent` — because that is literally what C
        // does: the block reduced (and was checked) at spin.y:734 before `do_unless`
        // ever ran, and `do_unless` then just adopts its `sl`.
        if let Stmt::Block(inner, end_line, end_file) = s {
            return self.build_wrapper_body(inner, *end_line, end_file.clone(), 0);
        }
        let mut seq = Sequence::default();
        self.build_stmt(s, &mut seq);
        self.check_close_seq(&seq, nottop_bare);
        seq.extent = seq.last; // freeze the original end for escape attachment
        self.g.add_seq(seq)
    }

    /// C `attach_escape` (flow.c:449): wire escape sequence `esc` into every element of
    /// normal sequence `normal` via [`Builder::escape_el`]. Walks `frst..=extent` so it
    /// does not run past the join target appended later.
    fn attach_escape(&mut self, normal: SeqId, esc: SeqId) {
        let extent = self.g.seqs[normal].extent;
        let mut cur = self.g.seqs[normal].frst;
        while let Some(f) = cur {
            self.escape_el(f, esc);
            if Some(f) == extent {
                break;
            }
            cur = self.g.els[f].nxt;
        }
    }

    /// C `escape_el` (flow.c:457): attach escape `esc` to element `f` (LIFO), then
    /// recurse per node type. CRUCIALLY the recursion is NOT uniform over child
    /// sequences:
    ///  * `UNLESS` → the NORMAL operand only (`f->sub->this`, not the escape);
    ///  * `IF`/`DO` → every option;
    ///  * `ATOMIC`/`NON_ATOMIC` (block) → ALL body statements;
    ///  * `D_STEP` → ONLY the body's FIRST (guard) statement — a d_step is indivisible,
    ///    so the escape can preempt only at its boundary; attaching to inner statements
    ///    would give the escape's start state spurious incoming FSM edges (inflating
    ///    `merge_in`). This is the flow.c:487-490 special case.
    ///
    /// Lower-level escapes already on `f` are covered first (flow.c:465-466), so a new
    /// outer escape also wraps any inner (nested-`unless`) escape's states.
    fn escape_el(&mut self, f: ElId, esc: SeqId) {
        if self.g.els[f].esc.contains(&esc) {
            return; // already there
        }
        // Cover the lower-level escapes of this state first.
        let lower = self.g.els[f].esc.clone();
        for z in lower {
            self.attach_escape(z, esc);
        }
        // Attach the escape to the state itself (LIFO).
        self.g.els[f].esc.insert(0, esc);
        match self.g.els[f].node.clone() {
            ElNode::Unless { normal, .. } => self.attach_escape(normal, esc),
            ElNode::Branch { options, .. } => {
                for o in options {
                    self.attach_escape(o, esc);
                }
            }
            ElNode::Seq {
                kind: SeqKind::DStep,
                body,
            } => {
                if let Some(fr) = self.g.seq(body).frst {
                    self.escape_el(fr, esc);
                }
            }
            ElNode::Seq { body, .. } => self.attach_escape(body, esc),
            _ => {}
        }
    }

    /// Expand `for (var : lo..hi) BODY` into `var=lo; do :: var<=hi -> BODY;
    /// var++ :: else -> break od` (`for_setup` + `for_body`).
    #[allow(clippy::too_many_arguments)]
    fn build_for_range(
        &mut self,
        var: &VarRef,
        lo: &Expr,
        hi: &Expr,
        body: &AstSeq,
        end_line: u32,
        end_file: Option<String>,
        seq: &mut Sequence,
    ) -> ElId {
        // C splits the line stamping (mirroring `for_index`/`for_body`): the `for_setup`
        // nodes built from the index-var token (init `var=lo`, `<=` guard, `var++`) take the
        // `for` HEAD line (`self.cur_line`); the `for_body` structural nodes (`do` head,
        // join, `else`, `goto :b`, break-target) take `lineno` at `for_body` — the for-body
        // CLOSING `}` (`end_line`). The BODY keeps its own lines.
        // C fires `rem_lab`/`fix_dest` for the bound expressions as they PARSE (spin.y:
        // 602, main.c:1425) — BEFORE `for_index`/`for_body` build any element. So a remote
        // label in `lo`/`hi` that marks a `goto` is split with its LATE `Unique` numbered
        // ahead of the init/guard, not after (§3.9 fix_dest timing, M7.5e). Fire it here
        // first, in parse order (lo then hi); `fix_dest` is idempotent (it turns the goto
        // into a skip), so the init/guard leaves re-firing it below is a harmless no-op.
        self.fire_bound_fix_dest(lo);
        self.fire_bound_fix_dest(hi);

        let head = self.cur_line;
        let head_file = self.cur_file.clone();
        let at_head = |k: Stmt| Step::new_at(head, head_file.clone(), StepKind::Stmt(k));
        let at_close = |k: Stmt| Step::new_at(end_line, end_file.clone(), StepKind::Stmt(k));

        // var = lo (head line). C's `for_index` `add_seq`s this init into the CURRENT
        // sequence as a side effect (flow.c), so it is a plain preceding element that
        // fall-through runs once; the `for` STATEMENT itself is the DO node. We therefore
        // append the init here but do NOT make it the returned entry (see the return).
        let init = Stmt::Assign(var.clone(), Box::new(lo.clone()));
        self.build_stmt(&init, seq);

        // option 1: guard `var <= hi` (head), BODY (own lines), `var++` (head)
        let guard = Stmt::Expr(Box::new(Expr::Bin(
            BinOp::Le,
            Box::new(Expr::Var(var.clone())),
            Box::new(hi.clone()),
        )));
        let mut opt1 = vec![at_head(guard)];
        opt1.extend(body.0.iter().cloned());
        // The increment `var++` is created from the index-var token, so its OWN element
        // takes the for-HEAD line (`at_head`). But C's `for_body` appends it only AFTER
        // the for-body sequence is CLOSED (flow.c:1053, after `close_seq`), so the last
        // body statement was already numbered against the for-body CLOSE `}` line, not
        // the increment. Model that with `opt_marker = end_line`: the preceding body
        // statement's loop-back `.` join (finding 005 #2 — the nested `do`/`if` case)
        // sees the close line, while the increment element itself keeps the head line.
        let mut incr = at_head(Stmt::Incr(var.clone()));
        incr.opt_marker = Some(end_line);
        opt1.push(incr);
        // option 2: else -> break (for-body close line)
        let opt2 = vec![at_close(Stmt::Else), at_close(Stmt::Break)];

        // The `do` head + break-target take the close line (`build_branch` reads
        // `self.cur_line`); the for's OWN loop-back join takes the natural continuation
        // (`self.next_line`, the statement after the `for`), so leave it unpinned.
        self.cur_line = end_line;
        self.cur_file = end_file.clone();
        // Return the DO-loop head (guard), NOT the init: C's `for` statement is the DO
        // node (the init was `add_seq`'d separately), so a label/goto on the `for`
        // targets the loop head. Returning the init would make `L: for(v:lo..hi){…goto L}`
        // re-run `v = lo` on every `goto L` and never terminate — a verdict-flipping
        // missed bug (review Finding 2). Fall-through is unaffected: the init is already
        // appended before this do-branch, so it still runs once on entry.
        // `for_body` (flow.c:1053) builds this `do` by hand; there is no `prune_opts`
        // call on that path, so the body's consecutive skips survive.
        self.build_branch(
            BranchKind::Do,
            &[AstSeq(opt1), AstSeq(opt2)],
            end_line,
            end_file,
            Prune::No,
            seq,
        )
    }

    /// `for_index`'s non-struct-index branch (flow.c:1022-1038): resolve the SOURCE to its
    /// leaf symbol, which must be an array, and return its bound. `Err` carries C's fatal
    /// message.
    ///
    /// The descent goes exactly ONE field deep. C walks `leaf->rgt` — which holds nothing
    /// for a `.field` chain, since the deeper `.` hangs off `lft` — and then takes
    /// `leaf->lft`, so the leaf of `t.in1.arr` is `in1`, and the oracle duly reports
    /// `bad arrayname in1` rather than looking at `arr`. A BARE struct (`for (i in s)`)
    /// has no `lft` at all, which is C's `!leaf` -> `unexpected type of for-loop`.
    fn for_array_bound(&self, ctx: Option<&str>, src: &VarRef) -> Result<i32, String> {
        let (name, is_array, nel) = match self.syms.lookup(ctx, &src.name) {
            Some(b) if b.type_code == spin_sym::STRUCT => {
                let Some(f) = src.field.as_deref() else {
                    return Err("unexpected type of for-loop".to_string());
                };
                let fld = b
                    .user_type
                    .as_deref()
                    .and_then(|t| self.syms.struct_def(t))
                    .and_then(|sd| sd.fields.iter().find(|x| x.name == f.name));
                match fld {
                    Some(fd) => (f.name.clone(), fd.is_array, fd.nel),
                    // An unknown field name — C would have rejected it earlier; report it
                    // as a non-array leaf so the message still names the right symbol.
                    None => (f.name.clone(), false, 0),
                }
            }
            Some(b) => (b.name.clone(), b.is_array, b.nel),
            None => (src.name.clone(), false, 0),
        };
        if !is_array || nel <= 0 {
            return Err(format!("bad arrayname {name}"));
        }
        Ok(nel)
    }

    /// C's `for_index` (flow.c:965-1044). The discriminator is the INDEX variable's own
    /// resolved type (`a3->sym->type == STRUCT`, flow.c:980), NOT the source's: a struct
    /// index means "rotate the channel", anything else means "range over an array".
    /// `spin_pangen::forsel` lowers the struct-index case pre-flow for CODEGEN, but the
    /// simulator builds its flow from the un-lowered program, so both branches are live
    /// here (`Examples/for_example.pml` is `for (foo in x)` with `m foo` — the struct one).
    ///
    /// Both branches read RESOLVED symbols. An earlier attempt used whole-program
    /// name-keyed maps and got two things wrong that scope resolution gets right for free:
    /// two proctypes each declaring `s` picked one another's array bound, and a struct
    /// declared inside an inline was invisible (a false reject). C never had the problem —
    /// it reads `a3->sym`, already bound by the parser.
    #[allow(clippy::too_many_arguments)]
    fn build_for_in(
        &mut self,
        var: &VarRef,
        src: &VarRef,
        body: &AstSeq,
        end_line: u32,
        end_file: Option<String>,
        seq: &mut Sequence,
    ) -> ElId {
        let ctx = self.cur_proc.clone();
        let idx_is_struct = self
            .syms
            .resolve(ctx.as_deref(), var)
            .is_some_and(|r| r.type_code == spin_sym::STRUCT);
        if !idx_is_struct {
            let bound = match self.for_array_bound(ctx.as_deref(), src) {
                Ok(nel) => nel - 1,
                Err(msg) => {
                    self.set_fatal(Fatal::NonFatal {
                        line: self.cur_line,
                        msg,
                    });
                    // Still build SOMETHING so the walk can finish; the fatal makes every
                    // consumer reject before an artifact is written.
                    0
                }
            };
            return self.build_for_range(
                var,
                &Expr::Const(0),
                &Expr::Const(i64::from(bound)),
                body,
                end_line,
                end_file,
                seq,
            );
        }
        // A struct index REQUIRES a channel source (flow.c:981).
        if self
            .syms
            .lookup(ctx.as_deref(), &src.name)
            .is_none_or(|s| s.type_code != spin_sym::CHAN)
        {
            // RESIDUAL: C's two further checks on the channel itself — `bad channel type
            // %s in for` (it must carry exactly one STRUCT message field, flow.c:986-991)
            // and `type of %s does not match chan` (`match_struct`, flow.c:993) — are not
            // ported; they need the channel's message-type list, which the symbol table
            // does not carry per-symbol. Both are invalid input the port still accepts.
            self.set_fatal(Fatal::NonFatal {
                line: self.cur_line,
                msg: format!("for ( {} in .channel_name ) {{ ... }}", var.name),
            });
        }
        // The channel-rotation fallback below is the SIMULATOR path only (codegen lowers a
        // struct-var for-in-channel pre-flow via `forsel`); the sim ignores source lines, so
        // its synthesized steps keep the default `Step::stmt` line. `end_line` is unused here.
        let _ = (end_line, &end_file);

        let tmp = VarRef::scalar(for_temp_name(self.for_temp));
        self.for_temp += 1;
        let init = Stmt::Assign(tmp.clone(), Box::new(Expr::Const(0)));
        let entry = self.build_stmt(&init, seq).unwrap();

        let guard = Stmt::Expr(Box::new(Expr::Bin(
            BinOp::Lt,
            Box::new(Expr::Var(tmp.clone())),
            Box::new(Expr::Len(src.clone())),
        )));
        let mut opt1 = vec![
            Step::stmt(guard),
            Step::stmt(Stmt::Recv {
                chan: src.clone(),
                args: vec![RecvArg::Var(var.clone())],
                random: false,
                poll: false,
            }),
            Step::stmt(Stmt::Send {
                chan: src.clone(),
                args: vec![Expr::Var(var.clone())],
                sorted: false,
            }),
        ];
        opt1.extend(body.0.iter().cloned());
        opt1.push(Step::stmt(Stmt::Incr(tmp)));
        let opt2 = vec![Step::stmt(Stmt::Else), Step::stmt(Stmt::Break)];
        // `for_body` again (flow.c:1053) — no `prune_opts`.
        self.build_branch(
            BranchKind::Do,
            &[AstSeq(opt1), AstSeq(opt2)],
            self.next_line,
            self.next_file.clone(),
            Prune::No,
            seq,
        );
        entry
    }

    /// Expand `select (var : lo..hi)` into `var=lo; do :: var<hi -> var++ ::
    /// break od` (`sel_index`: a `<` guard and a non-deterministic break, no
    /// loop body and no `else`).
    fn build_select(&mut self, var: &VarRef, from: &Expr, to: &Expr, seq: &mut Sequence) -> ElId {
        // C's `sel_index`/`for_body` build every node either from the select's
        // tokens (var/lo/hi — all on the select's line) or with `nn(ZN,..)` that
        // falls back to `lineno` (the select line). So the whole expansion carries
        // the select's source line/file: the condition, increment, break, the
        // do-guard, the loop-back join, and the break-target. Pin cur/next line +
        // file to it throughout (the synthetic `Step`s, and `next_line`, would
        // otherwise be 0 / the following statement's line).
        let line = self.cur_line;
        let file = self.cur_file.clone();

        // Bound `rem_lab`/`fix_dest` fires at parse, before any element (§3.9, M7.5e) —
        // see `build_for_range`. Fire it here (from then to), idempotent vs the re-scan.
        self.fire_bound_fix_dest(from);
        self.fire_bound_fix_dest(to);

        let init = Stmt::Assign(var.clone(), Box::new(from.clone()));
        self.build_stmt(&init, seq);

        let guard = Stmt::Expr(Box::new(Expr::Bin(
            BinOp::Lt,
            Box::new(Expr::Var(var.clone())),
            Box::new(to.clone()),
        )));
        let opt1 = vec![
            Step::new_at(line, file.clone(), StepKind::Stmt(guard)),
            Step::new_at(line, file.clone(), StepKind::Stmt(Stmt::Incr(var.clone()))),
        ];
        let opt2 = vec![Step::new_at(
            line,
            file.clone(),
            StepKind::Stmt(Stmt::Break),
        )];

        // The inner do's loop-back join is `lineno` (the select line) in C, not the
        // following statement's line — pin next_line/file across `build_branch`.
        let saved_next = self.next_line;
        let saved_next_file = self.next_file.clone();
        self.next_line = line;
        self.next_file = file.clone();
        // `sel_index` -> `for_body` (flow.c:1078) — no `prune_opts` here either.
        let guard_el = self.build_branch(
            BranchKind::Do,
            &[AstSeq(opt1), AstSeq(opt2)],
            line,
            file,
            Prune::No,
            seq,
        );
        self.next_line = saved_next;
        self.next_file = saved_next_file;

        // `for_body(..., with_else=0)` numbers the body before the break, but
        // links the break option first in the DO option list.
        if let ElNode::Branch { options, .. } = &mut self.g.els[guard_el].node {
            options.swap(0, 1);
        }
        // The DO node is the select STATEMENT (C's `sel_index` returns `for_body`'s `rv`,
        // flow.c:1078), so it — not the `var = lo` init `for_setup` `add_seq`d ahead of it
        // — is what a label attaches to and what a `goto` re-enters. Returning the init
        // instead would both re-run `var = lo` on every jump back (never terminating) and
        // put the label on the built sequence's `frst`, making `close_seq` reject a
        // `{ L: select (i : lo .. hi) }` the oracle accepts. Same rule as
        // `build_for_range`.
        guard_el
    }

    /// Build an `atomic`/`d_step`/`{...}` block: number the body first (as its
    /// own sequence), OR `bits` (`ATOM`/`D_ATOM`) into every body element
    /// (`walk_atomic`), then create the wrapper element (`new_el`) and append it.
    /// Returns the wrapper (the entry; a label on the block targets it).
    fn build_wrapper(
        &mut self,
        kind: SeqKind,
        body: &AstSeq,
        end_line: u32,
        end_file: Option<String>,
        bits: u32,
        seq: &mut Sequence,
    ) -> ElId {
        let wrapper_line = self.cur_line;
        let wrapper_file = self.cur_file.clone();
        let body_id = self.build_wrapper_body(body, end_line, end_file, bits);
        let wrapper = self.wrapper_el(kind, body_id, wrapper_line, wrapper_file);
        // spin.y:725-730 — the D_STEP node is `nn`'d (so it keeps the d_step's own
        // identity) and only THEN does `unrem_Seq` fire.
        self.end_dstep_scope(bits);
        self.append(seq, wrapper);
        wrapper
    }

    /// C's `unrem_Seq` (flow.c:58-62, spin.y:730): leave the current `d_step` scope.
    /// Returns the identity that was in force, for the one caller that creates the D_STEP
    /// wrapper element only LATER (`do_unless`'s body/wrapper split) and must still stamp
    /// it with the value `nn` gave the wrapper's Lextok back at spin.y:725.
    ///
    /// Note C resets to `-1` unconditionally rather than restoring an enclosing `d_step`.
    fn end_dstep_scope(&mut self, bits: u32) -> i32 {
        let ds = self.dstep_start;
        if bits & D_ATOM != 0 {
            self.dstep_start = -1;
        }
        ds
    }

    /// Number an `atomic`/`d_step`/`{…}` block's BODY as its own sequence and run
    /// `make_atomic` (for `bits & ATOM`), returning the body sequence — WITHOUT creating
    /// the enclosing wrapper element. Split out of [`Builder::build_wrapper`] so an
    /// `unless` whose normal body is a DIRECT `atomic`/`d_step` can reproduce C's
    /// `do_unless` numbering SPLIT: the body is numbered at parse (before the escape),
    /// but the wrapper element is created later, in `do_unless`, AFTER the escape
    /// (flow.c:267-269). Callers that don't split (`build_wrapper`) create the wrapper
    /// immediately via [`Builder::wrapper_el`].
    fn build_wrapper_body(
        &mut self,
        body: &AstSeq,
        end_line: u32,
        end_file: Option<String>,
        bits: u32,
    ) -> SeqId {
        // C's `rem_Seq` (flow.c:52-56), fired from spin.y:723 right after `open_seq(0)` and
        // BEFORE the body is parsed: every node built inside the `d_step` is stamped with
        // the element counter as it stands now, giving this `d_step` a distinct identity.
        if bits & D_ATOM != 0 {
            self.dstep_start = self.unique;
        }
        let mut body_seq = self.build_seq_with_next(body, end_line, end_file);
        // C's `close_seq` nottop: `d_step`=4, `atomic`=3, a plain `{…}` block=5
        // (derived from the wrapper's atomicity bits). W18.
        let nottop = if bits & D_ATOM != 0 {
            4
        } else if bits & ATOM != 0 {
            3
        } else {
            5
        };
        self.check_close_seq(&body_seq, nottop);
        // C `close_seq` (flow.c:216-218) runs `Rjumpslocal` over the just-closed d_step
        // body — AFTER the "label placed incorrectly" test above, which for `nottop == 4`
        // ends in `alldone(1)` and so wins when both apply.
        if nottop == 4 {
            self.check_rjumpslocal(&body_seq);
        }
        // C `close_seq` (flow.c:222) freezes `extent = last` for EVERY sequence,
        // wrapper bodies included; the port only did so for proctype bodies, branch
        // options, and unless operands. The d_step emitter reads a wrapper body's
        // `extent` as the `putCode`/`put_code` recursion boundary — the element after
        // which it emits `goto <successor>` (dstep.c:293/344, port dstep.rs:314/490).
        // Left `None`, that `e == last` check never fires, so a `d_step { {block} stmt }`
        // dropped the `goto S_<stmt>_0;` C keeps before the successor's label
        // (finding 011). `extent` is read only by the d_step emitter and the unless
        // path — never by the sim or merge analysis — so this is codegen-only.
        body_seq.extent = body_seq.last;
        let body_id = self.g.add_seq(body_seq);
        // C `make_atomic`/`walk_atomic` (flow.c:834/1094) for an `atomic`/`d_step`:
        //  1. `walk_atomic` ORs `(ATOM|added)` into each body element AND converts a
        //     NESTED `atomic` wrapper (and, when already inside a d_step, a nested
        //     `d_step`) to NON_ATOMIC — recursing through blocks and if/do options.
        //     CRUCIALLY a nested `d_step` inside a *plain* atomic (added==0) is NOT
        //     descended (C's `case D_STEP: if (added) goto mknonat; break;`,
        //     flow.c:1108-1111): its inner elements keep the `D_ATOM|L_ATOM` their own
        //     `make_atomic` gave them and never acquire the outer `ATOM` bit. Because
        //     `huntele` stops only on `o & ATOM` (pangen1.c:1266), a d_step-inner step
        //     (no ATOM) collapses the if-convergence past the boundary to the loop head,
        //     keeping that `.(goto)` join a `merge_single` — the finding-010δ/013c fix.
        //     The status-OR and the kind conversion therefore MUST share ONE recursion
        //     so both honour that non-descent (the old flat `els[start..]` OR set ATOM
        //     on the d_step-inner elements, so the port stopped `huntele` early and
        //     over-merged the join).
        //  2. `make_atomic` marks the DEEPEST last step (descending through
        //     wrapper-last elements) as the atomicity boundary: clear ATOM, set L_ATOM.
        if bits & ATOM != 0 {
            let in_dstep = bits & D_ATOM != 0;
            self.walk_atomic(body_id, bits, in_dstep);
            if let Some(last) = self.deepest_last(body_id) {
                self.g.els[last].status &= !ATOM;
                self.g.els[last].status |= L_ATOM;
            }
        }
        body_id
    }

    /// Create the wrapper element (`new_el(ATOMIC/D_STEP/NON_ATOMIC)`) for an
    /// already-built body, stamped with `line`/`file` (C's `new_el(No)` uses the
    /// wrapper node's own `->ln`/`->fn`). Returns the element WITHOUT appending it.
    fn wrapper_el(
        &mut self,
        kind: SeqKind,
        body_id: SeqId,
        line: u32,
        file: Option<String>,
    ) -> ElId {
        self.cur_line = line;
        self.cur_file = file;
        self.new_el(ElNode::Seq {
            kind,
            body: body_id,
        })
    }

    /// C `walk_atomic` (flow.c:1094): a faithful single-pass port that, for each
    /// element of the sequence, ORs `bits` (`ATOM|added`) into its status AND rewrites
    /// nested wrapper KINDs. A nested `atomic` (or a nested `d_step` when already inside
    /// a d_step, `in_dstep`) is converted to `Block` (NON_ATOMIC) and descended
    /// (`mknonat`); a `d_step` inside a plain `atomic` keeps its kind and is **not
    /// descended** (C's `case D_STEP: … break;`, flow.c:1108-1111) — so its inner
    /// elements never acquire the outer `ATOM` bit (they keep the `D_ATOM|L_ATOM` from
    /// their own `make_atomic`). The walk recurses through `Block` wrappers and if/do
    /// options (and `unless` operands), matching C's `f->n->sl` / `f->sub` recursion.
    /// Setting status and converting kinds in ONE recursion is what makes the
    /// non-descent apply to the status bits too (finding 010δ/013c).
    fn walk_atomic(&mut self, seq_id: SeqId, bits: u32, in_dstep: bool) {
        let mut cur = self.g.seq(seq_id).frst;
        let last = self.g.seq(seq_id).last;
        while let Some(eid) = cur {
            // C: `f->status |= (ATOM|added)` (flow.c:1101) — set on THIS element (the
            // wrapper included) before deciding whether to descend into its body.
            self.g.els[eid].status |= bits;
            match self.g.els[eid].node.clone() {
                ElNode::Seq { kind, body } => match kind {
                    SeqKind::Atomic => {
                        self.g.els[eid].node = ElNode::Seq {
                            kind: SeqKind::Block,
                            body,
                        };
                        self.walk_atomic(body, bits, in_dstep);
                    }
                    SeqKind::DStep => {
                        if in_dstep {
                            self.g.els[eid].node = ElNode::Seq {
                                kind: SeqKind::Block,
                                body,
                            };
                            self.walk_atomic(body, bits, in_dstep);
                        }
                        // d_step inside a plain atomic: wrapper keeps ATOM, body NOT
                        // descended (C break) — inner elements keep D_ATOM|L_ATOM only.
                    }
                    SeqKind::Block => self.walk_atomic(body, bits, in_dstep),
                },
                ElNode::Branch { options, .. } => {
                    for o in options {
                        self.walk_atomic(o, bits, in_dstep);
                    }
                }
                ElNode::Unless { normal, escape } => {
                    self.walk_atomic(normal, bits, in_dstep);
                    self.walk_atomic(escape, bits, in_dstep);
                }
                _ => {}
            }
            if Some(eid) == last {
                break;
            }
            cur = self.g.els[eid].nxt;
        }
    }

    /// C `make_atomic`'s re-descend (flow.c:838-848): the atomicity boundary is the
    /// DEEPEST last step — follow the last element into a `Block`/(post-conversion)
    /// wrapper body or an `unless` normal operand until a non-wrapper is reached. A
    /// branch/leaf/`d_step` last step is the boundary itself (C's `default`).
    fn deepest_last(&self, seq_id: SeqId) -> Option<ElId> {
        let last = self.g.seq(seq_id).last?;
        match &self.g.els[last].node {
            ElNode::Seq {
                kind: SeqKind::Atomic | SeqKind::Block,
                body,
            } => self.deepest_last(*body).or(Some(last)),
            ElNode::Unless { normal, .. } => self.deepest_last(*normal).or(Some(last)),
            _ => Some(last),
        }
    }

    /// Resolve `goto`/`break` targets for elements `start..` against the labels
    /// collected while building the current proctype (`fix_dest`).
    fn resolve_gotos(&mut self, start: usize) {
        let labels = self.labels.clone();
        for el in self.g.els.iter_mut().skip(start) {
            if let ElNode::Goto { label, target } = &mut el.node {
                if target.is_none() {
                    *target = labels.get(label).copied();
                }
            }
        }
        // C's `get_lab(n, 1)` (flow.c:688) fatals on a `goto` whose label was never
        // defined in the proctype. After resolution, a still-unresolved goto to a
        // USER label is exactly that undefined-label case: generated break targets
        // are the only other `Goto` nodes and they carry a `:b<n>` label (always
        // resolved; a `break` outside a loop leaves an empty label — a separate
        // corner), so a non-empty label not starting with `:` that stayed `None` is
        // a user `goto` to a missing label. C fatals at the first `get_lab` during
        // codegen, which walks the `ready` list built LIFO by `mk_rdy` (sched.c:98);
        // proctype bodies are built here in SOURCE order, so OVERWRITE with each
        // body's first bad goto — the LAST-declared body with one wins, matching C's
        // "last-declared reported first". `generate` → `Err(Error::Fatal)`, the
        // simulator → `spin: <file>:<line>, Error: undefined label X`. §3.10 / M7.5c.
        // ANY parse-time fatal outranks this one: C's parser has already reached
        // `alldone(1)` by the time `ana_src`/`gensrc` would resolve the label. (Originally
        // guarded on `break_fatal` alone; every [`FatalStage::Parse`] fatal has the same
        // precedence, so the guard is the stage itself.)
        if self.g.fatal.is_some() && self.g.fatal_stage == FatalStage::Parse {
            return;
        }
        for el in self.g.els.iter().skip(start) {
            if let ElNode::Goto {
                label,
                target: None,
            } = &el.node
            {
                if !label.is_empty() && !label.starts_with(':') {
                    self.g.fatal = Some(Fatal::NonFatal {
                        line: el.line,
                        msg: format!("undefined label {label}"),
                    });
                    self.g.fatal_stage = FatalStage::AnaSrc;
                    break;
                }
            }
        }
    }
}

/// An accept/end/progress label (`has_lab(e, 1|2|4)`, flow.c:701-703): the special
/// labels that must mark a real state, so a `goto` carrying one gets a preceding skip.
///
/// BOUNDED GAP (codex review): C `mov_lab` moves exactly ONE label (the first labtab
/// match) to the skip; on a STACKED special goto (`accept: progress: goto X`) the
/// other special label stays on the goto. Here every stacked label resolves to the
/// skip, so the two markers land on one state instead of two. No corpus model stacks
/// special labels on a goto; a faithful fix would thread labtab order + single-move
/// through the recursive label build.
fn is_special_label(name: &str) -> bool {
    name.starts_with("accept") || name.starts_with("end") || name.starts_with("progress")
}

/// Peel a (possibly stacked) label chain off an `unless` NORMAL operand and report
/// whether what it labels is a direct `if`/`do` — C's `colons` walks the whole `':'`
/// chain down to one statement node (flow.c:580-592) and `new_el` turns an `IF`/`DO`
/// into `if_seq` (flow.c:565), which is the split `build_unless` needs. Returns the
/// label names OUTERMOST-first, the branch kind and options, the construct's close
/// line/file, and the innermost label's line/file. `None` for anything else (including
/// `for`/`select`, whose `for_setup` `add_seq`s its init into the ENCLOSING sequence at
/// parse — a different split the port does not model; that shape diverges with or
/// without a label and is tracked as a pre-existing `for`/`select`-in-`unless` gap).
#[allow(clippy::type_complexity)]
fn peel_labels(
    s: &Stmt,
) -> Option<(
    Vec<String>,
    BranchKind,
    Vec<AstSeq>,
    u32,
    Option<String>,
    u32,
    Option<String>,
)> {
    let mut names = Vec::new();
    let (mut cur, mut line, mut file) = (s, 0u32, None);
    while let Stmt::Label {
        name,
        body: Some(inner),
        body_line,
        body_file,
    } = cur
    {
        names.push(name.clone());
        line = *body_line;
        file = body_file.clone();
        cur = inner;
    }
    if names.is_empty() {
        return None;
    }
    let (kind, opts, end_line, end_file) = match cur {
        Stmt::Do(o, l, f) => (BranchKind::Do, o.clone(), *l, f.clone()),
        Stmt::If(o, l, f) => (BranchKind::If, o.clone(), *l, f.clone()),
        _ => return None,
    };
    Some((names, kind, opts, end_line, end_file, line, file))
}

/// A `skip` statement (`true` guard), used for bare labels.
fn skip_stmt() -> Stmt {
    Stmt::Expr(Box::new(spin_ast::Expr::Const(1)))
}
