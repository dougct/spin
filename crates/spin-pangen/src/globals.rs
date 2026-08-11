//! `has_global` (`Src/pangen2.c:2267`) + the per-model run metadata `fproc`
//! (`pangen2.c:124`) and `Npars` (`Src/sched.c:105`), used by the Stage E walker.
//!
//! `has_global` decides a transition's `settr` "global reference" flag (the `g`
//! argument): 1 when the statement touches a global variable (or is one of the
//! unconditionally-global primitives), so the partial-order reduction treats the
//! transition as global. `ProcMeta` supplies the proctype index and the
//! parameter-padding count a `run` needs to emit `addproc(...)`.

use std::collections::{HashMap, HashSet};

use spin_ast::{
    Expr, ForRange, Init, Proctype, Program, RecvArg, Sequence, StepKind, Stmt, TypeSpec, Unit,
    VarDecl, VarRef, Vis,
};
use spin_flow::{ElNode, FlowGraph};
use spin_sym::{SymbolTable, BIT, BYTE, CHAN, INT, MTYPE, SHORT, UNSIGNED};

// XU exclusive-channel bits (`Src/spin.h:236-238`). A channel named in `xr ch`
// gets `XR`, `xs ch` gets `XS`; `XX` (set only when a never claim polls the
// channel's status, `main.c:1389`) overrides exclusivity. Stored OR-accumulated
// per channel symbol (`setonexu`, `sym.c:318`).
const XR: u8 = 1;
const XS: u8 = 2;
const XX: u8 = 4;

/// `setxus`/`setonexu` (sym.c:318-355): OR the XR/XS bit into every channel named by
/// an `xr`/`xs` statement, anywhere in a body — top-level or nested (`atomic`, `if`/`do`
/// option, `unless`, `for`, label). C fires this wherever the `xr`/`xs` statement parses,
/// in any process (proctype/init/never/trace), so scan them all recursively.
fn scan_xu_seq(
    syms: &SymbolTable,
    ctx: &str,
    seq: &Sequence,
    chan_xu: &mut HashMap<(Option<String>, String), u8>,
) {
    for step in &seq.0 {
        match &step.kind {
            StepKind::Xu { is_send, chans } => {
                let bit = if *is_send { XS } else { XR };
                for c in chans {
                    if let Some(sym) = syms.lookup(Some(ctx), &c.name) {
                        *chan_xu
                            .entry((sym.context.clone(), sym.name.clone()))
                            .or_insert(0) |= bit;
                    }
                }
            }
            StepKind::Stmt(s) => scan_xu_stmt(syms, ctx, s, chan_xu),
            StepKind::Decl(_) => {}
        }
    }
}

fn scan_xu_stmt(
    syms: &SymbolTable,
    ctx: &str,
    s: &Stmt,
    chan_xu: &mut HashMap<(Option<String>, String), u8>,
) {
    match s {
        Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
            opts.iter().for_each(|o| scan_xu_seq(syms, ctx, o, chan_xu))
        }
        Stmt::Atomic(b, ..) | Stmt::DStep(b, ..) | Stmt::Block(b, ..) => {
            scan_xu_seq(syms, ctx, b, chan_xu)
        }
        Stmt::For { body, .. } => scan_xu_seq(syms, ctx, body, chan_xu),
        Stmt::Unless { body, escape } => {
            scan_xu_stmt(syms, ctx, body, chan_xu);
            scan_xu_stmt(syms, ctx, escape, chan_xu);
        }
        Stmt::Label { body: Some(b), .. } => scan_xu_stmt(syms, ctx, b, chan_xu),
        _ => {}
    }
}

/// Per-model run/proctype facts: the declaration-order proctype list (so
/// `fproc(name)` is its index), `Npars` (the max formal-parameter count across
/// all proctypes — what a `run` pads its argument list to), and the set of
/// "unsafe" proctypes (those whose `run X(...)` is a global transition).
pub(crate) struct ProcMeta {
    /// Declaration order (matches `FlowGraph::procs` / C's `p->tn`).
    names: Vec<String>,
    /// `Npars` — `max` parameter count over all proctypes (`sched.c:105`).
    npars: i32,
    /// `proc_is_safe`'s `unsafe` flag (`spin.y:160`): proctypes whose final
    /// `has_ini == 1`, so `has_global(run X)` is 1 (pangen2.c:2253-2260).
    unsafe_procs: HashSet<String>,
    /// Per-channel exclusivity bits (`sym->xu`): keyed by the channel symbol's
    /// identity `(context, name)` so a global tagged across proctypes accumulates
    /// (e.g. snoopy's `grant0` is `xr` in one proctype and `xs` in another).
    chan_xu: HashMap<(Option<String>, String), u8>,
    /// `has_xu` (`pangen2.c:55`): the spec contains any `xr`/`xs` assertion.
    has_xu: bool,
    /// Auto-hidden GLOBAL scalar names (`chanaccess`, sym.c:665-680): a global of
    /// scalar type that is never *read* anywhere. These render without the `now.`
    /// prefix (pangen1.c:855) — bare C scratch globals outside the state vector.
    hidden: HashSet<String>,
    /// `(proctype, label)` → target element `seqno`, from each `ProcEntry.labels`.
    /// C's `find_lab`/`remotelab` (sched.c:1119): resolves a remote label reference
    /// `proc[i]@label` to the target state number.
    label_seqno: HashMap<(String, String), i32>,
}

impl ProcMeta {
    pub(crate) fn build(
        prog: &Program,
        g: &FlowGraph,
        syms: &SymbolTable,
        has_code: bool,
        deadvar: bool,
    ) -> Self {
        let names = g.procs.iter().map(|p| p.name.clone()).collect();
        // Npars = the max EXPANDED formal-parameter count over all proctypes: a struct
        // param counts its scalar leaves (C's Expand_Ok formal expansion, spin.y:135),
        // a scalar param counts 1. A struct with an array field (`struct_leaf_names` →
        // None) is invalid input (C fatals); count it as 1 (the model bails). (§3.7)
        let npars = prog
            .0
            .iter()
            .filter_map(|u| match u {
                Unit::Proc(p) => Some(
                    p.params
                        .iter()
                        .flat_map(|d| {
                            let ut = match &d.typ {
                                TypeSpec::User(t) => Some(t.clone()),
                                _ => None,
                            };
                            d.vars.iter().map(move |v| {
                                ut.as_deref()
                                    .and_then(|t| crate::pang::struct_leaf_names(syms, &v.name, t))
                                    .map_or(1, |l| l.len() as i32)
                            })
                        })
                        .sum::<i32>(),
                ),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        let unsafe_procs = prog
            .0
            .iter()
            .filter_map(|u| match u {
                Unit::Proc(p) if proc_unsafe_flag(p) => Some(p.name.clone()),
                _ => None,
            })
            .collect();
        // `setxus`/`setonexu` (sym.c:318-355): each `xr`/`xs ch` ORs XR/XS into the
        // named channel's `sym->xu`. Tags are top-level in a proctype body in the
        // corpus; key by the resolved symbol identity so a global tagged in two
        // proctypes accumulates. (XX — a never-claim poll, main.c:1386 — is added in a
        // second pass below, after `has_xu` is fixed.)
        let mut chan_xu: HashMap<(Option<String>, String), u8> = HashMap::new();
        for u in &prog.0 {
            let (ctx, body) = match u {
                Unit::Proc(p) => (p.name.as_str(), &p.body),
                Unit::Init(i) => (":init:", &i.body),
                Unit::Never(nv) => (nv.name.as_str(), &nv.body),
                Unit::Trace(t) => (if t.notrace { ":notrace:" } else { ":trace:" }, &t.body),
                _ => continue,
            };
            scan_xu_seq(syms, ctx, body, &mut chan_xu);
        }
        // `has_xu` (sym.c:352) is set ONLY by `xr`/`xs` — compute it now, before the
        // XX pass below, so a claim-only poll does not spuriously turn it on.
        let has_xu = !chan_xu.is_empty();
        // XX (main.c:1386): a channel-status op or receive-poll INSIDE A NEVER CLAIM makes
        // that channel non-exclusive (`sym->xu |= XX`), overriding any xr/xs in has_global.
        // This does not affect `has_xu`. (No corpus model has xr/xs + a claim poll of the
        // same channel, so this is faithfulness-only; verified vs ./Src/spin -a.)
        for u in &prog.0 {
            if let Unit::Never(nv) = u {
                crate::walk::seq_visit(&nv.body, &mut |e| {
                    let chan = match e {
                        Expr::Len(v) | Expr::Probe(_, v) => Some(v),
                        Expr::Recv { chan, .. } => Some(chan),
                        _ => None,
                    };
                    if let Some(v) = chan {
                        if let Some(sym) = syms.lookup(Some(&nv.name), &v.name) {
                            *chan_xu
                                .entry((sym.context.clone(), sym.name.clone()))
                                .or_insert(0) |= XX;
                        }
                    }
                });
            }
        }
        let hidden = hidden_globals(prog, syms, has_code, deadvar, &prog.1);
        // `labtab` (main.c) flattened to (proctype, label) -> target seqno, from the
        // per-proctype label maps `spin_flow` records.
        let mut label_seqno = HashMap::new();
        for p in &g.procs {
            for (label, &elid) in &p.labels {
                label_seqno.insert((p.name.clone(), label.clone()), g.el(elid).seqno);
            }
        }
        ProcMeta {
            names,
            npars,
            unsafe_procs,
            chan_xu,
            has_xu,
            hidden,
            label_seqno,
        }
    }

    /// `find_lab`/`remotelab` (sched.c:1119): the state number of `label` in
    /// proctype `proc`. C `fatal`s ("unknown labelname") when the ref does not
    /// resolve; here we return 0, which would emit `_p==0` for a MALFORMED model.
    /// A malformed remote ref is now rejected up front by [`Self::remote_label_defined`]
    /// (M7.5c), so this only ever sees resolvable refs — the `unwrap_or(0)` is a
    /// defensive fallback.
    pub(crate) fn find_lab(&self, proc: &str, label: &str) -> i32 {
        self.label_seqno
            .get(&(proc.to_string(), label.to_string()))
            .copied()
            .unwrap_or(0)
    }

    /// Whether a remote reference `proc@label` resolves to a real label — C's
    /// `remotelab` (sched.c:1119) searches the proctype's labels and `fatal`s
    /// "unknown labelname" (sched.c:1133) when it does not. Used by `generate` to
    /// REJECT a malformed remote ref (M7.5c) rather than silently emit `_p==0`.
    pub(crate) fn remote_label_defined(&self, proc: &str, label: &str) -> bool {
        self.label_seqno
            .contains_key(&(proc.to_string(), label.to_string()))
    }

    /// `sp->hidden & 1` (pangen1.c:855): is global variable `name` auto-hidden
    /// (write-only, so demoted out of the state vector and rendered bare)?
    pub(crate) fn is_hidden(&self, name: &str) -> bool {
        self.hidden.contains(name)
    }

    /// `has_xu` (`pangen2.c:55`): does the model contain any `xr`/`xs` assertion?
    /// Gates the `q_R_check`/`q_S_check` forward emission (E.3).
    pub(crate) fn has_xu(&self) -> bool {
        self.has_xu
    }

    /// The channel's `sym->xu` bits for a send/recv on `name` resolved in `ctx`
    /// (0 = not exclusivity-tagged). Resolves to the symbol identity so a param and
    /// the global it shadows are distinguished, matching `setonexu`.
    pub(crate) fn chan_xu(&self, syms: &SymbolTable, ctx: Option<&str>, name: &str) -> u8 {
        match syms.lookup(ctx, name) {
            Some(sym) => self
                .chan_xu
                .get(&(sym.context.clone(), sym.name.clone()))
                .copied()
                .unwrap_or(0),
            None => 0,
        }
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

    /// `proc_is_safe(run X)` (pangen2.c:2253): whether proctype `name` is "unsafe"
    /// (`p->unsafe != 0`), which makes `has_global(run X)` return 1. A proctype not
    /// found (e.g. a forward reference resolved elsewhere) is treated as safe, as in
    /// C's loop fall-through.
    pub(crate) fn proc_unsafe(&self, name: &str) -> bool {
        self.unsafe_procs.contains(name)
    }
}

/// `unsafe`/`has_ini` (spin.y:136-160): a proctype is unsafe when the **last**
/// initializer parsed in its body classifies as `has_ini == 1`. The classifier
/// (spin.y:451/463-467/488):
/// - channel (`= [n] of {…}`) or array (`= {…}`) init → 1 (always "global");
/// - scalar `= expr`: a `CONST` or a bare local-variable `NAME` → 2 (local, safe),
///   anything else (a global read, an arithmetic expr, …) → 1.
///
/// `has_ini` is overwritten per initializer in source/parse order, so the *last*
/// initializer wins; a body with no initializers stays at 0 (safe). Parameters
/// cannot carry initializers (spin.y:139), so only body declarations matter — but
/// their names join the local set for the scalar-`NAME` test.
fn proc_unsafe_flag(p: &Proctype) -> bool {
    // Parameters are in scope before the body (their names count as local).
    let mut locals: HashSet<&str> = HashSet::new();
    for d in &p.params {
        for v in &d.vars {
            locals.insert(v.name.as_str());
        }
    }
    // A single source-order pass (review A4): classify each initializer against the
    // names declared *so far*, then add this declaration's own name — matching C,
    // which sets `sym->context` at the declaration point (spin.y:133), so a NAME init
    // is "local" only if the name was declared earlier. (A pre-pass over all body
    // names would wrongly treat a forward reference as a safe local.)
    let mut has_ini = 0;
    walk_decls(&p.body, &mut |v| {
        if let Some(init) = &v.init {
            has_ini = init_class(init, &locals);
        }
        locals.insert(v.name.as_str());
    });
    has_ini == 1
}

/// The `has_ini` value a single initializer sets (see [`proc_unsafe_flag`]).
fn init_class(init: &Init, locals: &HashSet<&str>) -> i32 {
    match init {
        // `= [n] of {…}` / `= {…}`: spin.y:451 / 488 set has_ini = 1 unconditionally.
        Init::Chan(_) | Init::Array(_) => 1,
        // `= expr`: CONST or a local NAME is a local init (2); else possibly global (1).
        Init::Scalar(e) => match &**e {
            Expr::Const(_) => 2,
            Expr::Var(v) if locals.contains(v.name.as_str()) => 2,
            _ => 1,
        },
    }
}

/// Visit every `VarDecl` in a sequence in source/parse order, descending into
/// nested blocks (if/do options, atomic/d_step/`{…}`, `for`, labelled bodies,
/// `unless`) so a declaration in a branch is seen where C's parser would set
/// `has_ini`. Decls within a step precede the step's nested sequences (matching
/// the bottom-up reduction order), so the closure sees initializers in source
/// order and "last wins" holds.
fn walk_decls<'a>(seq: &'a Sequence, f: &mut impl FnMut(&'a VarDecl)) {
    for step in &seq.0 {
        match &step.kind {
            StepKind::Decl(d) => {
                for v in &d.vars {
                    f(v);
                }
            }
            StepKind::Stmt(s) => walk_decls_stmt(s, f),
            StepKind::Xu { .. } => {}
        }
    }
}

fn walk_decls_stmt<'a>(s: &'a Stmt, f: &mut impl FnMut(&'a VarDecl)) {
    match s {
        Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
            for o in opts {
                walk_decls(o, f);
            }
        }
        Stmt::Atomic(b, ..)
        | Stmt::DStep(b, ..)
        | Stmt::Block(b, ..)
        | Stmt::For { body: b, .. } => walk_decls(b, f),
        Stmt::Label { body: Some(b), .. } => walk_decls_stmt(b, f),
        Stmt::Unless { body, escape } => {
            walk_decls_stmt(body, f);
            walk_decls_stmt(escape, f);
        }
        _ => {}
    }
}

/// `has_global(e->n)` for an element node. `all_global` is the proctype's
/// `AllGlobal` (set by a `provided` clause), which forces every transition global.
/// `meta` supplies `proc_is_safe` for a `run` target.
pub(crate) fn has_global_node(
    syms: &SymbolTable,
    ctx: Option<&str>,
    all_global: bool,
    meta: &ProcMeta,
    node: &ElNode,
) -> bool {
    if all_global {
        return true;
    }
    match node {
        ElNode::Stmt(s) => has_global_stmt(syms, ctx, meta, s),
        // '@' (pangen2.c:2329 -> 0), '.'/GOTO -> 0, branches not walked.
        _ => false,
    }
}

/// `glob_inline` (spinlex.c:962): a `c_code`/`c_expr` fragment touches global state
/// if its body mentions `now.` or contains a `(` past its first char (a possible C
/// function call). Drives the settr `g` (global-reference) flag.
pub(crate) fn glob_inline(body: &str) -> bool {
    body.contains("now.") || body.find('(').is_some_and(|i| i > 0)
}

fn has_global_stmt(syms: &SymbolTable, ctx: Option<&str>, meta: &ProcMeta, s: &Stmt) -> bool {
    match s {
        // 'c': has_global(lft).
        Stmt::Expr(e) => has_global_expr(syms, ctx, meta, e),
        // ASGN: has_global(lft) || has_global(rgt).
        Stmt::Assign(lhs, rhs) => {
            has_global_var(syms, ctx, lhs) || has_global_expr(syms, ctx, meta, rhs)
        }
        // `i++`/`i--` lower to `i = (i ± 1)`: global iff the var is global.
        Stmt::Incr(v) | Stmt::Decr(v) => has_global_var(syms, ctx, v),
        // PRINT / PRINTM: any global arg.
        Stmt::Print { args, .. } => args.iter().any(|a| has_global_expr(syms, ctx, meta, a)),
        Stmt::Printm(e) => has_global_expr(syms, ctx, meta, e),
        // ASSERT: has_global(lft).
        Stmt::Assert(e) => has_global_expr(syms, ctx, meta, e),
        // SEND `'s'` (pangen2.c:2288): `glob_args(n) || (xu&(XS|XX)) != XS`. An `xs`
        // (send-exclusive) channel with local args is NOT global; xu==0 → `0 != XS` →
        // always 1 (strict no-op vs the old unconditional `true`).
        Stmt::Send { chan, args, .. } => {
            let xu = meta.chan_xu(syms, ctx, &chan.name);
            args.iter().any(|a| has_global_expr(syms, ctx, meta, a)) || (xu & (XS | XX)) != XS
        }
        // RECV `'r'` (pangen2.c:2289): `glob_args(n) || (xu&(XR|XX)) != XR`. `glob_args`
        // for recv: a store var is global iff the var is, eval reads its expr, const 0.
        Stmt::Recv { chan, args, .. } => {
            let xu = meta.chan_xu(syms, ctx, &chan.name);
            let glob = args.iter().any(|a| match a {
                spin_ast::RecvArg::Var(v) => has_global_var(syms, ctx, v),
                spin_ast::RecvArg::Eval(e) => has_global_expr(syms, ctx, meta, e),
                // `glob_args` calls `has_global(v->lft->lft)` (pangen2.c:2242) — and for a
                // struct eval that operand is the `,` node, which `has_global`'s switch has
                // no case for, so it falls off the end and returns 0 (pangen2.c:2349). A
                // struct eval therefore never makes the recv global, even on a global
                // struct. C's, reproduced.
                spin_ast::RecvArg::EvalList(_) => false,
                spin_ast::RecvArg::Const(_) => false,
            });
            glob || (xu & (XR | XX)) != XR
        }
        // SET_P (pangen2.c:2321: `case SET_P: return 1`): unconditionally global (it
        // writes another process's priority).
        Stmt::SetPriority(..) => true,
        // C_CODE (pangen2.c:2316): `glob_inline(body)`.
        Stmt::CCode { body, .. } => glob_inline(body),
        // else/goto/break/'.' -> 0 (plain else; `n->val` chan-combined else is
        // unexercised). Other kinds are gated out of the walker.
        _ => false,
    }
}

fn has_global_expr(syms: &SymbolTable, ctx: Option<&str>, meta: &ProcMeta, e: &Expr) -> bool {
    match e {
        Expr::Var(v) => has_global_var(syms, ctx, v),
        Expr::Bin(_, l, r) => {
            has_global_expr(syms, ctx, meta, l) || has_global_expr(syms, ctx, meta, r)
        }
        Expr::Un(_, x) => has_global_expr(syms, ctx, meta, x),
        Expr::Cond(c, t, f) => {
            has_global_expr(syms, ctx, meta, c)
                || has_global_expr(syms, ctx, meta, t)
                || has_global_expr(syms, ctx, meta, f)
        }
        // RUN -> proc_is_safe (pangen2.c:2253): the target proctype's `unsafe` flag,
        // set when its body's last initializer is a channel/array init or a scalar
        // init that may read a global (spin.y:160). `child = [n] of {…}` makes the
        // fact/ack-style run targets unsafe -> 1 (p105.2/p108/p248).
        Expr::Run { name, .. } => meta.proc_unsafe(name),
        // Unconditionally global primitives (pangen2.c:2320-2329): `enabled`,
        // `pc_value`, `get_priority`, `timeout`, `np_`, and the decomposed remote
        // ref `'p'`/`'q'` (`case 'p': case 'q': return 1`) — a remote reference is
        // always global regardless of the referenced process.
        Expr::Enabled(_)
        | Expr::PcValue(_)
        | Expr::GetPriority(_)
        | Expr::Timeout
        | Expr::Nonprogress
        | Expr::RemotePc { .. }
        | Expr::RemoteLabelNum { .. }
        | Expr::RemoteVar { .. } => true,
        // Channel-status ops (pangen2.c:2282-2287) are global unless the channel's
        // exclusivity flags cover the access side: `full`/`nempty` are receiver-side
        // (`(xu&(XR|XX)) != XR`), `empty`/`nfull` sender-side (`(xu&(XS|XX)) != XS`),
        // and `len` needs BOTH (`(xu&(XR|XS|XX)) != (XR|XS)`). With no xr/xs (the common
        // case) every one is global. Closes hajek/ltl_example pan.t Global_ref.
        Expr::Len(ch) => {
            let xu = meta.chan_xu(syms, ctx, &ch.name);
            (xu & (XR | XS | XX)) != (XR | XS)
        }
        Expr::Probe(kind, ch) => {
            let xu = meta.chan_xu(syms, ctx, &ch.name);
            match kind {
                spin_ast::ProbeKind::Full | spin_ast::ProbeKind::Nempty => (xu & (XR | XX)) != XR,
                spin_ast::ProbeKind::Empty | spin_ast::ProbeKind::Nfull => (xu & (XS | XX)) != XS,
            }
        }
        // Receive-poll `'R'` (pangen2.c:2281): `glob_args || (xu&(XR|XS|XX))!=(XR|XS)` —
        // the same xu clause as `len` (a poll reads *and* peeks), plus a global store/eval
        // arg forces it global. Closes the settr Global_ref on poll guards (mobile1/2, …).
        Expr::Recv { chan, args, .. } => {
            let glob = args.iter().any(|a| match a {
                RecvArg::Var(v) => has_global_var(syms, ctx, v),
                RecvArg::Eval(e) => has_global_expr(syms, ctx, meta, e),
                // `has_global` of a `,` node is 0 — see the `'r'` arm above.
                RecvArg::EvalList(_) => false,
                RecvArg::Const(_) => false,
            });
            let xu = meta.chan_xu(syms, ctx, &chan.name);
            glob || (xu & (XR | XS | XX)) != (XR | XS)
        }
        // C_EXPR (pangen2.c:2316): `glob_inline(body)`.
        Expr::CExpr { body, .. } => glob_inline(body),
        // CONST/mtype -> 0; the undecomposed remote ref/run-of-value are gated out.
        _ => false,
    }
}

/// `case NAME` (pangen2.c:2294): a bare variable reference is global iff it
/// resolves to a global symbol (and is not one of the per-process predefineds).
fn has_global_var(syms: &SymbolTable, ctx: Option<&str>, v: &VarRef) -> bool {
    // C's `has_global` NAME case (pangen2.c:2296-2310): `_pid`/`_`/`_priority` are
    // never global; a `local`-declared global (`n->sym->hidden&64`, sym.c:291) is also
    // never global; every other name is global UNLESS it resolves to a proctype-local
    // (`n->sym->context`). A predefined global like `_nr_pr` (process count) or `_last`
    // is a `now.` field that is not in the user symbol table, so — matching C's default
    // for a non-local NAME — an unresolved name is treated as global.
    if matches!(v.name.as_str(), "_pid" | "_" | "_priority") {
        return false;
    }
    match syms.lookup(ctx, &v.name) {
        Some(s) => s.context.is_none() && s.vis != Vis::Local,
        None => true,
    }
}

// ---- Auto-hide read analysis (`chanaccess`, sym.c:665-680) ------------------

/// The scalar types `chanaccess` considers for auto-hiding (sym.c:670-676): the
/// integer/mtype kinds. CHAN/STRUCT/PROCTYPE are never hidden.
fn is_scalar(type_code: i32) -> bool {
    matches!(type_code, MTYPE | BIT | BYTE | SHORT | INT | UNSIGNED)
}

/// The GLOBAL `hidden&1` set — variables demoted out of the state vector (rendered
/// bare, no `now.`; skipped by `logval`/`c_globals`). Two sources: the explicit
/// `hidden` keyword (`:hide:`, any type, always) and the `chanaccess` auto-hide
/// (sym.c:665-680) of a scalar that is never *read*. "Read" follows
/// `realread`/`trapwonly` (spin.y): any varref used as a
/// value — guards, RHS, conditions, array indices, assert/send/run args, recv store
/// & eval args, `for`/`select` control vars, and the `provided` clause — but NOT an
/// assignment/incr/decr *target* base (only its index is read), and NOT a
/// `print`/`printm` argument (realread=0 / direct varref). The corpus always meets
/// C's other preconditions (`deadvar` on, `!separate`, `!has_code`), so no flag is
/// threaded for them here. Also used by `panh::state_vector` so pan.h's `State`
/// membership agrees with `putstmnt`'s `now.`-prefix suppression.
pub(crate) fn hidden_globals(
    prog: &Program,
    syms: &SymbolTable,
    has_code: bool,
    deadvar: bool,
    inline_reads: &HashSet<String>,
) -> HashSet<String> {
    // `hidden&1` has two independent sources (both checked as `sp->hidden&1`
    // downstream). (1) The EXPLICIT `hidden` keyword (`:hide:`, sym.c:283 /
    // structs.c:117) — set for a global of ANY type, unconditionally (embedded C does
    // NOT un-hide it). (2) AUTO-hide of a dead scalar (`chanaccess`, sym.c:680) — only
    // `!has_code && deadvar`. Seed the set with the explicit-hidden globals first.
    let mut set: HashSet<String> = syms
        .globals()
        .filter(|s| s.vis == Vis::Hidden)
        .map(|s| s.name.clone())
        .collect();
    // The auto-hide of a dead scalar requires `deadvar && !has_code` (sym.c:678). Any
    // embedded C keeps every *non-explicitly-hidden* global in the state vector (`now.`
    // prefix everywhere); `-o2` (deadvar off) likewise keeps otherwise-dead globals. In
    // either case skip the auto-hide read analysis and return the explicit-hidden set.
    if has_code || !deadvar {
        return set;
    }
    // A global passed as an inline actual argument is marked accessed by C at the call
    // site (`trapwonly`, main.c:1306), so it is NOT auto-hidden even if written-only —
    // the parser captured these names before inline expansion erased the calls
    // (finding 017).
    let mut reads: HashSet<String> = inline_reads.clone();
    // Proctype names seed the `ltl {}` re-parse so a remote ref `P[i]:v` in a formula
    // classifies (§3.3), matching claims.rs / gentxt.
    let proctypes = crate::gentxt::proctype_names(prog);
    for u in &prog.0 {
        match u {
            Unit::Proc(p) => {
                let ctx = Some(p.name.as_str());
                if let Some(pv) = &p.provided {
                    reads_expr(syms, ctx, pv, &mut reads);
                }
                reads_seq(syms, ctx, &p.body, &mut reads);
            }
            Unit::Init(i) => reads_seq(syms, Some(":init:"), &i.body, &mut reads),
            Unit::Never(n) => {
                reads_seq(syms, Some(&n.name), &n.body, &mut reads);
            }
            // C marks every variable in an `ltl {}` FORMULA as accessed while processing
            // `ltl_list` (main.c) — so a global read ONLY inside a formula is NOT
            // auto-hidden, EVEN when the Büchi translation strips it from the generated
            // never claim (a nested-temporal sub-formula: `A | (g == v V B)`). Walking
            // the lowered never body alone (above) can miss it, so account the formula's
            // reads directly, mirroring facts.rs::scan_formula (fuzz finding, M7.5a).
            // A formula that fails to re-parse is skipped (no reads accounted) — the
            // SAME lenience as claims.rs `lower_ltl`, which then injects no `Unit::Never`
            // for it either, so there is no claim reading the globals to account for.
            Unit::Ltl(p) => {
                if let Ok(tree) = spin_parser::parse_ltl_seeded(&p.formula, &proctypes) {
                    reads_ltl(syms, None, &tree, &mut reads);
                }
            }
            // A `trace`/`notrace` monitor is a real `mk_rdy` process whose body C
            // walks for global reads too, so a global read only by the monitor is
            // NOT auto-hidden (review MAJOR).
            Unit::Trace(t) => {
                let ctx = Some(if t.notrace { ":notrace:" } else { ":trace:" });
                reads_seq(syms, ctx, &t.body, &mut reads);
            }
            _ => {}
        }
    }
    set.extend(
        syms.globals()
            .filter(|s| is_scalar(s.type_code) && !reads.contains(&s.name))
            .map(|s| s.name.clone()),
    );
    set
}

/// Mark `name` (resolved in `ctx`) as read **iff it resolves to a global** — a local
/// read or a predef never marks a global as used (C `trapwonly` marks the *resolved*
/// symbol, main.c:1295-1313).
fn mark_read(syms: &SymbolTable, ctx: Option<&str>, name: &str, reads: &mut HashSet<String>) {
    if matches!(name, "_pid" | "_" | "_priority") {
        return;
    }
    if syms.lookup(ctx, name).is_some_and(|s| s.context.is_none()) {
        reads.insert(name.to_string());
    }
}

/// A varref used as a *value*: the base name is read, plus every index expression
/// (the base's `[index]` and each `.field` index).
fn reads_varref(syms: &SymbolTable, ctx: Option<&str>, v: &VarRef, reads: &mut HashSet<String>) {
    mark_read(syms, ctx, &v.name, reads);
    reads_varref_indices(syms, ctx, v, reads);
}

/// Only the index expressions of a varref — for an assignment/incr/decr/channel
/// *target*, whose base is written (not read) but whose `[index]` still is.
fn reads_varref_indices(
    syms: &SymbolTable,
    ctx: Option<&str>,
    v: &VarRef,
    reads: &mut HashSet<String>,
) {
    if let Some(ix) = &v.index {
        reads_expr(syms, ctx, ix, reads);
    }
    if let Some(f) = &v.field {
        reads_varref_indices(syms, ctx, f, reads);
    }
}

/// Mark every variable read anywhere in a parsed `ltl {}` formula tree, resolving
/// each leaf in `ctx` (the global scope for a top-level formula). A leaf Expr may
/// itself carry an `Expr::Ltl` LEAK — a temporal operator that landed in expression
/// position because a logical `|`/`&` parsed as a bitwise expr op (e.g.
/// `A | (g==v V B)`) — so `reads_expr` recurses back here for it. Mirrors
/// `walk::ltl_visit`, which likewise sees refs inside the leak.
fn reads_ltl(
    syms: &SymbolTable,
    ctx: Option<&str>,
    t: &spin_ast::Ltl,
    reads: &mut HashSet<String>,
) {
    match t {
        spin_ast::Ltl::Leaf(e) => reads_expr(syms, ctx, e, reads),
        spin_ast::Ltl::Un(_, a) => reads_ltl(syms, ctx, a, reads),
        spin_ast::Ltl::Bin(_, a, b) => {
            reads_ltl(syms, ctx, a, reads);
            reads_ltl(syms, ctx, b, reads);
        }
    }
}

fn reads_expr(syms: &SymbolTable, ctx: Option<&str>, e: &Expr, reads: &mut HashSet<String>) {
    match e {
        Expr::Var(v) => reads_varref(syms, ctx, v, reads),
        Expr::Bin(_, l, r) => {
            reads_expr(syms, ctx, l, reads);
            reads_expr(syms, ctx, r, reads);
        }
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
            reads_expr(syms, ctx, x, reads)
        }
        Expr::Cond(c, t, f) => {
            reads_expr(syms, ctx, c, reads);
            reads_expr(syms, ctx, t, reads);
            reads_expr(syms, ctx, f, reads);
        }
        Expr::Run { args, .. } => {
            for a in args {
                reads_expr(syms, ctx, a, reads);
            }
        }
        // A channel reference read by `len`/a status probe / a poll. Channels are
        // non-scalar (never hidden), but mark for fidelity and to read any `[index]`.
        Expr::Len(v) | Expr::Probe(_, v) => reads_varref(syms, ctx, v, reads),
        Expr::Recv { chan, args, .. } => {
            reads_varref(syms, ctx, chan, reads);
            for a in args {
                reads_recvarg(syms, ctx, a, reads);
            }
        }
        Expr::RemoteLabel { index, .. } | Expr::RemotePc { index, .. } => {
            if let Some(ix) = index {
                reads_expr(syms, ctx, ix, reads);
            }
        }
        Expr::RemoteVar {
            index, var_index, ..
        } => {
            if let Some(ix) = index {
                reads_expr(syms, ctx, ix, reads);
            }
            if let Some(vi) = var_index {
                reads_expr(syms, ctx, vi, reads);
            }
        }
        // A label-number is a compile-time constant (its seqno): reads nothing.
        Expr::RemoteLabelNum { .. } => {}
        // An `Expr::Ltl` LEAK: a temporal operator that landed in expression position
        // inside an `ltl {}` formula (a logical `|`/`&` parsed as a bitwise expr op).
        // Its operand subtree is kept, so recurse to mark reads inside it — a global
        // read ONLY there must still block auto-hide (mirrors facts.rs remote-ref
        // counting). Only reached via the `Unit::Ltl` formula walk; a proctype body
        // never carries an `Expr::Ltl`.
        Expr::Ltl(l) => reads_ltl(syms, ctx, l, reads),
        // `Expr::CExpr`'s raw C is opaque to the deadvar read analysis (and `has_code`
        // disables deadvar anyway, so this arm is never actually reached for c_expr).
        Expr::Const(_)
        | Expr::Mtype(_)
        | Expr::Timeout
        | Expr::Nonprogress
        | Expr::CommaList(_)
        | Expr::CExpr { .. } => {}
    }
}

fn reads_recvarg(syms: &SymbolTable, ctx: Option<&str>, a: &RecvArg, reads: &mut HashSet<String>) {
    match a {
        // A plain store-var recv arg IS marked read in C (trapwonly, spin.y:982), so a
        // recv target is never hidden; an eval arg reads its expr; a const just matches.
        RecvArg::Var(v) => reads_varref(syms, ctx, v, reads),
        RecvArg::Eval(e) => reads_expr(syms, ctx, e, reads),
        // A struct eval reads every leaf it matches against; they all share the operand's
        // base symbol, so this marks exactly the name the unexpanded operand would have.
        RecvArg::EvalList(es) => es.iter().for_each(|e| reads_expr(syms, ctx, e, reads)),
        RecvArg::Const(_) => {}
    }
}

fn reads_seq(syms: &SymbolTable, ctx: Option<&str>, seq: &Sequence, reads: &mut HashSet<String>) {
    for step in &seq.0 {
        match &step.kind {
            StepKind::Decl(d) => {
                for v in &d.vars {
                    // A scalar initializer `= expr` reads its operands (array/chan
                    // inits are constant lists / buffer sizes — no scalar var reads).
                    if let Some(Init::Scalar(e)) = &v.init {
                        reads_expr(syms, ctx, e, reads);
                    }
                }
            }
            StepKind::Stmt(s) => reads_stmt(syms, ctx, s, reads),
            StepKind::Xu { .. } => {} // `xr`/`xs` name a channel (non-scalar)
        }
    }
}

fn reads_stmt(syms: &SymbolTable, ctx: Option<&str>, s: &Stmt, reads: &mut HashSet<String>) {
    match s {
        Stmt::Expr(e) => reads_expr(syms, ctx, e, reads),
        // ASGN/incr/decr: the *target* base is written, not read — only its index is.
        Stmt::Assign(lhs, rhs) => {
            reads_varref_indices(syms, ctx, lhs, reads);
            reads_expr(syms, ctx, rhs, reads);
        }
        Stmt::Incr(v) | Stmt::Decr(v) => reads_varref_indices(syms, ctx, v, reads),
        Stmt::Send { chan, args, .. } => {
            reads_varref_indices(syms, ctx, chan, reads);
            for a in args {
                reads_expr(syms, ctx, a, reads);
            }
        }
        Stmt::Recv { chan, args, .. } => {
            reads_varref_indices(syms, ctx, chan, reads);
            for a in args {
                reads_recvarg(syms, ctx, a, reads);
            }
        }
        Stmt::Assert(e) => reads_expr(syms, ctx, e, reads),
        // PRINT sets realread=0 around its args (spin.y:681-682) -> nothing is read.
        Stmt::Print { .. } => {}
        // PRINTM does NOT reset realread (spin.y:683), so the *index* of a `printm(arr[g])`
        // is read via expr:varref (spin.y:548/852) — but the printm varref *base* is a
        // bare varref non-terminal (not trapwonly'd), like an assignment target.
        Stmt::Printm(e) => {
            if let Expr::Var(v) = e.as_ref() {
                reads_varref_indices(syms, ctx, v, reads);
            }
        }
        Stmt::SetPriority(a, b) => {
            reads_expr(syms, ctx, a, reads);
            reads_expr(syms, ctx, b, reads);
        }
        Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
            for o in opts {
                reads_seq(syms, ctx, o, reads);
            }
        }
        Stmt::Atomic(b, ..) | Stmt::DStep(b, ..) | Stmt::Block(b, ..) => {
            reads_seq(syms, ctx, b, reads)
        }
        // `for`/`select` control vars ARE read (trapwonly, spin.y:579/609).
        Stmt::For {
            var, range, body, ..
        } => {
            reads_varref(syms, ctx, var, reads);
            match range {
                ForRange::Range(lo, hi) => {
                    reads_expr(syms, ctx, lo, reads);
                    reads_expr(syms, ctx, hi, reads);
                }
                // C `for_index`: `for (x in src)` has two lowerings. The CHANNEL
                // branch (loop var is a struct, `src` a channel) emits recv/send on
                // `src` (flow.c:1018-1019) → a real access. The ARRAY branch lowers
                // to `for (x : 0 .. nel-1)` using only the compile-time `nel`
                // constant (flow.c:1040) and never references the array. So an array
                // source is NOT read; recording it would wrongly block the
                // scalar-array `chanaccess` auto-hide (finding 001). Only a channel
                // source is read (channels are non-scalar, so never auto-hidden).
                ForRange::In(arr, _) => {
                    let is_chan = syms
                        .lookup(ctx, &arr.name)
                        .is_some_and(|s| s.type_code == CHAN);
                    if is_chan {
                        reads_varref(syms, ctx, arr, reads);
                    }
                }
            }
            reads_seq(syms, ctx, body, reads);
        }
        Stmt::Select { var, from, to } => {
            reads_varref(syms, ctx, var, reads);
            reads_expr(syms, ctx, from, reads);
            reads_expr(syms, ctx, to, reads);
        }
        Stmt::Unless { body, escape } => {
            reads_stmt(syms, ctx, body, reads);
            reads_stmt(syms, ctx, escape, reads);
        }
        Stmt::Label { body: Some(b), .. } => reads_stmt(syms, ctx, b, reads),
        // goto/break/else/bare-label: no reads.
        _ => {}
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(src: &str) -> ProcMeta {
        let prog = spin_parser::parse_program(src).expect("parse");
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        ProcMeta::build(&prog, &g, &syms, false, true)
    }

    // chanaccess auto-hide (sym.c:665-680): a global scalar that is never *read*
    // anywhere is hidden (rendered bare). pathfinder's `l_state` is only ever
    // assigned (writes) -> hidden; `h_state` is read in `provided (h_state==idle)`
    // -> not hidden; `mutex` is read in `mutex==free` guards -> not hidden.
    #[test]
    fn pathfinder_auto_hides_only_write_only_global() {
        let src = "mtype = { free, busy, idle, waiting, running };\n\
                   show mtype h_state = idle;\n\
                   show mtype l_state = idle;\n\
                   show mtype mutex = free;\n\
                   active proctype high() {\n\
                   end: do :: h_state = waiting;\n\
                     atomic { mutex == free -> mutex = busy };\n\
                     h_state = running;\n\
                     atomic { h_state = idle; mutex = free } od }\n\
                   active proctype low() provided (h_state == idle) {\n\
                   end: do :: l_state = waiting;\n\
                     atomic { mutex == free -> mutex = busy};\n\
                     l_state = running;\n\
                     atomic { l_state = idle; mutex = free } od }\n";
        let m = meta(src);
        assert!(
            m.is_hidden("l_state"),
            "l_state is write-only -> auto-hidden"
        );
        assert!(
            !m.is_hidden("h_state"),
            "h_state read in `provided` -> not hidden"
        );
        assert!(
            !m.is_hidden("mutex"),
            "mutex read in `mutex==free` guards -> not hidden"
        );
    }

    // review A2: `printm` does NOT reset `realread` (spin.y:683), so the index `g` in
    // `printm(arr[g])` is read via its index expr (expr:varref) and must NOT be
    // auto-hidden (the oracle renders `now.g`); only the printm *base* `arr` is not a
    // read. Verified vs `spin -a`.
    #[test]
    fn printm_index_is_read_not_hidden() {
        let m = meta("byte g; byte arr[2];\nactive proctype P() { printm(arr[g]) }\n");
        assert!(!m.is_hidden("g"), "printm index `g` is read -> not hidden");
    }

    // p105.2/p108: `fact`/`ack` declare a local `chan child = [1] of {int}` ->
    // has_ini = 1 -> unsafe -> has_global(run) = 1.
    #[test]
    fn run_target_with_chan_init_is_unsafe() {
        let m = meta(
            "proctype fact(int n; chan p) { int result; chan child = [1] of { int }; p!1 }\n\
             init { chan c = [1] of {int}; run fact(7, c) }\n",
        );
        assert!(m.proc_unsafe("fact"));
    }

    // p95.2's `A` has only typed params, no local initializers -> safe.
    #[test]
    fn run_target_without_init_is_safe() {
        let m = meta(
            "proctype A(byte state; short set) { (state==1) -> state = set }\n\
             init { run A(1,3) }\n",
        );
        assert!(!m.proc_unsafe("A"));
    }

    // E.1: `xs out`/`xr inp` tag the channel symbol XS(2)/XR(1); `has_xu` is set.
    // E.2: an exclusive send/recv with local args is NOT global (the xu clause is
    // false), where a non-xu one stays global.
    #[test]
    fn xu_flags_and_has_global() {
        let src = "chan c = [1] of {byte};\n\
                   proctype P(chan out) { xs out; out!1 }\n\
                   proctype Q(chan inp) { byte x; xr inp; inp?x }\n\
                   init { run P(c); run Q(c) }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let m = ProcMeta::build(&prog, &g, &syms, false, true);
        assert!(m.has_xu());
        assert_eq!(m.chan_xu(&syms, Some("P"), "out"), 2, "xs -> XS");
        assert_eq!(m.chan_xu(&syms, Some("Q"), "inp"), 1, "xr -> XR");

        // has_global: the xs send / xr recv with a const/local arg is not global.
        let send = Stmt::Send {
            chan: VarRef::scalar("out"),
            args: vec![Expr::Const(1)],
            sorted: false,
        };
        assert!(
            !has_global_stmt(&syms, Some("P"), &m, &send),
            "xs send local"
        );
        let recv = Stmt::Recv {
            chan: VarRef::scalar("inp"),
            args: vec![spin_ast::RecvArg::Var(VarRef::scalar("x"))],
            random: false,
            poll: false,
        };
        assert!(
            !has_global_stmt(&syms, Some("Q"), &m, &recv),
            "xr recv local"
        );

        // A model with no xr/xs: same send is global (xu==0 -> always 1).
        let src2 = "chan c = [1] of {byte};\nproctype R(chan out) { out!1 }\ninit { run R(c) }\n";
        let prog2 = spin_parser::parse_program(src2).expect("parse");
        let syms2 = spin_sym::build(&prog2);
        let g2 = spin_flow::build(&prog2);
        let m2 = ProcMeta::build(&prog2, &g2, &syms2, false, true);
        assert!(!m2.has_xu());
        let send2 = Stmt::Send {
            chan: VarRef::scalar("out"),
            args: vec![Expr::Const(1)],
            sorted: false,
        };
        assert!(
            has_global_stmt(&syms2, Some("R"), &m2, &send2),
            "non-xu send global"
        );
    }

    // Channel-status ops (`len`/`empty`/`full`/`nempty`/`nfull`) are global via the
    // xu-aware clause (pangen2.c:2282-2287): with no xr/xs on the channel they are
    // always global; an xs channel makes `empty`/`nfull` local, xr makes `full`/`nempty`
    // local, and both xs+xr makes `len` local. Fixes hajek/ltl_example pan.t Global_ref.
    #[test]
    fn chan_status_ops_are_global() {
        let sm = |src: &str| {
            let prog = spin_parser::parse_program(src).expect("parse");
            let syms = spin_sym::build(&prog);
            let g = spin_flow::build(&prog);
            let m = ProcMeta::build(&prog, &g, &syms, false, true);
            (syms, m)
        };
        let q = VarRef::scalar("q");

        // No xu → all channel-status ops are global.
        let (syms, m) =
            sm("chan c = [1] of {byte};\nproctype R(chan q) { (len(q) > 0) }\ninit { run R(c) }\n");
        assert!(
            has_global_expr(&syms, Some("R"), &m, &Expr::Len(q.clone())),
            "len no-xu global"
        );
        for k in [
            spin_ast::ProbeKind::Full,
            spin_ast::ProbeKind::Nfull,
            spin_ast::ProbeKind::Empty,
            spin_ast::ProbeKind::Nempty,
        ] {
            assert!(
                has_global_expr(&syms, Some("R"), &m, &Expr::Probe(k, q.clone())),
                "{k:?} no-xu global"
            );
        }

        // xs channel: empty/nfull become local (sender-side exclusive); full/nempty/len
        // stay global.
        let (sx, mx) = sm("chan c = [1] of {byte};\nproctype R(chan q) { xs q; (len(q) > 0) }\ninit { run R(c) }\n");
        assert_eq!(mx.chan_xu(&sx, Some("R"), "q"), XS, "xs -> XS");
        assert!(
            !has_global_expr(
                &sx,
                Some("R"),
                &mx,
                &Expr::Probe(spin_ast::ProbeKind::Empty, q.clone())
            ),
            "xs empty local"
        );
        assert!(
            !has_global_expr(
                &sx,
                Some("R"),
                &mx,
                &Expr::Probe(spin_ast::ProbeKind::Nfull, q.clone())
            ),
            "xs nfull local"
        );
        assert!(
            has_global_expr(
                &sx,
                Some("R"),
                &mx,
                &Expr::Probe(spin_ast::ProbeKind::Full, q.clone())
            ),
            "xs full still global"
        );
        assert!(
            has_global_expr(&sx, Some("R"), &mx, &Expr::Len(q.clone())),
            "xs len still global"
        );

        // both xs+xr → len becomes local (needs both exclusivity flags).
        let (sxr, mxr) = sm("chan c = [1] of {byte};\nproctype R(chan q) { xr q; xs q; (len(q) > 0) }\ninit { run R(c) }\n");
        assert_eq!(mxr.chan_xu(&sxr, Some("R"), "q"), XR | XS, "xr+xs -> XR|XS");
        assert!(
            !has_global_expr(&sxr, Some("R"), &mxr, &Expr::Len(q.clone())),
            "xr+xs len local"
        );

        // A receive-poll expression `q?[msg]` (C's 'R' node) has the SAME xu clause as
        // `len` (pangen2.c:2281): global with no xu, local only when both xr+xs.
        let poll = |chan: VarRef| Expr::Recv {
            chan,
            args: vec![RecvArg::Const(Box::new(Expr::Const(1)))],
            random: false,
        };
        assert!(
            has_global_expr(&syms, Some("R"), &m, &poll(q.clone())),
            "poll no-xu global"
        );
        assert!(
            has_global_expr(&sx, Some("R"), &mx, &poll(q.clone())),
            "poll xs-only still global"
        );
        assert!(
            !has_global_expr(&sxr, Some("R"), &mxr, &poll(q.clone())),
            "poll xr+xs local"
        );
        // glob_args: a poll whose store arg is a global var is global regardless of xu.
        let gpoll = Expr::Recv {
            chan: q.clone(),
            args: vec![RecvArg::Var(VarRef::scalar("gv"))],
            random: false,
        };
        let (sg, mg) = sm("byte gv;\nchan c = [1] of {byte};\nproctype R(chan q) { xr q; xs q; q?gv }\ninit { run R(c) }\n");
        assert!(
            has_global_expr(&sg, Some("R"), &mg, &gpoll),
            "poll global-arg global despite xr+xs"
        );
    }

    // Review fix #1 (codex): a channel-status op / poll INSIDE A NEVER CLAIM sets XX on
    // the channel (main.c:1386), overriding xr/xs — so an `xs` channel's `empty()` becomes
    // global. XX must NOT flip `has_xu` (that is xr/xs-only, sym.c:352).
    #[test]
    fn claim_poll_sets_xx_overriding_xs() {
        let src = "chan c = [1] of {byte};\nactive proctype P() { xs c; empty(c) }\nltl f { [] (len(c) < 2) }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        // ProcMeta must be built from the LOWERED program so the never claim exists.
        let lowered = crate::remote::decompose(
            crate::claims::lower_ltl(&prog, true)
                .expect("test model translates")
                .program,
        );
        let syms = spin_sym::build(&lowered);
        let g = spin_flow::build(&lowered);
        let m = ProcMeta::build(&lowered, &g, &syms, false, true);
        assert_eq!(
            m.chan_xu(&syms, Some("P"), "c"),
            XS | XX,
            "xs + claim-poll -> XS|XX"
        );
        // empty(c) on an xs channel is normally local, but XX makes it global.
        assert!(
            has_global_expr(
                &syms,
                Some("P"),
                &m,
                &Expr::Probe(spin_ast::ProbeKind::Empty, VarRef::scalar("c"))
            ),
            "xs+XX empty is global"
        );
        // has_xu stays FALSE (no xr/xs? — there IS xs here, so true). Assert the XX-only
        // discrimination via a claim-poll-only model (no xr/xs).
        let src2 = "chan c = [1] of {byte};\nactive proctype P() { empty(c) }\nltl f { [] (len(c) < 2) }\n";
        let prog2 = spin_parser::parse_program(src2).expect("parse");
        let lowered2 = crate::remote::decompose(
            crate::claims::lower_ltl(&prog2, true)
                .expect("test model translates")
                .program,
        );
        let syms2 = spin_sym::build(&lowered2);
        let g2 = spin_flow::build(&lowered2);
        let m2 = ProcMeta::build(&lowered2, &g2, &syms2, false, true);
        assert_eq!(
            m2.chan_xu(&syms2, Some("P"), "c"),
            XX,
            "claim-poll-only -> XX"
        );
        assert!(!m2.has_xu(), "XX alone does not set has_xu (xr/xs-only)");
    }

    // `int x = 5` (const) -> has_ini = 2 (safe); `int y = g` (global) -> has_ini = 1
    // (unsafe). A bare local NAME init is also has_ini = 2 (safe).
    #[test]
    fn scalar_const_or_local_safe_global_unsafe() {
        assert!(!meta("proctype S() { int x = 5; skip }\ninit { run S() }\n").proc_unsafe("S"));
        assert!(
            meta("byte g; proctype U() { int y = g; skip }\ninit { run U() }\n").proc_unsafe("U")
        );
        assert!(
            !meta("proctype L() { int a = 5; int b = a; skip }\ninit { run L() }\n")
                .proc_unsafe("L")
        );
    }

    // `has_ini` is overwritten per initializer in source order, so the LAST one
    // decides: chan(1) then const(2) -> safe; const(2) then chan(1) -> unsafe.
    #[test]
    fn last_initializer_wins() {
        assert!(!meta(
            "proctype P() { chan c = [1] of {int}; int x = 5; skip }\ninit { run P() }\n"
        )
        .proc_unsafe("P"));
        assert!(meta(
            "proctype Q() { int x = 5; chan c = [1] of {int}; skip }\ninit { run Q() }\n"
        )
        .proc_unsafe("Q"));
    }

    // A declaration nested in an `if` option still feeds `has_ini` (DFS source order).
    #[test]
    fn nested_initializer_counts() {
        assert!(meta(
            "proctype N() { if :: chan c = [1] of {int}; skip :: skip fi }\ninit { run N() }\n"
        )
        .proc_unsafe("N"));
    }

    // review A4: an initializer that references a name declared *later* is "possibly
    // global" (has_ini=1 -> unsafe) — C classifies at declaration order, when the
    // forward name has no `context` yet (spin.y:460). A pre-pass over all body names
    // would wrongly treat `a` as a safe local. (Contrived; no corpus model.)
    #[test]
    fn forward_local_ref_in_init_is_unsafe() {
        // `b = a` with `a` declared after -> unsafe; reverse order (`a` first) -> safe.
        assert!(
            meta("proctype F() { int b = a; int a; skip }\ninit { run F() }\n").proc_unsafe("F")
        );
        assert!(
            !meta("proctype S() { int a; int b = a; skip }\ninit { run S() }\n").proc_unsafe("S")
        );
    }

    // The wiring: `has_global` of a `run` guard element consults `proc_unsafe` —
    // true for the chan-init `fact`, false for an unknown/safe target.
    #[test]
    fn has_global_run_uses_proc_unsafe() {
        let src = "proctype fact(int n; chan p) { int result; chan child = [1] of {int}; p!1 }\n\
                   init { chan c = [1] of {int}; run fact(7, c) }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let m = ProcMeta::build(&prog, &g, &syms, false, true);
        let run_guard = ElNode::Stmt(Stmt::Expr(Box::new(Expr::Run {
            name: "fact".into(),
            args: vec![Expr::Const(7), Expr::Var(VarRef::scalar("c"))],
            priority: None,
            line: 2,
        })));
        assert!(has_global_node(
            &syms,
            Some(":init:"),
            false,
            &m,
            &run_guard
        ));
        let run_safe = ElNode::Stmt(Stmt::Expr(Box::new(Expr::Run {
            name: "nope".into(),
            args: vec![],
            priority: None,
            line: 2,
        })));
        assert!(!has_global_node(
            &syms,
            Some(":init:"),
            false,
            &m,
            &run_safe
        ));
    }

    // A remote label ref is unconditionally global (C `case 'p': case 'q': return 1`,
    // pangen2.c:2320) — so its settr `Global_ref`/I_GLOB is 1 even when the guard
    // reads no local/global variable. Exercised on the decomposed form.
    #[test]
    fn has_global_remote_ref_is_global() {
        let src = "byte x;\nactive [2] proctype p() { L: x = 1; goto L }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let m = ProcMeta::build(&prog, &g, &syms, false, true);
        // `p[0]@L`, decomposed to `EQ(RemotePc, RemoteLabelNum)`.
        let guard = ElNode::Stmt(Stmt::Expr(Box::new(Expr::Bin(
            spin_ast::BinOp::Eq,
            Box::new(Expr::RemotePc {
                proc: "p".into(),
                index: Some(Box::new(Expr::Const(0))),
            }),
            Box::new(Expr::RemoteLabelNum {
                proc: "p".into(),
                label: "L".into(),
                line: 2,
            }),
        ))));
        assert!(has_global_node(&syms, Some("p"), false, &m, &guard));
    }
}
