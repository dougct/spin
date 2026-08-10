//! Runtime state model — the data the simulator mutates as it runs: the variable
//! store, the channel table, and the process table (`RunList`).
//!
//! This Stage-C layer defines the structures and their *initialization* (global
//! variables, channels, and the initial active processes). Statement execution
//! that mutates them is Stage E.

use std::collections::HashMap;

use spin_ast::{ChanInit, Decl, Expr, Init, Program, Sequence, StepKind, Stmt, TypeSpec, Unit};
use spin_flow::{ElId, FlowGraph, ProcKind, SeqId};
use spin_sym::{cast_val, MTYPE, STRUCT};

use crate::rng::Rng;

/// Type/kind code for a parsed type spec (`User` typedefs are `STRUCT`).
fn type_code_of(ts: &TypeSpec) -> (i32, Option<String>) {
    match ts {
        TypeSpec::Builtin { code, .. } => (*code, None),
        TypeSpec::User(name) => (STRUCT, Some(name.clone())),
    }
}

/// A storage cell for one scalar or array variable (C's `Symbol.val[]` plus the
/// type info needed to mask writes).
#[derive(Debug, Clone)]
pub struct Cell {
    pub type_code: i32,
    pub nbits: i32,
    /// `nel` slots; scalars have one.
    pub vals: Vec<i32>,
    /// For a `chan x = [n] of {..}` variable: its initializer. Channels are
    /// created **lazily on first access** (`vars.c::checkvar`), so the qid order
    /// matches the oracle's (access order, not declaration order).
    pub chan_init: Option<ChanInit>,
    /// C's `Symbol.setat` (sched.c:1033): the scheduler depth at which this variable
    /// was last written. The `-g`/`-l` per-step dumps (vars.c:263/277/357) show a scalar
    /// variable only when `setat == depth` (changed this step) unless `-w` forces all.
    /// Starts at 0 (the initial value's "depth"), so a never-written global is not shown
    /// per-step. [E3 part 2b]
    pub setat: i32,
}

impl Cell {
    /// A cell of `nel` slots, all zero.
    pub fn new(type_code: i32, nbits: i32, nel: i32) -> Self {
        Cell {
            type_code,
            nbits,
            vals: vec![0; nel.max(1) as usize],
            chan_init: None,
            setat: 0,
        }
    }

    /// Read slot `idx`.
    pub fn get(&self, idx: usize) -> i32 {
        self.vals[idx]
    }

    /// Write slot `idx`, masking to the cell's width (`cast_val`); returns
    /// whether the value was truncated.
    pub fn set(&mut self, idx: usize, v: i32) -> bool {
        let (masked, trunc) = cast_val(self.type_code, v, self.nbits);
        self.vals[idx] = masked;
        trunc
    }
}

/// A channel instance (`Queue`). `nslots == 0` is a rendezvous channel.
#[derive(Debug, Clone)]
pub struct Channel {
    /// 1-based id; a `chan` variable stores this value (0 = uninitialized).
    pub qid: i32,
    pub nslots: i32,
    /// Per-field type codes (widths), in order.
    pub fields: Vec<i32>,
    /// For `STRUCT` fields, the typedef name.
    pub field_user_types: Vec<Option<String>>,
    /// Per-field mtype list name, for `mtype`-typed fields.
    pub field_mtypes: Vec<Option<String>>,
    /// Queued messages, each a row of field values (FIFO).
    pub contents: Vec<Vec<i32>>,
}

impl Channel {
    pub fn len(&self) -> usize {
        self.contents.len()
    }
    pub fn is_empty(&self) -> bool {
        self.contents.is_empty()
    }
    pub fn is_full(&self) -> bool {
        self.nslots > 0 && self.contents.len() as i32 >= self.nslots
    }
    pub fn is_rendezvous(&self) -> bool {
        self.nslots == 0
    }
}

/// A per-proctype template used to instantiate processes at `run` time: the
/// local-variable cells (with constant initializers) and the ordered parameter
/// names (bound positionally from `run` arguments).
#[derive(Debug, Clone, Default)]
pub struct ProcTemplate {
    pub locals: HashMap<String, Cell>,
    pub params: Vec<String>,
    /// Scalar local initializers `x = expr` (e.g. `me = _pid+1`), evaluated in
    /// the new process's context at startup (`setlocals`). Declaration order.
    pub inits: Vec<(String, Expr)>,
    /// Names of local channels declared WITH an initializer (`chan c = [n] of {…}`),
    /// in DECLARATION order — the order their queues must be created at process startup
    /// (`eval_proc_inits`, C's `setlocals` iterating `all_names`, sched.c:73). Kept
    /// separately because `locals` is a `HashMap` (arbitrary iteration order), which would
    /// otherwise assign qids in hash order — invisible in the default sim (locals are never
    /// dumped) but wrong in a `-s`/`-r` `queue N` display. [E3 2c]
    pub chan_order: Vec<String>,
}

/// A running process instance (`RunList`).
#[derive(Debug, Clone)]
pub struct Process {
    /// Display name (`P`, `:init:`, `:never:`).
    pub name: String,
    /// Symbol-table context for local-variable lookup.
    pub context: String,
    /// Proctype ordinal (`tn`).
    pub tn: i32,
    pub pid: i32,
    pub priority: i64,
    pub provided: Option<Expr>,
    /// Current control element (program counter); `None` once terminated.
    pub pc: Option<ElId>,
    /// Body sequence id (for huntele/start).
    pub body: SeqId,
    /// Local variable store.
    pub locals: HashMap<String, Cell>,
}

/// The whole simulator runtime state.
pub struct Runtime {
    pub globals: HashMap<String, Cell>,
    pub channels: Vec<Channel>,
    pub procs: Vec<Process>,
    /// Live process indices in C `run_lst` order (newest-first); the scheduler
    /// walks this and removes a process when it terminates.
    pub run_lst: Vec<usize>,
    /// Per-proctype instantiation templates, indexed by flow `ProcEntry` index
    /// (a process's `tn`). Used by `run`/`enable`.
    pub templates: Vec<ProcTemplate>,
    pub rng: Rng,
    /// Step counter (`depth`).
    pub depth: i32,
    /// Total processes ever created (`nproc`).
    pub nproc: i32,
    /// Processes that have terminated (`nstop`).
    pub nstop: i32,
    /// Timeout flag (`Tval`).
    pub tval: i32,
    /// Sum of live process priorities (`Priority_Sum`).
    pub priority_sum: i64,
    /// The model uses priority features (`has_priority`): priority scheduling
    /// switches from weighted random choice to highest-enabled priority.
    pub has_priority: bool,
    /// Scalar global initializers `x = expr` that are not plain integer constants
    /// (e.g. `mtype mutex = free`): evaluated once at run start in the global
    /// context, since `Runtime::new` has no symbol table to resolve mtype names.
    pub global_inits: Vec<(String, Expr)>,
}

impl Runtime {
    /// Initialize the runtime from a parsed program + its flow graph: create
    /// global variables and channels, then instantiate the initial active
    /// processes (active proctypes in declaration order, then `init`), assigning
    /// pids from 0 (`runnable`/`announce` order, validated against `spin -p`).
    pub fn new(prog: &Program, flow: &FlowGraph, seed: u32) -> Self {
        let mut rt = Runtime {
            globals: HashMap::new(),
            channels: Vec::new(),
            procs: Vec::new(),
            run_lst: Vec::new(),
            templates: Vec::new(),
            rng: Rng::new(seed),
            depth: 0,
            nproc: 0,
            nstop: 0,
            tval: 0,
            priority_sum: 0,
            has_priority: has_priority(prog, flow),
            global_inits: Vec::new(),
        };

        // Global variables and channels, in declaration order.
        for unit in &prog.0 {
            if let Unit::Decl(d) = unit {
                rt.add_decl_globals(d);
            }
        }

        // Per-proctype instantiation templates (local cells + param names).
        rt.templates = flow
            .procs
            .iter()
            .map(|pe| {
                let mut locals = local_cells(prog, &pe.name, pe.kind);
                // Synthetic `for (x in …)` counter temps introduced by flow
                // lowering: register them as plain INT locals.
                for name in &pe.synth_locals {
                    locals
                        .entry(name.clone())
                        .or_insert_with(|| Cell::new(spin_sym::INT, 0, 1));
                }
                ProcTemplate {
                    locals,
                    params: proc_params(prog, &pe.name, pe.kind),
                    inits: proc_local_inits(prog, &pe.name, pe.kind),
                    chan_order: local_chan_order(prog, &pe.name, pe.kind),
                }
            })
            .collect();

        // Initial processes: each ProcEntry with active>0, `active` instances
        // each, in declaration order. (`init` has active=1; never claims are not
        // started in random simulation.)
        for (tn, pe) in flow.procs.iter().enumerate() {
            for _ in 0..pe.active {
                let pid = rt.nproc;
                let locals = rt.templates[tn].locals.clone();
                rt.procs.push(Process {
                    name: pe.name.clone(),
                    context: pe.name.clone(),
                    tn: tn as i32,
                    pid,
                    priority: pe.priority,
                    provided: pe.provided.clone(),
                    pc: pe.active_start.or(flow.seqs[pe.body].frst),
                    body: pe.body,
                    locals,
                });
                rt.nproc += 1;
                rt.priority_sum += pe.priority;
            }
        }

        // C `run_lst` is newest-first (each `runnable` prepends): reverse of
        // creation order.
        rt.run_lst = (0..rt.procs.len()).rev().collect();

        rt
    }

    /// Look up the channel a `chan`-typed value refers to (1-based qid).
    pub fn channel(&self, qid: i32) -> Option<&Channel> {
        if qid <= 0 {
            return None;
        }
        self.channels.get((qid - 1) as usize)
    }
    pub fn channel_mut(&mut self, qid: i32) -> Option<&mut Channel> {
        if qid <= 0 {
            return None;
        }
        self.channels.get_mut((qid - 1) as usize)
    }

    /// Create global cells (and channels) for one global declaration.
    fn add_decl_globals(&mut self, d: &Decl) {
        let (code, _user) = type_code_of(&d.typ);
        for v in &d.vars {
            let nel = array_len(v.array.as_deref());
            let nbits = v.width.unwrap_or(0) as i32;
            let mut cell = Cell::new(code, nbits, nel);

            match &v.init {
                Some(Init::Scalar(e)) => {
                    if let Some(n) = spin_ast::fold_const(e) {
                        cell.set(0, n);
                    } else {
                        // mtype names / expressions: evaluated at run start.
                        self.global_inits.push((v.name.clone(), (**e).clone()));
                    }
                }
                Some(Init::Array(vals)) => {
                    for (i, n) in vals.iter().enumerate() {
                        if i < cell.vals.len() {
                            cell.set(i, *n as i32);
                        }
                    }
                }
                Some(Init::Chan(ci)) => {
                    // Defer channel creation to first access (`checkvar`).
                    cell.chan_init = Some(ci.clone());
                }
                None => {}
            }
            self.globals.insert(v.name.clone(), cell);
        }
    }

    /// Allocate a channel from a `[len] of { fields }` initializer; returns its
    /// 1-based qid.
    pub(crate) fn make_channel(&mut self, ci: &ChanInit) -> i32 {
        let nslots = spin_ast::fold_const(&ci.len).unwrap_or(0);
        let mut fields = Vec::new();
        let mut field_user_types = Vec::new();
        let mut field_mtypes = Vec::new();
        for ts in &ci.msg {
            let (code, user) = type_code_of(ts);
            fields.push(code);
            field_user_types.push(user);
            field_mtypes.push(if code == MTYPE {
                Some(mtype_list_of(ts).unwrap_or_else(|| "_unnamed_".into()))
            } else {
                None
            });
        }
        let qid = self.channels.len() as i32 + 1;
        self.channels.push(Channel {
            qid,
            nslots,
            fields,
            field_user_types,
            field_mtypes,
            contents: Vec::new(),
        });
        qid
    }
}

/// Collect local-variable cells for a process of the given context, walking the
/// matching proctype/init/never body's declarations (including nested blocks).
fn local_cells(prog: &Program, context: &str, kind: ProcKind) -> HashMap<String, Cell> {
    let mut cells = HashMap::new();
    let body = find_body(prog, context, kind);
    if let Some(body) = body {
        collect_decl_cells(body, &mut cells);
    }
    // Parameters are also locals (set by `run` args at launch; default 0 here).
    if kind == ProcKind::Proctype {
        if let Some(Unit::Proc(p)) = prog
            .0
            .iter()
            .find(|u| matches!(u, Unit::Proc(p) if p.name == context))
        {
            for d in &p.params {
                add_decl_cells(d, &mut cells);
            }
        }
    }
    cells
}

/// Scalar local initializers `x = expr` of a process body (recursing into
/// nested blocks), evaluated per instance at startup.
fn proc_local_inits(prog: &Program, context: &str, kind: ProcKind) -> Vec<(String, Expr)> {
    let mut out = Vec::new();
    if let Some(body) = find_body(prog, context, kind) {
        collect_inits(body, &mut out);
    }
    out
}

/// The names of local channels declared with an initializer (`chan c = [n] of {…}`), in
/// DECLARATION order (recursing into nested blocks the same way `collect_decl_cells` does).
/// Drives eager queue creation at process startup in the correct order (C `setlocals`).
fn local_chan_order(prog: &Program, context: &str, kind: ProcKind) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(body) = find_body(prog, context, kind) {
        collect_chan_order(body, &mut out);
    }
    out
}

fn collect_chan_order(seq: &Sequence, out: &mut Vec<String>) {
    for step in &seq.0 {
        match &step.kind {
            StepKind::Decl(d) => {
                for v in &d.vars {
                    if matches!(v.init, Some(Init::Chan(_))) {
                        out.push(v.name.clone());
                    }
                }
            }
            StepKind::Stmt(s) => collect_stmt_chan_order(s, out),
            StepKind::Xu { .. } => {}
        }
    }
}

fn collect_stmt_chan_order(s: &Stmt, out: &mut Vec<String>) {
    match s {
        Stmt::If(opts, _, _) | Stmt::Do(opts, _, _) => {
            opts.iter().for_each(|o| collect_chan_order(o, out))
        }
        Stmt::Atomic(b, _, _)
        | Stmt::DStep(b, _, _)
        | Stmt::Block(b, _, _)
        | Stmt::For { body: b, .. } => collect_chan_order(b, out),
        Stmt::Unless { body, escape } => {
            collect_stmt_chan_order(body, out);
            collect_stmt_chan_order(escape, out);
        }
        Stmt::Label {
            body: Some(inner), ..
        } => collect_stmt_chan_order(inner, out),
        _ => {}
    }
}

fn collect_inits(seq: &Sequence, out: &mut Vec<(String, Expr)>) {
    for step in &seq.0 {
        match &step.kind {
            StepKind::Decl(d) => {
                for v in &d.vars {
                    if let Some(Init::Scalar(e)) = &v.init {
                        out.push((v.name.clone(), (**e).clone()));
                    }
                }
            }
            StepKind::Stmt(s) => collect_stmt_inits(s, out),
            StepKind::Xu { .. } => {}
        }
    }
}

fn collect_stmt_inits(s: &Stmt, out: &mut Vec<(String, Expr)>) {
    match s {
        Stmt::If(opts, _, _) | Stmt::Do(opts, _, _) => {
            opts.iter().for_each(|o| collect_inits(o, out))
        }
        Stmt::Atomic(b, _, _)
        | Stmt::DStep(b, _, _)
        | Stmt::Block(b, _, _)
        | Stmt::For { body: b, .. } => collect_inits(b, out),
        Stmt::Unless { body, escape } => {
            collect_stmt_inits(body, out);
            collect_stmt_inits(escape, out);
        }
        Stmt::Label {
            body: Some(inner), ..
        } => collect_stmt_inits(inner, out),
        _ => {}
    }
}

/// The ordered parameter names of a proctype (empty for init/never).
fn proc_params(prog: &Program, context: &str, kind: ProcKind) -> Vec<String> {
    if kind != ProcKind::Proctype {
        return Vec::new();
    }
    let mut names = Vec::new();
    if let Some(Unit::Proc(p)) = prog
        .0
        .iter()
        .find(|u| matches!(u, Unit::Proc(p) if p.name == context))
    {
        for d in &p.params {
            for v in &d.vars {
                names.push(v.name.clone());
            }
        }
    }
    names
}

/// Find the body sequence for a process context.
fn find_body<'a>(prog: &'a Program, context: &str, kind: ProcKind) -> Option<&'a Sequence> {
    for unit in &prog.0 {
        match (kind, unit) {
            (ProcKind::Proctype, Unit::Proc(p)) if p.name == context => return Some(&p.body),
            (ProcKind::Init, Unit::Init(i)) => return Some(&i.body),
            (ProcKind::Never, Unit::Never(n)) if n.name == context => return Some(&n.body),
            _ => {}
        }
    }
    None
}

/// Walk a sequence collecting declaration cells (recursing into control flow).
fn collect_decl_cells(seq: &Sequence, out: &mut HashMap<String, Cell>) {
    for step in &seq.0 {
        match &step.kind {
            StepKind::Decl(d) => add_decl_cells(d, out),
            StepKind::Stmt(s) => collect_stmt_decl_cells(s, out),
            StepKind::Xu { .. } => {}
        }
    }
}

fn collect_stmt_decl_cells(s: &Stmt, out: &mut HashMap<String, Cell>) {
    match s {
        Stmt::If(opts, _, _) | Stmt::Do(opts, _, _) => {
            opts.iter().for_each(|o| collect_decl_cells(o, out))
        }
        Stmt::Atomic(b, _, _)
        | Stmt::DStep(b, _, _)
        | Stmt::Block(b, _, _)
        | Stmt::For { body: b, .. } => collect_decl_cells(b, out),
        Stmt::Unless { body, escape } => {
            collect_stmt_decl_cells(body, out);
            collect_stmt_decl_cells(escape, out);
        }
        Stmt::Label {
            body: Some(inner), ..
        } => collect_stmt_decl_cells(inner, out),
        _ => {}
    }
}

/// Create cells for one declaration (a local), applying constant initializers.
fn add_decl_cells(d: &Decl, out: &mut HashMap<String, Cell>) {
    let (code, _user) = type_code_of(&d.typ);
    for v in &d.vars {
        let nel = array_len(v.array.as_deref());
        let nbits = v.width.unwrap_or(0) as i32;
        let mut cell = Cell::new(code, nbits, nel);
        match &v.init {
            Some(Init::Scalar(e)) => {
                if let Some(n) = spin_ast::fold_const(e) {
                    cell.set(0, n);
                }
            }
            // Unlike globals, local channels are materialized eagerly at
            // process startup (`eval_proc_inits`, mirroring C `setlocals`); the
            // initializer is stashed here and consumed there.
            Some(Init::Chan(ci)) => cell.chan_init = Some(ci.clone()),
            _ => {}
        }
        out.insert(v.name.clone(), cell);
    }
}

/// Fold a literal array length; default 1 (sized later when non-literal).
fn array_len(arr: Option<&Expr>) -> i32 {
    match arr {
        Some(e) => spin_ast::fold_const(e).unwrap_or(1),
        None => 1,
    }
}

/// The mtype list name a type spec carries, if it is `mtype`/`mtype:foo`.
fn mtype_list_of(ts: &TypeSpec) -> Option<String> {
    match ts {
        TypeSpec::Builtin { code, subtype } if *code == MTYPE => {
            Some(subtype.clone().unwrap_or_else(|| "_unnamed_".into()))
        }
        _ => None,
    }
}

/// C's `has_priority` counter, which `runnable` reads to decide whether to append
/// ` priority %d` to its `Starting %s with pid %d` line (sched.c:52-56) and `pickproc`
/// reads to switch scheduling policy (sched.c:440).
///
/// It is a PARSE-TIME counter, bumped from the grammar and the lexer, never from
/// `runnable`: `Opt_priority` on a proctype/init header or a `run` (spin.y:876),
/// `get_priority(x)` (spin.y:842), and a lexed `_priority` (spinlex.c:1849). So the
/// header case keys on the CLAUSE, not on the resulting weight — a passive `proctype P()
/// priority 3` counts even though `runnable` is never called for it, and so does
/// `priority 1`, whose weight is indistinguishable from the default.
///
/// Reading the FLOW weight instead (`p.priority != 1`) is what lost both of those: the
/// weight for a passive proctype is the codegen default 1 (see `spin_flow`'s
/// `ProcEntry::priority`), so `proctype P() priority 3 { … } init { run P() }` printed
/// `Starting P with pid 1` where C prints `Starting P with pid 1 priority 1`. (PD-J)
///
/// `Program.3` — the inline call sites' ACTUALS — has to be scanned too, and separately
/// from the bodies: C counts the clause as it parses the actual, so
/// `inline ignore(x){skip} … ignore(run Q() priority 0)` counts even though the expanded
/// body discarded the argument and no body walk can ever see it (W20). This mirrors
/// `spin_pangen`'s `scan_inline_actuals`, which does the same for the generator's
/// `HAS_PRIORITY`. (B4)
fn has_priority(prog: &Program, _flow: &FlowGraph) -> bool {
    prog.0.iter().any(|u| match u {
        Unit::Proc(p) => p.priority.is_some() || p.body.0.iter().any(step_has_priority),
        Unit::Init(i) => i.priority.is_some() || i.body.0.iter().any(step_has_priority),
        Unit::Never(n) => n.body.0.iter().any(step_has_priority),
        _ => false,
    }) || prog
        .3
        .iter()
        .any(|(_ctx, actuals)| actuals.iter().any(expr_has_priority))
}

fn step_has_priority(step: &spin_ast::Step) -> bool {
    match &step.kind {
        StepKind::Decl(d) => d.vars.iter().any(|v| {
            v.init.as_ref().is_some_and(|i| match i {
                Init::Scalar(e) => expr_has_priority(e),
                Init::Array(_) | Init::Chan(_) => false,
            })
        }),
        StepKind::Stmt(s) => stmt_has_priority(s),
        StepKind::Xu { .. } => false,
    }
}

fn stmt_has_priority(s: &Stmt) -> bool {
    match s {
        Stmt::SetPriority(_, _) => true,
        Stmt::Assign(v, e) => v.name == "_priority" || expr_has_priority(e),
        Stmt::Incr(v) | Stmt::Decr(v) => v.name == "_priority",
        Stmt::Send { args, .. } => args.iter().any(expr_has_priority),
        Stmt::Recv { args, .. } => args.iter().any(recvarg_has_priority),
        Stmt::Assert(e) | Stmt::Printm(e) | Stmt::Expr(e) => expr_has_priority(e),
        Stmt::Print { args, .. } => args.iter().any(expr_has_priority),
        Stmt::If(opts, _, _) | Stmt::Do(opts, _, _) => {
            opts.iter().any(|seq| seq.0.iter().any(step_has_priority))
        }
        Stmt::Atomic(seq, _, _)
        | Stmt::DStep(seq, _, _)
        | Stmt::Block(seq, _, _)
        | Stmt::For { body: seq, .. } => seq.0.iter().any(step_has_priority),
        Stmt::Unless { body, escape } => stmt_has_priority(body) || stmt_has_priority(escape),
        Stmt::Label { body, .. } => body.as_deref().is_some_and(stmt_has_priority),
        Stmt::Select { from, to, .. } => expr_has_priority(from) || expr_has_priority(to),
        _ => false,
    }
}

fn expr_has_priority(e: &Expr) -> bool {
    match e {
        Expr::Var(v) => v.name == "_priority",
        Expr::GetPriority(_) => true,
        // `Opt_priority` bumps `has_priority` on the clause's PRESENCE (spin.y:876), so
        // `run X() priority 0` counts exactly like `run X() priority 3`. (B4)
        Expr::Run { args, priority, .. } => {
            priority.is_some() || args.iter().any(expr_has_priority)
        }
        Expr::Bin(_, l, r) => expr_has_priority(l) || expr_has_priority(r),
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) => expr_has_priority(x),
        Expr::Cond(c, t, f) => expr_has_priority(c) || expr_has_priority(t) || expr_has_priority(f),
        Expr::Len(v) | Expr::Probe(_, v) => v.name == "_priority",
        Expr::Recv { args, .. } => args.iter().any(recvarg_has_priority),
        Expr::RemoteLabel { index, .. } => index.as_deref().is_some_and(expr_has_priority),
        Expr::RemoteVar {
            index, var_index, ..
        } => {
            index.as_deref().is_some_and(expr_has_priority)
                || var_index.as_deref().is_some_and(expr_has_priority)
        }
        _ => false,
    }
}

/// Does a receive argument read/bind `_priority`? (`?<…>`/`?` arg form.)
fn recvarg_has_priority(a: &spin_ast::RecvArg) -> bool {
    match a {
        spin_ast::RecvArg::Eval(e) => expr_has_priority(e),
        spin_ast::RecvArg::EvalList(es) => es.iter().any(expr_has_priority),
        spin_ast::RecvArg::Var(v) => v.name == "_priority",
        spin_ast::RecvArg::Const(_) => false,
    }
}
