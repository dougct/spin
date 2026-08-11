//! The interpreter core (`run.c`'s `eval`/`assign`/`interprint`): expression
//! evaluation, variable read/write, the per-statement effect, `printf`
//! rendering, and `if`/`do` option selection via the RNG.
//!
//! This is Stage E — the building blocks. Whole-program navigation
//! (`eval_sub`'s silent moves, atomic continuation) and the scheduler loop are
//! Stage G; here each piece is exercised directly.

use spin_ast::{BinOp, Expr, ProbeKind, RecvArg, Stmt, UnOp, VarRef};
use spin_flow::{ElNode, FlowGraph, SeqId, ATOM, D_ATOM, ENDSTATE, L_ATOM};
use spin_sym::{Field, SymbolTable};

use crate::state::{Process, Runtime};

/// The result of attempting a leaf statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exec {
    /// Executed; the effect (if any) was applied.
    Done,
    /// Not executable now (a false guard, full/empty channel) — the process
    /// blocks.
    Blocked,
}

/// The simulator: runtime state plus the (immutable) flow graph and symbol
/// table, and the accumulated output.
pub struct Sim<'a> {
    pub rt: Runtime,
    pub flow: &'a FlowGraph,
    pub sym: &'a SymbolTable,
    /// stdout text accumulated so far (printf, diagnostics).
    /// Accumulated stdout as raw bytes — C's simulation writes bytes (`putchar`),
    /// so `printf("%c", v)` for `v >= 128` must emit the single byte `v`, not its
    /// multi-byte UTF-8 encoding (a `String` cannot hold a lone `0x80..=0xFF`).
    pub out: Vec<u8>,
    /// A fatal error recorded during a step (assertion, div-by-zero, …); the
    /// scheduler turns this into the oracle's error output. `pub(crate)` so the
    /// guided-trail replay ([`crate::trail`]) can emit it inline after `eval_sub`
    /// (C's `non_fatal` prints during the statement, not deferred).
    pub(crate) err: Option<String>,
    /// C's `nr_errs` (main.c:44), incremented by every `non_fatal` (main.c:1256). The
    /// simulation path ends in `alldone(nr_errs)` (main.c:1196), so this IS the process
    /// exit code — verified: three out-of-range assignments and no assert exit **3**.
    pub(crate) nr_errs: u32,
    /// Set when C would leave through `wrapup(1)` (`alldone(1)`, sched.c:368) or a
    /// `fatal()` (main.c:1273) instead of the normal `alldone(nr_errs)`, which pins the
    /// exit code at 1 no matter how many `non_fatal`s preceded it. The only `wrapup(1)`
    /// in the simulator is a violated assertion (run.c:469); `fatal()` covers division by
    /// zero (run.c:381) and `enabled(pid=thisproc)` (run.c:681).
    pub(crate) hard_exit: bool,
    /// pids currently blocked since the last successful step (`is_blocked`);
    /// when all live processes are blocked, a timeout/deadlock is detected.
    blocked: std::collections::HashSet<i32>,
    /// True while resolving a rendezvous handshake (`Rvous`): only a synchronous
    /// receive may execute.
    rvous: bool,
    /// Set when a rendezvous handshake completed during the current step. C's
    /// `complete_rendez` leaves `X_lst` pointing at the receiver, so on return the
    /// main loop sees `oX != X_lst` and silent-moves the *sender's* continuation.
    rvous_done: bool,
    rvous_receiver: Option<usize>,
    /// Source file name shown in `file:line (state N)` lines (the model path, as
    /// the oracle was invoked).
    pub fname: String,
    /// Source line of the statement currently executing (for error messages).
    cur_line: u32,
    /// The element executed in the current step (`LastStep`), for tracing.
    last_step: Option<usize>,
    /// Debug: emit a per-step trace to stderr (set from `SPIN_TRACE`). `pub(crate)` so
    /// the trail replay ([`crate::trail`]) can log its merge-chain backstop the same way.
    pub(crate) trace: bool,
    /// Label names referenced via `@label` in `ltl { }` formulas. Spin's remote
    /// label lookup registers each as a global symbol (value 0), so they appear
    /// in the `dumpglobals` block after the real globals, in first-use order.
    pub ltl_labels: Vec<String>,
    stdin_blocked: bool,
    /// Skip the end-of-run wrapup entirely. Set by the `-t` replay path AND by `-B`
    /// (`SimOpts.no_wrapup`, E3) — `pub(crate)` so [`crate::simulate_with_opts`] can set it.
    pub(crate) suppress_wrapup: bool,
    /// Struct variables whose channel fields have been materialized (C's `ini_struct`,
    /// structs.c:304). The FIRST access to any field of a struct instance creates ALL of
    /// its chan-field queues at once, in declaration order (depth-first, array-expanded) —
    /// unlike a top-level `chan`, whose queue is created lazily per-variable on first send.
    /// So a never-touched sibling field still gets a queue (dumped empty), and the qids
    /// follow declaration order regardless of which field is accessed first. Keyed by
    /// `(Some(pid) for a proctype-local struct, None for a global)` and the root var name.
    materialized_structs: std::collections::HashSet<(Option<usize>, String)>,
    /// A C `fatal()` (main.c:1260 -> `alldone(1)`) was raised mid-step: the enclosing
    /// statement must produce no further stdout (C aborts immediately, so e.g. a
    /// `printf(..., enabled(_pid))` never prints its line). Paired with `err` (the
    /// message) and `suppress_wrapup` (no end-of-run dump). `pub(crate)` so guided-trail
    /// replay ([`crate::trail`]) can stop like C's `alldone(1)` when a fatal fires mid-trail.
    pub(crate) fatal: bool,
    /// `-m` message loss (`SimOpts.m_loss`, C's `m_loss`): a send to a FULL channel
    /// succeeds by dropping the message (`q_full` returns `m_loss`, mesg.c:316). Off by
    /// default; set by [`crate::simulate_with_opts`]. Consumed by the send path (T5.2).
    pub m_loss: bool,
    /// `-t` guided-trail replay (`s_trail`, T5.6): set by [`Sim::replay_trail`]. In this
    /// mode a rendezvous send does NOT search for a receiver — `complete_rendez` returns
    /// success immediately (`if (s_trail) return 1`, sched.c:800), leaving the message in
    /// the 0-slot queue for the matching receive, which the trail schedules as a SEPARATE
    /// step. Off on the random path.
    pub(crate) s_trail: bool,
    /// `-b` no_print (`SimOpts.no_print`): gate `printf`/`printm` OUTPUT (the step still
    /// executes). Set by [`crate::simulate_with_opts`]; off by default. [E3]
    pub(crate) no_print: bool,
    /// `-p`/`-v`/… verbose display bitset (C's global `verbose`). `0` (off) keeps the
    /// default `spin -n` path byte-identical. Consumed by the per-step trace in [`Sim::run`]
    /// and the parse-time "creates proc" lines. [E3 part 2a]
    pub(crate) verbose: u32,
    /// `-jN` jumpsteps: suppress the verbose display for the first N steps (`depth >=
    /// jumpsteps`, sched.c:705). [E3 part 2a]
    pub(crate) jumpsteps: i32,
    /// C's `qh_lst` (mesg.c:25) — the `-q<N>` hidden queue numbers. See
    /// [`crate::SimOpts::qhide`].
    pub(crate) qhide: Vec<i32>,
    /// The element of the statement currently executing (C's `LastStep` for the file/line
    /// of the running statement). Set in `eval_sub`'s `Stmt` path before `exec_leaf`, so
    /// `do_send`/`do_recv` can render `-s`/`-r` message events with the send/recv
    /// statement's `file:line` (C's `n->fn->name`/`n->ln`, mesg.c:684). [E3 part 2c]
    cur_elem: Option<usize>,
    /// The receiver captured during a rendezvous handshake (C's `n_rem`/`q_rem`,
    /// mesg.c:426-429): the `-s`/`-r` display of a rendezvous send prints BOTH the sender's
    /// `Sent` events and the receiver's `Recv` events, and the receiver's are rendered here
    /// (in `s_snd`, after `complete_rendez` returns). `None` outside a rendezvous. [E3 2c]
    rvous_recv: Option<RvousRecv>,
}

/// The receiver side of a rendezvous handshake, captured by `do_recv` (under `rvous`) for
/// the sender's `s_snd` `-s`/`-r` display (C's `n_rem`/`q_rem`, mesg.c:517-534).
struct RvousRecv {
    /// The receiving process index (for `whoruns` + arg re-evaluation context).
    pidx: usize,
    /// The receive statement's element (for its `file:line`).
    elem: usize,
    /// The receive's channel reference (for the `channm` display name).
    chan: VarRef,
    /// The receive's argument list (re-evaluated for the `Recv` field values — a `_` arg
    /// shows 0, mesg.c:523-528).
    args: Vec<RecvArg>,
    /// The receive's queue id (for `queue N`).
    qid: i32,
}

impl<'a> Sim<'a> {
    /// C's `fatal(msg)` raised from `eval` (run.c:381/388): `non_fatal` prints
    /// `spin: <file>:<line>, Error: <msg>` and bumps `nr_errs`, then `alldone(1)` exits
    /// — no `#processes` dump and no "N processes created" line.
    fn eval_fatal(&mut self, msg: &str) {
        if self.err.is_none() {
            self.nr_errs += 1;
            self.hard_exit = true;
            self.fatal = true;
            self.suppress_wrapup = true;
            self.err = Some(format!(
                "spin: {}:{}, Error: {msg}\n",
                self.fname, self.cur_line
            ));
        }
    }

    /// [`Sim::eval_fatal`] for a fatal that names an element other than the one whose line
    /// `cur_line` happens to hold — the goto's own line, in C's `lineno = a->ln`
    /// (flow.c:91).
    fn step_fatal(&mut self, line: u32, msg: &str) {
        if self.err.is_none() {
            self.nr_errs += 1;
            self.hard_exit = true;
            self.fatal = true;
            self.suppress_wrapup = true;
            self.err = Some(self.fatal_line(line, msg));
        }
    }

    /// C's simulation exit status: `alldone(nr_errs)` (main.c:1196) unless the run left
    /// through `wrapup(1)` / `fatal()`, which pin it at 1 (see
    /// [`simulate_with_status`](crate::simulate_with_status)).
    pub(crate) fn status(&self) -> i32 {
        if self.hard_exit {
            1
        } else {
            self.nr_errs as i32
        }
    }

    pub fn new(rt: Runtime, flow: &'a FlowGraph, sym: &'a SymbolTable) -> Self {
        Sim {
            rt,
            flow,
            sym,
            out: Vec::new(),
            err: None,
            nr_errs: 0,
            hard_exit: false,
            blocked: std::collections::HashSet::new(),
            rvous: false,
            rvous_done: false,
            rvous_receiver: None,
            fname: String::new(),
            cur_line: 0,
            last_step: None,
            trace: std::env::var_os("SPIN_TRACE").is_some(),
            ltl_labels: Vec::new(),
            stdin_blocked: false,
            suppress_wrapup: false,
            materialized_structs: std::collections::HashSet::new(),
            fatal: false,
            m_loss: false,
            s_trail: false,
            no_print: false,
            verbose: 0,
            jumpsteps: 0,
            qhide: Vec::new(),
            cur_elem: None,
            rvous_recv: None,
        }
    }

    // ---- expression evaluation (`eval`) ----------------------------------

    /// Evaluate an expression in process `pid`'s context.
    pub fn eval(&mut self, pid: usize, e: &Expr) -> i64 {
        match e {
            Expr::Const(n) => *n,
            Expr::Mtype(name) => self.sym.mtypes.value_of(name).unwrap_or(0) as i64,
            Expr::Var(vr) => self.getval(pid, vr) as i64,
            Expr::Bin(op, l, r) => self.eval_bin(pid, *op, l, r),
            Expr::Un(op, x) => {
                let v = self.eval(pid, x);
                match op {
                    UnOp::BitNot => !v,
                    UnOp::Neg => -v,
                    UnOp::Not => (v == 0) as i64,
                }
            }
            Expr::Cond(c, t, f) => {
                if self.eval(pid, c) != 0 {
                    self.eval(pid, t)
                } else {
                    self.eval(pid, f)
                }
            }
            Expr::Timeout => self.rt.tval as i64,
            Expr::Len(vr) => {
                let q = self.getval(pid, vr);
                self.rt.channel(q).map(|c| c.len() as i64).unwrap_or(0)
            }
            Expr::GetPriority(x) => {
                let pid = self.eval(pid, x) as i32;
                self.get_priority(pid)
            }
            Expr::Probe(kind, vr) => {
                let q = self.getval(pid, vr);
                let ch = self.rt.channel(q);
                let v = match (kind, ch) {
                    (ProbeKind::Full, Some(c)) => c.is_full(),
                    (ProbeKind::Nfull, Some(c)) => !c.is_full(),
                    (ProbeKind::Empty, Some(c)) => c.is_empty(),
                    (ProbeKind::Nempty, Some(c)) => !c.is_empty(),
                    (_, None) => false,
                };
                v as i64
            }
            Expr::Run {
                name,
                args,
                priority,
                // `enable()` reads `m->val`, which the RUN production already collapsed
                // to `($7) ? $7->val : 0` (spin.y:837) — so an absent clause and
                // `priority 0` hand the same 0 down, and only the has_priority COUNT
                // tells them apart. What `Sim::enable` then DOES with a 0 is not yet C's:
                // C clamps it to 1 (`if (m->val < 1) m->val = 1;`, sched.c:235-237) and
                // never consults the proctype header, while the port falls back to the
                // header-derived flow weight. They agree today only because a passive
                // proctype's flow weight is the codegen default 1 — ROADMAP 5.1/B42's to
                // fix, not this step's. Passing `unwrap_or(0)` is exactly what C passes.
                // (B4)
                ..
            } => self.enable(pid, name, args, priority.unwrap_or(0)),
            Expr::Recv { chan, args, random } => {
                (self.recv_ready(pid, chan, args, *random) == Exec::Done) as i64
            }
            Expr::RemoteLabel {
                proc, index, label, ..
            } => {
                (self.remote_pc(pid, proc, index.as_deref()) == self.remote_label_num(proc, label))
                    as i64
            }
            Expr::RemotePc { proc, index } => self.remote_pc(pid, proc, index.as_deref()) as i64,
            Expr::RemoteLabelNum { proc, label, .. } => self.remote_label_num(proc, label) as i64,
            Expr::Enabled(x) => {
                // Guided-trail replay: `enabled()` returns 1 unconditionally (run.c:416,
                // `case ENABLED: if (s_trail) return 1;`) — BEFORE evaluating the argument
                // (so a side-effecting arg like `enabled(run P())` is not run), and BEFORE
                // `pc_enabled`, which would raise the `enabled(_pid==thisproc)` fatal. The
                // trail already encodes the schedule, so the enabledness question is moot.
                if self.s_trail {
                    return 1;
                }
                let target = self.eval(pid, x) as i32;
                self.pc_enabled(pid, target)
            }
            Expr::PcValue(x) => {
                let target = self.eval(pid, x) as i32;
                self.pc_value_of(target)
            }
            // A `c_expr { ... }` embedded-C guard is UNINTERPRETED in simulation
            // (run.c:456, `C_EXPR if (!analyze)`): C does not evaluate the C — it PRINTS
            // `<name>:\t<body>` (`plunk_expr` = the raw body, no parens) and returns
            // executable (1). Reached once per step on the `-t` path (via `exec_leaf`);
            // the random scheduler evaluates a leaf guard once per step too. `analyze` is
            // always false in the simulator. (Pairs with the `has_code` "uninterpreted"
            // warning + the `Stmt::CCode` statement print.)
            Expr::CExpr { name, body, .. } => {
                if !self.fatal {
                    self.out
                        .extend_from_slice(format!("{name}:\t{body}\n").as_bytes());
                }
                1
            }
            // Remaining forms (remote vars, np_) arrive in later iterations.
            _ => 0,
        }
    }

    /// `enabled(pid)` (C `pc_enabled`, run.c:673): is the process selected by the
    /// argument value executable at its current control point (C `Enabled0`, which
    /// — unlike `enabled_proc` — ignores `provided`)? Using the caller's own pid is
    /// fatal (run.c:681). The argument is resolved via the same `run_lst` walk as
    /// `pc_value` (see [`Self::live_by_index`]).
    fn pc_enabled(&mut self, cur: usize, target: i32) -> i64 {
        if target == self.rt.procs[cur].pid {
            // C `fatal()` (main.c:1260) prints "spin: file:line, Error: <msg>" and
            // exits via `alldone(1)` — no `#processes` dump, no "N created" line.
            // (For the exotic case of `enabled(_pid)` in a process's local
            // *initializer*, `cur_line` is 0 — local inits carry no per-init source
            // line — so the fatal's line is 0 rather than the decl's; a line-only
            // divergence on invalid input in an exotic spot.)
            let name = self.rt.procs[cur].name.clone();
            self.err.get_or_insert_with(|| {
                format!(
                    "spin: {}:{}, Error: used: enabled(pid=thisproc) [{name}]\n",
                    self.fname, self.cur_line
                )
            });
            self.nr_errs += 1; // `fatal` calls `non_fatal` first (main.c:1262)
            self.hard_exit = true;
            self.fatal = true;
            self.suppress_wrapup = true;
            return 0;
        }
        let Some(pidx) = self.live_by_index(target) else {
            return 0;
        };
        let pc = self.rt.procs[pidx].pc;
        match pc {
            Some(pc) => self.enabled0(pidx, pc) as i64,
            None => 0,
        }
    }

    /// C `Enabled0` (run.c:633) as used by the `enabled(pid)` builtin: structural
    /// executability of element `e` in process `pidx`'s context. Identical to the
    /// scheduler's [`Self::enabled_el`] except at the `-end-` terminal (`ElNode::Stop`
    /// = C's `'@'`), which C treats as executable iff `pidx` is the highest-numbered
    /// live process (`X_lst->pid == nproc-nstop-1`, run.c:641) — the rule that lets a
    /// finished process take its end transition in LIFO order. The scheduler encodes
    /// that rule in its own `highest` gate, so `enabled_el` keeps `Stop => false`; the
    /// builtin needs the faithful terminal answer, hence this dedicated variant.
    fn enabled0(&mut self, pidx: usize, e: usize) -> bool {
        match self.flow.els[e].node.clone() {
            ElNode::Stop => self.rt.procs[pidx].pid == self.rt.nproc - self.rt.nstop - 1,
            ElNode::Goto {
                target: Some(t), ..
            } => self.enabled0(pidx, self.huntele(t, self.flow.els[e].status)),
            ElNode::Goto { target: None, .. } => false,
            ElNode::Nop | ElNode::Break => {
                self.flow.els[e].nxt.is_some_and(|n| self.enabled0(pidx, n))
            }
            ElNode::Unless { normal, escape } => [normal, escape].into_iter().any(|s| {
                self.flow.seqs[s]
                    .frst
                    .is_some_and(|f| self.enabled0(pidx, f))
            }),
            ElNode::Seq { body, .. } => self.flow.seqs[body]
                .frst
                .is_some_and(|f| self.enabled0(pidx, f)),
            ElNode::Branch { options, .. } => {
                options.into_iter().any(|s| self.option_executable(pidx, s))
            }
            ElNode::Stmt(s) => self.stmt_enabled(pidx, &s),
        }
    }

    /// `pc_value(pid)` (C `pc_value`, guided.c:419): the seqno (control state) of
    /// the process selected by `target`, via the same `run_lst` walk as
    /// `enabled()`; 0 if there is no such live process.
    fn pc_value_of(&self, target: i32) -> i64 {
        match self.live_by_index(target) {
            Some(pidx) => self.rt.procs[pidx]
                .pc
                .map(|pc| self.flow.els[pc].seqno as i64)
                .unwrap_or(0),
            None => 0,
        }
    }

    /// Resolve an `enabled()`/`pc_value()` argument to a live-process index exactly
    /// as C does (`pc_enabled`/`pc_value`): walk `run_lst` (newest-first) with a
    /// counter from `nproc-nstop`, decrement before each compare, and match when it
    /// equals `target`. That counter is the live-process ordinal in creation order
    /// (0 = oldest live), which equals the real pid until a process stops.
    fn live_by_index(&self, target: i32) -> Option<usize> {
        let mut i = self.rt.nproc - self.rt.nstop;
        for &pidx in &self.rt.run_lst {
            i -= 1;
            if i == target {
                return Some(pidx);
            }
        }
        None
    }

    // C's `remotevar` for the `_p` pseudo-variable (sched.c:1138-1183): resolve
    // `proc[prno]` by walking the live run list in SLOT order and return that slot's
    // current pc seqno — NOT a `(pid, name)`-keyed lookup. When slot `prno` holds a
    // DIFFERENT proctype than the one named, C still uses it but first prints a runtime
    // diagnostic (`remote reference error …` + a non_fatal `refers to wrong proctype`),
    // once per evaluation of the reference. `proc[i]@label` decomposes to
    // `remote_pc(proc[i]) == label_seqno`, so this is the `@`-ref path. W13 (§3.11).
    fn remote_pc(&mut self, pid: usize, proc: &str, index: Option<&Expr>) -> i32 {
        // `prno`: the referenced pid. With an index it is the evaluated value (C
        // `eval(n->lft->lft)`); without one it is `f_pid(name)` — the pid of the named
        // proctype's live instance (C `f_pid`, sched.c:1149). A negative / absent
        // process yields 0 (C `prno < 0` guard, sched.c:1159).
        let prno = match index {
            Some(i) => self.eval(pid, i) as i32,
            None => match self
                .rt
                .run_lst
                .iter()
                .find(|&&pidx| self.rt.procs[pidx].name == proc)
            {
                Some(&pidx) => self.rt.procs[pidx].pid,
                None => return 0,
            },
        };
        if prno < 0 {
            return 0;
        }
        // C `i = nproc - nstop (+ Skip_claim); for (Y=run_lst; Y; Y=Y->nxt) if (--i==prno)`
        // (sched.c:1169-1171) — the live-slot walk, newest-first, exactly `live_by_index`.
        let Some(slot) = self.live_by_index(prno) else {
            return 0;
        };
        // C `if (strcmp(Y->n->name, name) != 0)` (sched.c:1172): slot `prno` holds a
        // different proctype — print the diagnostic (a `printf` line + a non_fatal), but
        // still fall through and return this process's value.
        let yname = self.rt.procs[slot].name.clone();
        if yname != proc {
            let msg = format!(
                "spin: remote reference error on '{proc}[{prno}]'\n\
                 spin: {}:{}, Error: refers to wrong proctype '{yname}'\n",
                self.fname, self.cur_line
            );
            self.nr_errs += 1; // sched.c:1175 `non_fatal`
            self.emit(&msg);
        }
        // C `if (strcmp(n->sym->name, "_p") == 0) { if (Y->pc) return Y->pc->seqno; }`
        // (sched.c:1177-1179): the `_p` pc-value is the found slot's current pc seqno.
        self.rt.procs[slot]
            .pc
            .map(|pc| self.flow.els[pc].seqno)
            .unwrap_or(0)
    }

    fn remote_label_num(&self, proc: &str, label: &str) -> i32 {
        self.flow
            .procs
            .iter()
            .find(|pe| pe.name == proc)
            .and_then(|pe| pe.labels.get(label))
            .map(|&e| self.flow.els[e].seqno)
            .unwrap_or(0)
    }

    /// `&&`/`||` short-circuit exactly like C `eval` (`run.c:401-402`); the rest
    /// evaluate both sides.
    fn eval_bin(&mut self, pid: usize, op: BinOp, l: &Expr, r: &Expr) -> i64 {
        if op == BinOp::And {
            return ((self.eval(pid, l) != 0) && (self.eval(pid, r) != 0)) as i64;
        }
        if op == BinOp::Or {
            return ((self.eval(pid, l) != 0) || (self.eval(pid, r) != 0)) as i64;
        }
        let a = self.eval(pid, l);
        let b = self.eval(pid, r);
        match op {
            BinOp::Add => a + b,
            BinOp::Sub => a - b,
            BinOp::Mul => a * b,
            BinOp::Div => {
                if b == 0 {
                    // run.c:381 `fatal("division by zero")` -> `non_fatal` (the
                    // `spin: <file>:<line>, Error: <msg>` line + `nr_errs++`) then
                    // `alldone(1)`, so there is NO end-of-run wrapup dump.
                    self.eval_fatal("division by zero");
                    0
                } else {
                    a / b
                }
            }
            BinOp::Mod => {
                if b == 0 {
                    // run.c:388, the same `fatal`.
                    self.eval_fatal("taking modulo of zero");
                    0
                } else {
                    a % b
                }
            }
            BinOp::BitAnd => a & b,
            BinOp::BitXor => a ^ b,
            BinOp::BitOr => a | b,
            BinOp::Eq => (a == b) as i64,
            BinOp::Ne => (a != b) as i64,
            BinOp::Gt => (a > b) as i64,
            BinOp::Lt => (a < b) as i64,
            BinOp::Ge => (a >= b) as i64,
            BinOp::Le => (a <= b) as i64,
            // `wrapping_*` matches `<<`/`>>` for in-range counts but, unlike
            // `<<`/`>>`, never panics on a pathological (negative/oversized) RHS.
            BinOp::Shl => a.wrapping_shl(b as u32),
            BinOp::Shr => a.wrapping_shr(b as u32),
            BinOp::And | BinOp::Or => unreachable!(),
        }
    }

    // ---- variable access (`getval`/`setval`) ------------------------------

    /// Read a variable reference: process-local first, then global, then an
    /// mtype constant, then the predefined `_pid` (`getval`/`lookup`).
    pub fn getval(&mut self, pid: usize, vr: &VarRef) -> i32 {
        if vr.field.is_some() {
            let key = self.dotted_key(pid, vr);
            self.ensure_field_cell(pid, vr);
            // A struct-field channel's per-instance queue is created on first access
            // (`ensure_chan` reads the field cell's `chan_init`, §3.6).
            self.ensure_chan(pid, &key, 0);
            let proc = &self.rt.procs[pid];
            if let Some(cell) = proc.locals.get(&key) {
                return cell.get(0);
            }
            if let Some(cell) = self.rt.globals.get(&key) {
                return cell.get(0);
            }
            return 0;
        }
        let idx = match self.var_slot_count(pid, vr) {
            // Out-of-bounds read reports the indexing error and yields 0.
            Some(nel) => match self.check_index(pid, vr, nel) {
                Some(i) => i,
                None => return 0,
            },
            None => 0,
        };
        self.ensure_chan(pid, &vr.name, idx);
        let proc = &self.rt.procs[pid];
        if let Some(cell) = proc.locals.get(&vr.name) {
            return cell.get(idx);
        }
        if let Some(cell) = self.rt.globals.get(&vr.name) {
            return cell.get(idx);
        }
        if let Some(v) = self.sym.mtypes.value_of(&vr.name) {
            return v;
        }
        if vr.name == "_pid" {
            return proc.pid;
        }
        if vr.name == "_priority" {
            return proc.priority as i32;
        }
        if vr.name == "_nr_pr" {
            return self.rt.nproc - self.rt.nstop;
        }
        0
    }

    /// Write a variable reference (process-local first, else global), masking to
    /// the cell's width (`setval`/`cast_val`).
    pub fn setval(&mut self, pid: usize, vr: &VarRef, v: i32) {
        // C `r->setat = depth` on every write (sched.c:1033) — drives the `-g`/`-l`
        // per-step "changed this step" gate.
        let depth = self.rt.depth;
        if vr.field.is_some() {
            let key = self.dotted_key(pid, vr);
            self.ensure_field_cell(pid, vr);
            let (type_code, truncated, masked) =
                if let Some(cell) = self.rt.procs[pid].locals.get_mut(&key) {
                    let old = cell.vals[0];
                    let t = cell.set(0, v);
                    if cell.vals[0] != old {
                        cell.setat = depth;
                    }
                    (cell.type_code, t, cell.vals[0])
                } else if let Some(cell) = self.rt.globals.get_mut(&key) {
                    let old = cell.vals[0];
                    let t = cell.set(0, v);
                    if cell.vals[0] != old {
                        cell.setat = depth;
                    }
                    (cell.type_code, t, cell.vals[0])
                } else {
                    return;
                };
            if truncated {
                self.nr_errs += 1; // vars.c:192 `non_fatal`
                self.emit(&format!(
                    "spin: {}:{}, Error: value ({}->{} ({})) truncated in assignment\n",
                    self.fname, self.cur_line, v, masked, type_code
                ));
            }
            return;
        }
        if vr.name == "_priority" {
            let old = self.rt.procs[pid].priority;
            self.rt.priority_sum += v as i64 - old;
            self.rt.procs[pid].priority = v as i64;
            return;
        }
        let idx = match self.var_slot_count(pid, vr) {
            // Out-of-bounds write reports the indexing error and is suppressed.
            Some(nel) => match self.check_index(pid, vr, nel) {
                Some(i) => i,
                None => return,
            },
            None => return,
        };
        let proc = &mut self.rt.procs[pid];
        // C `setglobal`/`Lval_struct` update `setat` ONLY when the value actually changes
        // (`if (oval != nval)`, vars.c:208 / structs.c:230) — a `turn = _pid` that rewrites
        // the same value must NOT re-flag the variable as changed this step.
        let (type_code, truncated, masked) = if let Some(cell) = proc.locals.get_mut(&vr.name) {
            let old = cell.vals[idx];
            let t = cell.set(idx, v);
            if cell.vals[idx] != old {
                cell.setat = depth;
            }
            (cell.type_code, t, cell.vals[idx])
        } else if let Some(cell) = self.rt.globals.get_mut(&vr.name) {
            let old = cell.vals[idx];
            let t = cell.set(idx, v);
            if cell.vals[idx] != old {
                cell.setat = depth;
            }
            (cell.type_code, t, cell.vals[idx])
        } else {
            return;
        };
        if truncated {
            // `cast_val`'s non-fatal "value truncated in assignment" warning
            // (vars.c:192 `non_fatal`).
            self.nr_errs += 1;
            self.emit(&format!(
                "spin: {}:{}, Error: value ({}->{} ({})) truncated in assignment\n",
                self.fname, self.cur_line, v, masked, type_code
            ));
        }
    }

    /// Lazily create the channel a `chan` variable refers to, on first access
    /// (`checkvar`): a chan cell whose slot is still 0 and which has an
    /// initializer gets a freshly-`qmake`d channel. This is what makes qids
    /// follow access order, matching the oracle.
    fn ensure_chan(&mut self, pid: usize, name: &str, idx: usize) {
        // Find the cell (local first, then global) and check whether this slot
        // needs a channel created.
        let ci = {
            let local = self.rt.procs[pid].locals.get(name);
            let cell = local.or_else(|| self.rt.globals.get(name));
            match cell {
                Some(c) if c.chan_init.is_some() => {
                    let i = idx.min(c.vals.len() - 1);
                    if c.vals[i] == 0 {
                        Some(c.chan_init.clone().unwrap())
                    } else {
                        None
                    }
                }
                _ => None,
            }
        };
        if let Some(ci) = ci {
            let local = self.rt.procs[pid].locals.get_mut(name);
            if let Some(c) = local.or_else(|| self.rt.globals.get_mut(name)) {
                let mut needed = Vec::new();
                for (i, v) in c.vals.iter().enumerate() {
                    if *v == 0 {
                        needed.push(i);
                    }
                }
                for i in needed {
                    let qid = self.rt.make_channel(&ci);
                    let local = self.rt.procs[pid].locals.get_mut(name);
                    if let Some(c) = local.or_else(|| self.rt.globals.get_mut(name)) {
                        c.vals[i] = qid;
                    }
                }
            }
        }
    }

    /// C's `ini_struct` (structs.c:304) for the ROOT struct variable of `vr`: on the
    /// first touch of *any* field, create a queue for *every* channel field of the whole
    /// instance, in declaration order — depth-first through nested structs, expanded over
    /// each struct array's `nel`. Top-level `chan`s stay lazy (created per-variable on
    /// first send); only struct fields are eager, matching spin's simulator. So a
    /// never-accessed sibling field still gets a queue (dumped empty) and the qids follow
    /// declaration order regardless of which field is accessed first.
    fn ensure_struct_materialized(&mut self, pid: usize, vr: &VarRef) {
        let ctx = self.rt.procs[pid].context.clone();
        // Root facts (nel/is_array/user_type) come from the base symbol; a local shadows
        // a global of the same name (`lookup` honors context).
        let (user, nel, is_arr) = match self.sym.lookup(Some(&ctx), &vr.name) {
            Some(s) if s.type_code == spin_sym::STRUCT => match &s.user_type {
                Some(u) => (u.clone(), s.nel.max(1), s.is_array || s.nel > 1),
                None => return,
            },
            _ => return,
        };
        // A local shadows a global of the same name; a local's queues live in this proc.
        let local_pid = self.rt.procs[pid]
            .locals
            .contains_key(&vr.name)
            .then_some(pid);
        self.materialize_struct_root(local_pid, &vr.name, &user, nel, is_arr);
    }

    /// Materialize a GLOBAL struct's channel fields at DUMP time — C's `dump_struct`
    /// calls `ini_struct` before walking (structs.c:489), so a global struct that was
    /// NEVER touched during execution still has its queues created (dumped empty) in
    /// declaration order. Idempotent: an already-materialized struct keeps its qids.
    fn materialize_global_struct(&mut self, name: &str, user: &str, nel: i32, is_arr: bool) {
        self.materialize_struct_root(None, name, user, nel.max(1), is_arr);
    }

    /// Create every channel field's queue+cell of a struct instance in declaration order
    /// (C's `ini_struct`, structs.c:304), expanded over the root's own `nel`. `local_pid`
    /// = `Some(pid)` for a proctype-local struct, `None` for a global. Idempotent per root.
    fn materialize_struct_root(
        &mut self,
        local_pid: Option<usize>,
        name: &str,
        user: &str,
        nel: i32,
        is_arr: bool,
    ) {
        if !self
            .materialized_structs
            .insert((local_pid, name.to_string()))
        {
            return;
        }
        for ix in 0..nel {
            let prefix = if is_arr {
                format!("{name}[{ix}]")
            } else {
                name.to_string()
            };
            self.materialize_struct_chans(local_pid, &prefix, user);
        }
    }

    /// Recurse struct `user` at instance path `prefix`, creating each channel field's
    /// queue+cell in declaration order (C's `ini_struct` field walk, structs.c:316). A
    /// nested struct-array field expands per element; a chan-array field is one queue per
    /// element. Non-chan leaves stay lazy (default 0 on read).
    fn materialize_struct_chans(&mut self, local_pid: Option<usize>, prefix: &str, user: &str) {
        let Some(sd) = self.sym.struct_def(user).cloned() else {
            return;
        };
        for f in &sd.fields {
            let is_arr = f.is_array || f.nel > 1;
            for ix in 0..f.nel.max(1) {
                let elem = if is_arr {
                    format!("{prefix}.{}[{ix}]", f.name)
                } else {
                    format!("{prefix}.{}", f.name)
                };
                if f.type_code == spin_sym::STRUCT {
                    if let Some(u) = &f.user_type {
                        self.materialize_struct_chans(local_pid, &elem, u);
                    }
                } else if f.type_code == spin_sym::CHAN {
                    if let Some(ci) = &f.chan_init {
                        let qid = self.rt.make_channel(ci);
                        let mut cell = crate::Cell::new(spin_sym::CHAN, f.nbits, 1);
                        cell.chan_init = Some(ci.clone());
                        cell.set(0, qid);
                        match local_pid {
                            Some(pid) => self.rt.procs[pid].locals.insert(elem, cell),
                            None => self.rt.globals.insert(elem, cell),
                        };
                    }
                }
            }
        }
    }

    fn ensure_field_cell(&mut self, pid: usize, vr: &VarRef) {
        // C's `ini_struct` (structs.c:304) materializes a struct instance's channel
        // fields as a group on first touch — before this single field's cell is created —
        // so their qids follow declaration order and untouched siblings still get a queue.
        self.ensure_struct_materialized(pid, vr);
        let key = self.dotted_key(pid, vr);
        if self.rt.procs[pid].locals.contains_key(&key) || self.rt.globals.contains_key(&key) {
            return;
        }
        let ctx = &self.rt.procs[pid].context;
        let Some(info) = self.sym.resolve(Some(ctx), vr) else {
            return;
        };
        let mut cell = crate::Cell::new(info.type_code, info.nbits, 1);
        // An initialized `chan c = [N] of {…}` field carries its initializer so
        // `ensure_chan` can lazily `qmake` this instance's queue (§3.6).
        cell.chan_init = info.chan_init.clone();
        // finding 019: a field with a scalar/array default (`typedef T { byte x = 3 }`)
        // initializes to it at struct creation (C's `ini_struct` copies the template).
        // A scalar init broadcasts to every element; a `{list}` init is per-element.
        if let Some(init) = &info.scalar_init {
            let v = match init {
                spin_ast::Init::Scalar(e) => spin_ast::fold_const(e),
                spin_ast::Init::Array(vals) => {
                    let mut leaf: &VarRef = vr;
                    while let Some(f) = leaf.field.as_deref() {
                        leaf = f;
                    }
                    let idx = if leaf.index.is_some() {
                        self.index_of(pid, leaf)
                    } else {
                        0
                    };
                    vals.get(idx).map(|n| *n as i32)
                }
                spin_ast::Init::Chan(_) => None,
            };
            if let Some(n) = v {
                cell.set(0, n);
            }
        }
        if self.rt.procs[pid].locals.contains_key(&vr.name) {
            self.rt.procs[pid].locals.insert(key, cell);
        } else {
            self.rt.globals.insert(key, cell);
        }
    }

    fn dotted_key(&mut self, pid: usize, vr: &VarRef) -> String {
        let mut s = vr.name.clone();
        if vr.index.is_some() {
            s.push('[');
            s.push_str(&self.index_of(pid, vr).to_string());
            s.push(']');
        }
        let mut cur = vr.field.as_deref();
        while let Some(f) = cur {
            s.push('.');
            s.push_str(&f.name);
            if f.index.is_some() {
                s.push('[');
                s.push_str(&self.index_of(pid, f).to_string());
                s.push(']');
            }
            cur = f.field.as_deref();
        }
        s
    }

    /// The array index of a reference (0 for scalars), evaluating `[expr]`.
    fn index_of(&mut self, pid: usize, vr: &VarRef) -> usize {
        match &vr.index {
            Some(e) => self.eval(pid, e).max(0) as usize,
            None => 0,
        }
    }

    /// Slot count of the stored variable `vr` names (local shadows global), or
    /// `None` if it is not a stored variable (an mtype constant, `_pid`, …).
    fn var_slot_count(&self, pid: usize, vr: &VarRef) -> Option<usize> {
        self.rt.procs[pid]
            .locals
            .get(&vr.name)
            .or_else(|| self.rt.globals.get(&vr.name))
            .map(|c| c.vals.len())
    }

    /// Bounds-check an indexed access against an `nel`-slot variable (`in_bound`),
    /// evaluating the index exactly once. An unindexed reference yields `Some(0)`.
    /// An out-of-range index emits the oracle's two-line indexing error and
    /// returns `None` (callers read 0 / suppress the write).
    fn check_index(&mut self, pid: usize, vr: &VarRef, nel: usize) -> Option<usize> {
        let Some(e) = vr.index.as_deref() else {
            return Some(0);
        };
        let raw = self.eval(pid, e);
        if raw < 0 || raw as usize >= nel {
            self.emit(&format!(
                "spin: indexing {}[{}] - size is {}\n",
                vr.name, raw, nel
            ));
            self.nr_errs += 1; // sched.c:997 `non_fatal`
            self.emit(&format!(
                "spin: {}:{}, Error: indexing array '{}'\n",
                self.fname, self.cur_line, vr.name
            ));
            return None;
        }
        Some(raw as usize)
    }

    // ---- statement effect (`eval` statement cases) ------------------------

    /// Attempt a leaf statement: check executability and, if executable, apply
    /// its effect. (Send/recv arrive in Stage F; control-flow nodes never reach
    /// here.)
    pub fn exec_leaf(&mut self, pid: usize, s: &Stmt) -> Exec {
        // During a rendezvous handshake only a synchronous receive may run
        // (`eval_sync`).
        if self.rvous && !matches!(s, Stmt::Recv { .. }) {
            return Exec::Blocked;
        }
        match s {
            Stmt::Assign(vr, e) => {
                let v = self.eval(pid, e) as i32;
                self.setval(pid, vr, v);
                Exec::Done
            }
            Stmt::Incr(vr) => {
                let v = self.getval(pid, vr);
                self.setval(pid, vr, v + 1);
                Exec::Done
            }
            Stmt::Decr(vr) => {
                let v = self.getval(pid, vr);
                self.setval(pid, vr, v - 1);
                Exec::Done
            }
            // A bare expression is a guard: executable iff it evaluates nonzero.
            Stmt::Expr(e) => {
                if self.eval(pid, e) != 0 {
                    Exec::Done
                } else {
                    Exec::Blocked
                }
            }
            // `else` executability is decided by option selection; reached
            // directly it always succeeds.
            Stmt::Else => Exec::Done,
            Stmt::Print { fmt, args } => {
                let s = self.interprint(pid, fmt, args);
                // A fatal raised while evaluating an argument (C `alldone(1)`)
                // aborts before the line is printed. `-b` (no_print) suppresses the
                // OUTPUT only — the step still executes (run.c:522).
                if !self.fatal && !self.no_print {
                    self.out.extend_from_slice(&s);
                }
                Exec::Done
            }
            Stmt::Printm(e) => {
                let v = self.eval(pid, e) as i32;
                let name = self.mtype_text(pid, e, v);
                let t = self.tagged(pid, name.as_bytes());
                if !self.fatal && !self.no_print {
                    self.out.extend_from_slice(&t);
                }
                Exec::Done
            }
            Stmt::Assert(e) => {
                if self.eval(pid, e) == 0 {
                    // `spin: file:line, Error: assertion violated` then the text
                    // of the failed assertion (`run.c` ASSERT case).
                    let text = render_expr(e);
                    // run.c:464 `non_fatal("assertion violated")`, then `wrapup(1)` —
                    // except under `-t`, where run.c:468 returns and the run continues to
                    // its normal `alldone(nr_errs)`.
                    if self.err.is_none() {
                        self.nr_errs += 1;
                        self.hard_exit = !self.s_trail;
                    }
                    self.err.get_or_insert_with(|| {
                        format!(
                            "spin: {}:{}, Error: assertion violated\n\
                             spin: text of failed assertion: assert({})\n",
                            self.fname, self.cur_line, text
                        )
                    });
                }
                Exec::Done
            }
            Stmt::Send { chan, args, sorted } => self.do_send(pid, chan, args, *sorted),
            Stmt::Recv {
                chan,
                args,
                random,
                poll,
            } => self.do_recv(pid, chan, args, *random, *poll),
            Stmt::SetPriority(who, val) => {
                let target = self.eval(pid, who) as i32;
                let prio = self.eval(pid, val);
                self.set_priority(target, prio);
                Exec::Done
            }
            // A `c_code { ... }` embedded-C statement is UNINTERPRETED in `spin`
            // simulation (run.c:450, `C_CODE if (!analyze)`): it is not executed, only
            // PRINTED as `<name>:\t{ <body> }` (`plunk_inline(fd, name, 0, 1)`,
            // spinlex.c:997-1014 → `{ ` + raw body + ` }\n`), then reported executable.
            // The state is therefore unchanged — hence the `has_code` "uninterpreted"
            // warning `simulate_with_opts` emits up front. `analyze` is always false in
            // the simulator.
            Stmt::CCode { name, body, .. } => {
                if !self.fatal {
                    self.out
                        .extend_from_slice(format!("{name}:\t{{ {body} }}\n").as_bytes());
                }
                Exec::Done
            }
            // No-effect / deferred statements (run, set_priority, …) are
            // executable; effects beyond the above arrive in later iterations.
            _ => Exec::Done,
        }
    }

    fn get_priority(&self, pid: i32) -> i64 {
        self.rt
            .procs
            .iter()
            .find(|p| p.pid == pid)
            .map(|p| p.priority)
            .unwrap_or(0)
    }

    fn set_priority(&mut self, pid: i32, prio: i64) {
        let Some(pidx) = self.rt.procs.iter().position(|p| p.pid == pid) else {
            return;
        };
        let old = self.rt.procs[pidx].priority;
        self.rt.procs[pidx].priority = prio;
        self.rt.priority_sum += prio - old;
        self.emit(&format!(
            "{:3}: setting priority of proc {} ({}) to {}\n",
            self.rt.depth, pid, self.rt.procs[pidx].name, prio
        ));
    }

    /// `ch ! args` / `ch !! args`: send. Each argument is width-masked to its field type
    /// ([`Self::cast_to_slots`]), then delivered by one of three paths
    /// (`a_snd`/`sa_snd`/`s_snd`): a rendezvous channel offers the message and completes a
    /// handshake (blocking if no receiver is ready), a sorted send (`!!`) inserts keeping
    /// the queue ordered, and a plain send appends FIFO (blocking if the queue is full).
    /// The channel's EXPANDED scalar slot types `(type_code, nbits)` — a struct-typed
    /// message field recurses into its typedef's leaves (`Cnt_flds`), a scalar field is
    /// one slot. Drives per-slot masking in [`Self::build_message`].
    fn chan_slot_types(&self, q: i32) -> Vec<(i32, i32)> {
        let Some(ch) = self.rt.channel(q) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, &code) in ch.fields.iter().enumerate() {
            if code == spin_sym::STRUCT {
                if let Some(u) = ch.field_user_types.get(i).and_then(|u| u.as_deref()) {
                    self.push_struct_leaf_types(u, &mut out);
                    continue;
                }
            }
            out.push((code, 0));
        }
        out
    }

    fn push_struct_leaf_types(&self, user: &str, out: &mut Vec<(i32, i32)>) {
        let Some(sd) = self.sym.struct_def(user) else {
            return;
        };
        for f in &sd.fields {
            if f.type_code == spin_sym::STRUCT {
                if let Some(u) = &f.user_type {
                    self.push_struct_leaf_types(u, out);
                }
            } else {
                for _ in 0..self.field_leaf_count(f) {
                    out.push((f.type_code, f.nbits));
                }
            }
        }
    }

    fn do_send(&mut self, pid: usize, chan: &VarRef, args: &[Expr], sorted: bool) -> Exec {
        let q = self.getval(pid, chan);
        // `qsend`'s first act (mesg.c:139-145): `whichq = eval(n->lft)-1`, and
        //     if (whichq == -1)
        //     {   printf("Error: sending to an uninitialized chan\n");
        //         return 0;
        //     }
        // i.e. a chan variable still holding its default 0 — declared `chan c;` with no
        // `= [n] of {…}`. C PRINTS AND CONTINUES (returns 0 = not executable), so the
        // surrounding trace is unchanged and the line simply repeats on every attempt.
        // Note the message names no channel, unlike the receive one. A `whichq` that is
        // merely out of range falls past this to the silent `return 0` (mesg.c:153). (N7)
        if q == 0 {
            self.out
                .extend_from_slice(b"Error: sending to an uninitialized chan\n");
            return Exec::Blocked;
        }
        let (full, rendez) = match self.rt.channel(q) {
            Some(c) => (c.is_full(), c.is_rendezvous()),
            None => return Exec::Blocked,
        };
        // Expand the args to raw field VALUES (one eval each — C's parse-time `structexp`
        // + `a_snd`'s single `eval(m->lft)` per field): a whole-struct arg expands to its
        // leaves. `raw` (UNCAST) is what the `-s` display shows (C passes `New`/`eval`, not
        // the stored value, mesg.c:334/497 — so `q!300` on a byte chan shows `Send 300`
        // while the queue holds `44`); its slot-cast form is what the queue stores.
        let raw = self.expand_send_vals(pid, args);
        // The send statement's `file:line` for the `-s` event (C's `n->fn->name`/`n->ln`),
        // captured BEFORE `complete_rendez`, which overwrites `cur_elem` with the receiver's.
        let (sfile, sline) = self.stmt_loc();

        if rendez {
            // `s_snd` casts (and warns on truncation) the whole offer BEFORE looking for a
            // receiver (mesg.c:474-480), so a rendezvous send that finds no receiver still
            // emits the warning. Offer the message, then look for a matching receiver;
            // withdraw it if none is ready (`complete_rendez`).
            let msg = self.cast_send_msg(q, &raw);
            self.rt.channel_mut(q).unwrap().contents = vec![msg];
            self.rvous_recv = None;
            if self.complete_rendez(pid) {
                // `-s` shows the sender's `Sent` events, then — only when `-s` is ALSO set,
                // as C nests the receiver's `Recv` loop inside the `verbose&16` block AND
                // guards it with `verbose&8` (s_snd, mesg.c:492/529) — the receiver's `Recv`
                // events. So `-r` alone prints nothing for a rendezvous.
                if self.verbose & 16 != 0 && self.rt.depth >= self.jumpsteps {
                    self.sr_send_display(pid, &sfile, sline, &raw, q, chan, "Sent ", "rv-send");
                    if self.verbose & 8 != 0 {
                        if let Some(r) = self.rvous_recv.take() {
                            self.sr_rvous_recv_display(&r);
                        }
                    }
                }
                Exec::Done
            } else {
                self.rt.channel_mut(q).unwrap().contents.clear();
                Exec::Blocked
            }
        } else if full {
            // `-m` message loss: `a_snd` returns before the store loop on a full queue
            // (mesg.c:310-316), so the send "succeeds" by DROPPING the message (nothing
            // enqueued) instead of blocking. No `-s` display (a_snd returns before it).
            if self.m_loss {
                Exec::Done
            } else {
                Exec::Blocked
            }
        } else {
            // `a_snd` casts (and warns on truncation) each field as it stores it
            // (mesg.c:328). A full queue returned above before this point, so no cast/warn
            // happens for a blocked/lost send (matching C).
            let msg = self.cast_send_msg(q, &raw);
            {
                let ch = self.rt.channel_mut(q).unwrap();
                if sorted {
                    // `sa_snd`: insert keeping the queue sorted by message value.
                    let pos = ch.contents.partition_point(|m| m < &msg);
                    ch.contents.insert(pos, msg);
                } else {
                    ch.contents.push(msg);
                }
            }
            // `-s` async send events (a_snd, mesg.c:333-352).
            if self.verbose & 16 != 0 && self.rt.depth >= self.jumpsteps {
                self.sr_send_display(pid, &sfile, sline, &raw, q, chan, "Send ", "send");
            }
            Exec::Done
        }
    }

    /// Expand a send's arguments to their raw scalar field VALUES (one `eval` each), a
    /// whole-struct arg spilling to its leaves — the flatten half of the former
    /// `build_message` (see [`Self::do_send`] for why raw + cast are kept separate). [E3 2c]
    fn expand_send_vals(&mut self, pid: usize, args: &[Expr]) -> Vec<i32> {
        let mut vals = Vec::new();
        for e in args {
            if let Expr::Var(vr) = e {
                if let Some(user) = self.struct_type_for_var(pid, vr) {
                    for leaf in self.struct_leaf_refs(&user, vr) {
                        vals.push(self.getval(pid, &leaf));
                    }
                    continue;
                }
            }
            vals.push(self.eval(pid, e) as i32);
        }
        vals
    }

    /// Mask each raw value by its channel SLOT type (`cast_val`) to form the stored message,
    /// emitting the "value (v->m (t)) truncated in assignment" warning for any field that
    /// does not fit — exactly as C's `a_snd`/`s_snd` store loops do via `cast_val`
    /// (mesg.c:328/475, vars.c:176). This is a DEFAULT-path emission (independent of `-s`):
    /// no corpus model sends an out-of-range value, so the byte-exact corpus is unaffected.
    /// `raw` STOPS at `min(raw, slots)`: a send with MORE args than the channel has fields
    /// silently DROPS the extras (C's store loop is bounded by `j < q->nflds`, mesg.c:326);
    /// a send with FEWER stores only what was given. W12. [E3 2c]
    ///
    /// (Residual: with `-s` AND an async send whose LATER field truncates, C interleaves the
    /// warning between the `Send` fields on one line — `Send 5`⏎`spin: …truncated`⏎`,300`;
    /// here all warnings precede the `Send` line. Pathological — out-of-range send arg under
    /// `-s`; the default-path warning and every in-range `-s` line are byte-exact.)
    fn cast_send_msg(&mut self, q: i32, raw: &[i32]) -> Vec<i32> {
        let slots = self.chan_slot_types(q);
        let mut msg = Vec::with_capacity(raw.len().min(slots.len()));
        for (j, &v) in raw.iter().enumerate() {
            let Some(&(code, nbits)) = slots.get(j) else {
                break;
            };
            let (masked, truncated) = spin_sym::cast_val(code, v, nbits);
            if truncated {
                self.nr_errs += 1; // vars.c:192 `non_fatal`
                self.emit(&format!(
                    "spin: {}:{}, Error: value ({}->{} ({})) truncated in assignment\n",
                    self.fname, self.cur_line, v, masked, code
                ));
            }
            msg.push(masked);
        }
        msg
    }

    /// Scan the other processes (from a random start, `Rand()%Priority_Sum`) for
    /// one whose current statement can synchronously receive the offered message;
    /// if found, advance that receiver and report success (`complete_rendez`).
    fn complete_rendez(&mut self, sender: usize) -> bool {
        // Guided-trail replay (`-t`): the trail schedules the matching receive as its own
        // step, so the send does NOT search for a receiver — it just succeeds, leaving the
        // message in the 0-slot queue (`if (s_trail) return 1`, sched.c:800, the very first
        // line of `complete_rendez`, before `Rvous` is set).
        if self.s_trail {
            return true;
        }
        // C `s_was = LastStep` (sched.c:789) at entry — the send element, which the Stmt
        // path recorded before `exec_leaf`. The receiver scan below overwrites `last_step`,
        // so save it now for the sender's verbose step line.
        let s_was = self.last_step;
        let len = self.rt.run_lst.len();
        if len == 0 {
            return false;
        }
        // `Rvous = 1` is set at the very top of C's `complete_rendez` (sched.c:797),
        // BEFORE the `Rand()%Priority_Sum` start-point draw — every `eval_sub` in the
        // scan below runs with the rendezvous flag on.
        self.rvous = true;
        // The scan starts at the run-list head (C `X_lst = run_lst`) and walks
        // forward applying the weighted `Rand()%Priority_Sum` offset.
        let mut j = self.rt.rng.rand_mod(self.rt.priority_sum);
        let mut pos = 0usize;
        loop {
            let prio = self.rt.procs[self.rt.run_lst[pos]].priority;
            if j - prio < 0 {
                break;
            }
            j -= prio;
            pos = if pos + 1 < len { pos + 1 } else { 0 };
        }
        let live = self.rt.nproc - self.rt.nstop;
        let mut found = false;
        for _ in 0..live {
            let cand = self.rt.run_lst[pos];
            if cand != sender && self.provided_allows(cand) {
                if let Some(pc) = self.rt.procs[cand].pc {
                    if let Some(e) = self.eval_sub(cand, pc) {
                        // Verbose rendezvous display (sched.c:816-829): the SENDER's step
                        // line then the RECEIVER's, both at the current depth. C prints them
                        // here (inside `complete_rendez`) instead of the main loop, which
                        // then skips them because `X_lst != oX` after the switch (our
                        // `rvous_done` guard). `-p`/`-v`-gated. `eval_sub(cand)` set
                        // `last_step` to the receiver's element.
                        if self.verbose & (4 | 32) != 0 && self.rt.depth >= self.jumpsteps {
                            if let Some(sw) = s_was.or(self.rt.procs[sender].pc) {
                                self.talk_step(sender, sw);
                            }
                            if let Some(rl) = self.last_step.or(Some(pc)) {
                                self.talk_step(cand, rl);
                            }
                        }
                        let nxt = self.silent_moves(e);
                        self.rt.procs[cand].pc = Some(nxt);
                        found = true;
                        self.rvous_done = true;
                        self.rvous_receiver = Some(cand);
                        break;
                    }
                }
            }
            pos = if pos + 1 < len { pos + 1 } else { 0 };
        }
        self.rvous = false;
        found
    }

    /// `ch ? args`: receive. A FIFO receive matches only the head message; a
    /// random receive (`ch??`) scans for the first matching message. `var` args
    /// bind, `const`/`eval` args must match. A poll (`ch?[..]`) does not consume.
    /// (`a_rcv`.)
    fn do_recv(
        &mut self,
        pid: usize,
        chan: &VarRef,
        args: &[RecvArg],
        random: bool,
        poll: bool,
    ) -> Exec {
        let q = self.getval(pid, chan);
        if q == 0 && chan.name == "STDIN" {
            self.stdin_blocked = true;
            return Exec::Blocked;
        }
        // `qrecv`'s `whichq == -1` arm (mesg.c:222-224), reached only after the STDIN
        // branch just above — the same order as C. This is the RECEIVE-STATEMENT entry to
        // `qrecv`; `recv_ready` is the poll-expression one and carries the twin. (N7)
        if q == 0 {
            self.out.extend_from_slice(
                format!(
                    "Error: receiving from an uninitialized chan {}\n",
                    chan.name
                )
                .as_bytes(),
            );
            return Exec::Blocked;
        }
        let contents = match self.rt.channel(q) {
            // During a rendezvous handshake only a rendezvous channel matches
            // (`eval_sync`).
            Some(c) if !c.is_empty() && (!self.rvous || c.is_rendezvous()) => c.contents.clone(),
            _ => return Exec::Blocked,
        };
        // Find the slot to receive from: head only (FIFO) or first match (random).
        let limit = if random { contents.len() } else { 1 };
        let mut slot = None;
        for (i, m) in contents.iter().enumerate().take(limit) {
            if self.msg_matches(pid, m, args) {
                slot = Some(i);
                break;
            }
        }
        let Some(slot) = slot else {
            return Exec::Blocked;
        };
        let msg = contents[slot].clone();
        // Matched: bind variables and (unless polling) dequeue the slot.
        let layout = self.recv_layout(pid, args);
        for (i, a) in args.iter().enumerate() {
            if let RecvArg::Var(vr) = a {
                let start = layout.get(i).map(|(s, _)| *s).unwrap_or(i);
                let width = layout.get(i).map(|(_, w)| *w).unwrap_or(1);
                if width == 1 {
                    let v = msg.get(start).copied().unwrap_or(0);
                    self.setval(pid, vr, v);
                } else if let Some(user) = self.struct_type_for_var(pid, vr) {
                    let leaves = self.struct_leaf_refs(&user, vr);
                    for (j, leaf) in leaves.iter().enumerate() {
                        let v = msg.get(start + j).copied().unwrap_or(0);
                        self.setval(pid, leaf, v);
                    }
                }
            }
        }
        if !poll {
            self.rt.channel_mut(q).unwrap().contents.remove(slot);
        }
        // `-r` receive events. During a rendezvous handshake the receiver's `sr_talk` is
        // suppressed (C `!Rvous`, mesg.c:435) and its `n_rem`/`q_rem` captured for the
        // sender's `s_snd` display (mesg.c:426-429); otherwise emit them here (a_rcv).
        if self.rvous {
            self.rvous_recv = Some(RvousRecv {
                pidx: pid,
                elem: self.cur_elem.unwrap_or(slot),
                chan: chan.clone(),
                args: args.to_vec(),
                qid: q,
            });
        } else if self.verbose & 8 != 0 {
            self.sr_recv_display(pid, &msg, q, chan, args, poll);
        }
        Exec::Done
    }

    fn recv_ready(&mut self, pid: usize, chan: &VarRef, args: &[RecvArg], random: bool) -> Exec {
        let q = self.getval(pid, chan);
        // `qrecv`'s `whichq == -1` arm (mesg.c:190-225) — the receive twin of the send
        // message in `do_send`. Two details of C's shape are load-bearing:
        //  * the STDIN special case is tested FIRST (mesg.c:191) and returns without ever
        //    reaching the printf, so a `STDIN?v` never produces this line;
        //  * the message DOES name the channel, as `n->sym->name` — the base symbol, so
        //    an array element `c[1]?v` still reports plain `c` (measured).
        // Like the send, C prints and returns 0, so it repeats per attempt and leaves the
        // trace otherwise untouched. Shared with the POLL form `c?[…]`, which reaches
        // `qrecv` through the same `'R'` case. (N7)
        if q == 0 {
            if chan.name != "STDIN" {
                self.out.extend_from_slice(
                    format!(
                        "Error: receiving from an uninitialized chan {}\n",
                        chan.name
                    )
                    .as_bytes(),
                );
            }
            return Exec::Blocked;
        }
        let contents = match self.rt.channel(q) {
            Some(c) if !c.is_empty() && (!self.rvous || c.is_rendezvous()) => c.contents.clone(),
            _ => return Exec::Blocked,
        };
        let limit = if random { contents.len() } else { 1 };
        let mut slot = None;
        for (i, m) in contents.iter().enumerate().take(limit) {
            if self.msg_matches(pid, m, args) {
                slot = Some(i);
                break;
            }
        }
        let Some(slot) = slot else {
            return Exec::Blocked;
        };
        // `a_rcv` runs its `-r` display on a MATCH whatever `full` is: the gate is
        // `(verbose&8) && !Rvous && depth >= jumpsteps` (mesg.c:435) and the trailing
        // 0-padding loop's is the same (mesg.c:454-459). `full` decides only the LABEL —
        // `(full && n->val < 2) ? "Recv " : "[Recv] "` (mesg.c:437/458) — and, further
        // down, whether the fields are stored and the slot dequeued (`if (!full)
        // continue;`, mesg.c:439). A bracketed poll `c?[…]`/`c??[…]` is `qrecv(n, 0)`, so
        // it takes the `[Recv] ` label and no store; the port had no display here at all,
        // which is why the poll printed nothing. (N8)
        //
        // `sr_recv_display`'s `poll` argument selects exactly that label, so the poll
        // form passes `true`. The rendezvous suppression and `verbose&8` are the same two
        // conditions `do_recv` applies.
        if !self.rvous && self.verbose & 8 != 0 {
            let msg = contents[slot].clone();
            self.sr_recv_display(pid, &msg, q, chan, args, true);
        }
        Exec::Done
    }

    // ---- `-s`/`-r` message-event display (`sr_talk`, mesg.c) -----------------

    /// The current statement's `file:line` (C's `n->fn->name`/`n->ln`) for a `-s`/`-r`
    /// event, from `cur_elem` (set in `eval_sub`'s `Stmt` path). Falls back to the model
    /// path + `cur_line` if unset.
    fn stmt_loc(&self) -> (String, u32) {
        match self.cur_elem {
            Some(e) => (
                self.flow.els[e]
                    .file
                    .clone()
                    .unwrap_or_else(|| self.fname.clone()),
                self.flow.els[e].line,
            ),
            None => (self.fname.clone(), self.cur_line),
        }
    }

    /// C's `channm` display name for a channel reference (mesg.c:544): the channel var's
    /// name, an EVALUATED array index (`q[1]`, not `q[i]`), and any struct-field path.
    /// (`-q` hidden queues are a no-op in this build, so no `qishidden` suppression.)
    fn chan_disp(&mut self, pid: usize, vr: &VarRef) -> String {
        let mut s = vr.name.clone();
        if let Some(idx) = &vr.index {
            let i = self.eval(pid, idx);
            s.push_str(&format!("[{i}]"));
        }
        if let Some(f) = &vr.field {
            s.push('.');
            s.push_str(&self.chan_disp(pid, f));
        }
        s
    }

    /// C's `sr_talk` (mesg.c:645) for the non-`-M`/`-c`, non-xspin path — emit ALL `nflds`
    /// message fields of one send/receive event. Per field `j`: on `j==0` the `whoruns(1)`
    /// prefix + `{file}:{line} {tr}`, else `,`; then the field value (mtype name or number,
    /// `sr_mesg`); on the last field `\t{arrow} queue {qid} ({chan})\n`. `vals[j]` is the
    /// field value (raw eval for a send, the stored/received value for a receive); fields
    /// past `vals.len()` show 0 (C's missing-field padding loop).
    #[allow(clippy::too_many_arguments)]
    fn sr_talk_fields(
        &mut self,
        pidx: usize,
        file: &str,
        line: u32,
        vals: &[i32],
        nflds: usize,
        tr: &str,
        arrow: &str,
        qid: i32,
        chan: &str,
    ) {
        // C's `qishidden` guard, the FIRST thing `sr_talk` does (mesg.c:645-649):
        //     if (qishidden(eval(n->lft))) return;
        // `qh_lst` holds the `-q<N>` numbers (mesg.c:628-633) and `eval(n->lft)` is this
        // event's queue number, so a `-q` naming a queue that never carries traffic is a
        // no-op — the comparison simply never matches. This is the only reader of
        // `qh_lst` in all of Spin.
        if self.qhide.contains(&qid) {
            return;
        }
        let layout = self.chan_field_layout(qid);
        for j in 0..nflds {
            if j == 0 {
                let mut pre = self.whoruns(pidx);
                pre.push_str(&format!("{file}:{line} {tr}"));
                self.emit(&pre);
            } else {
                self.emit(",");
            }
            let v = vals.get(j).copied().unwrap_or(0);
            let (code, mt) = layout
                .get(j)
                .map(|(c, m)| (*c, m.clone()))
                .unwrap_or((spin_sym::INT, None));
            let text = self.value_text(code, mt.as_deref(), v);
            self.emit(&text);
            if j == nflds - 1 {
                self.emit(&format!("\t{arrow} queue {qid} ({chan})\n"));
            }
        }
    }

    /// `-s` send-event display for one async or rendezvous send (`a_snd`/`s_snd`): the
    /// fields (`Send `/`Sent `), then the missing/too-many-params warning. `kind` is the
    /// warning noun (`send` / `rv-send`, mesg.c:346-351/504-509).
    #[allow(clippy::too_many_arguments)]
    fn sr_send_display(
        &mut self,
        pidx: usize,
        file: &str,
        line: u32,
        raw: &[i32],
        q: i32,
        chan: &VarRef,
        tr: &str,
        kind: &str,
    ) {
        let nflds = self.chan_field_layout(q).len();
        let disp = self.chan_disp(pidx, chan);
        self.sr_talk_fields(pidx, file, line, raw, nflds, tr, "->", q, &disp);
        if raw.len() < nflds {
            self.emit(&format!(
                "{:3}: warning: missing params in {kind}\n",
                self.rt.depth
            ));
        } else if raw.len() > nflds {
            self.emit(&format!(
                "{:3}: warning: too many params in {kind}\n",
                self.rt.depth
            ));
        }
    }

    /// `-r` async receive-event display (`a_rcv`, mesg.c:416-459): the missing/too-many
    /// warning FIRST (ungated by jumpsteps), then — gated on `depth >= jumpsteps` — the
    /// `Recv `/`[Recv] ` fields showing the STORED message values (`msg[j]`, 0-padded).
    fn sr_recv_display(
        &mut self,
        pidx: usize,
        msg: &[i32],
        q: i32,
        chan: &VarRef,
        args: &[RecvArg],
        poll: bool,
    ) {
        let nflds = self.chan_field_layout(q).len();
        let nargs = self.recv_arg_field_count(pidx, args);
        // The warning reads the executability loop's `j` (mesg.c:412-419); the display
        // below reads the set loop's. They differ only for a struct `eval`.
        if nargs < nflds {
            self.emit(&format!(
                "{:3}: warning: missing params in next recv\n",
                self.rt.depth
            ));
        } else if nargs > nflds {
            self.emit(&format!(
                "{:3}: warning: too many params in next recv\n",
                self.rt.depth
            ));
        }
        if self.rt.depth >= self.jumpsteps {
            let (file, line) = self.stmt_loc();
            let disp = self.chan_disp(pidx, chan);
            let tr = if poll { "[Recv] " } else { "Recv " };
            // Only the fields the recv NAMES are shown from the message; the rest pad to 0.
            let show = self
                .recv_set_field_count(pidx, args)
                .min(nflds)
                .min(msg.len());
            self.sr_talk_fields(pidx, &file, line, &msg[..show], nflds, tr, "<-", q, &disp);
        }
    }

    /// `-r` rendezvous receive-event display, deferred to the sender's `s_snd`
    /// (mesg.c:517-534). The field values are the receiver's args RE-EVALUATED (a `_` arg
    /// shows 0, not the message value — unlike the async path), 0-padded to `nflds`. No
    /// param-count warning on this side (C's `s_snd` has none).
    fn sr_rvous_recv_display(&mut self, r: &RvousRecv) {
        let file = self.flow.els[r.elem]
            .file
            .clone()
            .unwrap_or_else(|| self.fname.clone());
        let line = self.flow.els[r.elem].line;
        let nflds = self.chan_field_layout(r.qid).len();
        let vals = self.recv_arg_display_vals(r.pidx, &r.args);
        let disp = self.chan_disp(r.pidx, &r.chan);
        let show = vals.len().min(nflds);
        self.sr_talk_fields(
            r.pidx,
            &file,
            line,
            &vals[..show],
            nflds,
            "Recv ",
            "<-",
            r.qid,
            &disp,
        );
    }

    /// The number of EXPANDED message fields a receive's args name (a whole-struct arg
    /// counts its leaves), for the `-r` param-count warning (`j`/`m` in `a_rcv`).
    ///
    /// This is the **executability** loop's `j` (mesg.c:365-410), which is NOT the same
    /// cursor as [`Self::recv_layout`]'s: a struct `eval` advances it once per leaf
    /// (`usertype7`, mesg.c:385-405) while the "set the fields" loop counts it as one
    /// argument. The two coincide for every non-struct-`eval` receive, which is why one
    /// function served both before.
    fn recv_arg_field_count(&self, pid: usize, args: &[RecvArg]) -> usize {
        args.iter()
            .map(|a| match a {
                RecvArg::Eval(_) => self.eval_leaf_refs(pid, a).map_or(1, |l| l.len()),
                RecvArg::EvalList(es) => es.len(),
                RecvArg::Var(vr) => self
                    .struct_type_for_var(pid, vr)
                    .map_or(1, |u| self.struct_leaf_count(&u)),
                RecvArg::Const(_) => 1,
            })
            .sum()
    }

    /// The number of message fields the **"set the fields"** loop visits (mesg.c:427-451):
    /// one per receive ARGUMENT, with a whole-struct store var counting its leaves because
    /// C's parser had already split it into one rarg per leaf. It decides how many real
    /// message values the `-r` `Recv` line shows before the trailing 0-padding
    /// (`for (i = j; i < q->nflds; i++)`, mesg.c:453-457).
    fn recv_set_field_count(&self, pid: usize, args: &[RecvArg]) -> usize {
        self.recv_layout(pid, args).iter().map(|(_, w)| w).sum()
    }

    /// The scalar leaf fields an `eval(<operand>)` argument matches against, when C's
    /// parse-time `mk_explicit` (structs.c:596, driven by `varref: cmpnd { mk_explicit($1,
    /// Expand_Ok, NAME) }` at spin.y:538) would have rewritten that operand into a
    /// `,`-chain — i.e. whenever the operand is a whole-struct varref. `None` for the plain
    /// scalar `eval`, which C leaves alone.
    ///
    /// The chain is re-derived HERE rather than carried in the AST because the simulator's
    /// flow is deliberately not struct-expanded: it already does exactly this at run time
    /// for a whole-struct STORE arg (`struct_leaf_refs` in [`Self::recv_layout`] and
    /// [`Self::do_recv`]). This is the same list, for the argument kind that was missing —
    /// the `,`-chain `a_rcv` walks at `usertype7` (mesg.c:385-405).
    fn eval_leaf_refs(&self, pid: usize, a: &RecvArg) -> Option<Vec<VarRef>> {
        let RecvArg::Eval(e) = a else { return None };
        let Expr::Var(vr) = e.as_ref() else {
            return None;
        };
        let user = self.struct_type_for_var(pid, vr)?;
        Some(self.struct_leaf_refs(&user, vr))
    }

    /// The receiver-side display values for a rendezvous `Recv` (C's `eval(m->lft)` per
    /// arg, `0` for `_`): a struct-var arg spills to its leaves' bound values, a scalar var
    /// reads its bound value (`_` reads 0), a `const`/`eval` arg evaluates its expression.
    fn recv_arg_display_vals(&mut self, pidx: usize, args: &[RecvArg]) -> Vec<i32> {
        let mut vals = Vec::new();
        for a in args {
            match a {
                RecvArg::Var(vr) => {
                    if let Some(user) = self.struct_type_for_var(pidx, vr) {
                        for leaf in self.struct_leaf_refs(&user, vr) {
                            vals.push(self.getval(pidx, &leaf));
                        }
                    } else {
                        vals.push(self.getval(pidx, vr));
                    }
                }
                // C's `eval()` of an `EVAL` over a `,`-chain is the AND of the elements
                // (`usertype6`, run.c:422-431), so a struct eval contributes ONE display
                // value like any other argument — `s_snd`'s receiver-side loop is
                // `for (j = 0; m && j < q->nflds; m = m->rgt, j++) i = eval(m->lft)`
                // (mesg.c:517-528), one `eval` per ARGUMENT, not per field.
                RecvArg::Eval(e) => {
                    let v = match self.eval_leaf_refs(pidx, a) {
                        Some(leaves) => leaves.iter().all(|l| self.getval(pidx, l) != 0) as i32,
                        None => self.eval(pidx, e) as i32,
                    };
                    vals.push(v);
                }
                RecvArg::Const(e) => vals.push(self.eval(pidx, e) as i32),
                // The already-expanded shape (`spin_pangen`'s `structexp` output); the
                // simulator's own flow never carries it. Same `usertype6` AND.
                RecvArg::EvalList(es) => {
                    let all = es.iter().all(|e| self.eval(pidx, e) != 0);
                    vals.push(all as i32);
                }
            }
        }
        vals
    }

    /// Does message `msg` match the `const`/`eval` fields of a receive arg list?
    fn msg_matches(&mut self, pid: usize, msg: &[i32], args: &[RecvArg]) -> bool {
        let mut off = 0usize;
        for a in args {
            // A struct `eval` spans one message field PER LEAF and must match all of them:
            // `a_rcv`'s `usertype7` branch (mesg.c:385-405) walks the `,`-chain comparing
            // `q->contents[i*nflds+j]` to `eval(fix->lft)`, bumping `j` per element. Without
            // this the whole struct is compared against a single field, which never matches
            // and silently turns `if :: q??eval(t) :: else` into the `else` branch.
            let eval_leaves = self.eval_leaf_refs(pid, a);
            let width = match (a, &eval_leaves) {
                (_, Some(l)) => l.len(),
                (RecvArg::Var(vr), _) => self
                    .struct_type_for_var(pid, vr)
                    .map(|u| self.struct_leaf_refs(&u, vr).len())
                    .unwrap_or(1),
                (RecvArg::EvalList(es), _) => es.len(),
                _ => 1,
            };
            let field = msg.get(off).copied().unwrap_or(0);
            match a {
                RecvArg::Eval(_) if eval_leaves.is_some() => {
                    for (k, leaf) in eval_leaves.unwrap().iter().enumerate() {
                        let want = self.getval(pid, leaf);
                        if msg.get(off + k).copied().unwrap_or(0) != want {
                            return false;
                        }
                    }
                }
                RecvArg::Const(e) | RecvArg::Eval(e) => {
                    if field != self.eval(pid, e) as i32 {
                        return false;
                    }
                }
                // The already-expanded shape; same per-leaf walk.
                RecvArg::EvalList(es) => {
                    for (k, e) in es.iter().enumerate() {
                        let want = self.eval(pid, e) as i32;
                        if msg.get(off + k).copied().unwrap_or(0) != want {
                            return false;
                        }
                    }
                }
                RecvArg::Var(_) => {}
            }
            off += width;
        }
        true
    }

    fn recv_layout(&self, pid: usize, args: &[RecvArg]) -> Vec<(usize, usize)> {
        // Each arg's slot width is decided by the ARG type, not the channel field type:
        // a whole-struct arg (`c?r`, r:M) spans M's leaves; a scalar arg — even an
        // explicit field of a struct-typed message (`c?r.a,r.b` on `[N] of {M}`) — is one
        // slot. (Using the channel field type mis-sized an explicit-field recv.)
        let mut out = Vec::new();
        let mut off = 0usize;
        for a in args {
            let width = match a {
                RecvArg::Var(vr) => self
                    .struct_type_for_var(pid, vr)
                    .map(|u| self.struct_leaf_count(&u))
                    .unwrap_or(1),
                // An `eval` arg — struct-typed or not — falls into `_ => 1`, and that is
                // load-bearing. `a_rcv` runs TWO loops with independent `j` cursors: the
                // executability test walks the `,`-chain (`usertype7`, mesg.c:385-405), but
                // the "set the fields" loop this function models (mesg.c:427-451) is a
                // plain `for (m = n->rgt, j = 0; m && j < q->nflds; m = m->rgt, j++)` with
                // no chain case at all — one field per ARGUMENT. Measured: on
                // `chan q = [2] of {T, byte}` with `q!t,9; q??eval(t),got`, the oracle binds
                // `got == 2` (field 1), not 9 (field 2), and its `-r` line reads
                // `Recv 1,2,0`. A struct STORE var is different: C's parser split it into
                // one rarg per leaf, so its leaves really are separate arguments here.
                _ => 1,
            };
            out.push((off, width));
            off += width;
        }
        out
    }

    /// The typedef name IF the full varref `vr` (including any `.field` path) resolves
    /// to a whole STRUCT — a bare struct var `foo`, or a nested struct field `foo.inner`.
    /// A scalar leaf (`foo.x`) returns `None`, so it is bound as one field, not expanded
    /// into the enclosing struct's leaves (a base-name lookup would wrongly expand it).
    fn struct_type_for_var(&self, pid: usize, vr: &VarRef) -> Option<String> {
        let ctx = self.rt.procs[pid].context.clone();
        self.resolve_struct_type(Some(&ctx), vr)
    }

    fn struct_type_for_name(&self, vr: &VarRef) -> Option<String> {
        self.resolve_struct_type(None, vr)
    }

    fn resolve_struct_type(&self, ctx: Option<&str>, vr: &VarRef) -> Option<String> {
        let info = self.sym.resolve(ctx, vr)?;
        (info.type_code == spin_sym::STRUCT)
            .then_some(info.user_type)
            .flatten()
    }

    fn struct_leaf_count(&self, user: &str) -> usize {
        self.sym
            .struct_def(user)
            .map(|sd| sd.fields.iter().map(|f| self.field_leaf_count(f)).sum())
            .unwrap_or(1)
    }

    fn field_leaf_count(&self, f: &Field) -> usize {
        // A scalar array field flattens to one cell per element; a struct field
        // contributes its leaves once (C `Cnt_flds` ignores struct-array `nel`).
        if f.type_code == spin_sym::STRUCT {
            f.user_type
                .as_deref()
                .map(|u| self.struct_leaf_count(u))
                .unwrap_or(1)
        } else {
            f.nel.max(1) as usize
        }
    }

    fn struct_leaf_refs(&self, user: &str, base: &VarRef) -> Vec<VarRef> {
        let mut out = Vec::new();
        if let Some(sd) = self.sym.struct_def(user) {
            for f in &sd.fields {
                self.push_field_refs(base, f, &mut out);
            }
        }
        out
    }

    fn push_field_refs(&self, base: &VarRef, f: &Field, out: &mut Vec<VarRef>) {
        let child = append_field(base, &f.name);
        if f.type_code == spin_sym::STRUCT {
            // A struct field contributes its leaves once (matching
            // `field_leaf_count`; C does not flatten struct-array `nel`).
            if let Some(user) = &f.user_type {
                if let Some(sd) = self.sym.struct_def(user) {
                    for sf in &sd.fields {
                        self.push_field_refs(&child, sf, out);
                    }
                    return;
                }
            }
            out.push(child);
        } else if f.nel > 1 {
            // A scalar array field flattens to one ref per element.
            for e in 0..f.nel {
                out.push(index_leaf(&child, e as i64));
            }
        } else {
            out.push(child);
        }
    }

    /// Per-message-cell `(type_code, mtype-list)` layout for a channel, flattening
    /// each declared struct field into its leaves so a dumped message's cells line
    /// up with the right type (e.g. an `mtype` leaf renders by name, not number).
    fn chan_field_layout(&self, qid: i32) -> Vec<(i32, Option<String>)> {
        let Some(ch) = self.rt.channel(qid) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, &code) in ch.fields.iter().enumerate() {
            if code == spin_sym::STRUCT {
                if let Some(user) = ch.field_user_types.get(i).and_then(|u| u.as_deref()) {
                    if let Some(sd) = self.sym.struct_def(user) {
                        for f in &sd.fields {
                            self.push_field_leaf_types(f, &mut out);
                        }
                        continue;
                    }
                }
            }
            out.push((code, ch.field_mtypes.get(i).and_then(|m| m.clone())));
        }
        out
    }

    fn push_field_leaf_types(&self, f: &Field, out: &mut Vec<(i32, Option<String>)>) {
        if f.type_code == spin_sym::STRUCT {
            if let Some(user) = &f.user_type {
                if let Some(sd) = self.sym.struct_def(user) {
                    for sf in &sd.fields {
                        self.push_field_leaf_types(sf, out);
                    }
                    return;
                }
            }
            out.push((f.type_code, None));
        } else {
            let mt = if f.type_code == spin_sym::MTYPE {
                f.mtype_name.clone()
            } else {
                None
            };
            for _ in 0..f.nel.max(1) {
                out.push((f.type_code, mt.clone()));
            }
        }
    }

    /// Append `s`'s UTF-8 bytes to the byte-accumulated output. Non-`%c` output is
    /// always ASCII, so this is a plain byte copy; `%c >= 128` bypasses this and
    /// pushes its raw byte directly (see `interprint`).
    fn emit(&mut self, s: &str) {
        self.out.extend_from_slice(s.as_bytes());
    }

    // ---- printf (`interprint`) -------------------------------------------

    /// Render a `printf` to its output bytes, including the `dotag` indent
    /// (`interprint` + `dotag`). Byte-faithful to the oracle: `%c` emits the single
    /// raw byte `v & 0xff` (C `putchar`), so `v >= 128` is one byte, not UTF-8.
    pub fn interprint(&mut self, pid: usize, fmt: &str, args: &[Expr]) -> Vec<u8> {
        let mut buf: Vec<u8> = Vec::new();
        let chars: Vec<char> = fmt.chars().collect();
        let mut ai = 0;
        let mut i = 0;
        // Append a `char`'s UTF-8 bytes (format-string literals are ASCII in
        // practice; a `%c` byte >= 128 is pushed directly, not through this).
        let push_ch = |buf: &mut Vec<u8>, c: char| {
            let mut b = [0u8; 4];
            buf.extend_from_slice(c.encode_utf8(&mut b).as_bytes());
        };
        while i < chars.len() {
            let c = chars[i];
            match c {
                '"' => {} // ignore quote chars
                '\\' => {
                    i += 1;
                    match chars.get(i) {
                        Some('t') => buf.push(b'\t'),
                        Some('n') => buf.push(b'\n'),
                        Some(other) => push_ch(&mut buf, *other),
                        None => {}
                    }
                }
                '%' => {
                    i += 1;
                    match chars.get(i) {
                        Some('%') => buf.push(b'%'),
                        Some(spec) => {
                            let arg = args.get(ai);
                            let j = arg.map(|e| self.eval(pid, e)).unwrap_or(0);
                            ai += 1;
                            match spec {
                                // C renders `%c` with `sprintf(lbuf, "%c", j)` then
                                // `strcat(GBuf, lbuf)` (run.c:556/575): the single
                                // byte `j & 0xff`, EXCEPT a zero low byte makes
                                // `lbuf` an empty C string (NUL terminator), so it
                                // contributes nothing — the rest of the format still
                                // follows. Emit the byte only when it is non-zero.
                                'c' => {
                                    let b = (j as u32 & 0xff) as u8;
                                    if b != 0 {
                                        buf.push(b);
                                    }
                                }
                                'd' => buf.extend_from_slice(j.to_string().as_bytes()),
                                'e' => {
                                    // `%e` prints the mtype name in the arg's list.
                                    let name = arg.map(|e| self.mtype_text(pid, e, j as i32));
                                    buf.extend_from_slice(
                                        name.unwrap_or_else(|| j.to_string()).as_bytes(),
                                    );
                                }
                                // `%o`/`%x`/`%u` view the value as a 32-bit
                                // `unsigned` (C `int` is 32-bit), so a negative
                                // operand prints its 32-bit two's-complement form
                                // (e.g. `-14` → `fffffff2`), not a 64-bit one.
                                'o' => buf.extend_from_slice(format!("{:o}", j as u32).as_bytes()),
                                'u' => buf.extend_from_slice(format!("{}", j as u32).as_bytes()),
                                'x' => buf.extend_from_slice(format!("{:x}", j as u32).as_bytes()),
                                _ => {}
                            }
                        }
                        None => {}
                    }
                }
                other => push_ch(&mut buf, other),
            }
            i += 1;
        }
        self.tagged(pid, &buf)
    }

    /// Prepend the `dotag` indent: `"  "` then `"    "` repeated `pid+1` times.
    fn tagged(&self, pid: usize, s: &[u8]) -> Vec<u8> {
        let mut out: Vec<u8> = b"  ".to_vec();
        for _ in 0..=self.rt.procs[pid].pid {
            out.extend_from_slice(b"    ");
        }
        out.extend_from_slice(s);
        out
    }

    /// The mtype list a `%e`/`printm` argument belongs to (so the name can be
    /// looked up). For an mtype constant it's the constant's list; for a variable
    /// it's the variable's declared `mtype:list` (resolved in the process's
    /// context).
    fn mtype_list_of_arg(&self, pid: usize, e: &Expr) -> Option<String> {
        match e {
            Expr::Mtype(name) => self.sym.mtypes.list_of(name).map(String::from),
            Expr::Var(vr) => {
                let ctx = &self.rt.procs[pid].context;
                self.sym.resolve(Some(ctx), vr).and_then(|r| r.mtype_name)
            }
            _ => None,
        }
    }

    /// Render an mtype value as its name (for `%e`/`printm`), else the number.
    fn mtype_text(&self, pid: usize, e: &Expr, v: i32) -> String {
        if let Some(list) = self.mtype_list_of_arg(pid, e) {
            if let Some(name) = self.sym.mtypes.name_of(&list, v) {
                return name.to_string();
            }
        }
        // Fall back to searching all lists, then the number.
        for l in &self.sym.mtypes.lists {
            if let Some(name) = self.sym.mtypes.name_of(&l.name, v) {
                return name.to_string();
            }
        }
        v.to_string()
    }

    // ---- if/do option selection (`eval_sub`'s `Rand()%j`) -----------------

    /// Choose an executable option of an `if`/`do` branch at element `el`,
    /// returning the chosen option's first element. Uses `Rand()%count` among
    /// the executable options; `else` is executable only when no other option
    /// is (`eval_sub`, `run.c:85-218`). Returns `None` if none are executable.
    pub fn select_option(&mut self, pid: usize, el: usize) -> Option<usize> {
        let opt_seqs = match &self.flow.els[el].node {
            ElNode::Branch { options, .. } => options.clone(),
            _ => return None,
        };
        let mut executable: Vec<usize> = Vec::new(); // option-sequence ids
        let mut else_opt: Option<SeqId> = None;
        for &os in &opt_seqs {
            if self.option_is_else(os) {
                else_opt = Some(os);
            } else if self.option_executable(pid, os) {
                executable.push(os);
            }
        }
        if executable.is_empty() {
            // only `else` (if present) is executable when nothing else is
            else_opt.and_then(|os| self.flow.seqs[os].frst)
        } else {
            let k = self.rt.rng.rand_mod(executable.len() as i64) as usize;
            self.flow.seqs[executable[k]].frst
        }
    }

    /// Is an option's first element an `else` guard?
    fn option_is_else(&self, os: SeqId) -> bool {
        match self.flow.seqs[os].frst {
            Some(f) => matches!(self.flow.els[f].node, ElNode::Stmt(Stmt::Else)),
            None => false,
        }
    }

    /// Is an option executable? Its first element must be runnable: a true
    /// guard, or any non-guard statement (which is always at least startable).
    fn option_executable(&mut self, pid: usize, os: SeqId) -> bool {
        let Some(f) = self.flow.seqs[os].frst else {
            return false;
        };
        match self.flow.els[f].node.clone() {
            ElNode::Stmt(Stmt::Expr(e)) => self.eval(pid, &e) != 0,
            ElNode::Stmt(Stmt::Else) => false, // handled separately
            // Non-guard leaders (assignment, printf, …) are executable; channel
            // ops gain their real predicate in Stage F.
            _ => true,
        }
    }

    // ---- navigation (`eval_sub` / `huntele`) ------------------------------

    /// Skip silent elements (`.`, `goto`, `break`, `unless`) from `e` to the
    /// next real element (`huntele`). `o & ATOM` stops the walk before leaving an
    /// atomic chain.
    fn huntele(&self, e: usize, o: u32) -> usize {
        self.huntele_stopat(e, o, -1)
    }

    /// `huntele` (pangen1.c:1229) with the `stopat` seqno the merge loop passes
    /// (`match_trail`, guided.c:355): follow `goto`/`.`/`break`/`unless` links to the
    /// next real element, stopping early when `e->seqno == stopat` (the merge-chain
    /// boundary) or at an atomic boundary when `o & ATOM`. `stopat == -1` (the
    /// [`Sim::huntele`] default) never matches a real seqno, so the random-scheduler
    /// path is byte-identical.
    pub(crate) fn huntele_stopat(&self, mut e: usize, o: u32, stopat: i32) -> usize {
        for _ in 0..500 {
            if self.flow.els[e].seqno == stopat {
                return e;
            }
            let g = match &self.flow.els[e].node {
                ElNode::Goto {
                    target: Some(t), ..
                } => *t,
                ElNode::Goto { target: None, .. } => return e,
                // `.` join and the do break-target both follow `nxt` (C huntele
                // treats `case '.': case BREAK` identically).
                ElNode::Nop | ElNode::Break => {
                    let Some(n) = self.flow.els[e].nxt else {
                        return e;
                    };
                    n
                }
                ElNode::Unless { normal, .. } => {
                    return match self.flow.seqs[*normal].frst {
                        Some(f) => self.huntele_stopat(f, o, stopat),
                        None => e,
                    };
                }
                // leaf / branch / seq-wrapper / stop are real stopping points
                _ => return e,
            };
            if (o & ATOM != 0) && (self.flow.els[g].status & ATOM == 0) {
                return e;
            }
            e = g;
        }
        e
    }

    /// Resolve silent elements after a rendezvous receiver advances
    /// (`silent_moves`): follow `goto`/`.`/`unless` and splice atomic/block
    /// bodies. Unlike `huntele`, it descends into atomic sequences.
    fn silent_moves(&self, e: usize) -> usize {
        match self.flow.els[e].node.clone() {
            ElNode::Goto {
                target: Some(t), ..
            } => t,
            ElNode::Nop | ElNode::Break => match self.flow.els[e].nxt {
                Some(n) => self.silent_moves(n),
                None => e,
            },
            ElNode::Unless { normal, .. } => match self.flow.seqs[normal].frst {
                Some(f) => self.silent_moves(f),
                None => e,
            },
            ElNode::Seq { body, .. } => match self.flow.seqs[body].frst {
                Some(f) => self.silent_moves(f),
                None => e,
            },
            _ => e,
        }
    }

    /// Execute one step of process `pid` starting at element `e`: resolve
    /// silent moves / compound nodes and execute the reached leaf, returning the
    /// next pc, or `None` if blocked (`eval_sub`).
    pub(crate) fn eval_sub(&mut self, pid: usize, e: usize) -> Option<usize> {
        match self.flow.els[e].node.clone() {
            ElNode::Goto { target, .. } => {
                if self.rvous {
                    return None;
                }
                let t = target?;
                self.last_step = Some(e);
                let f = self.huntele(t, self.flow.els[e].status);
                // `cross_dsteps(e->n, f->n)` (run.c:76) — against the HUNTED element, not
                // the raw label target. This is the last line of defence for a
                // boundary-crossing goto that neither `Rjumpslocal` nor `ana_src` sees,
                // e.g. one opening a `{…}` nested in a `d_step`: nothing hunts onto it, so
                // the oracle generates a verifier for that model yet still refuses to
                // simulate it.
                if self.flow.els[e].indstep != self.flow.els[f].indstep {
                    self.step_fatal(self.flow.els[e].line, "jump into d_step sequence");
                    return None;
                }
                Some(f)
            }
            ElNode::Unless { normal, .. } => {
                let f = self.flow.seqs[normal].frst?;
                self.eval_sub(pid, f)
            }
            ElNode::Branch { .. } => self.eval_branch(pid, e),
            // atomic/d_step/{}: splice into the body (its last element already
            // continues to this wrapper's successor via `loose_ends`).
            ElNode::Seq { body, .. } => {
                let f = self.flow.seqs[body].frst?;
                self.eval_sub(pid, f)
            }
            // `.` join (C `case '.'`, run.c:233): outside a rendezvous move to the
            // raw successor in one step; inside one recurse into the successor
            // (`return eval_sub(e->nxt)`).
            ElNode::Nop => {
                if self.rvous {
                    self.flow.els[e].nxt.and_then(|n| self.eval_sub(pid, n))
                } else {
                    self.flow.els[e].nxt
                }
            }
            // do break-target (C ntyp `BREAK`, flow.c:447): unlike `.` it has no
            // `case` in eval_sub, so it reaches the default statement path. Inside a
            // rendezvous that path offers it to `eval_sync`, which accepts only a
            // synchronous receive (`'r'`) — a BREAK yields ZE with NO recursion and
            // NO `Rand()` draw (run.c:301-303 + eval_sync). Outside a rendezvous it
            // passes through to the raw successor in one step (`eval(BREAK)` is true).
            // Grouping it with `.` (recursing during rvous) drew a spurious `Rand()`
            // for a break-target candidate in a rendezvous scan, desyncing the
            // scheduler's RNG position (pftp seeds 3/4/5).
            ElNode::Break => {
                if self.rvous {
                    None
                } else {
                    self.flow.els[e].nxt
                }
            }
            // `@` end state: blocks (the scheduler turns this into termination).
            ElNode::Stop => None,
            ElNode::Stmt(s) => {
                if let Some(g) = self.try_escapes(pid, e) {
                    return Some(g);
                }
                self.cur_line = self.flow.els[e].line;
                // The executing statement's element — read by `do_send`/`do_recv` for the
                // `-s`/`-r` message-event `file:line` (C's `n->fn->name`/`n->ln`). [E3 2c]
                self.cur_elem = Some(e);
                // C sets `LastStep = e` for a toplevel statement BEFORE `eval` (run.c:287-
                // 297) — so a rendezvous send's element is already recorded when
                // `complete_rendez` (called from within the send) displays the sender step.
                // A blocked statement's `LastStep = e` is harmless (a blocked step shows no
                // trace, and `LastStep` is reset each scheduler iteration).
                self.last_step = Some(e);
                match self.exec_leaf(pid, &s) {
                    Exec::Done => self.flow.els[e].nxt,
                    Exec::Blocked => None,
                }
            }
        }
    }

    /// Try the `unless` escapes attached to element `e`; if one is executable,
    /// return its continuation (the escape is taken).
    fn try_escapes(&mut self, pid: usize, e: usize) -> Option<usize> {
        for es in self.flow.els[e].esc.clone() {
            if let Some(f) = self.flow.seqs[es].frst {
                if let Some(g) = self.eval_sub(pid, f) {
                    // run.c:276-282, inside the `for (x = e->esc; …)` loop, the moment an
                    // escape's guard proves executable:
                    //     if (verbose&4)
                    //     {   printf("\tEscape taken ");
                    //         if (g->n && g->n->fn)
                    //             printf("%s:%d", g->n->fn->name, g->n->ln);
                    //         printf("\n");
                    //     }
                    // Note the location is `g`'s — the element `eval_sub` RETURNED, i.e.
                    // the continuation AFTER the guard, not the guard itself (measured: a
                    // guard on line 9 whose body starts on line 10 reports `m.pml:10`).
                    // The trailing space after `taken` is printed unconditionally, and a
                    // node with no file contributes nothing after it. C's `like_java`
                    // (`-J`) arm prints `Escape taken (-J) ` instead; `-J` is rejected by
                    // `Cli::unsupported`, so only this arm is reachable. (PD-G / B48)
                    //
                    // `!self.s_trail` is not an extra condition — C's WHOLE escape loop,
                    // printf included, lives inside `if (!s_trail)` (run.c:259), because
                    // the trail already encodes which branch was taken. The port does not
                    // yet gate the loop itself (that is ROADMAP 5.5/B45, which must change
                    // BEHAVIOUR under `-t` and so belongs in its own commit), but porting
                    // the printf without its enclosing condition would emit an `Escape
                    // taken` line during a `-t -p` replay where C emits none. So the guard
                    // travels with the statement it guards.
                    if self.verbose & 4 != 0 && !self.s_trail {
                        // The element's own `file`, falling back to the model path
                        // exactly as `stmt_loc` (and hence every per-step trace line)
                        // does: C's `g->n->fn` is the cpp-mapped `Fname`, which the port
                        // carries on `Element::file` only when the source went through
                        // cpp. Same fallback, so the escape line and the step line that
                        // follows it can never disagree about the file.
                        let (file, line) = (&self.flow.els[g].file, self.flow.els[g].line);
                        let f = file.as_deref().unwrap_or(&self.fname);
                        self.out
                            .extend_from_slice(format!("\tEscape taken {f}:{line}\n").as_bytes());
                    }
                    return Some(g);
                }
            }
        }
        None
    }

    /// Select and execute an `if`/`do` option (`eval_sub`'s `sub` handling): try
    /// options starting at `Rand()%j` (wrapping); the first executable one wins
    /// (its first statement is executed here). If none are executable, take
    /// `else` if present. In a `d_step` the first executable option (k=0) is
    /// taken deterministically.
    fn eval_branch(&mut self, pid: usize, e: usize) -> Option<usize> {
        let opts = match &self.flow.els[e].node {
            ElNode::Branch { options, .. } => options.clone(),
            _ => return None,
        };
        let j = opts.len();
        if j == 0 {
            return None;
        }
        let in_dstep = self.flow.els[e].status & D_ATOM != 0;
        let k = if in_dstep {
            0
        } else {
            self.rt.rng.rand_mod(j as i64) as usize
        };
        let mut has_else: Option<usize> = None;
        // C's `bas_else` (run.c:87): the `else` guard element itself. When the loop falls
        // through to the else (no other option executable), `LastStep = bas_else` so the
        // verbose trace shows `[else]` at the else's own state — NOT the enclosing `IF`.
        let mut bas_else: Option<usize> = None;
        let mut zi = 0usize;
        let mut i = 0usize;
        while i < j + k {
            let os = opts[zi];
            let frst = self.flow.seqs[os].frst;
            let is_else = frst
                .map(|f| matches!(self.flow.els[f].node, ElNode::Stmt(Stmt::Else)))
                .unwrap_or(false);
            if is_else {
                bas_else = frst;
                has_else = if self.rvous {
                    None
                } else {
                    frst.and_then(|f| self.flow.els[f].nxt)
                };
            } else if i >= k {
                if let Some(f) = frst {
                    if let Some(g) = self.eval_sub(pid, f) {
                        return Some(g);
                    }
                }
            }
            zi = if zi + 1 < j { zi + 1 } else { 0 };
            i += 1;
        }
        // C `LastStep = bas_else; return has_else` (run.c:217-218): record the else element
        // as the executed step (or `None` when the branch simply blocks — harmless, since
        // a blocked branch shows no trace line).
        self.last_step = bas_else;
        has_else
    }

    // ---- scheduler (`sched` / `pickproc`) ---------------------------------

    /// Process startup shared by the random scheduler ([`Sim::run`]) and guided-trail
    /// replay ([`Sim::replay_trail`]): evaluate non-constant global initializers, then
    /// `runnable` each initial process (huntele its body start, run its local/global
    /// initializers with C's `run_lst`/`nproc` timing). Returns the head pid of the run
    /// list (C's `X_lst = run_lst`), or `None` if no process is runnable.
    pub(crate) fn startup(&mut self) -> Option<usize> {
        // Evaluate non-constant scalar global initializers (e.g. `mtype mutex =
        // free`), which need the mtype table available only here. Done before
        // process startup so process-local initializers can read them.
        if !self.rt.procs.is_empty() {
            for (name, expr) in self.rt.global_inits.clone() {
                let v = self.eval(0, &expr) as i32;
                if let Some(cell) = self.rt.globals.get_mut(&name) {
                    cell.set(0, v);
                }
            }
        }
        // Each initial process starts at `huntele(body.frst)` (`runnable`), and its
        // local initializers run in its own context (`setlocals` — e.g.
        // `byte me = _pid+1`). C's `runnable` (sched.c:48/74/77) does `nproc++`,
        // then `setlocals(r)`, then `run_lst = r`: so during a proc's init eval it
        // is counted in `nproc` but NOT yet linked into `run_lst`. That only matters
        // for `enabled()`/`pc_value()` in an initializer, which walk `run_lst`; we
        // reproduce the timing by presenting the run list / count as of that proc's
        // creation (procs created before it, newest-first) around `eval_proc_inits`.
        let full_run_lst = self.rt.run_lst.clone();
        let full_nproc = self.rt.nproc;
        for i in 0..self.rt.procs.len() {
            if let Some(pc) = self.rt.procs[i].pc {
                let h = self.huntele(pc, 0);
                self.rt.procs[i].pc = Some(h);
            }
            // Procs are created in index order (index == pid for initial procs);
            // at proc `i`'s `setlocals`, `run_lst` holds only procs `0..i`.
            self.rt.run_lst = (0..i).rev().collect();
            self.rt.nproc = (i + 1) as i32;
            self.eval_proc_inits(i);
        }
        self.rt.run_lst = full_run_lst;
        self.rt.nproc = full_nproc;
        self.rt.run_lst.first().copied()
    }

    /// Run the simulation to the step bound `cutoff` (`-u`), producing output in
    /// [`Sim::out`]. Ports `sched`'s main loop (default, non-interactive path).
    pub fn run(&mut self, cutoff: i32) {
        let Some(mut x) = self.startup() else {
            self.wrapup();
            return;
        };
        // The current process is tracked by pid (`x`), not list position, so a
        // `run` that prepends to the run list doesn't invalidate it.
        self.pickproc(&mut x);
        // `notbeyond` (sched.c): once an L_ATOM boundary is crossed, the atomic
        // chain ends after the next non-switching step.
        let mut notbeyond = false;

        let mut guard: u64 = 0;
        while !self.rt.run_lst.is_empty() {
            guard += 1;
            if guard > 50_000_000 {
                // Defensive backstop against a non-terminating scheduler loop;
                // the `-u` cutoff bounds normal runs, so this should never fire.
                if self.trace {
                    eprintln!(
                        "spin-rs: scheduler backstop hit at depth {} — possible \
                         non-terminating run (output may be truncated)",
                        self.rt.depth
                    );
                }
                break;
            }
            if cutoff > 0 && self.rt.depth >= cutoff {
                self.emit("-------------\n");
                self.emit(&format!("depth-limit (-u{cutoff} steps) reached\n"));
                break;
            }
            let pidx = x;
            self.rt.depth += 1;
            let pc = self.rt.procs[pidx].pc;
            self.last_step = None;
            self.rvous_done = false;
            self.rvous_receiver = None;
            // `oX = X_lst` — a rendezvous could move the running process; in our
            // model the sender keeps running, so `oX == pidx` and `x_switched`
            // is only ever true after a `run` (handled below by `notbeyond`).
            //
            // `go` (sched.c:694-703): under the new priority rules a process that is
            // NOT the highest-priority runnable one does not execute — even mid-atomic
            // — so the scheduler falls through to re-pick. `x_can_run` is `pc_highest`
            // here (a no-op when `!has_priority`, so non-priority models are
            // unaffected). This is what stops `init`'s startup `atomic { run…; run… }`
            // the instant it creates a HIGHER-priority process (the created child then
            // pre-empts before `init` runs its remaining `run`s).
            let d_atom = pc
                .map(|p| self.flow.els[p].status & D_ATOM != 0)
                .unwrap_or(false);
            // C `go = 1; if (pc && !(pc->status&D_ATOM) && !x_can_run()) { <<Not Enabled>>;
            // go = 0 }` (sched.c:694-703). `x_can_run()` = the `provided` clause AND (under
            // priority rules) `pc_highest`, so BOTH an unmet `provided` and a
            // priority-outranked process yield `go = 0` — and, under `-p`/`-v`, a
            // `<<Not Enabled>>` step line at the incremented depth, then a re-pick. (The
            // prior `has_priority`-only gate suppressed the `provided`-blocked case.)
            let cant_run = pc.is_some() && !d_atom && !self.x_can_run(pidx);
            if cant_run && self.verbose & (4 | 32) != 0 && self.rt.depth >= self.jumpsteps {
                let line = self.p_talk(pidx, pc);
                self.out.extend_from_slice(line.as_bytes());
                self.out.extend_from_slice(b"\t<<Not Enabled>>\n");
            }
            let result = if cant_run {
                None
            } else {
                pc.and_then(|p| self.eval_sub(pidx, p))
            };

            if self.trace && result.is_some() {
                let le = self.last_step.or(pc).unwrap_or(0);
                let el = &self.flow.els[le];
                eprintln!(
                    "{:3}: proc {} line {} (state {})",
                    self.rt.depth, self.rt.procs[pidx].pid, el.line, el.seqno
                );
            }

            if let Some(msg) = self.err.take() {
                // assertion/div-by-zero: emit the error, then wrap up (`wrapup(1)`).
                self.emit(&msg);
                break;
            }

            match result {
                Some(mut e) => {
                    // Verbose per-step trace (sched.c:705-715), BEFORE `silent_moves` so the
                    // shown element's `D_ATOM` status is the RAW `eval_sub` result, exactly as
                    // C reads `e->status`. Gated on `depth >= jumpsteps` and the `-p` bit.
                    if self.rt.depth >= self.jumpsteps && self.verbose & (4 | 32) != 0 {
                        // C `if (X_lst == oX)`: a rendezvous switch printed the step line
                        // inside `complete_rendez`, so skip it here. `!(e->status & D_ATOM) ||
                        // verbose&32`: individual d_step interior steps are silent under `-p`.
                        let e_status = self.flow.els[e].status;
                        if !self.rvous_done && (e_status & D_ATOM == 0 || self.verbose & 32 != 0) {
                            // C `if (!LastStep) LastStep = X_lst->pc` — a pure silent move
                            // (goto/`.`) left `last_step` unset, so fall back to the pre-step pc.
                            if let Some(l) = self.last_step.or(pc) {
                                self.talk_step(pidx, l);
                            }
                        }
                        // `if (verbose&1) dumpglobals(); if (verbose&2) dumplocal(X_lst,0)`
                        // (sched.c:716-717). `-g` (bit 1) lands here (E3 part 2b); `-l`
                        // (bit 2) is still gated (it needs C's access-order `r->symtab`).
                        if self.verbose & 1 != 0 {
                            self.dumpglobals(true);
                        }
                    }
                    // `if (oX != X_lst || (pc->status & (ATOM|D_ATOM)))
                    //      e = silent_moves(e)` — collapse goto/`.`/atomic-splice
                    // links after a step taken inside an atomic chain (or after a
                    // process switch). Outside an atomic, the raw next pc is kept
                    // and its silent links are executed as individual steps.
                    let pc_status = pc.map(|p| self.flow.els[p].status).unwrap_or(0);
                    if self.rvous_done || pc_status & (ATOM | D_ATOM) != 0 {
                        e = self.silent_moves(e);
                        notbeyond = false;
                    }
                    self.rt.procs[pidx].pc = Some(e);
                    self.rt.tval = 0;
                    self.blocked.clear();
                    let switched_to = self.rvous_receiver.take();
                    if let Some(rx) = switched_to {
                        x = rx;
                    }
                    // Stay on the same process while inside an atomic chain, until
                    // the L_ATOM boundary has been crossed (`notbeyond`).
                    let cur_pc = switched_to.and_then(|rx| self.rt.procs[rx].pc).unwrap_or(e);
                    let e_status = self.flow.els[cur_pc].status;
                    // Stay on the same process inside an atomic chain until the L_ATOM
                    // boundary is crossed (`notbeyond`). C does NOT gate this on
                    // `has_priority` (sched.c:733); the per-step `go`/`x_can_run` check
                    // above is what breaks a priority process out of its atomic.
                    if e_status & (ATOM | L_ATOM) != 0 && (!notbeyond || switched_to.is_some()) {
                        if e_status & L_ATOM != 0 {
                            notbeyond = true;
                        }
                        continue;
                    }
                    notbeyond = false;
                }
                None => {
                    self.rt.depth -= 1;
                    let is_stop = pc
                        .map(|p| matches!(self.flow.els[p].node, ElNode::Stop))
                        .unwrap_or(false);
                    let highest = self.rt.procs[pidx].pid == self.rt.nproc - self.rt.nstop - 1;
                    let in_dstep = pc
                        .map(|p| self.flow.els[p].status & D_ATOM != 0)
                        .unwrap_or(false);
                    if is_stop && highest {
                        // Verbose termination line (sched.c:754-757): `whoruns(1)` then
                        // `dotag("terminates\n")` — the `whoruns` prefix (at the already
                        // decremented depth) plus the per-pid indent. `-p`-gated.
                        if self.verbose & 4 != 0 {
                            let prefix = self.p_talk(pidx, None);
                            self.out.extend_from_slice(prefix.as_bytes());
                            let tag = self.tagged(pidx, b"terminates\n");
                            self.out.extend_from_slice(&tag);
                        }
                        // Process termination (only the highest live pid may end).
                        // `procs` holds only live processes, indexed by pid; the
                        // terminating one is the top of the stack, so pop it (its
                        // pid is freed and reused on the next `run`).
                        let pos = self.run_pos(pidx);
                        self.rt.run_lst.remove(pos);
                        self.rt.nstop += 1;
                        self.rt.priority_sum -= self.rt.procs[pidx].priority;
                        self.rt.procs.pop();
                        self.rt.tval = 0;
                        self.blocked.clear();
                        if self.rt.nproc == self.rt.nstop || self.rt.run_lst.is_empty() {
                            break;
                        }
                        // X_lst = X_lst->nxt ?: run_lst
                        x = self.rt.run_lst[pos.min(self.rt.run_lst.len() - 1)];
                    } else if in_dstep {
                        if self.err.is_none() {
                            self.nr_errs += 1; // sched.c:742 `non_fatal`
                        }
                        self.err
                            .get_or_insert_with(|| "stmnt in d_step blocks".into());
                        break;
                    } else if self.p_blocked(pidx) {
                        // All live processes blocked: timeout, then deadlock. C
                        // nulls `X_lst` before this `dotag`, so the indent is
                        // always pid-0 (6 spaces), not the timed-out process's.
                        if self.rt.tval != 0 {
                            break;
                        }
                        self.emit("      timeout\n");
                        if self.stdin_blocked {
                            self.suppress_wrapup = true;
                            self.rt.nstop = self.rt.nproc;
                            self.rt.run_lst.clear();
                            break;
                        }
                        self.rt.tval = 1;
                    }
                }
            }
            if self.rt.run_lst.is_empty() {
                break;
            }
            self.pickproc(&mut x);
        }
        self.wrapup();
    }

    /// Position of process `pid` within the run list.
    fn run_pos(&self, pid: usize) -> usize {
        self.rt.run_lst.iter().position(|&p| p == pid).unwrap_or(0)
    }

    /// Select the next process to run (`pickproc`): with priority features,
    /// choose a random live start point and scan for the first process that is
    /// not outranked by an executable higher-priority process. Otherwise use the
    /// classic weighted random walk by priority.
    fn pickproc(&mut self, x: &mut usize) {
        let live = self.rt.nproc - self.rt.nstop;
        if live <= 1 {
            *x = self.rt.run_lst[0];
            return;
        }
        if self.rt.has_priority {
            let mut pos = self.rt.rng.rand_mod(live as i64) as usize;
            for _ in 0..live {
                let cand = self.rt.run_lst[pos];
                if self.x_can_run(cand) {
                    *x = cand;
                    return;
                }
                pos = if pos + 1 < self.rt.run_lst.len() {
                    pos + 1
                } else {
                    0
                };
            }
            // C `pickproc` (sched.c:453-457): when the scan finds NO runnable process,
            // `X_lst` is left at the random START position (the loop advances exactly
            // `nproc-nstop` times, wrapping back to it) — the main loop then shows that
            // process `<<Not Enabled>>` and re-picks. `pos` has wrapped full circle, so it
            // is that start position. (The prior "leave `x` unchanged" shortcut suppressed
            // those verbose lines and diverged from C's re-pick loop.)
            *x = self.rt.run_lst[pos];
            return;
        }
        let mut pos = self.run_pos(*x);
        let mut j = self.rt.rng.rand_mod(self.rt.priority_sum);
        loop {
            let prio = self.rt.procs[self.rt.run_lst[pos]].priority;
            if j - prio < 0 {
                break;
            }
            j -= prio;
            pos = if pos + 1 < self.rt.run_lst.len() {
                pos + 1
            } else {
                0
            };
        }
        *x = self.rt.run_lst[pos];
    }

    fn x_can_run(&mut self, pidx: usize) -> bool {
        if !self.provided_allows(pidx) {
            return false;
        }
        self.pc_highest(pidx)
    }

    fn pc_highest(&mut self, pidx: usize) -> bool {
        let target = self.rt.procs[pidx].priority;
        for cand in self.rt.run_lst.clone() {
            if self.rt.procs[cand].priority > target {
                let en = self.rt.procs[cand]
                    .pc
                    .is_some_and(|p| self.enabled0(cand, p))
                    && self.provided_allows(cand);
                if en {
                    return false;
                }
            }
        }
        true
    }

    fn enabled_proc(&mut self, pidx: usize) -> bool {
        if !self.provided_allows(pidx) {
            return false;
        }
        let Some(pc) = self.rt.procs[pidx].pc else {
            return false;
        };
        self.enabled_el(pidx, pc)
    }

    fn provided_allows(&mut self, pidx: usize) -> bool {
        match self.rt.procs[pidx].provided.clone() {
            Some(e) => self.eval(pidx, &e) != 0,
            None => true,
        }
    }

    fn enabled_el(&mut self, pid: usize, e: usize) -> bool {
        match self.flow.els[e].node.clone() {
            ElNode::Goto {
                target: Some(t), ..
            } => self.enabled_el(pid, self.huntele(t, self.flow.els[e].status)),
            ElNode::Goto { target: None, .. } | ElNode::Stop => false,
            ElNode::Nop | ElNode::Break => self.flow.els[e]
                .nxt
                .is_some_and(|n| self.enabled_el(pid, n)),
            ElNode::Unless { normal, escape } => [normal, escape].into_iter().any(|s| {
                self.flow.seqs[s]
                    .frst
                    .is_some_and(|f| self.enabled_el(pid, f))
            }),
            ElNode::Seq { body, .. } => self.flow.seqs[body]
                .frst
                .is_some_and(|f| self.enabled_el(pid, f)),
            ElNode::Branch { options, .. } => {
                options.into_iter().any(|s| self.option_executable(pid, s))
            }
            ElNode::Stmt(s) => self.stmt_enabled(pid, &s),
        }
    }

    fn stmt_enabled(&mut self, pid: usize, s: &Stmt) -> bool {
        match s {
            Stmt::Expr(e) => self.eval_enabled_expr(pid, e) != 0,
            Stmt::Send { chan, .. } => {
                let q = self.getval(pid, chan);
                // `-m` message loss: `a_snd` returns `m_loss` on a full queue (mesg.c:316),
                // so a send is ALWAYS executable under -m (it drops instead of blocking).
                self.rt
                    .channel(q)
                    .is_some_and(|c| c.is_rendezvous() || !c.is_full() || self.m_loss)
            }
            Stmt::Recv {
                chan, args, random, ..
            } => {
                let q = self.getval(pid, chan);
                let Some(c) = self.rt.channel(q) else {
                    return false;
                };
                if c.is_empty() {
                    return false;
                }
                let contents = c.contents.clone();
                let limit = if *random { contents.len() } else { 1 };
                contents
                    .iter()
                    .take(limit)
                    .any(|m| self.msg_matches(pid, m, args))
            }
            Stmt::Else => true,
            _ => true,
        }
    }

    fn eval_enabled_expr(&mut self, pid: usize, e: &Expr) -> i64 {
        match e {
            Expr::Run { name, .. } => {
                // Cap on the LIVE count (`nproc - nstop`), consistent with `enable`'s
                // `runnable` gate (sched.c:240) — not the total ever created.
                (self.flow.procs.iter().any(|pe| pe.name == *name)
                    && self.rt.nproc - self.rt.nstop < 255) as i64
            }
            Expr::Bin(BinOp::And, l, r) => {
                (self.eval_enabled_expr(pid, l) != 0 && self.eval_enabled_expr(pid, r) != 0) as i64
            }
            Expr::Bin(BinOp::Or, l, r) => {
                (self.eval_enabled_expr(pid, l) != 0 || self.eval_enabled_expr(pid, r) != 0) as i64
            }
            Expr::Cond(c, t, f) => {
                if self.eval_enabled_expr(pid, c) != 0 {
                    self.eval_enabled_expr(pid, t)
                } else {
                    self.eval_enabled_expr(pid, f)
                }
            }
            _ => self.eval(pid, e),
        }
    }

    /// Instantiate a process via `run name(args)` (`enable`/`runnable`): clone
    /// the proctype's local template, bind parameters from the caller's argument
    /// values, prepend to the run list (newest-first), and return the new pid (or
    /// 0 if the process cap of 255 is hit).
    fn enable(&mut self, caller: usize, name: &str, args: &[Expr], priority: i64) -> i64 {
        let Some(tn) = self.flow.procs.iter().position(|pe| pe.name == name) else {
            return 0;
        };
        // C's cap is on the LIVE process count (`nproc - nstop >= MAXP`, sched.c:240),
        // NOT the total ever created — a model with heavy LIFO churn (e.g. recursive
        // `run`, p108's Ackermann) creates hundreds total while never exceeding 255 live.
        // On overflow C prints and fails the `run` (returns 0).
        if self.rt.nproc - self.rt.nstop >= 255 {
            self.out
                .extend_from_slice(b"spin: too many processes (255 max)\n");
            return 0;
        }
        // pid = nproc - nstop (`runnable`): freed pids are reused because
        // processes terminate strictly LIFO, keeping the pid space dense.
        let pid = self.rt.nproc - self.rt.nstop;
        let body = self.flow.procs[tn].body;
        let prio = if priority > 0 {
            priority
        } else {
            self.flow.procs[tn].priority
        };

        // Evaluate the arguments in the caller's context, then bind to params.
        let arg_vals: Vec<i32> = args.iter().map(|e| self.eval(caller, e) as i32).collect();
        let mut locals = self.rt.templates[tn].locals.clone();
        let params = self.rt.templates[tn].params.clone();
        for (i, pname) in params.iter().enumerate() {
            if let (Some(cell), Some(v)) = (locals.get_mut(pname), arg_vals.get(i)) {
                cell.set(0, *v);
            }
        }

        let pc = self.flow.seqs[body].frst.map(|f| self.huntele(f, 0));
        self.rt.procs.push(Process {
            name: name.to_string(),
            context: name.to_string(),
            tn: tn as i32,
            pid,
            priority: prio,
            provided: self.flow.procs[tn].provided.clone(),
            pc,
            body,
            locals,
        });
        self.rt.run_lst.insert(0, pid as usize); // prepend (newest-first)
        self.rt.nproc += 1;
        self.rt.priority_sum += prio;
        // Verbose process-creation lines, emitted BEFORE the new proc's local inits (C
        // order: `runnable` then `announce` then `setlocals`, sched.c:244-247). `runnable`
        // prints `Starting {name} with pid {pid}` under `-p`/`-v` (verbose&4|32, since a
        // run-created proc has `noparams == 0`, sched.c:52); `announce` then prints the
        // creator's `whoruns` prefix + `creates proc {pid} ({name})` under `-p` only
        // (verbose&4, sched.c:210). Both append a ` priority N` tail — `Starting` when the
        // model uses priorities, `creates proc` when the new priority is > 1.
        if self.verbose & (4 | 32) != 0 {
            let mut s = format!("Starting {name} with pid {pid}");
            if self.rt.has_priority {
                s.push_str(&format!(" priority {prio}"));
            }
            s.push('\n');
            self.out.extend_from_slice(s.as_bytes());
        }
        if self.verbose & 4 != 0 {
            let mut s = self.p_talk(caller, None);
            s.push_str(&format!("creates proc {pid:2} ({name})"));
            if prio > 1 {
                s.push_str(&format!(" priority {prio}"));
            }
            s.push('\n');
            self.out.extend_from_slice(s.as_bytes());
        }
        // Evaluate local initializers in the new process's context (after params).
        self.eval_proc_inits(pid as usize);
        pid as i64 // `run` returns the new pid (`enable`); nonzero in practice
    }

    /// Evaluate a process's scalar local initializers in its own context and
    /// store them (`setlocals`; e.g. `byte me = _pid+1`).
    fn eval_proc_inits(&mut self, pidx: usize) {
        let tn = self.rt.procs[pidx].tn as usize;
        // Create local channel queues in DECLARATION order (C `setlocals` walks `all_names`,
        // sched.c:73) — NOT the `locals` HashMap's arbitrary iteration order, which assigns
        // qids by hash (invisible in the default sim, but wrong in a `-s`/`-r` `queue N`).
        let local_channels = self.rt.templates[tn].chan_order.clone();
        for name in local_channels {
            let (ci, empty_slots) = {
                let Some(cell) = self.rt.procs[pidx].locals.get(&name) else {
                    continue;
                };
                let Some(ci) = cell.chan_init.clone() else {
                    continue;
                };
                let empty_slots = cell
                    .vals
                    .iter()
                    .enumerate()
                    .filter_map(|(i, v)| (*v == 0).then_some(i))
                    .collect::<Vec<_>>();
                (ci, empty_slots)
            };
            for i in empty_slots {
                let qid = self.rt.make_channel(&ci);
                if let Some(cell) = self.rt.procs[pidx].locals.get_mut(&name) {
                    cell.vals[i] = qid;
                }
            }
        }
        for (name, expr) in self.rt.templates[tn].inits.clone() {
            let v = self.eval(pidx, &expr) as i32;
            self.setval(pidx, &VarRef::scalar(name), v);
        }
    }

    /// Record `pid` as blocked; return true when every live process is blocked
    /// (`p_blocked`).
    fn p_blocked(&mut self, pid: usize) -> bool {
        self.blocked.insert(self.rt.procs[pid].pid);
        let live = self.rt.nproc - self.rt.nstop;
        if self.blocked.len() as i32 >= live {
            self.blocked.clear();
            true
        } else {
            false
        }
    }

    // ---- end-of-run output (`wrapup` / `dumpglobals`) ---------------------

    /// Emit the end-of-run summary (`wrapup`): if some process is stuck, the
    /// `#processes:` block (count + globals dump + per-process state lines —
    /// the state lines need source line numbers, a later iteration), then the
    /// `N process(es) created` line.
    pub(crate) fn wrapup(&mut self) {
        if self.suppress_wrapup {
            return;
        }
        if self.rt.nproc != self.rt.nstop {
            let live = self.rt.nproc - self.rt.nstop;
            self.emit(&format!("#processes: {live}\n"));
            self.dumpglobals(false);
            // One `p_talk` state line per live process, in run-list order
            // (newest-first).
            for pidx in self.rt.run_lst.clone() {
                self.state_line(pidx);
            }
        }
        let n = self.rt.nproc;
        let suffix = if n != 1 { "es" } else { "" };
        self.emit(&format!("{n} process{suffix} created\n"));
    }

    /// Emit one process's current-state line (`whoruns` + `p_talk`) at wrapup.
    fn state_line(&mut self, pidx: usize) {
        let s = self.p_talk(pidx, self.rt.procs[pidx].pc);
        self.emit(&s);
        self.out.push(b'\n');
    }

    /// C's `whoruns(1)` + `p_talk(e, 1)` prefix (sched.c:1039-1116) — WITHOUT the trailing
    /// newline (callers add `\n`, or the ` [comment]` tail on the verbose per-step path):
    /// `{depth:3}:\tproc {pid:2} ({name}:{prio}) ` (`whoruns`, always ending with a space),
    /// then — ONLY when `el` is `Some` (`p_talk`'s `if (e)`) — `{file}:{line} (state {seqno})`
    /// plus ` <valid end state>` when the element is a valid end state (`status&ENDSTATE`,
    /// which the flow also sets for `end…` labels — C's `has_lab(e,2)`). A process whose pc
    /// is null prints just the `whoruns` prefix, NOT `file:0 (state 0)`.
    fn p_talk(&self, pidx: usize, el: Option<usize>) -> String {
        let mut s = self.whoruns(pidx);
        if let Some(e) = el {
            let el = &self.flow.els[e];
            let file = el.file.clone().unwrap_or_else(|| self.fname.clone());
            s.push_str(&format!("{}:{} (state {})", file, el.line, el.seqno));
            if el.status & ENDSTATE != 0 {
                s.push_str(" <valid end state>");
            }
        }
        s
    }

    /// C's `whoruns(1)` (sched.c:1039): the `{depth:3}:\tproc {pid:2} ({name}:{priority}) `
    /// prefix (always trailing a space) shared by the `-p` step line ([`Self::p_talk`]) and
    /// the `-s`/`-r` message-event line ([`Self::sr_talk_fields`]). (`Have_claim`/
    /// `old_priority_rules` are out of scope here: no never-claim runs in the simulator and
    /// `-o6` is generate-only, so this always renders the `(name:priority)` form.)
    fn whoruns(&self, pidx: usize) -> String {
        let p = &self.rt.procs[pidx];
        format!(
            "{:3}:\tproc {:2} ({}:{}) ",
            self.rt.depth, p.pid, p.name, p.priority
        )
    }

    /// C's `announce(":root:")` for each initial (active/`init`) process (spin.y:150/196),
    /// emitted at PARSE time under `-p` (verbose&4) — before the sched-start warnings. Each
    /// line: `  0:\tproc  - (:root:) creates proc {pid} ({name})` (+ ` priority N` when the
    /// weight is > 1), in creation (pid) order. Never claims are excluded (they are not in
    /// `rt.procs`; C starts them via `start_claim`, not `runnable` at parse). Called from
    /// [`crate::simulate_with_opts`]; a no-op unless `-p` is set, so the default path is
    /// byte-identical.
    pub(crate) fn emit_initial_creates(&mut self) {
        if self.verbose & 4 == 0 {
            return;
        }
        let rows: Vec<(i32, String, i64)> = self
            .rt
            .procs
            .iter()
            .map(|p| (p.pid, p.name.clone(), p.priority))
            .collect();
        for (pid, name, prio) in rows {
            let mut s = format!("  0:\tproc  - (:root:) creates proc {pid:2} ({name})");
            if prio > 1 {
                s.push_str(&format!(" priority {prio}"));
            }
            s.push('\n');
            self.out.extend_from_slice(s.as_bytes());
        }
    }

    /// `spin: <file>:<line>, Error: <msg>` — `non_fatal`'s rendering (main.c:1253).
    fn fatal_line(&self, line: u32, msg: &str) -> String {
        format!("spin: {}:{line}, Error: {msg}\n", self.fname)
    }

    /// Render the flow build's recorded `fatal()` and mark the run dead (`alldone(1)`,
    /// main.c:1273).
    fn emit_flow_fatal(&mut self) {
        let text = match self.flow.fatal.as_ref() {
            // A misplaced label is `close_seq`'s bespoke multi-line block: its own
            // `(file:line)`, no `spin: … Error:` prefix (W18).
            Some(f @ spin_flow::Fatal::LabelPlaced { .. }) => {
                f.placed_incorrectly_text(&self.fname).unwrap_or_default()
            }
            Some(spin_flow::Fatal::NonFatal { line, msg }) => self.fatal_line(*line, msg),
            None => return,
        };
        self.out.extend_from_slice(text.as_bytes());
        self.nr_errs += 1;
        self.hard_exit = true;
    }

    /// Emit the initial `creates proc` block, interleaved with the fatals C can raise
    /// while it is being printed. Returns `true` when one was emitted, in which case the
    /// caller must stop — C leaves through `alldone(1)` without ever reaching `sched()`.
    ///
    /// The block is not printed all at once. C emits one line as each `active`/`init`
    /// declaration is REDUCED (`runnable(); announce(":root:")`, spin.y:149-150), so
    /// parsing is interleaved with it, and two things can cut it short:
    ///  * a PARSE-time fatal inside proctype *k*'s body — `close_seq`'s misplaced label or
    ///    `Rjumpslocal`, `break_dest`, `for_index` — lands after *k-1*'s line and before
    ///    *k*'s ([`spin_flow::FatalStage::Parse`] carries the count);
    ///  * `runnable` itself resolves the process's START element with `huntele`
    ///    (sched.c:62), which fatals on a goto fault reachable along that chain — again
    ///    just before that process's own line.
    ///
    /// Whatever neither catches waits for `ana_src` (main.c:1193), i.e. after the entire
    /// block; that is the caller's remaining `flow.fatal`.
    ///
    /// The `creates proc` lines themselves are `-p`-gated, but the fatals are not — so the
    /// walk runs even when nothing is printed.
    pub(crate) fn emit_creates_and_startup_fatals(&mut self) -> bool {
        let parse_cut = (self.flow.fatal_stage == spin_flow::FatalStage::Parse
            && self.flow.fatal.is_some())
        .then_some(self.flow.fatal_announced);
        let rows: Vec<(i32, String, i64, Option<usize>)> = self
            .rt
            .procs
            .iter()
            .map(|p| {
                (
                    p.pid,
                    p.name.clone(),
                    p.priority,
                    self.flow.seqs[p.body].frst,
                )
            })
            .collect();
        for (i, (pid, name, prio, frst)) in rows.into_iter().enumerate() {
            if parse_cut == Some(i) {
                self.emit_flow_fatal();
                return true;
            }
            if let Some(text) = frst.and_then(|s| self.huntele_startup_fatal(s)) {
                self.out.extend_from_slice(text.as_bytes());
                self.nr_errs += 1;
                self.hard_exit = true;
                return true;
            }
            if self.verbose & 4 != 0 {
                let mut s = format!("  0:\tproc  - (:root:) creates proc {pid:2} ({name})");
                if prio > 1 {
                    s.push_str(&format!(" priority {prio}"));
                }
                s.push('\n');
                self.out.extend_from_slice(s.as_bytes());
            }
        }
        // A parse-time fatal in a unit declared after the last initial process (or in a
        // model with none) follows the whole block.
        if parse_cut.is_some() {
            self.emit_flow_fatal();
            return true;
        }
        false
    }

    /// The `ana_src` sweep's share of the goto fatals (main.c:1193): whatever the parse
    /// and `runnable`'s start-chain walk left. Returns `true` when one was emitted.
    ///
    /// `flow.fatal` (the undefined label) is reported before the `d_step` crossing when a
    /// model somehow has both — C would report whichever element its `huntele` traversals
    /// reached first, which for one traversal order is the same thing; picking a fixed
    /// order here keeps a two-fault model deterministic rather than right.
    pub(crate) fn emit_ana_src_fatal(&mut self) -> bool {
        if self.flow.fatal.is_some() {
            self.emit_flow_fatal();
            return true;
        }
        let Some(e) = spin_flow::cross_dsteps_offender(self.flow) else {
            return false;
        };
        let text = self.fatal_line(e.line, "jump into d_step sequence");
        self.out.extend_from_slice(text.as_bytes());
        self.nr_errs += 1;
        self.hard_exit = true;
        true
    }

    /// C's `huntele` (pangen1.c:1229-1275) as `runnable` calls it on a process's start
    /// element (sched.c:62), reporting the `fatal()`s it raises on the way instead of the
    /// element it lands on: an infinite `goto` self-loop (pangen1.c:1244), a `d_step`
    /// boundary crossing (`cross_dsteps`, pangen1.c:1246) and an undefined label
    /// (`get_lab(n, 1)`, flow.c:688). `None` when the walk reaches a real element, which
    /// is every valid model.
    fn huntele_startup_fatal(&self, start: usize) -> Option<String> {
        let o = self.flow.els[start].status;
        let mut e = start;
        for _ in 0..500 {
            let el = &self.flow.els[e];
            let next = match &el.node {
                ElNode::Goto { label, target } => {
                    let Some(t) = *target else {
                        return Some(self.fatal_line(el.line, &format!("undefined label {label}")));
                    };
                    if t == e {
                        return Some(self.fatal_line(el.line, "infinite goto loop"));
                    }
                    if el.indstep != self.flow.els[t].indstep {
                        return Some(self.fatal_line(el.line, "jump into d_step sequence"));
                    }
                    t
                }
                // `.` join and the do break-target both follow `nxt`; a dangling one ends
                // the walk with no fault.
                ElNode::Nop | ElNode::Break => el.nxt?,
                ElNode::Unless { normal, .. } => match self.flow.seqs[*normal].frst {
                    // C recurses here, so the atomic-boundary test below is skipped.
                    Some(f) => {
                        e = f;
                        continue;
                    }
                    None => return None,
                },
                // leaf / branch / seq-wrapper / stop: a real element, walk over.
                _ => return None,
            };
            if (o & ATOM != 0) && (self.flow.els[next].status & ATOM == 0) {
                return None;
            }
            e = next;
        }
        None
    }

    /// The verbose per-step trace line (`spin -p`/`-v`): `p_talk(LastStep)` then
    /// `\t[<comment>]\n`, where `<comment>` is the executed statement rendered by C's
    /// `comment()` (sched.c:709-714). `el` is `LastStep` (the executed leaf) — C uses the
    /// running process's `X_lst->pc` when `eval_sub` left `LastStep` unset (a pure
    /// silent move). `spin_pangen::render_comment` is the SAME renderer the generator uses
    /// for the settr `"txt"`, so the trace text matches pan.t exactly.
    fn talk_step(&mut self, pidx: usize, el: usize) {
        let mut line = self.p_talk(pidx, Some(el));
        line.push_str("\t[");
        let bytes = line.into_bytes();
        self.out.extend_from_slice(&bytes);
        let context = self.rt.procs[pidx].context.clone();
        let ctx = (!context.is_empty()).then_some(context.as_str());
        spin_pangen::render_comment(&mut self.out, &self.flow.els[el].node, self.sym, ctx);
        self.out.extend_from_slice(b"]\n");
    }

    /// Dump global variables (`dumpglobals`): `\t\t<name>[idx] = <value>` per
    /// scalar/array slot (mtype values as their names), and channel contents.
    /// Dump the global variables (C `dumpglobals`, vars.c:244). `step` selects the `-g`
    /// per-step mode: a scalar/array global is shown only when it was written THIS step
    /// (`setat == depth`) unless `-w` (verbose&64), a STRUCT global is never shown (C sets
    /// `setat` on the leaf field, not the root — structs.c:232 — so `sp->setat` stays 0),
    /// and the `@label` pseudo-globals (setat 0) are omitted. Channels dump every step once
    /// created (C `doq` has no non-xspin setat gate). `step == false` is the wrapup dump
    /// (everything). [E3 part 2b]
    fn dumpglobals(&mut self, step: bool) {
        let depth = self.rt.depth;
        // C `(verbose&4) && !(verbose&64) && sp->setat < depth` skip (vars.c:263/277).
        let gate = step && (self.verbose & 64) == 0;
        // Snapshot the globals' static facts (declaration order) to avoid
        // borrowing `self.sym` while writing `self.out`.
        struct GlobalFacts {
            name: String,
            type_code: i32,
            nel: i32,
            is_array: bool,
            mtype_name: Option<String>,
            user_type: Option<String>,
        }
        let globals: Vec<GlobalFacts> = self
            .sym
            .globals()
            .map(|s| GlobalFacts {
                name: s.name.clone(),
                type_code: s.type_code,
                nel: s.nel,
                is_array: s.is_array,
                mtype_name: s.mtype_name.clone(),
                user_type: s.user_type.clone(),
            })
            .collect();
        for g in globals {
            let GlobalFacts {
                name,
                type_code,
                nel,
                is_array,
                mtype_name,
                user_type,
            } = g;
            if type_code == spin_sym::STRUCT {
                // Per-step (-g): a struct root's `setat` is never updated (field writes set
                // the LEAF's setat, structs.c:232), so `sp->setat < depth` always holds ->
                // the struct is skipped every step. Wrapup (step=false) dumps it.
                if gate {
                    continue;
                }
                // A struct global: dump each leaf as `o.field = v` (mirroring C
                // `dump_struct`). Struct-array fields expand per element here — the
                // dump path multiplies by `nel` (B3), unlike the channel-flatten
                // path (`field_leaf_count`/`push_field_refs`), which does not.
                if let Some(user) = user_type {
                    // C's `dump_struct` calls `ini_struct` first (structs.c:489), so a
                    // never-touched global struct still gets its chan queues here (dumped
                    // empty) in declaration order; an already-materialized one is untouched.
                    self.materialize_global_struct(&name, &user, nel, is_array || nel > 1);
                    let mut leaves = Vec::new();
                    for ix in 0..nel.max(1) {
                        let prefix = if is_array || nel > 1 {
                            format!("{name}[{ix}]")
                        } else {
                            name.clone()
                        };
                        self.collect_struct_leaves(&prefix, &user, &mut leaves);
                    }
                    for item in leaves {
                        match item {
                            StructDump::Scalar { dotted, tc, mt, v } => {
                                let val = self.value_text(tc, mt.as_deref(), v);
                                self.emit(&format!("\t\t{dotted} = {val}\n"));
                            }
                            StructDump::Queue { qid, disp } => self.dump_queue(qid, &disp),
                        }
                    }
                }
                continue;
            }
            if type_code == spin_sym::CHAN {
                // A `chan` (or array of channels): dump each element's queue,
                // skipping rendezvous channels (`[0]`, which the oracle omits).
                let Some(cell) = self.rt.globals.get(&name).cloned() else {
                    continue;
                };
                for j in 0..cell.vals.len() {
                    let disp = if nel > 1 || is_array {
                        format!("{name}[{j}]")
                    } else {
                        name.clone()
                    };
                    self.dump_queue(cell.get(j), &disp);
                }
                continue;
            }
            let cell = match self.rt.globals.get(&name) {
                Some(c) => c.clone(),
                None => continue,
            };
            // Per-step (-g): show a scalar/array only when written this step (per-variable
            // `setat`, one per Cell — matches C's per-symbol `sp->setat`), unless `-w`.
            if gate && cell.setat < depth {
                continue;
            }
            for j in 0..(nel.max(1) as usize) {
                let v = cell.get(j.min(cell.vals.len() - 1));
                let val = self.value_text(type_code, mtype_name.as_deref(), v);
                if nel > 1 || is_array {
                    self.emit(&format!("\t\t{name}[{j}] = {val}\n"));
                } else {
                    self.emit(&format!("\t\t{name} = {val}\n"));
                }
            }
        }
        // Labels referenced via `@label` in LTL formulas become global symbols (value 0,
        // setat 0), dumped after the real globals — but only in the full (wrapup) dump; a
        // per-step -g omits them (setat 0 < depth).
        if !gate {
            for lbl in &self.ltl_labels {
                // Direct field write (not `emit`) to keep the `&self.ltl_labels` borrow.
                self.out
                    .extend_from_slice(format!("\t\t{lbl} = 0\n").as_bytes());
            }
        }
    }

    /// Collect the dumpable items of a struct instance rooted at `prefix` with typedef
    /// `user`, in field/element order (C `dump_struct`, structs.c:483): a nested struct
    /// field recurses, an array field (scalar or struct) expands per element, a scalar
    /// leaf reads its cell (unassigned = 0), and a CHANNEL field becomes a queue dump
    /// (`doq`) interleaved at its declaration position — never a scalar.
    fn collect_struct_leaves(&self, prefix: &str, user: &str, out: &mut Vec<StructDump>) {
        let Some(sd) = self.sym.struct_def(user) else {
            return;
        };
        for f in &sd.fields {
            for ix in 0..f.nel.max(1) {
                let is_arr = f.is_array || f.nel > 1;
                let elem = if is_arr {
                    format!("{prefix}.{}[{ix}]", f.name)
                } else {
                    format!("{prefix}.{}", f.name)
                };
                if f.type_code == spin_sym::STRUCT {
                    if let Some(u) = &f.user_type {
                        self.collect_struct_leaves(&elem, u, out);
                    }
                } else if f.type_code == spin_sym::CHAN {
                    // C's `dump_struct` dumps a chan field via `doq` (the queue itself),
                    // in-line in declaration order — NOT as a scalar (structs.c:507). The
                    // display name is the leaf FIELD name (`c`, + `[ix]` for a chan-array
                    // field), never the full dotted path (`doq`, mesg.c:760-764). The field
                    // cell holds the qid (the `addqueue` return value).
                    let qid = self.rt.globals.get(&elem).map(|c| c.get(0)).unwrap_or(0);
                    let disp = if is_arr {
                        format!("{}[{ix}]", f.name)
                    } else {
                        f.name.clone()
                    };
                    out.push(StructDump::Queue { qid, disp });
                } else {
                    let v = self.rt.globals.get(&elem).map(|c| c.get(0)).unwrap_or(0);
                    out.push(StructDump::Scalar {
                        dotted: elem,
                        tc: f.type_code,
                        mt: f.mtype_name.clone(),
                        v,
                    });
                }
            }
        }
    }

    /// Dump one channel's contents: `\t\tqueue <qid> (<disp>): [v,v]…`.
    /// Rendezvous channels (`nslots == 0`) are omitted, matching the oracle.
    fn dump_queue(&mut self, qid: i32, disp: &str) {
        let Some(ch) = self.rt.channel(qid) else {
            return;
        };
        if ch.is_rendezvous() {
            return;
        }
        // Snapshot the contents and the flattened per-cell layout (struct fields
        // expanded into leaves) to avoid borrowing while rendering each cell.
        let contents = ch.contents.clone();
        let layout = self.chan_field_layout(qid);
        let mut line = format!("\t\tqueue {qid} ({disp}): ");
        for msg in &contents {
            line.push('[');
            let cells: Vec<String> = msg
                .iter()
                .enumerate()
                .map(|(j, v)| {
                    let (code, mt) = layout
                        .get(j)
                        .map(|(c, m)| (*c, m.as_deref()))
                        .unwrap_or((spin_sym::INT, None));
                    self.value_text(code, mt, *v)
                })
                .collect();
            line.push_str(&cells.join(","));
            line.push(']');
        }
        line.push('\n');
        self.emit(&line);
    }

    /// Render a stored value: an mtype value as its name, else the number.
    fn value_text(&self, type_code: i32, mtype_name: Option<&str>, v: i32) -> String {
        if type_code == spin_sym::MTYPE {
            // A bare-mtype field/var carries no declared list (`mtype_name == None`,
            // C `sym->mtype_name == 0`); rendering its value still resolves via the
            // default (unnamed) list, as C's `symbolic` does. A `mtype:foo` field uses
            // its declared list `foo`.
            let list = mtype_name.unwrap_or(spin_sym::MtypeTable::UNNAMED);
            if let Some(n) = self.sym.mtypes.name_of(list, v) {
                return n.to_string();
            }
        }
        v.to_string()
    }
}

/// One dumpable item of a struct global (C `dump_struct`, structs.c:483): a scalar
/// leaf `foo.x = v`, or a channel field dumped as its queue (`doq`, mesg.c:738). Kept
/// in declaration order so scalars and queue dumps interleave exactly as C emits them.
enum StructDump {
    Scalar {
        dotted: String,
        tc: i32,
        mt: Option<String>,
        v: i32,
    },
    Queue {
        qid: i32,
        disp: String,
    },
}

/// Render an expression as `comment()` does for the failed-assertion text:
/// binary operators fully parenthesized with no surrounding spaces
/// (`(din==((prev_din+1)%8))`).
pub(crate) fn render_expr(e: &Expr) -> String {
    match e {
        Expr::Const(n) => n.to_string(),
        Expr::Mtype(name) => name.clone(),
        Expr::Var(vr) => render_varref(vr),
        Expr::Bin(op, l, r) => {
            format!("({}{}{})", render_expr(l), bin_op_text(*op), render_expr(r))
        }
        Expr::Un(op, x) => format!("{}({})", un_op_text(*op), render_expr(x)),
        Expr::Cond(c, t, f) => format!(
            "(({})->({}):({}))",
            render_expr(c),
            render_expr(t),
            render_expr(f)
        ),
        Expr::Timeout => "timeout".into(),
        Expr::Nonprogress => "np_".into(),
        Expr::Len(vr) => format!("len({})", render_varref(vr)),
        Expr::Probe(k, vr) => {
            let name = match k {
                ProbeKind::Full => "full",
                ProbeKind::Nfull => "nfull",
                ProbeKind::Empty => "empty",
                ProbeKind::Nempty => "nempty",
            };
            format!("{name}({})", render_varref(vr))
        }
        Expr::Enabled(x) => format!("enabled({})", render_expr(x)),
        Expr::PcValue(x) => format!("pc_value({})", render_expr(x)),
        Expr::GetPriority(x) => format!("get_priority({})", render_expr(x)),
        // A remote label reference is parenthesized by `comment` (`(p[0]@CS)`).
        Expr::RemoteLabel {
            proc, index, label, ..
        } => match index {
            Some(i) => format!("({proc}[{}]@{label})", render_expr(i)),
            None => format!("({proc}@{label})"),
        },
        // Decomposed remote-label form — produced only by the spin_pangen codegen
        // pass, so the simulator never renders these; kept total for robustness.
        Expr::RemotePc { proc, index } => match index {
            Some(i) => format!("{proc}[{}]._p", render_expr(i)),
            None => format!("{proc}._p"),
        },
        Expr::RemoteLabelNum { label, .. } => label.clone(),
        // A remote variable reference `proc[index]:var[var_index]` (source `:` form).
        Expr::RemoteVar {
            proc,
            index,
            var,
            var_index,
        } => {
            let base = match index {
                Some(i) => format!("{proc}[{}]:{var}", render_expr(i)),
                None => format!("{proc}:{var}"),
            };
            match var_index {
                Some(vi) => format!("{base}[{}]", render_expr(vi)),
                None => base,
            }
        }
        // A receive poll: `chan?[args]` / `chan??[args]`.
        Expr::Recv { chan, args, random } => {
            let q = if *random { "??" } else { "?" };
            let items: Vec<String> = args.iter().map(render_recv_arg).collect();
            format!("{}{q}[{}]", render_varref(chan), items.join(","))
        }
        Expr::Run { name, args, .. } => {
            let items: Vec<String> = args.iter().map(render_expr).collect();
            format!("run {name}({})", items.join(","))
        }
        // A temporal operator reached in a ProMeLa-expression context leaks its raw
        // bison token number, exactly as C's `comwork` `default:` does
        // (pangen3.c:530-534) — the operand subtree is dropped, not rendered.
        Expr::Ltl(l) => spin_ast::leak_token(l).to_string(),
        // c_expr renders as its `{name}` echo (comment, pangen3.c:512).
        Expr::CExpr { name, .. } => format!("{{{name}}}"),
        // An array-list initializer `,`-node renders `','` in comment context
        // (C's `comwork` `default: '%c'`, pangen3.c).
        Expr::CommaList(_) => "','".into(),
    }
}

/// Render a receive-argument (`var` / `eval(e)` / `const`) like `comment`.
fn render_recv_arg(a: &spin_ast::RecvArg) -> String {
    match a {
        spin_ast::RecvArg::Var(vr) => render_varref(vr),
        spin_ast::RecvArg::Eval(e) => format!("eval({})", render_expr(e)),
        // A struct eval prints only the head of its `,`-chain (pangen3.c:415-418).
        spin_ast::RecvArg::EvalList(es) => format!("eval({})", render_expr(&es[0])),
        // Const-match renders its constant bare (number or mtype name), never `eval(...)`.
        spin_ast::RecvArg::Const(e) => render_expr(e),
    }
}

/// Render a variable reference (`name[index].field`).
fn render_varref(vr: &VarRef) -> String {
    let mut s = vr.name.clone();
    if let Some(idx) = &vr.index {
        s = format!("{s}[{}]", render_expr(idx));
    }
    if let Some(field) = &vr.field {
        s = format!("{s}.{}", render_varref(field));
    }
    s
}

fn append_field(base: &VarRef, name: &str) -> VarRef {
    let mut out = base.clone();
    append_field_inner(&mut out, name);
    out
}

/// Set the array index on the deepest node of `vr`'s field chain (used to address
/// the `e`-th element of an array field, e.g. `base.arr[e]`).
fn index_leaf(vr: &VarRef, idx: i64) -> VarRef {
    let mut out = vr.clone();
    let mut cur = &mut out;
    while cur.field.is_some() {
        cur = cur.field.as_mut().unwrap();
    }
    cur.index = Some(Box::new(spin_ast::Expr::Const(idx)));
    out
}

fn append_field_inner(vr: &mut VarRef, name: &str) {
    match vr.field.as_mut() {
        Some(next) => append_field_inner(next, name),
        None => vr.field = Some(Box::new(VarRef::scalar(name.to_string()))),
    }
}

/// The source text of a binary operator (`comment` spelling).
fn bin_op_text(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::Mod => "%",
        BinOp::BitAnd => "&",
        BinOp::BitXor => "^",
        BinOp::BitOr => "|",
        BinOp::Eq => "==",
        BinOp::Ne => "!=",
        BinOp::Gt => ">",
        BinOp::Lt => "<",
        BinOp::Ge => ">=",
        BinOp::Le => "<=",
        BinOp::And => "&&",
        BinOp::Or => "||",
        BinOp::Shl => "<<",
        BinOp::Shr => ">>",
    }
}

/// The source text of a unary operator.
fn un_op_text(op: UnOp) -> &'static str {
    match op {
        UnOp::BitNot => "~",
        UnOp::Neg => "-",
        UnOp::Not => "!",
    }
}
