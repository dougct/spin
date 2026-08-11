//! `putstmnt`/`undostmnt` — the pan.m/pan.b **executable-C** renderer
//! (`Src/pangen2.c:2389-3315` `putstmnt`, `putname` at 3331, and the undo cases in
//! `Src/pangen4.c:21` `undostmnt`).
//!
//! This is the non-terse sibling of [`crate::comment`]: `comwork` renders the
//! human-readable form (`state`, `(state==1)`) for the settr `"txt"` field and the
//! pan.m `// STATE` comment, while this renders the *runnable* C the verifier
//! executes — variable references become runtime accesses (`now.x` for a global,
//! `((Pn *)_this)->x` for a local), sub-`short` reads are wrapped in an `(int)`
//! cast, and array indices get an `Index(...)` bounds check (`putname`'s non-terse
//! branch). The two renderers never share output.
//!
//! **Scope.** CONST/mtype/varref/unary/binary expressions, the `'c'` guard, `else`,
//! `ASGN`/`incr`/`decr` (with `bup.oval` backup + `undostmnt` restore), `printf`,
//! `assert` (`spin_assert`), `run` (`addproc`), and **channel send/recv** (`ch!val` →
//! `q_full`/`qsend`/`unsend`; `ch?…` → `q_len`/`qrecv`/`unrecv`, the full `val == 0`
//! receive: store vars, const/eval *match* fields with a queue-front test + `q_flds`
//! count, and the `_` sink) — including the **rendezvous `u_sync` boq handshake**
//! (8.E10): the send publishes `boq` after qsend, the recv pre-guards on `boq` and
//! releases it (with the Rule-2 fairness credit) once the offer is consumed.
//! Random/poll recv (`val != 0`) and remote refs land with later stages; until then
//! the walker's [`crate::pant::node_supported`] gate keeps those out (their arms are
//! `unreachable!`). The merger (8.F1/8.F2) assembles these
//! fragments into whole pan.m cases; standalone they are validated against golden
//! *fragments*.

use std::io::Write;

use spin_ast::{BinOp, Expr, ProbeKind, RecvArg, Stmt, UnOp, VarRef, Vis};
use spin_flow::ElNode;
use spin_sym::{SymbolTable, CHAN, SHORT};

use crate::comment::binop;
use crate::globals::{self, ProcMeta};

/// Per-element rendering context — the C globals `Pid_nr`/`context`/`nocast` plus
/// the `has_enabled || has_priority` flag and the model's run metadata, bundled so
/// the renderer is a plain value rather than a pile of `static`s.
pub(crate) struct PutCtx<'a> {
    syms: &'a SymbolTable,
    /// `Pid_nr` — the current proctype's index; drives `((P%d *)_this)`.
    pid: i32,
    /// Current proctype context for local-vs-global resolution (`A`, `:init:`),
    /// or `None` at global scope (`context` in C).
    ctx: Option<&'a str>,
    /// `has_enabled || has_priority` — gates the `if (TstOnly) return 1` guards a
    /// few statement kinds emit before mutating state.
    tst_only: bool,
    /// `AllGlobal` (`provided` clause, pangen2.c:994/2272) — makes `has_global`
    /// return 1 for every **leaf**. PERMANENT for the proctype. C does NOT consult it
    /// for branch/seq heads (those use the `I_GLOB` bit only). The `mark_seq` I_GLOB bit
    /// itself is a persistent per-element property, ported as [`crate::pant`]'s `Walk::iglob`
    /// (not a walk-time flag here).
    all_global: bool,
    /// Proctype index/`Npars` facts for `run` (`addproc`).
    meta: &'a ProcMeta,
    /// `Mpars` — max channel message-field count (qsend/qrecv arg padding).
    mpars: i32,
    /// `u_async`/`u_sync` — buffered/rendezvous channel counts; pick `q_full` vs
    /// `q_len` for the send/recv block guard.
    u_async: i32,
    u_sync: i32,
    /// C global `rvopt` (`-o4`): for a pure-rendezvous model (`u_sync && !u_async`) the
    /// send codegen emits an early `if (no_recvs(II)) continue;` (pangen2.c:2622). Off
    /// by default; set from `facts.rvopt` via [`PutCtx::with_chans`]. (T5.3)
    rvopt: bool,
    /// C global `m_loss` (`-m`): a send to a FULL channel drops the message instead of
    /// blocking (`{ nlost++; delta_m = 1; } else {`, pangen2.c:2612) and the executability
    /// test becomes `1` (pangen2.c:2590). Off by default; set from `facts.m_loss` via
    /// [`PutCtx::with_chans`]. (T5.2)
    m_loss: bool,
    /// C global `has_random` (`pangen2.c:54`): the spec contains a `??` random-receive
    /// ANYWHERE (`spin.y:690/702/850`) — a model-wide flag, not a per-statement one.
    /// With `has_xu`, it gates the `rand receive on xr channel` po-reduction error
    /// (pangen2.c:2755). Set from `facts.has_random` via [`PutCtx::with_random`].
    has_random: bool,
    /// C global `nocast`: suppresses the `(int)` read cast in lvalue position.
    nocast: bool,
    /// C global `terse`: render names *plain* — no `now.`/`((Pn *)_this)->` prefix,
    /// `simplify_name` applied, and a plain `[index]` (no `Index()` bounds-check).
    /// Set (with `nocast`) for the `spin_assert(...)` source-text argument, which C
    /// renders with `putstmnt` under `terse=nocast=1` (pangen2.c:3283).
    terse: bool,
    /// C global `GenCode` — inside a `d_step` body the renderer emits inline
    /// structured code (no per-statement backup; guards `Bailout` to a label).
    gen_code: bool,
    /// C global `IsGuard` — a `GenCode` blocking guard bails to `NextLab[Level]`
    /// rather than `Uerror(...)`.
    is_guard: bool,
    /// C `NextLab[]` indexed by `Level` (`Level == nextlab.len()-1`): the `goto`
    /// target a `GenCode` guard bails to. Managed by the d_step emitter.
    nextlab: Vec<String>,
    /// `Pid_nr == eventmapnr` — this proctype IS the `trace`/`notrace` event
    /// monitor, so its send/recv statements emit the compact event-scope form
    /// (`if ((II == -EVENT_TRACE && _tp != 'r') || _qid+1 != … ) continue`,
    /// pangen2.c:2568/2672) and append to `in_s_scope`/`in_r_scope`.
    pub(crate) is_event: bool,
    /// `pid_is_claim(Pid_nr)` — this proctype is a never/ltl claim. A d_step inside a
    /// claim omits the `boq` rendezvous gate in its first-statement guard (dstep.c:249/257).
    pub(crate) is_claim: bool,
    /// The rendered channel refs (`now.q[0]`) of the event monitor's RECVs, in walk
    /// order — the walker appends each as ` || (x_y3_ == <ref>)` to the pan.c
    /// `in_r_scope` macro after the trace proc's transition walk (pangen2.c:2690).
    pub(crate) in_r_clauses: Vec<Vec<u8>>,
    /// C global `separate` (`-S1`/`-S2`). Under `-S2` (claim side) the claim's forward
    /// moves are compiled into `step_claim(int o_pm, int tau, …)`, which takes `o_pm`/
    /// `tau` as BARE parameters — so `else`/`timeout`/`np_` render `o_pm`/`tau` without
    /// the `trpt->` prefix (pangen2.c:2423/2498/3119). 0/1 keep the `trpt->` form.
    pub(crate) separate: u8,
}

/// The per-case backup state machine — one struct (S3) for what C keeps as the
/// `YZ[]`/`CnT[]`/`YZcnt`/`didcase` walker globals **and** the `multi_oval`/
/// `multi_needed`/`multi_undo` value-restore globals. Owned by the walker
/// ([`crate::pant`]) and threaded into the renderer methods, so the restore
/// invariants (multi_oval advances on backup, retreats on restore; `check_needed`
/// fires once per case) live in one place.
#[derive(Default)]
pub(crate) struct CaseBackup {
    /// `YZ[]`: dead-after-read local names, restored LIFO in `dobackward`.
    pub(crate) yz: Vec<String>,
    /// `CnT[]`: how many `yz` pushes each chain step made (indexed by `yzcnt`).
    cnt: Vec<i32>,
    /// `YZcnt`: the current chain step.
    pub(crate) yzcnt: i32,
    /// `didcase`: has the pan.b `case` label been emitted for this case?
    pub(crate) didcase: bool,
    /// C global `multi_oval`: the next `bup.ovals[]` slot (1-based; 0 = use the
    /// scalar `bup.oval`).
    multi_oval: i32,
    /// C global `multi_needed`: the `grab_ints(n)` size to emit before the first
    /// `bup.ovals[]` write (deferred until after the edge condition).
    multi_needed: i32,
    /// C global `multi_undo`: how many `bup.ovals[]` slots to `ungrab_ints` on the
    /// backward move (set by [`CaseBackup::check_needed`]).
    multi_undo: i32,
}

impl CaseBackup {
    /// `CnT[i]` — grown with zeros on demand. C uses a fixed `CnT[]`; the debug
    /// assert (S4) surfaces a negative `yzcnt` (which would otherwise wrap to a huge
    /// index) instead of silently hiding a step-counter bug.
    pub(crate) fn cnt(&mut self, i: i32) -> &mut i32 {
        debug_assert!(i >= 0, "CaseBackup::cnt: yzcnt underflow ({i})");
        let i = i as usize;
        while self.cnt.len() <= i {
            self.cnt.push(0);
        }
        &mut self.cnt[i]
    }

    /// `case_cache` per-case setup (pangen2.c:1746): a merged case with more than
    /// one backup uses the `bup.ovals[]` array (allocated lazily by `check_needed`);
    /// otherwise the scalar `bup.oval`.
    pub(crate) fn begin_case(&mut self, nrbups: i32) {
        if nrbups > 1 {
            self.multi_oval = 1;
            self.multi_needed = nrbups;
        } else {
            self.multi_oval = 0;
            self.multi_needed = 0;
        }
    }

    /// `check_needed` (pangen2.c:1516): emit the deferred `grab_ints(n)` once, just
    /// before the first `bup.ovals[]` write, and arm `multi_undo`.
    fn check_needed(&mut self, b: &mut Vec<u8>) {
        if self.multi_needed != 0 {
            write!(
                b,
                "(trpt+1)->bup.ovals = grab_ints({});\n\t\t",
                self.multi_needed
            )
            .unwrap();
            self.multi_undo = self.multi_needed;
            self.multi_needed = 0;
        }
    }

    /// `multi_undo` — how many `bup.ovals[]` slots the backward move must release;
    /// taking it resets the counter (the walker calls this once per case).
    pub(crate) fn take_multi_undo(&mut self) -> i32 {
        let n = self.multi_undo;
        self.multi_undo = 0;
        n
    }

    /// `(trpt+1)->bup.ovals[i] = ` (merged) or `(trpt+1)->bup.oval = ` (scalar),
    /// advancing `multi_oval`. Used by `doforward`'s dead-after-read backup and the
    /// ASGN renderer.
    pub(crate) fn bup_target(&mut self, b: &mut Vec<u8>) {
        if self.multi_oval != 0 {
            self.check_needed(b);
            write!(b, "(trpt+1)->bup.ovals[{}] = ", self.multi_oval - 1).unwrap();
            self.multi_oval += 1;
        } else {
            b.extend_from_slice(b"(trpt+1)->bup.oval = ");
        }
    }

    /// ` = trpt->bup.oval` (scalar) or ` = trpt->bup.ovals[i]` (merged), consuming
    /// one `multi_oval` slot. The restore suffix shared by `undostmnt` ASGN and the
    /// dead-after-read undo — a faithful port of the **ASGN** undo (`pangen4.c:163`:
    /// `multi_oval--; ovals[multi_oval-1]`, descending). Recv undo is different — see
    /// [`CaseBackup::multi_oval`]/[`CaseBackup::recv_consume`].
    pub(crate) fn bup_restore_suffix(&mut self, b: &mut Vec<u8>) {
        b.extend_from_slice(b" = trpt->bup.oval");
        if self.multi_oval > 0 {
            self.multi_oval -= 1;
            write!(b, "s[{}]", self.multi_oval - 1).unwrap();
        }
    }

    /// Current `multi_oval` (0 = scalar `bup.oval`, >0 = `bup.ovals[]`). The recv
    /// undo restores from an **ascending** cursor `jj = multi_oval - ii - 1` rather
    /// than the descending [`CaseBackup::bup_restore_suffix`] (`pangen4.c:127-150`),
    /// so it reads `multi_oval` directly instead of decrementing per var.
    pub(crate) fn multi_oval(&self) -> i32 {
        self.multi_oval
    }

    /// `multi_oval -= ii` (`pangen4.c:150`): the recv undo consumes all `ii` of its
    /// backup slots in one bulk step after restoring them in source order.
    pub(crate) fn recv_consume(&mut self, ii: i32) {
        self.multi_oval -= ii;
    }
}

impl<'a> PutCtx<'a> {
    /// The symbol table (for `comment_node`'s printm list-name resolution).
    pub(crate) fn syms(&self) -> &SymbolTable {
        self.syms
    }
    /// The current proctype context (`None` at global scope).
    pub(crate) fn context(&self) -> Option<&str> {
        self.ctx
    }

    pub(crate) fn new(
        syms: &'a SymbolTable,
        pid: i32,
        ctx: Option<&'a str>,
        tst_only: bool,
        all_global: bool,
        meta: &'a ProcMeta,
    ) -> Self {
        PutCtx {
            syms,
            pid,
            ctx,
            tst_only,
            all_global,
            meta,
            mpars: 0,
            u_async: 0,
            u_sync: 0,
            rvopt: false,
            m_loss: false,
            has_random: false,
            nocast: false,
            terse: false,
            gen_code: false,
            is_guard: false,
            nextlab: vec![String::from("continue")],
            is_event: false,
            is_claim: false,
            in_r_clauses: Vec::new(),
            separate: 0,
        }
    }

    /// Mark this context as compiled for `-S2` (claim side): `else`/`timeout`/`np_`
    /// read bare `o_pm`/`tau` (the `step_claim` params) instead of `trpt->o_pm`/`tau`.
    pub(crate) fn with_separate(mut self, separate: u8) -> Self {
        self.separate = separate;
        self
    }

    /// Render a varref as C's `putname` under `terse = 1` (vars.c:234-236): plain
    /// names (no `now.`/`((Pn *)_this)->`, `simplify_name` applied) and a terse
    /// `[index]`. Unlike the assert source-text, `nocast` stays 0, so a scalar var
    /// index keeps its `((int)…)` read cast — matching the oracle's `setq_claim`
    /// name string (`ch[((int)i)]`, W11). Toggles `terse` exactly as C does.
    pub(crate) fn terse_name(&mut self, b: &mut Vec<u8>, vr: &spin_ast::VarRef) {
        let saved = self.terse;
        self.terse = true;
        self.expr(b, &spin_ast::Expr::Var(vr.clone()));
        self.terse = saved;
    }

    /// Mark this context as the event-trace monitor proctype (`Pid_nr == eventmapnr`).
    pub(crate) fn with_event(mut self, is_event: bool) -> Self {
        self.is_event = is_event;
        self
    }

    /// Mark this context as a never/ltl claim (`pid_is_claim`), for the d_step boq gate.
    pub(crate) fn with_claim(mut self, is_claim: bool) -> Self {
        self.is_claim = is_claim;
        self
    }

    /// C global `has_random` (`pangen2.c:54`): does the spec contain a `??` receive
    /// anywhere? Read by the `xr` receive guard (pangen2.c:2755).
    pub(crate) fn with_random(mut self, has_random: bool) -> Self {
        self.has_random = has_random;
        self
    }

    /// The channel-send executability test used by a d_step first-statement guard
    /// (`putstmnt` under `TestOnly`, pangen2.c:2589-2593): `!q_full(ch)`, or `1` under
    /// `-m` message-loss (a send never blocks, so it is always executable).
    pub(crate) fn send_guard_test(&mut self, b: &mut Vec<u8>, chan: &VarRef) {
        if self.m_loss {
            b.extend_from_slice(b"1");
        } else {
            self.name(b, "!q_full(", chan, ")");
        }
    }

    /// The channel-receive executability test used by a d_step first-statement guard
    /// (`putstmnt` recv under `TestOnly`, pangen2.c:2694-2748): `((q_len(ch))` + a
    /// `&& (<const> == qrecv(ch,0,i,0))` clause per const/eval arg (normal recv), or a
    /// `&& Q_has(ch,…)` clause (random recv), all wrapped `(…)`. A rendezvous (`u_sync`)
    /// channel adds the `boq`/`q_zero` alternation.
    pub(crate) fn recv_guard_test(
        &mut self,
        b: &mut Vec<u8>,
        chan: &VarRef,
        args: &[RecvArg],
        random: bool,
        poll: bool,
    ) {
        b.extend_from_slice(b"((");
        // `(boq == -1 && ` is a bare literal (pangen2.c:2696) — NOT a `putname` (which
        // would splice the channel ref in). The `q_len(ch)` below supplies the ref.
        if self.u_sync > 0 {
            b.extend_from_slice(b"(boq == -1 && ");
        }
        self.name(b, "q_len(", chan, ")");
        // The `) || (boq == ch && q_zero(ch))` alternation is gated on `now->val <= 1`
        // (pangen2.c:2700) — a destructive recv, NOT a poll (`?[…]`/`??[…]`, val 2/3).
        if self.u_sync > 0 && !poll {
            self.name(b, ") || (boq == ", chan, " && ");
            self.name(b, "q_zero(", chan, "))");
        }
        b.push(b')');
        if !random {
            // val==0: `&& (<const/eval> == qrecv(ch, 0, i, 0))` per const/eval arg.
            for (i, a) in args.iter().enumerate() {
                let e = match a {
                    RecvArg::Const(e) | RecvArg::Eval(e) => e,
                    // pangen2.c:2705-2717 has no `,`-chain case — see `match_expr`.
                    RecvArg::EvalList(_) => unreachable!(
                        "a non-random recv with a struct eval is refused before codegen"
                    ),
                    RecvArg::Var(_) => continue,
                };
                b.extend_from_slice(b"\n\t\t&& (");
                self.expr(b, e);
                self.name(b, " == qrecv(", chan, "");
                write!(b, ", 0, {i}, 0))").unwrap();
            }
        } else {
            // random recv: `&& Q_has(ch, <is_const,val> pairs padded to Mpars)`.
            self.name(b, "\n\t\t&& Q_has(", chan, "");
            self.q_has_pairs(b, args);
            b.push(b')');
        }
        b.push(b')');
    }

    /// The `Q_has(<ch>, <is_const>, <val>, …)` match-pair list, padded to `Mpars`. C spells
    /// it out three times, identically: pangen2.c:2719-2745 (`'r'` under `TestOnly`,
    /// `usertype1`), :2814-2839 (`'r'` random recv, `usertype2`) and :3081-3104 (`'R'`
    /// random poll, `usertype3`).
    ///
    /// A `CONST`/plain `EVAL` arg contributes `, 1, <value>`, a store var `, 0, 0`, and a
    /// struct-typed `eval` — C's `EVAL` over a `,`-chain — contributes ONE PAIR PER LEAF
    /// FIELD, each bumping C's field cursor `i` **in addition to** the per-argument bump the
    /// `for` header does. That double count is C's, and it is load-bearing for the padding
    /// loop `for ( ; i < Mpars; i++)` below: on `q??eval(<2-field struct>), v` the cursor
    /// ends at 4 with `Mpars == 2`, so no padding is emitted and the call carries three
    /// pairs — more arguments than `Q_has` declares. Reproduced, not corrected.
    fn q_has_pairs(&mut self, b: &mut Vec<u8>, args: &[RecvArg]) {
        let mut i: i32 = 0;
        for a in args {
            match a {
                RecvArg::Const(e) | RecvArg::Eval(e) => {
                    b.extend_from_slice(b", 1, ");
                    self.expr(b, e);
                }
                RecvArg::EvalList(es) => {
                    for e in es {
                        i += 1;
                        b.extend_from_slice(b", 1, ");
                        self.expr(b, e);
                    }
                }
                RecvArg::Var(_) => b.extend_from_slice(b", 0, 0"),
            }
            i += 1;
        }
        for _ in i..self.mpars {
            b.extend_from_slice(b", 0, 0");
        }
    }

    /// `Bailout` (pangen2.c:2353): what a blocking statement does when its guard is
    /// false — `continue` (normal), `NextLab[Level]` (a `GenCode` guard), or
    /// `Uerror("block in d_step seq")` (a `GenCode` non-guard step). `suffix` is the
    /// trailing text (`;`/``).
    pub(crate) fn bailout(&self, b: &mut Vec<u8>, suffix: &str) {
        if !self.gen_code {
            b.extend_from_slice(b"continue");
        } else if self.is_guard {
            b.extend_from_slice(self.nextlab.last().expect("nextlab").as_bytes());
        } else {
            b.extend_from_slice(b"Uerror(\"block in d_step seq\")");
        }
        b.extend_from_slice(suffix.as_bytes());
    }

    /// d_step emitter hooks (`GenCode`/`IsGuard`/`NextLab`/`Level`): set the GenCode
    /// mode, push/pop a `NextLab` target for a branch option.
    pub(crate) fn set_gencode(&mut self, gen_code: bool, is_guard: bool) {
        self.gen_code = gen_code;
        self.is_guard = is_guard;
    }
    pub(crate) fn push_nextlab(&mut self, lab: String) {
        self.nextlab.push(lab);
    }
    /// `NextLab[0]`, which `putcode` swaps for the d_step's own `Uerror(…, line N)`
    /// around the body walk (dstep.c:291-292) — C simply assigns over the `"continue"`
    /// set at :209.
    pub(crate) fn set_nextlab0(&mut self, lab: String) {
        self.nextlab[0] = lab;
    }
    pub(crate) fn take_nextlab0(&self) -> String {
        self.nextlab[0].clone()
    }
    pub(crate) fn pop_nextlab(&mut self) {
        self.nextlab.pop();
    }

    /// Attach the model's channel facts (`Mpars`/`u_async`/`u_sync`) plus the send-codegen
    /// CLI-flag globals (`rvopt`/`m_loss`) the send renderer reads right alongside them.
    /// (Builder so the existing leaf call sites are unchanged.)
    pub(crate) fn with_chans(
        mut self,
        mpars: i32,
        u_async: i32,
        u_sync: i32,
        rvopt: bool,
        m_loss: bool,
    ) -> Self {
        self.mpars = mpars;
        self.u_async = u_async;
        self.u_sync = u_sync;
        self.rvopt = rvopt;
        self.m_loss = m_loss;
        self
    }

    /// Render a local variable reference `((Pn *)_this)->name` + `suff`, no cast —
    /// the form `doforward`'s dead-variable resets use (`putname` directly).
    pub(crate) fn name_ref(&mut self, b: &mut Vec<u8>, name: &str, suff: &str) {
        let vr = VarRef::scalar(name);
        self.name(b, "", &vr, suff);
    }

    /// `has_enabled || has_priority` — the `@` end state consults it for its
    /// `if (TstOnly) return ...` guard (`pangen2.c`).
    pub(crate) fn tst_only(&self) -> bool {
        self.tst_only
    }

    /// `Pid_nr` — the current proctype index (the d_step emitter needs it for the
    /// `reached[Pid][…]` preamble).
    pub(crate) fn pid(&self) -> i32 {
        self.pid
    }

    /// `has_global(e->n)` — C's `has_global` (pangen2.c:2267) is a PURE node predicate
    /// (no walk-time mark; I_GLOB is a persistent status bit, ported as [`Walk::iglob`]).
    /// The `settr` `g` flag reads `Walk::iglob` for the mark and this for the node's own
    /// global reference. `AllGlobal` (a `provided` clause) is honoured here.
    pub(crate) fn has_global_nomark(&self, node: &ElNode) -> bool {
        globals::has_global_node(self.syms, self.ctx, self.all_global, self.meta, node)
    }

    /// `putstmnt` — render an expression as executable C (`pangen2.c:2398`).
    pub(crate) fn expr(&mut self, b: &mut Vec<u8>, e: &Expr) {
        match e {
            // `fprintf(fd, "%d", now->val)` — C `int`, so mirror its 32-bit width.
            Expr::Const(n) => write!(b, "{}", *n as i32).unwrap(),
            // An array-list initializer in an inline array-decl assignment: C's ASGN
            // codegen renders `now->rgt->lft` — the FIRST list element (pangen2.c:3168).
            // (The `non_fatal` there is diagnostic-only; pan.* stay byte-exact.)
            Expr::CommaList(vals) => write!(b, "{}", *vals.first().unwrap_or(&0) as i32).unwrap(),
            // An mtype constant is a CONST node carrying the mtype number in C.
            Expr::Mtype(name) => {
                let v = self.syms.mtypes.value_of(name).unwrap_or(0);
                write!(b, "{v}").unwrap();
            }
            Expr::Var(vr) => self.read_var(b, vr),
            // cat1: `(` L op R `)`.
            Expr::Bin(op, l, r) => {
                b.push(b'(');
                self.expr(b, l);
                b.extend_from_slice(binop(*op).as_bytes());
                self.expr(b, r);
                b.push(b')');
            }
            // cat3 with a leading space: ` !(x)` / ` -(x)` / ` ~(x)`.
            Expr::Un(op, x) => {
                b.extend_from_slice(match op {
                    UnOp::Not => b" !(".as_slice(),
                    UnOp::Neg => b" -(",
                    UnOp::BitNot => b" ~(",
                });
                self.expr(b, x);
                b.push(b')');
            }
            // `( (c) ? (t) : (f) )` (pangen2.c:3127-3135).
            Expr::Cond(c, t, f) => {
                b.extend_from_slice(b"( (");
                self.expr(b, c);
                b.extend_from_slice(b") ? (");
                self.expr(b, t);
                b.extend_from_slice(b") : (");
                self.expr(b, f);
                b.extend_from_slice(b") )");
            }
            // `((trpt->tau)&1)`, or bare `((tau)&1)` under `-S2` (pangen2.c:2423).
            Expr::Timeout if self.separate == 2 => b.extend_from_slice(b"((tau)&1)"),
            Expr::Timeout => b.extend_from_slice(b"((trpt->tau)&1)"),
            // `(!(trpt->o_pm&4) && !(trpt->tau&128))`, bare under `-S2` (pangen2.c:2498).
            Expr::Nonprogress if self.separate == 2 => {
                b.extend_from_slice(b"(!(o_pm&4) && !(tau&128))")
            }
            Expr::Nonprogress => b.extend_from_slice(b"(!(trpt->o_pm&4) && !(trpt->tau&128))"),
            Expr::Enabled(x) => {
                b.extend_from_slice(b"enabled(II, ");
                self.expr(b, x);
                b.push(b')');
            }
            Expr::PcValue(x) => {
                b.extend_from_slice(b"((P0 *) Pptr(");
                self.expr(b, x);
                b.extend_from_slice(b"+BASE))->_p");
            }
            // !old_priority_rules (the default).
            Expr::GetPriority(x) => {
                b.extend_from_slice(b"get_priority(");
                self.expr(b, x);
                b.push(b')');
            }
            // `run name(args)` -> `addproc(II, prio, fproc, args..., 0-pad)`
            // (pangen2.c:2443). prio defaults to 1; the argument list is padded
            // with zeros to `Npars`.
            Expr::Run {
                name,
                args,
                priority,
                ..
            } => {
                // `(now->val > 0 && !old_priority_rules) ? now->val : 1` (pangen2.c:2447),
                // over `now->val = ($7) ? $7->val : 0` (spin.y:837) — so an absent clause
                // and `priority 0` both emit 1 here. Only the has_priority COUNT tells
                // them apart. (B4)
                let prio = priority.unwrap_or(0);
                let prio = if prio > 0 { prio as i32 } else { 1 };
                write!(b, "addproc(II, {prio}, {}", self.meta.fproc(name)).unwrap();
                for a in args {
                    b.extend_from_slice(b", ");
                    self.expr(b, a);
                }
                for _ in (args.len() as i32)..self.meta.npars() {
                    b.extend_from_slice(b", 0");
                }
                b.push(b')');
            }
            // `len(ch)` and the channel-status probes render as C's q_len/q_full
            // predicates (pangen2.c:2508-2565). The channel ref goes through putname
            // (`now.q` / `((Pn *)_this)->q`), exactly matching C's
            // `putname(fd, "q_len(", now->lft, m, ")")` pre/suff bracketing.
            //
            // The XUSAFE `q_R_check`/`q_S_check` prefix (pangen2.c:2509-2564) precedes
            // the op when `!terse && !TestOnly && has_xu` (8.E12b), with a per-op
            // asymmetry: LEN/FULL/EMPTY emit BOTH checks, NFULL only `q_S_check` (&2),
            // NEMPTY only `q_R_check` (&1). It appears only in this executable (`!terse`)
            // pan.m form; the terse settr comment and pan.b undo carry no prefix.
            Expr::Len(chan) => {
                self.xu_prefix(b, chan, true, true);
                self.name(b, "q_len(", chan, ")");
            }
            Expr::Probe(kind, chan) => match kind {
                ProbeKind::Full => {
                    self.xu_prefix(b, chan, true, true);
                    self.name(b, "q_full(", chan, ")");
                }
                ProbeKind::Empty => {
                    self.xu_prefix(b, chan, true, true);
                    self.name(b, "(q_len(", chan, ")==0)");
                }
                ProbeKind::Nfull => {
                    self.xu_prefix(b, chan, false, true);
                    self.name(b, "(!q_full(", chan, "))");
                }
                ProbeKind::Nempty => {
                    self.xu_prefix(b, chan, true, false);
                    self.name(b, "(q_len(", chan, ")>0)");
                }
            },
            // Decomposed remote-label ref (8.E13b): C's `putremote` (pangen2.c:3461)
            // for the `_p` access and `remotelab` (3246) for the state number.
            //   RemotePc{proc,idx} -> ((int)((P<fproc> *)Pptr(BASE+idx))->_p),
            //     or f_pid(<fproc>) when there is no pid.
            //   RemoteLabelNum{proc,label} -> the label's seqno.
            // `_p` is a uchar (< SHORT), so putremote always adds the `((int)` cast.
            Expr::RemotePc { proc, index } => {
                // Terse (putremote 3465): the source form `proc[index]._p`.
                if self.terse {
                    b.extend_from_slice(proc.as_bytes());
                    if let Some(idx) = index {
                        b.push(b'[');
                        self.expr(b, idx);
                        b.push(b']');
                    }
                    b.extend_from_slice(b"._p");
                } else {
                    let fp = self.meta.fproc(proc);
                    write!(b, "((int)((P{fp} *)Pptr(").unwrap();
                    match index {
                        Some(idx) => {
                            b.extend_from_slice(b"BASE+");
                            self.expr(b, idx);
                        }
                        None => write!(b, "f_pid({fp})").unwrap(),
                    }
                    b.extend_from_slice(b"))->_p)");
                }
            }
            Expr::RemoteLabelNum { proc, label, .. } => {
                // C's `'q'` node (pangen2.c:3242): terse renders the label NAME, else the
                // resolved state number. Reachable via the assert source-text (terse) arg
                // of a decomposed remote-label assert `assert(P@L)`.
                if self.terse {
                    b.extend_from_slice(label.as_bytes());
                } else {
                    write!(b, "{}", self.meta.find_lab(proc, label)).unwrap();
                }
            }
            // Remote variable ref `proc[index]:var` — C's `'p'` node with a var `sym`,
            // rendered by `putremote` (pangen2.c:3461) like `RemotePc` but with the var's
            // name in place of `_p`. Terse (`putremote`'s `if (terse)` branch, 3465): the
            // source form `proc[index].var`. Executable: a remote var's type is unresolved
            // cross-proctype (`Sym_typ` sees the default), so it always takes `((int)`.
            Expr::RemoteVar {
                proc,
                index,
                var,
                var_index,
            } => {
                if self.terse {
                    b.extend_from_slice(proc.as_bytes());
                    if let Some(idx) = index {
                        b.push(b'[');
                        self.expr(b, idx);
                        b.push(b']');
                    }
                    b.push(b'.');
                    b.extend_from_slice(var.as_bytes());
                } else {
                    let fp = self.meta.fproc(proc);
                    write!(b, "((int)((P{fp} *)Pptr(").unwrap();
                    match index {
                        Some(idx) => {
                            b.extend_from_slice(b"BASE+");
                            self.expr(b, idx);
                        }
                        None => write!(b, "f_pid({fp})").unwrap(),
                    }
                    write!(b, "))->{var}").unwrap();
                }
                // target array index (`n->rgt`, pangen2.c:3492): `[j]` after the var, in
                // both the terse and executable forms.
                if let Some(vi) = var_index {
                    b.push(b'[');
                    self.expr(b, vi);
                    b.push(b']');
                }
                if !self.terse {
                    b.push(b')');
                }
            }
            // Channel poll `ch?[args]` / `ch??[args]` — C's `'R'` node (pangen2.c:3039).
            // `random` is C's `now->val` for this node (0 non-random, 1 random). A poll
            // is side-effect-free: no store var is bound, so the match args split into
            // const/eval (rendered) and var (skipped) exactly as in the recv statement.
            //
            //   IF branch (C's `now->val == 0 || i == j`, where `i`=total args and
            //     `j`=var args — so `i == j` means *all* args are var): non-random, OR a
            //     random poll whose args are all var. Renders
            //     `(q_len(ch) > 0 [&& qrecv(ch, 0, i, 0) == <const/eval>]…)`; var args are
            //     dropped (they match any field), so an all-var poll is just `(q_len > 0)`.
            //   ELSE branch (a random poll with at least one const/eval arg): `Q_has(ch, …)`
            //     with a `1,<val>` pair per const/eval arg, `0,0` per var arg, padded to Mpars.
            //
            // The has_xu prefix (`!terse && !TestOnly && has_xu`) is the same q_R_check/
            // q_S_check pair as the channel-status ops (both sides), and a `not_RV(ch) &&`
            // rendezvous guard precedes it when the model has any sync channel.
            Expr::Recv { chan, args, random } => {
                // has_xu prefix (pangen2.c:3040 `!terse && !TestOnly && has_xu`).
                // `TestOnly` (a C codegen flag for the side-effect-free expression path)
                // is 0 whenever an `'R'` node is rendered in the normal guard/assert path
                // — the only path the corpus reaches — so it reduces to `!terse && has_xu`,
                // which `xu_prefix` already gates internally. (It is NOT `self.tst_only`,
                // which is the unrelated `has_enabled||has_priority` runtime-guard flag.)
                self.xu_prefix(b, chan, true, true);
                if self.u_sync > 0 {
                    self.name(b, "not_RV(", chan, ") && \\\n\t\t");
                }
                // C's `j` — the count of var args; `i == j` (all args var) iff `j == len`.
                let var_args = args.iter().filter(|a| matches!(a, RecvArg::Var(_))).count();
                if !*random || var_args == args.len() {
                    self.name(b, "(q_len(", chan, ") > 0");
                    // C's field cursor `i` (pangen2.c:3057), which a struct `eval`
                    // advances once per leaf INSIDE the clause it is already writing
                    // (:3069-3077, `usertype2`). The `qrecv(ch, 0, i, 0) ==` head is
                    // printed once, before those bumps, and the leaves then follow it
                    // with NO separator — so a struct eval here yields
                    // `qrecv(q,0,0,0) == ((int)t.a)((int)t.b)`, which no C compiler
                    // accepts. That is the oracle's own output for `q?[eval(<struct>)]`
                    // (measured), and a byte-exact port reproduces it rather than
                    // inventing a repair C never performs.
                    let mut i: i32 = 0;
                    for a in args {
                        match a {
                            RecvArg::Var(_) => {
                                i += 1;
                                continue;
                            }
                            RecvArg::Const(e) | RecvArg::Eval(e) => {
                                self.name(b, " \\\n\t\t&& qrecv(", chan, ", ");
                                write!(b, "0, {i}, 0) == ").unwrap();
                                self.expr(b, e);
                            }
                            RecvArg::EvalList(es) => {
                                self.name(b, " \\\n\t\t&& qrecv(", chan, ", ");
                                write!(b, "0, {i}, 0) == ").unwrap();
                                for e in es {
                                    i += 1;
                                    self.expr(b, e);
                                }
                            }
                        }
                        i += 1;
                    }
                    b.push(b')');
                } else {
                    self.name(b, "Q_has(", chan, "");
                    self.q_has_pairs(b, args);
                    b.push(b')');
                }
            }
            // The undecomposed remote-label ref should not survive the pre-flow
            // decomposition; reaching here is a wiring bug, not a model feature.
            // `Expr::Ltl` only lives in an `ltl {}` echo tree (never an executable
            // body) and is gated out by `expr_supported`, so it is unreachable too.
            Expr::RemoteLabel { .. } | Expr::Ltl(_) => {
                unreachable!("putstmnt: expr kind not yet supported (walker should bail): {e:?}")
            }
            // c_expr (pangen2.c:3249): `( <body> )` — the raw C wrapped in one paren
            // (C's `plunk_expr` renders the body verbatim; `terse && nocast` would
            // backslash-escape `"`, but a settr echo takes the `{name}` comwork form,
            // not this executable path).
            Expr::CExpr { body, .. } => {
                b.push(b'(');
                b.extend_from_slice(body.as_bytes());
                b.push(b')');
            }
        }
    }

    /// The XUSAFE exclusive-access guard prefix for a channel-status op
    /// (`q_R_check`/`q_S_check`, pangen2.c:2509-2564). Emitted only in the executable
    /// (`!terse`) pan.m form of a `has_xu` model. `r_check`/`s_check` select the
    /// receive-side (`q_claim&1`) / send-side (`q_claim&2`) guards: LEN/FULL/EMPTY pass
    /// both, NFULL only `s_check`, NEMPTY only `r_check`. Each guard ends `&&`; the last
    /// one is followed by `\n#endif\n\t\t`, intermediate ones by `\n\t\t`.
    fn xu_prefix(&mut self, b: &mut Vec<u8>, chan: &VarRef, r_check: bool, s_check: bool) {
        if self.terse || !self.meta.has_xu() {
            return;
        }
        b.extend_from_slice(b"\n#ifndef XUSAFE\n\t\t");
        if r_check {
            self.name(b, "(!(q_claim[", chan, "]&1) || ");
            self.name(b, "q_R_check(", chan, ", II)) &&");
            if s_check {
                b.extend_from_slice(b"\n\t\t");
            }
        }
        if s_check {
            self.name(b, "(!(q_claim[", chan, "]&2) || ");
            self.name(b, "q_S_check(", chan, ", II)) &&");
        }
        b.extend_from_slice(b"\n#endif\n\t\t");
    }

    /// `putname` (pangen2.c:3331) — a varref as a runtime C access. `pre`/`suff`
    /// bracket the whole reference (the `((int)`…`)` read cast comes through here).
    pub(crate) fn name(&mut self, b: &mut Vec<u8>, pre: &str, vr: &VarRef, suff: &str) {
        let sym = self.syms.lookup(self.ctx, &vr.name);
        let predef = predef_kind(&vr.name);

        // Truly undeclared (and not a predefined name): C prints `pre name suff`
        // verbatim (the `!s` branch).
        if sym.is_none() && predef.is_none() {
            b.extend_from_slice(pre.as_bytes());
            b.extend_from_slice(vr.name.as_bytes());
            b.extend_from_slice(suff.as_bytes());
            return;
        }

        b.extend_from_slice(pre.as_bytes());

        // Runtime prefix: `((Pn *)_this)->` for a local (or the process-local predefs
        // `_p`/`_pid`/`_priority`), `now.` for a visible global (or a global predef),
        // nothing for the write-only sink `_`. A `.field` recursion (pre == ".") is
        // already qualified by its base, so it carries no prefix. Non-terse only.
        // C gates the whole runtime-prefix block on `!terse` (pangen2.c:3360): a terse
        // render (the assert source-text) names variables plainly.
        let is_field = pre == ".";
        if !is_field && !self.terse {
            let local = predef == Some(Predef::Local) || sym.is_some_and(|s| s.context.is_some());
            if local {
                write!(b, "((P{} *)_this)->", self.pid).unwrap();
            } else if predef == Some(Predef::Global) {
                b.extend_from_slice(b"now.");
            } else if predef.is_none() {
                // Ordinary global: a visible global gets `now.`; a `hidden` (explicit
                // keyword) or auto-hidden (write-only, `chanaccess`) global renders
                // bare — a C scratch global outside the state vector (pangen1.c:855).
                let s = sym.expect("ordinary name has a symbol");
                let hidden = s.vis == Vis::Hidden || self.meta.is_hidden(&s.name);
                if !hidden && vr.name != "_" {
                    b.extend_from_slice(b"now.");
                }
            }
            // Predef::Sink (`_`): no prefix.
        }

        // The name itself. Terse applies `simplify_name` to a non-PREDEF name
        // (pangen2.c:3391-3396: `if (terse) ptr = simplify_name(ptr)`); PREDEF names
        // (`_pid`/`_priority`/…) render verbatim.
        if self.terse && predef.is_none() {
            b.extend_from_slice(simplify_name(&vr.name).as_bytes());
        } else {
            b.extend_from_slice(vr.name.as_bytes());
        }

        // Array element: `[k]` for an in-bounds constant (or a bare array name,
        // whose null index C renders as `0`), else `[ Index(idx, nel) ]`. Predefined
        // names are scalars (no symbol → no array brackets).
        if let Some(sym) = sym {
            if sym.nel > 1 || sym.is_array {
                match &vr.index {
                    // terse (or a const-in-bounds / bare) index is plain `[idx]`; only
                    // a non-terse variable index gets the `Index()` bound-check
                    // (pangen2.c:3424-3444, the `terse || CONST<nel || !lft` branch).
                    Some(ix) if self.terse || self.const_in_bounds(ix, sym.nel) => {
                        b.push(b'[');
                        self.expr(b, ix);
                        b.push(b']');
                    }
                    Some(ix) => {
                        b.extend_from_slice(b"[ Index(");
                        self.expr(b, ix);
                        write!(b, ", {}) ]", sym.nel).unwrap();
                    }
                    None => b.extend_from_slice(b"[0]"),
                }
            }
        }

        // `a.b`: recurse on the field with a `.` prefix. A field is not a top-level
        // symbol, so its facts (array bound, nested struct type) come from the base's
        // struct layout, not `lookup` — C's putname reads them off the field's Symbol
        // (pangen2.c:3452). `name_fields` threads the current struct type down the chain.
        if let Some(f) = &vr.field {
            let parent = sym.and_then(|s| s.user_type.clone()).unwrap_or_default();
            self.name_fields(b, f, &parent);
        }

        b.extend_from_slice(suff.as_bytes());
    }

    /// Render a `.field[idx]…` chain, resolving each field's facts from its parent
    /// struct's layout (`parent`) rather than the symbol table — C's putname field
    /// recursion, where the field lextok carries the field Symbol. A field takes no
    /// runtime qualifier (`now.`/`_this->`) and no procname prefix (C: the whole block
    /// is gated on `pre != "."`, pangen2.c:3361/3390); a nested struct recurses with
    /// its own type; a scalar array field renders `[idx]` (plain for a terse/const-in-
    /// bounds index, `Index()`-bounded otherwise, matching the base-name path).
    fn name_fields(&mut self, b: &mut Vec<u8>, vr: &VarRef, parent: &str) {
        b.push(b'.');
        let fld = self
            .syms
            .struct_def(parent)
            .and_then(|sd| sd.fields.iter().find(|x| x.name == vr.name))
            .cloned();
        // Name (terse still simplifies; a field is never procname-prefixed).
        if self.terse {
            b.extend_from_slice(simplify_name(&vr.name).as_bytes());
        } else {
            b.extend_from_slice(vr.name.as_bytes());
        }
        if let Some(f) = &fld {
            if f.nel > 1 || f.is_array {
                match &vr.index {
                    Some(ix) if self.terse || self.const_in_bounds(ix, f.nel) => {
                        b.push(b'[');
                        self.expr(b, ix);
                        b.push(b']');
                    }
                    Some(ix) => {
                        b.extend_from_slice(b"[ Index(");
                        self.expr(b, ix);
                        write!(b, ", {}) ]", f.nel).unwrap();
                    }
                    None => b.extend_from_slice(b"[0]"),
                }
            }
        }
        if let Some(sub) = &vr.field {
            let child = fld.and_then(|f| f.user_type).unwrap_or_default();
            self.name_fields(b, sub, &child);
        }
    }

    /// A varref read: `((int)<ref>)` for a sub-`short` scalar (unless `nocast`),
    /// else `<ref>` (`pangen2.c:3231` NAME case). The predefined names are all type
    /// PREDEF (3) `< SHORT`, so they cast like a byte.
    fn read_var(&mut self, b: &mut Vec<u8>, vr: &VarRef) {
        let small = predef_kind(&vr.name).is_some()
            || self
                .syms
                .resolve(self.ctx, vr)
                .is_some_and(|r| r.type_code < SHORT);
        if !self.nocast && small {
            self.name(b, "((int)", vr, ")");
        } else {
            self.name(b, "", vr, "");
        }
    }

    /// `preruse` (spinlex.c:940): a `c_expr` guard with a `[precondition]` emits a
    /// runtime check ahead of the guard — `if (!(prec)) { … uerror("c_expr line N
    /// precondition false: prec") … }`. Walks the guard expression for every
    /// `Expr::CExpr` carrying a precondition (C recurses `lft`/`rgt`).
    fn preruse(&mut self, b: &mut Vec<u8>, e: &Expr) {
        match e {
            Expr::CExpr {
                prec: Some(p),
                line,
                ..
            } => {
                write!(b, "if (!({p})) {{ if (!readtrail) {{ depth++; ").unwrap();
                b.extend_from_slice(b"trpt++; trpt->pr = II; trpt->o_t = t; trpt->st = tt; ");
                write!(
                    b,
                    "uerror(\"c_expr line {line} precondition false: {p}\"); continue;"
                )
                .unwrap();
                write!(
                    b,
                    " }} else {{ printf(\"pan: precondition false: {p}\\n\"); "
                )
                .unwrap();
                b.extend_from_slice(b"_m = 3; goto P999; } } \n\t\t");
            }
            Expr::Bin(_, l, r) => {
                self.preruse(b, l);
                self.preruse(b, r);
            }
            Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
                self.preruse(b, x)
            }
            Expr::Cond(c, t, f) => {
                self.preruse(b, c);
                self.preruse(b, t);
                self.preruse(b, f);
            }
            _ => {}
        }
    }

    /// `putstmnt` — render the statement-level cases the walker reaches. `bup` is the
    /// per-case backup state machine (the ASGN backup advances it).
    pub(crate) fn stmt(&mut self, b: &mut Vec<u8>, bup: &mut CaseBackup, s: &Stmt) {
        match s {
            // 'c' guard: `if (!(<expr>))\n\t\t\t<Bailout>` (pangen2.c:3111). Bailout is
            // `continue` normally, a `goto`/`Uerror` inside a d_step. A `c_expr` in the
            // guard with a precondition emits a `preruse` check first (pangen2.c:3112).
            Stmt::Expr(e) => {
                self.preruse(b, e);
                b.extend_from_slice(b"if (!(");
                self.expr(b, e);
                b.extend_from_slice(b"))\n\t\t\t");
                self.bailout(b, "");
            }
            // else (pangen2.c:3117-3126): `/* else */` inside a d_step (GenCode);
            // otherwise `if (trpt->o_pm&1)\n\t\t\t<Bailout>`, or bare `o_pm` under `-S2`.
            Stmt::Else => {
                if self.gen_code {
                    b.extend_from_slice(b"/* else */");
                } else {
                    if self.separate == 2 {
                        b.extend_from_slice(b"if (o_pm&1)\n\t\t\t");
                    } else {
                        b.extend_from_slice(b"if (trpt->o_pm&1)\n\t\t\t");
                    }
                    self.bailout(b, "");
                }
            }
            // Simple (un-merged) assignment: bup the old value, assign, log range.
            Stmt::Assign(lhs, rhs) => self.asgn(b, bup, lhs, rhs),
            // `i++`/`i--` are parsed as `i = (i ± 1)` (spin.y:664-679).
            Stmt::Incr(v) => self.asgn(b, bup, v, &incr_rhs(v, true)),
            Stmt::Decr(v) => self.asgn(b, bup, v, &incr_rhs(v, false)),
            // channel send `ch!args` (pangen2.c:2567, the async no-xu path): block if
            // the queue is full, then qsend. The `#ifdef HAS_CODE` readtrail/gui block
            // is always emitted (guarded).
            Stmt::Send { chan, args, sorted } => self.send(b, chan, args, *sorted),
            // channel recv `ch?args` (pangen2.c:2671, the async store path): block if
            // the queue is empty, back up each store var, then qrecv into it.
            Stmt::Recv {
                chan,
                args,
                poll,
                random,
            } => self.recv(b, bup, chan, args, *poll, *random),
            // assert: `spin_assert(<exec>, "<terse>", II, tt, t)` (pangen2.c:3278).
            Stmt::Assert(e) => {
                if self.tst_only {
                    b.extend_from_slice(b"if (TstOnly) return 1; /* T7 */\n\t\t");
                }
                b.extend_from_slice(b"spin_assert(");
                self.expr(b, e);
                b.extend_from_slice(b", \"");
                // The source-text arg is the SAME putstmnt renderer as the executable
                // above, under `terse = nocast = 1` (pangen2.c:3282-3284): plain names,
                // no cast — but mtype→value, `enabled(II,…)`, `len`/probe, etc. render
                // exactly as the executable (which comwork does NOT).
                let (t, c) = (self.terse, self.nocast);
                self.terse = true;
                self.nocast = true;
                self.expr(b, e);
                self.terse = t;
                self.nocast = c;
                b.extend_from_slice(b"\", II, tt, t)");
            }
            // printf: `Printf("fmt", args...)`.
            Stmt::Print { fmt, args } => {
                if self.tst_only {
                    b.extend_from_slice(b"if (TstOnly) return 1; /* T4 */\n\t\t");
                }
                b.extend_from_slice(b"Printf(\"");
                b.extend_from_slice(fmt.as_bytes());
                b.push(b'"');
                for a in args {
                    b.extend_from_slice(b", ");
                    self.expr(b, a);
                }
                b.push(b')');
            }
            // printm: `[if(TstOnly)...] /* YY */ printm(<arg>, "<list>"|0)` (pangen2.c:3205).
            // `self.expr` renders an mtype-constant arg as its number and a variable arg
            // via `read_var` — exactly C's `ismtyp ? %d : putstmnt` split. The list name
            // is the arg symbol's `mtype_name` (`, 0` when the arg is not an mtype).
            Stmt::Printm(e) => {
                if self.tst_only {
                    b.extend_from_slice(b"if (TstOnly) return 1; /* T5 */\n\t\t");
                }
                b.extend_from_slice(b"/* YY */ printm(");
                self.expr(b, e);
                match crate::comment::printm_list_name(self.syms, self.ctx, e) {
                    Some(list) => write!(b, ", \"{list}\"").unwrap(),
                    None => b.extend_from_slice(b", 0"),
                }
                b.push(b')');
            }
            // set_priority(a, b) (pangen2.c:2487, the default `!old_priority_rules`
            // path): a TstOnly early-return then the runtime call. The `if (TstOnly)`
            // is unconditional here (unlike the has_priority/has_enabled-gated forms) —
            // C emits it for every SET_P.
            Stmt::SetPriority(lhs, rhs) => {
                b.extend_from_slice(b"if (TstOnly) return 1; /* T30 */\n\t\tset_priority(");
                self.expr(b, lhs);
                b.extend_from_slice(b", ");
                self.expr(b, rhs);
                b.push(b')');
            }
            // c_code { ... } (pangen2.c:3259): the `/* name */` comment, an optional
            // TstOnly early return, `plunk_inline(fd, name, 1, GenCode)` (spinlex.c:991),
            // then — outside a d_step (GenCode=0) — the `c_update` state capture.
            Stmt::CCode {
                name,
                body,
                prec,
                line,
            } => {
                write!(b, "/* {name} */\n\t\t").unwrap();
                if self.tst_only {
                    b.extend_from_slice(b"if (TstOnly) return 1; /* T6 */\n\t\t");
                }
                plunk_inline(b, body, prec.as_deref(), *line, self.gen_code);
                if !self.gen_code {
                    b.extend_from_slice(
                        b"\n#if defined(C_States) && (HAS_TRACK==1)\n\t\tc_update((uchar *) &(now.c_state[0]));\n#endif\n",
                    );
                }
            }
            // Other leaf kinds (send/recv, goto, assert, …) reach the executable
            // path only with their own stages; until then the walker bails.
            _ => unreachable!("putstmnt: stmt kind not yet supported (walker should bail): {s:?}"),
        }
    }

    /// `case ASGN` (pangen2.c:3139): back up the old lvalue (scalar `bup.oval`, or
    /// `bup.ovals[i]` in a merged case), do the assignment, then the `VAR_RANGES`
    /// `logval`.
    fn asgn(&mut self, b: &mut Vec<u8>, bup: &mut CaseBackup, lhs: &VarRef, rhs: &Expr) {
        // `check_track(now) == STRUCT` (pangen2.c:3140): a tracked whole-struct
        // decl-init (`foo = 0`) emits NO forward code — a no-code element.
        if crate::pant::is_struct_track(lhs, self.syms, self.ctx) {
            return;
        }
        if self.tst_only {
            b.extend_from_slice(b"if (TstOnly) return 1; /* T3 */\n\t\t");
        }
        // Backup the old lvalue (read form, so the cast applies). Inside a d_step
        // (GenCode) there is no per-statement backup — `sv_save`/`sv_restor` undoes
        // the whole block (pangen2.c:3147 `if (!GenCode)`).
        if !self.gen_code {
            bup.bup_target(b);
            self.read_var(b, lhs);
            b.extend_from_slice(b";\n\t\t");
        }
        // The assignment itself: lvalue (no cast) = rvalue.
        self.nocast = true;
        self.read_var(b, lhs);
        self.nocast = false;
        b.extend_from_slice(b" = ");
        self.expr(b, rhs);
        // VAR_RANGES log (skipped for a chan target — C tests the BASE symbol's type,
        // so a chan-typed struct *field* is still logged, pangen2.c:3175).
        if self.base_typ(lhs) != CHAN {
            b.extend_from_slice(b";\n#ifdef VAR_RANGES\n\t\tlogval(\"");
            self.logval_name(b, lhs);
            b.extend_from_slice(b"\", ");
            self.read_var(b, lhs);
            b.extend_from_slice(b");\n#endif\n\t\t");
        }
    }

    /// `case 's'` (pangen2.c:2567), the corpus async / no-xu / no-eventmap path:
    /// block while the queue is full, the `HAS_CODE` readtrail/gui echo block, then
    /// `qsend(ch, sorted, args…, 0-pad to Mpars, nargs)`.
    fn send(&mut self, b: &mut Vec<u8>, chan: &VarRef, args: &[Expr], sorted: bool) {
        // Event-trace monitor send (pangen2.c:2567-2586): the compact scope guard,
        // mirroring the recv form with `_tp != 's'`. Match fields are checked with
        // `qrecv` (the monitor observes the send). Only CONST/EVAL args are checked;
        // the channel ref goes to the pan.h `in_s_scope` macro (emitted by panh from
        // its own trace-body send scan). No corpus trace has sends, so this is
        // unexercised but kept faithful to C's `'s'` case.
        if self.is_event {
            b.extend_from_slice(b"if ((II == -EVENT_TRACE && _tp != 's') ");
            self.name(b, "|| _qid+1 != ", chan, "");
            for (i, a) in args.iter().enumerate() {
                if !matches!(a, Expr::Const(_) | Expr::Mtype(_)) {
                    continue;
                }
                // send inspects the just-enqueued TAIL slot `q_len(ch)-1`
                // (pangen2.c:2577), unlike recv which reads the head (slot 0).
                b.extend_from_slice(b" \\\n\t\t|| qrecv(");
                self.name(b, "", chan, ", ");
                self.name(b, "q_len(", chan, ")-1, ");
                write!(b, "{i}, 0) != ").unwrap();
                self.expr(b, a);
            }
            b.extend_from_slice(b")\n\t\t\tcontinue");
            return;
        }
        // q_S_check: an `xs` send asserts exclusive-send access under partial-order
        // reduction (pangen2.c:2596-2607), gated on `has_xu` (`&2` = send bit).
        if self.meta.has_xu() {
            b.extend_from_slice(b"\n#if !defined(XUSAFE) && !defined(NOREDUCE)\n\t\t");
            self.name(b, "if (q_claim[", chan, "]&2)\n\t\t");
            self.name(b, "{\tq_S_check(", chan, ", II);\n\t\t");
            b.extend_from_slice(b"}\n");
            // sorted send (`!!`) on an xr channel is a po-reduction violation
            // (pangen2.c:2601-2605); no-op for a plain `!` send.
            //
            // C writes `if (has_sorted && now->val == 1)`, and the `has_sorted`
            // conjunct is REDUNDANT here: `spin.y:708` is the only producer of a
            // send's `val == 1`, and it sets the flag in the same assignment
            // (`$$->val = has_sorted = 1`), so the flag is already 1 whenever the
            // per-statement test passes. Hence the bare `sorted` below.
            //
            // Do NOT "restore the symmetry" with the rand-receive twin at
            // :1348, which looks like the same shape but is not. There C's test is
            // `has_random && now->val != 0`, and `val != 0` also catches a NON-random
            // fifo poll `?<..>` (val 2), which does not set `has_random` — so that
            // conjunct really does gate, and dropping it would over-emit. The
            // asymmetry is `!= 0` vs `== 1`, not a C inconsistency.
            if sorted {
                self.name(b, "\t\tif (q_claim[", chan, "]&1)\n\t\t");
                b.extend_from_slice(
                    b"{\tuerror(\"sorted send on xr channel violates po reduction\");\n\t\t}\n",
                );
            }
            b.extend_from_slice(b"#endif\n\t\t");
        }
        // `q_len` when every channel is rendezvous, else `q_full` (async).
        let qcheck = if self.u_sync > 0 && self.u_async == 0 {
            "q_len"
        } else {
            "q_full"
        };
        write!(b, "if ({qcheck}(").unwrap();
        self.name(b, "", chan, "");
        b.extend_from_slice(b"))\n");
        // `-m` message loss (pangen2.c:2612): a send to a FULL channel drops the message
        // (`{ nlost++; delta_m = 1; } else {`) — the send always "succeeds", the `else`
        // being closed after the qsend below. Default (pangen2.c:2616): `Bailout(fd, ";")`
        // — `continue;` normally, a `goto`/`Uerror` inside a d_step. Non-GenCode
        // reproduces the old `\t\t\tcontinue;` exactly.
        if self.m_loss {
            b.extend_from_slice(b"\t\t{ nlost++; delta_m = 1; } else {");
        } else {
            b.extend_from_slice(b"\t\t\t");
            self.bailout(b, ";");
        }
        if self.tst_only {
            b.extend_from_slice(b"\n\t\tif (TstOnly) return 1; /* T1 */");
        }
        // `-o4` rendezvous optimization (pangen2.c:2622): for a pure-rendezvous model
        // (`u_sync && !u_async`), skip this send transition when no OTHER process has an
        // enabled receive (`no_recvs`). Off by default; emitted only under `rvopt`.
        if self.u_sync > 0 && self.u_async == 0 && self.rvopt {
            b.extend_from_slice(b"\n\n\t\tif (no_recvs(II)) continue;\n");
        }
        // HAS_CODE readtrail/gui simvals echo (always emitted, guarded).
        b.extend_from_slice(
            b"\n#ifdef HAS_CODE\n\t\tif (readtrail && gui) {\n\t\t\tchar simtmp[64];\n\t\t\tsprintf(simvals, \"%d!\", ",
        );
        self.name(b, "", chan, "");
        b.extend_from_slice(b");\n");
        for (i, a) in args.iter().enumerate() {
            b.extend_from_slice(b"\t\tsprintf(simtmp, \"%d\", ");
            self.expr(b, a);
            b.extend_from_slice(b"); strcat(simvals, simtmp);");
            if i + 1 < args.len() {
                b.extend_from_slice(b"\t\tstrcat(simvals, \",\");\n");
            }
        }
        b.extend_from_slice(b"\t\t}\n#endif\n\t\t");
        // qsend(ch, sorted, args..., 0-pad, nargs)
        b.extend_from_slice(b"\n\t\tqsend(");
        self.name(b, "", chan, "");
        write!(b, ", {}", sorted as i32).unwrap();
        for a in args {
            b.extend_from_slice(b", ");
            self.expr(b, a);
        }
        for _ in args.len()..self.mpars as usize {
            b.extend_from_slice(b", 0");
        }
        write!(b, ", {})", args.len()).unwrap();
        // rendezvous handshake (pangen2.c:2655-2665): on a model with any `[0]`
        // channel (`u_sync`), the send publishes the offer to `boq` right after
        // qsend. A mixed model (`u_async` too) guards the publish with `q_zero`
        // (the send only rendezvous-blocks when the queue is at capacity 0);
        // pure-rendezvous publishes unconditionally. Inside a d_step (`GenCode`)
        // an rv-attempt is a fatal Uerror. The `-m` `else`-block close (pangen2.c:2666)
        // follows this handshake (emitted just below when `m_loss`); `rvopt`'s continue
        // line (pangen2.c:2622) was already emitted above, before this handshake.
        if self.u_sync > 0 {
            b.extend_from_slice(b";\n\t\t");
            if self.u_async > 0 {
                self.name(b, "if (q_zero(", chan, ")) ");
            }
            self.name(b, "{ boq = ", chan, "");
            if self.gen_code {
                b.extend_from_slice(b"; Uerror(\"rv-attempt in d_step\")");
            }
            b.extend_from_slice(b"; }");
        }
        // Close the `-m` message-loss `else {` opened at the full-channel test above
        // (pangen2.c:2666): `;\n\t\t}\n\t\t`.
        if self.m_loss {
            b.extend_from_slice(b";\n\t\t}\n\t\t");
        }
    }

    /// `case 'r'` (pangen2.c:2671), the async / val==0 path: block while the queue is
    /// empty, verify each const/eval *match* field against the queue front, back up each
    /// store var (`bup.oval`), `qrecv` the fields (`fully`=1 only on the last),
    /// `VAR_RANGES` log, then the `HAS_CODE` `%d?` echo. Handles const-match
    /// (`ch?mtype`/`ch?N`), eval-match (`ch?eval(x)`), store vars, and the `_` sink.
    /// NOT handled (gated / diverging): random/poll (`val != 0`, gated by
    /// [`crate::pant::stmt_supported`]); the rendezvous boq handshake (a `u_sync` recv
    /// emits this async body and so its pan.m diverges — not gated, emits-but-diverges);
    /// and STRUCT-typed args, which C expands to one field per scalar leaf at parse time
    /// so field index would advance by the leaf count — that expansion is unported and
    /// gated at the model level ([`crate::pant`] `seq_has_struct_chan_arg`), so here every
    /// arg is one field and field index == arg index. Usertype `eval((a,b))` comma-lists
    /// are likewise absent (the same struct gate would need extending if they appeared).
    fn recv(
        &mut self,
        b: &mut Vec<u8>,
        bup: &mut CaseBackup,
        chan: &VarRef,
        args: &[RecvArg],
        poll: bool,
        random: bool,
    ) {
        // Event-trace monitor recv (pangen2.c:2672-2692): the compact scope guard
        // `if ((II == -EVENT_TRACE && _tp != 'r') || _qid+1 != <ch> [|| qrecv(...) !=
        // <const>]…) continue`. Only CONST/EVAL match fields get a qrecv check (store
        // vars like `_` are skipped); `i` is the field position (advances over all
        // args). The channel ref is recorded for the pan.c `in_r_scope` macro.
        if self.is_event {
            b.extend_from_slice(b"if ((II == -EVENT_TRACE && _tp != 'r') ");
            self.name(b, "|| _qid+1 != ", chan, "");
            for (i, arg) in args.iter().enumerate() {
                let val = match arg {
                    RecvArg::Const(e) | RecvArg::Eval(e) => e.as_ref(),
                    // pangen2.c:2677-2686 has no `,`-chain case either, and unlike its two
                    // siblings it is NOT gated on `now->val` — a struct eval kills C here
                    // whether the recv is random or not. `structexp::unrenderable_struct_eval`
                    // therefore scans event-trace bodies at ANY `random`, so this stays
                    // unreachable if trace bodies ever start being struct-expanded.
                    RecvArg::EvalList(_) => unreachable!(
                        "a struct eval in an event-trace recv is refused before codegen \
                         (C: bad node type 44 (.m))"
                    ),
                    RecvArg::Var(_) => continue,
                };
                b.extend_from_slice(b" \\\n\t\t|| qrecv(");
                self.name(b, "", chan, ", ");
                write!(b, "0, {i}, 0) != ").unwrap();
                self.expr(b, val);
            }
            b.extend_from_slice(b")\n\t\t\tcontinue");
            let mut cref = Vec::new();
            self.name(&mut cref, "", chan, "");
            self.in_r_clauses.push(cref);
            return;
        }
        // q_R_check: an `xr` recv asserts exclusive-receive access under partial-order
        // reduction (pangen2.c:2751-2759), gated on `has_xu`.
        if self.meta.has_xu() {
            b.extend_from_slice(b"\n#if !defined(XUSAFE) && !defined(NOREDUCE)\n\t\t");
            self.name(b, "if (q_claim[", chan, "]&1)\n\t\t");
            self.name(b, "{\tq_R_check(", chan, ", II);\n\t\t");
            // C (pangen2.c:2755-2756):
            //     if (has_random && now->val != 0)
            //     fprintf(fd, "	uerror(\"rand receive on xr channel violates po
            //         reduction\");\n\t\t");
            // Nested INSIDE the `q_claim&1` body, so the error fires only on a channel
            // actually declared `xr`. The predicate is a MIXTURE: `has_random` is the
            // model-wide "`??` appears somewhere" flag (spin.y:690/702/850), while
            // `now->val != 0` is this receive's own kind — 1 `??`, 2 `?<…>` poll,
            // 3 `??<…>` random poll. So a plain `?` (val 0) never trips it, but a
            // NON-random fifo poll `?<…>` (val 2) does, as soon as some other statement
            // in the model uses `??`. That is C's condition, quirk included.
            if self.has_random && (random || poll) {
                b.extend_from_slice(
                    b"\tuerror(\"rand receive on xr channel violates po reduction\");\n\t\t",
                );
            }
            b.extend_from_slice(b"}\n#endif\n\t\t");
        }
        // rendezvous handshake, recv side (pangen2.c:2760-2786). A NON-destructive poll
        // statement (`ch?<vars>`, C's `now->val >= 2`) on a rendezvous channel is a
        // runtime error: C emits `uerror("polling rv chan")` (mixed: only when actually at
        // rendezvous, `q_zero`), then `IfNotBlocked`. A destructive recv (`val < 2`) does
        // the boq handshake: pure rendezvous bails unless this recv matches the pending
        // offer (`boq == <ch>`); mixed applies the guard only at rendezvous (`q_zero`),
        // else behaves as a buffered recv but must not steal an outstanding offer
        // (`boq == -1`).
        // NOTE: `poll` here is C's `now->val >= 2` (non-destructive), orthogonal to the
        // `random` `??` bit (C's `now->val & 1`). The rendezvous handshake keys only on
        // `poll` (a rendezvous chan has no queue to scan, so `random` does not change it).
        if self.u_sync > 0 {
            if poll {
                if self.u_async > 0 {
                    self.name(b, "if (q_zero(", chan, "))\n\t\t{\t");
                }
                b.extend_from_slice(b"uerror(\"polling rv chan\");\n\t\t");
                if self.u_async > 0 {
                    b.extend_from_slice(b"\tcontinue;\n\t\t}\n\t\t");
                }
                b.extend_from_slice(b"IfNotBlocked\n\t\t");
            } else {
                b.extend_from_slice(b"if (");
                if self.u_async == 0 {
                    self.name(b, "boq != ", chan, ") ");
                } else {
                    self.name(b, "q_zero(", chan, "))");
                    b.extend_from_slice(b"\n\t\t{\tif (boq != ");
                    self.name(b, "", chan, ") ");
                    self.bailout(b, ";\n\t\t} else\n\t\t");
                    b.extend_from_slice(b"{\tif (boq != -1) ");
                }
                self.bailout(b, ";\n\t\t");
                if self.u_async > 0 {
                    b.extend_from_slice(b"}\n\t\t");
                }
            }
        }
        b.extend_from_slice(b"if (q_len(");
        self.name(b, "", chan, "");
        // `Bailout(fd, "")` (pangen2.c:2788): `continue` normally, a `goto`/`Uerror`
        // inside a d_step. Non-GenCode reproduces the old `") == 0) continue"` exactly.
        b.extend_from_slice(b") == 0) ");
        self.bailout(b, "");
        b.extend_from_slice(b";\n\n\t\tXX=1");
        // `j` (pangen2.c:2790): the number of *settable* (non-const/eval) fields.
        let j = args.iter().filter(|a| !is_const_eval(a)).count();
        let n = args.len();

        // Match test (pangen2.c:2797-2841). A non-random recv peeks the queue FRONT
        // (`qrecv(ch, 0, i, 0)`) for each const/eval field and bails on a mismatch. A
        // RANDOM recv (`??`, C's `now->val` 1/3) instead scans the whole queue with
        // `Q_has(ch, <is_const, val> pairs padded to Mpars)`, which returns the 1-based
        // matching slot in `XX` (0 -> bail); the store below reads that slot via
        // `qrecv(ch, XX-1, …)` (the same `XX-1` a non-random recv uses with `XX==1`).
        if random {
            b.extend_from_slice(b";\n\t\tif (!(XX = ");
            self.name(b, "Q_has(", chan, "");
            self.q_has_pairs(b, args);
            b.extend_from_slice(b"))) ");
            self.bailout(b, "");
        } else {
            for (i, a) in args.iter().enumerate() {
                if let Some(e) = match_expr(a) {
                    b.extend_from_slice(b";\n\t\tif (");
                    self.expr(b, e);
                    b.extend_from_slice(b" != ");
                    self.name(b, "qrecv(", chan, ", ");
                    write!(b, "0, {i}, 0)) ").unwrap();
                    self.bailout(b, "");
                }
            }
        }
        if self.tst_only {
            b.extend_from_slice(b";\n\t\tif (TstOnly) return 1 /* T2 */");
        }
        // Random recv backs up the found slot `XX` (pangen2.c:2846-2857) as the FIRST
        // backup slot, so undo (unrecv) can re-enqueue at slot XX. `nr_bup` already
        // reserves this extra slot (`random || poll`), so it lands in `ovals[0]`.
        if random && !self.gen_code {
            b.extend_from_slice(b";\n\t\t");
            bup.bup_target(b);
            b.extend_from_slice(b"XX");
        }

        // Poll without side-effect (pangen2.c:2859): a poll `ch?<…>` whose args are all
        // const/eval (`j == 0`) matches the head but stores nothing, so it stops after
        // the guard checks — no backup, store, HAS_CODE echo, or rendezvous release.
        if poll && j == 0 {
            b.extend_from_slice(b";\n\t\t");
            return;
        }

        // `if (!GenCode)` (pangen2.c:2864): the `;\n\t\t` lead-in, the all-const field
        // count check, then each store var's old-value backup — all skipped in a
        // d_step, where `sv_save`/`sv_restor` undoes the whole block.
        if !self.gen_code {
            b.extend_from_slice(b";\n\t\t");
            // q_flds check (pangen2.c:2868-2876): when no field is stored (`j == 0`),
            // assert the message has exactly `n` fields — else the recv is malformed.
            // Only for a plain recv (C's `now->val == 0`): a random `??` (val 1) already
            // matched via `Q_has`, and a poll (val 2/3) returned above.
            if j == 0 && !random {
                b.extend_from_slice(b"\n#ifndef BFS_PAR\n\t\tif (q_flds[((Q0 *)qptr(");
                self.name(b, "", chan, "");
                write!(b, "-1))->_t] != {n})\n\t\t\t").unwrap();
                b.extend_from_slice(b"Uerror(\"wrong nr of msg fields in rcv\");\n#endif\n\t\t");
            }
            // backup each settable field (pangen2.c:2884-2909): a store var backs up
            // its old value; the `_` sink backs up the received value (it has nowhere
            // to store it, so undo re-enqueues from the backup). C also `fatal()`s here
            // on a double-entry recv (`q?x,x`, pangen2.c:2911-2925); that input-validation
            // error is not ported (no corpus model is malformed that way, and it rejects
            // rather than renders).
            for (i, a) in args.iter().enumerate() {
                match a {
                    RecvArg::Var(v) if v.name == "_" => {
                        bup.bup_target(b);
                        self.name(b, "qrecv(", chan, "");
                        write!(b, ", XX-1, {i}, 0);\n\t\t").unwrap();
                    }
                    RecvArg::Var(v) => {
                        bup.bup_target(b);
                        self.read_var(b, v);
                        b.extend_from_slice(b";\n\t\t");
                    }
                    _ => {} // const/eval: nothing to back up
                }
            }
        }

        // store each field (pangen2.c:2927-2983): `<var> = qrecv(ch, XX-1, i, fully)`.
        // A const/eval field that is not the last is skipped (it was matched above and
        // is dequeued when the last field's `fully=1` qrecv fires); the `_` sink and a
        // trailing const/eval still qrecv (to dequeue) but store nowhere.
        //
        // `i` is the MESSAGE-FIELD cursor, not the argument index: a struct `eval` covers
        // several fields, and C walks its `,`-chain to advance `i` by `nleaves` (`usertype9`,
        // pangen2.c:2933-2941 — `i++` per element, then one `i--` because the `for` header's
        // own `i++` completes the count). A trailing struct eval therefore dequeues at the
        // LAST leaf's index, which is what makes `qrecv(ch, XX-1, <nleaves-1>, 1)` correct.
        let mut i: i32 = 0;
        for (k, a) in args.iter().enumerate() {
            let is_last = k + 1 == n;
            if let RecvArg::EvalList(es) = a {
                let old = i;
                i += es.len() as i32;
                if i > old {
                    i -= 1;
                }
            }
            if is_const_eval(a) && !is_last {
                i += 1;
                continue;
            }
            b.extend_from_slice(b";\n\t\t");
            let store = matches!(a, RecvArg::Var(v) if v.name != "_");
            if let RecvArg::Var(v) = a {
                if store {
                    self.nocast = true;
                    self.read_var(b, v);
                    self.nocast = false;
                    b.extend_from_slice(b" = ");
                }
            }
            self.name(b, "qrecv(", chan, ", ");
            // A poll (`?<…>`) keeps the message: the last field uses the keep flag 0,
            // never the dequeue flag 1 (pangen2.c:2963 `(v->rgt || now->val >= 2)?0:1`).
            let fully = if is_last && !poll { 1 } else { 0 };
            write!(b, "XX-1, {i}, {fully})").unwrap();
            if store {
                if let RecvArg::Var(v) = a {
                    // C tests the recv target's BASE symbol type (pangen2.c:2969), so a
                    // chan-typed struct *field* (`foo.c`) is still logged.
                    if self.base_typ(v) != CHAN {
                        b.extend_from_slice(b";\n#ifdef VAR_RANGES\n\t\tlogval(\"");
                        self.logval_name(b, v);
                        b.extend_from_slice(b"\", ");
                        self.read_var(b, v);
                        b.extend_from_slice(b");\n#endif\n\t\t");
                    }
                }
            }
            i += 1;
        }
        b.extend_from_slice(b";\n\t\t");
        // HAS_CODE readtrail/gui `%d?` echo (note: simtmp[32] and 3-tab args, unlike
        // send's [64] / 2-tab).
        b.extend_from_slice(
            b"\n#ifdef HAS_CODE\n\t\tif (readtrail && gui) {\n\t\t\tchar simtmp[32];\n\t\t\tsprintf(simvals, \"%d?\", ",
        );
        self.name(b, "", chan, "");
        b.extend_from_slice(b");\n");
        for (i, a) in args.iter().enumerate() {
            // An EVAL field's echo has a LEADING `\n` (pangen2.c:3003), unlike a
            // Var/Const field (pangen2.c:2993) — so an eval recv gets a blank line
            // before its first echoed field.
            match a {
                RecvArg::Eval(e) => {
                    b.extend_from_slice(b"\n\t\t\tsprintf(simtmp, \"%d\", ");
                    self.expr(b, e);
                    b.extend_from_slice(b"); strcat(simvals, simtmp);");
                }
                // `usertype4` (pangen2.c:2995-3001): a struct eval echoes one line per
                // leaf, and its format string carries a TRAILING COMMA (`"%d,"`) that no
                // other field kind uses — the inter-argument `strcat(simvals, ",")` below
                // is driven by `v->rgt` (the next ARGUMENT), so C separates the leaves
                // inside the format instead.
                RecvArg::EvalList(es) => {
                    for e in es {
                        b.extend_from_slice(b"\n\t\t\tsprintf(simtmp, \"%d,\", ");
                        self.expr(b, e);
                        b.extend_from_slice(b"); strcat(simvals, simtmp);");
                    }
                }
                RecvArg::Var(v) => {
                    b.extend_from_slice(b"\t\t\tsprintf(simtmp, \"%d\", ");
                    self.read_var(b, v);
                    b.extend_from_slice(b"); strcat(simvals, simtmp);");
                }
                RecvArg::Const(e) => {
                    b.extend_from_slice(b"\t\t\tsprintf(simtmp, \"%d\", ");
                    self.expr(b, e);
                    b.extend_from_slice(b"); strcat(simvals, simtmp);");
                }
            }
            if i + 1 < n {
                b.extend_from_slice(b"\n\t\t\tstrcat(simvals, \",\");\n");
            }
        }
        b.extend_from_slice(b"\n\t\t}\n#endif\n\t\t");
        // rendezvous release (pangen2.c:3012-3036): once the recv consumes the
        // rendezvous offer (`q_zero`), clear `boq` and apply the weak-fairness
        // Rule 2 credit adjustment (NEW 3.0.8) so a rendezvous step does not
        // double-count against the process's fairness counter. Emitted verbatim
        // (chan name aside) for every `u_sync` model, pure or mixed.
        if self.u_sync > 0 {
            self.name(b, "if (q_zero(", chan, "))");
            b.extend_from_slice(
                b"\n\t\t{\tboq = -1;\n#ifndef NOFAIR\n\t\t\tif (fairness\n\t\t\t&& !(trpt->o_pm&32)\n\t\t\t&& (now._a_t&2)\n\t\t\t&&  now._cnt[now._a_t&1] == II+2)\n\t\t\t{\tnow._cnt[now._a_t&1] -= 1;\n#ifdef VERI\n\t\t\t\tif (II == 1)\n\t\t\t\t\tnow._cnt[now._a_t&1] = 1;\n#endif\n#ifdef DEBUG\n\t\t\tprintf(\"%3ld: proc %d fairness \", depth, II);\n\t\t\tprintf(\"Rule 2: --cnt to %d (%d)\\n\",\n\t\t\t\tnow._cnt[now._a_t&1], now._a_t);\n#endif\n\t\t\t\ttrpt->o_pm |= (32|64);\n\t\t\t}\n#endif\n\n\t\t}",
            );
        }
    }

    /// `Tpe` (pangen2.c:1141): the settr type tag pair `(EPT[0], EPT[1])` — the
    /// partial-order class(es) that make a selection global. A leaf statement is `2`
    /// (local); `@` is `7*DELTA`; a send adds the channel `Nid` (`2 + getNid`), a recv
    /// `2 + DELTA + getNid`. A `'c'` **guard** is classified by the channel-status
    /// probes it *hides* ([`hidden`]): 0 probes → `(2, 0)`; 1 or 2 → their `valTpe`s;
    /// more than 2 → `(5*DELTA, 0)` (non-mixing). `len(ch)` is deliberately NOT a probe
    /// here (C's `hidden` omits `LEN`), so a `len`-only guard stays local.
    ///
    /// NB: the probe (`full`/`empty`/`nfull`/`nempty`) and non-mixing arms are not yet
    /// reachable on the real generation path — the walker's `expr_supported` gate bails
    /// on a probe/`len` guard, so such models emit an empty pan.t. Only `timeout`
    /// (`6*DELTA`), sends, recvs and `@` are corpus-reachable today; the probe arms are
    /// a faithful port-ahead, exercised by `tpe_guard_probes_and_non_mixing`.
    pub(crate) fn tpe(&self, node: &ElNode) -> (i32, i32) {
        const DELTA: i32 = 500;
        match node {
            ElNode::Stop => (7 * DELTA, 0),
            ElNode::Stmt(Stmt::Send { chan, .. }) => (2 + self.chan_nid(chan), 0),
            ElNode::Stmt(Stmt::Recv { chan, .. }) => (2 + DELTA + self.chan_nid(chan), 0),
            // 'c' guard: gather the FULL/EMPTY/NFULL/NEMPTY/TIMEOUT sub-nodes, then
            // collapse their valTpes into the (EPT[0], EPT[1]) pair.
            ElNode::Stmt(Stmt::Expr(e)) => {
                let mut probes = Vec::new();
                hidden(e, &mut probes);
                let vals: Vec<i32> = probes.iter().map(|p| self.val_tpe(p)).collect();
                ept_pair(&vals)
            }
            _ => (2, 0),
        }
    }

    /// `valTpe` (pangen2.c:1112) of a single channel-status / timeout node — the value
    /// `hidden` feeds into `EPT`. `FULL`=`2+3D+nid`, `EMPTY`=`2+2D+nid`,
    /// `NEMPTY`=`2+1D+nid`, `NFULL`=`2+nid`, `TIMEOUT`=`6D`.
    fn val_tpe(&self, e: &Expr) -> i32 {
        const DELTA: i32 = 500;
        match e {
            Expr::Timeout => 6 * DELTA,
            Expr::Probe(kind, chan) => {
                let base = match kind {
                    ProbeKind::Full => 2 + 3 * DELTA,
                    ProbeKind::Empty => 2 + 2 * DELTA,
                    ProbeKind::Nempty => 2 + DELTA,
                    ProbeKind::Nfull => 2,
                };
                base + self.chan_nid(chan)
            }
            _ => 2,
        }
    }

    /// `getNid(chan)` (pangen2.c:1098): the channel's `Nid`. For a struct-field channel
    /// (`foo.c`) C descends through the struct to the leaf channel field and reads ITS
    /// `Nid` (the direct chan field numbered at the typedef's declaration), not the
    /// struct base's (which is 0). A plain channel returns its own symbol's `nid`.
    fn chan_nid(&self, chan: &VarRef) -> i32 {
        let Some(base) = self.syms.lookup(self.ctx, &chan.name) else {
            return 0;
        };
        let mut nid = base.nid;
        let mut user = base.user_type.clone();
        let mut field = chan.field.as_deref();
        while let Some(f) = field {
            match user.as_deref().and_then(|u| self.syms.struct_def(u)) {
                Some(sd) => match sd.fields.iter().find(|x| x.name == f.name) {
                    Some(fld) => {
                        nid = fld.nid;
                        user = fld.user_type.clone();
                    }
                    None => return nid,
                },
                None => return nid,
            }
            field = f.field.as_deref();
        }
        nid
    }

    /// `undostmnt` (pangen4.c:21) for the statement kinds with a backward move.
    /// Only ASGN has a value to restore among the kinds we render; printf/else/
    /// guard-without-run have `any_undo == 0`, so dobackward never calls this for
    /// them.
    pub(crate) fn undostmnt(&mut self, b: &mut Vec<u8>, bup: &mut CaseBackup, s: &Stmt) {
        match s {
            // ASGN restore: `<lvalue> = trpt->bup.oval[s[i]]` (consumes one slot),
            // then `check_proc(rhs)` to delete any process the rhs `run` spawned.
            Stmt::Assign(lhs, rhs) => {
                // `check_track == STRUCT` (pangen4.c:164): a tracked whole-struct
                // decl-init has no backward move (it never backed up a value).
                if crate::pant::is_struct_track(lhs, self.syms, self.ctx) {
                    return;
                }
                self.nocast = true;
                self.read_var(b, lhs);
                self.nocast = false;
                bup.bup_restore_suffix(b);
                self.check_proc(b, rhs);
            }
            // `i++`/`i--` restore like the `i = (i ± 1)` assign they lower to (the
            // `± 1` rhs has no `run`, so no `check_proc`).
            Stmt::Incr(v) | Stmt::Decr(v) => {
                self.nocast = true;
                self.read_var(b, v);
                self.nocast = false;
                bup.bup_restore_suffix(b);
            }
            // channel send undo (pangen4.c): `_m = unsend(<ch>)`. The event-trace
            // monitor's send/recv have no undo (pangen4.c:54/62 `break`).
            Stmt::Send { chan, .. } => {
                if self.is_event {
                    return;
                }
                // `-m` message loss (pangen4.c:56): only a message that was actually
                // buffered (`_m == 2`, not dropped) is un-sent on the backward move.
                if self.m_loss {
                    b.extend_from_slice(b"if (_m == 2) ");
                }
                b.extend_from_slice(b"_m = unsend(");
                self.name(b, "", chan, "");
                b.push(b')');
            }
            // channel recv undo (pangen4.c:61, val==0 path): re-enqueue every field with
            // `unrecv` (const/eval re-send their matched value, a store var its received
            // value, the `_` sink its backed-up value), then restore each store var from
            // its backup. `ii` = the settable (non-const/eval) count.
            Stmt::Recv {
                chan,
                args,
                poll,
                random,
            } => {
                if self.is_event {
                    return; // event-trace recv has no undo (pangen4.c:62 break)
                }
                // `if (j == 0 && now->val >= 2) break` (pangen4.c:64-69): a copy-poll
                // `ch?<…>`/`ch??<…>` (`poll`, val>=2) with NO settable arg dequeues
                // nothing and stores nothing, so its undo body is empty — but the case
                // still exists (`any_undo` returns 1 for any receive). `j` = the count of
                // settable (non-const/eval) fields.
                if *poll && args.iter().filter(|a| !is_const_eval(a)).count() == 0 {
                    return;
                }
                let mo = bup.multi_oval();
                // `ii` counts backed-up fields; a random recv adds the XX slot
                // (pangen4.c:78). Restore XX from its backup for a random recv
                // (pangen4.c:77-85); a plain recv always received the head (XX==1).
                let ii = args.iter().filter(|a| !is_const_eval(a)).count() as i32 + *random as i32;
                // Only a random DESTRUCTIVE recv (C's `now->val == 1`) restores the found
                // slot; a plain recv or a poll (`now->val != 1`) used the head (XX==1).
                if *random && !*poll {
                    b.extend_from_slice(b"XX = trpt->bup.oval");
                    if mo > 0 {
                        write!(b, "s[{}]", mo - ii - 1).unwrap();
                    }
                    b.extend_from_slice(b";\n\t\t");
                } else {
                    b.extend_from_slice(b"XX = 1;\n\t\t");
                }
                // unrecv loop: re-enqueue field `i` (fully=1 only on the first, which
                // re-creates the message slot). The ascending `jj` cursor indexes the
                // sink's backup slot; it advances on every settable (Var/sink) field.
                // Skipped for a poll `?<…>` (pangen4.c:92 `if (now->val < 2)`): it never
                // dequeued, so there is nothing to re-enqueue — only the vars are restored.
                if !*poll {
                    // A random recv's `_`-sink cursor starts one slot later — its first
                    // backup slot held XX, not a field value (pangen4.c:83 `jj++`).
                    let mut jj = mo - ii - 1 + (*random && mo > 0) as i32;
                    for (i, a) in args.iter().enumerate() {
                        b.extend_from_slice(b"unrecv");
                        self.name(b, "(", chan, ", XX-1, ");
                        write!(b, "{i}, ").unwrap();
                        match a {
                            RecvArg::Const(e) | RecvArg::Eval(e) => self.expr(b, e),
                            // A struct `eval` re-sends only its FIRST leaf (pangen4.c:99-101,
                            // `undostmnt(v->lft->lft->lft, m)` — C takes the head of the
                            // `,`-chain and never walks it), and the field index `i` stays
                            // the plain argument index, so one `unrecv` is emitted for the
                            // whole struct. That under-restores the remaining leaves; it is
                            // C's backward move, reproduced verbatim.
                            RecvArg::EvalList(es) => {
                                self.expr(b, &es[0]);
                            }
                            RecvArg::Var(v) if v.name == "_" => {
                                b.extend_from_slice(b"trpt->bup.oval");
                                if mo > 0 {
                                    write!(b, "s[{jj}]").unwrap();
                                }
                            }
                            RecvArg::Var(v) => self.read_var(b, v),
                        }
                        let fully = if i == 0 { 1 } else { 0 };
                        write!(b, ", {fully});\n\t\t").unwrap();
                        if mo > 0 && !is_const_eval(a) {
                            jj += 1;
                        }
                    }
                }
                // Restore each store var (pangen4.c:127-150). Unlike ASGN's descending
                // `bup_restore_suffix`, recv reads `bup.ovals[jj]` on an **ascending**
                // cursor `jj = multi_oval - ii - 1` so vars land in the slots the forward
                // `bup_target` wrote — then a single bulk `multi_oval -= ii`. The `_`
                // sink has nowhere to restore but still consumes a slot.
                // A random recv's store-var cursor starts one slot later — its first
                // backup slot held XX, not a store var (pangen4.c:129 `jj++`).
                let mut jj = mo - ii - 1 + (*random && mo > 0) as i32;
                for a in args {
                    if let RecvArg::Var(v) = a {
                        if v.name != "_" {
                            self.nocast = true;
                            self.read_var(b, v);
                            self.nocast = false;
                            b.extend_from_slice(b" = trpt->bup.oval");
                            if mo > 0 {
                                write!(b, "s[{jj}]").unwrap();
                            }
                            b.extend_from_slice(b";\n\t\t");
                        }
                        if mo > 0 {
                            jj += 1;
                        }
                    }
                }
                bup.recv_consume(ii);
            }
            // 'c' guard / assert: `check_proc(lft)` — emit a `delproc`/`p_restor` for
            // any `run`/`@` the expression contains (pangen4.c:170/191).
            Stmt::Expr(e) | Stmt::Assert(e) => self.check_proc(b, e),
            // set_priority undo (pangen4.c:158): restore the target proc's priority from
            // the packed `o_priority` (high byte = pid, low byte = old value).
            Stmt::SetPriority(..) => {
                b.extend_from_slice(
                    b"((P0 *)pptr((trpt->o_priority >> 8)))->_priority = trpt->o_priority & 255",
                );
            }
            // c_code undo (pangen4.c:185): the forward `sv_save()` snapshotted the
            // globals, so restore them wholesale.
            Stmt::CCode { .. } => b.extend_from_slice(b"sv_restor();\n"),
            _ => {}
        }
    }

    /// `check_proc` (pangen4.c:230): walk an expression, undoing each `run` it
    /// contains with `;\n\t\tdelproc(0, now._nr_pr-1)` (the inverse of `addproc`).
    fn check_proc(&mut self, b: &mut Vec<u8>, e: &Expr) {
        if let Expr::Run { .. } = e {
            b.extend_from_slice(b";\n\t\tdelproc(0, now._nr_pr-1)");
        }
        match e {
            Expr::Bin(_, l, r) => {
                self.check_proc(b, l);
                self.check_proc(b, r);
            }
            Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
                self.check_proc(b, x)
            }
            Expr::Cond(c, t, f) => {
                self.check_proc(b, c);
                self.check_proc(b, t);
                self.check_proc(b, f);
            }
            Expr::Run { args, .. } => {
                for a in args {
                    self.check_proc(b, a);
                }
            }
            _ => {}
        }
    }

    /// The terse `withprocname` label for a `logval(...)`: the whole `name[idx].field`
    /// rendered by the [`WithProcname`] styler (pangen2.c:2973/3179 set the flag for
    /// the entire label) — `ctx:name` for a local, `name` for a global, verbatim for a
    /// PREDEF; index locals get the prefix too (life's `board[...(cell:x*5))+cell:y)]`),
    /// fields never do.
    ///
    /// NB the label index is rendered via `comwork` (terse ProMeLa), which is
    /// byte-exact for the arithmetic indices the corpus exercises but is *not* C's
    /// terse `putstmnt` for unary/ternary/`timeout`/… nodes; the faithful end-state is
    /// to route the whole label through terse `putstmnt` (no corpus model needs it yet).
    fn logval_name(&self, b: &mut Vec<u8>, vr: &VarRef) {
        // A bare array ref (the inline array-list init's `zx`) logs as `a[0]`, like
        // C's `putname` (pangen2.c:3331); `array_base_zero` is a no-op otherwise.
        let vr = crate::comment::array_base_zero(vr, self.syms, self.ctx);
        crate::comment::put_varref(
            b,
            &vr,
            &WithProcname {
                syms: self.syms,
                ctx: self.ctx,
            },
            &self.syms.mtypes,
            // Executable/logval path — never the ltl echo, so terse dot form (ltl_mode=0
            // by pangen time).
            false,
        );
    }

    /// The BASE symbol's type of a (possibly dotted/indexed) ref — C's `now->sym->type`
    /// / `v->lft->sym->type`, which the `VAR_RANGES` `logval` skip tests
    /// (pangen2.c:3175/2969). For a struct-field target (`foo.c`) this is the struct's
    /// type (STRUCT), NOT the leaf field's, so a chan-typed *field* still gets a logval —
    /// unlike a top-level chan variable, whose base IS the chan.
    fn base_typ(&self, vr: &VarRef) -> i32 {
        self.syms
            .lookup(self.ctx, &vr.name)
            .map_or(0, |s| s.type_code)
    }

    /// Whether an array index is a compile-time constant within bounds — C's
    /// `n->lft->ntyp == CONST && n->lft->val < s->nel` (else `Index(...)`).
    fn const_in_bounds(&self, ix: &Expr, nel: i32) -> bool {
        matches!(ix, Expr::Const(v) if *v < nel as i64)
    }
}

/// `hidden` (pangen2.c:1074): collect the channel-status probes (`full`/`empty`/
/// `nfull`/`nempty`) and `timeout` sub-nodes of a guard expression, in source order —
/// these are what set the settr's partial-order `EPT` class. C recurses through unary
/// and binary operators (and the ternary) but NOT into `len(...)` or the `enabled`/
/// `pc_value`/`get_priority` builtins, so probes nested in those are not gathered.
fn hidden<'e>(e: &'e Expr, out: &mut Vec<&'e Expr>) {
    match e {
        Expr::Probe(..) | Expr::Timeout => out.push(e),
        Expr::Un(_, x) => hidden(x, out),
        Expr::Bin(_, l, r) => {
            hidden(l, out);
            hidden(r, out);
        }
        Expr::Cond(c, t, f) => {
            hidden(c, out);
            hidden(t, out);
            hidden(f, out);
        }
        _ => {}
    }
}

/// Collapse a list of `EPT` type values into the settr `(tpe0, tpe1)` pair — shared
/// by [`PutCtx::tpe`] (a `'c'` guard's hidden probes) and `typ_seq` (an atomic
/// block's accumulated classes). 0/1/2 values → `(first or 2, second or 0)`; more
/// than two classes make the whole selection "non-mixing" → `(5*DELTA, 0)`
/// (`Tpe`:1152 / `typ_seq`:1068, pangen2.c).
pub(crate) fn ept_pair(vals: &[i32]) -> (i32, i32) {
    const DELTA: i32 = 500;
    if vals.len() > 2 {
        (5 * DELTA, 0)
    } else {
        (
            vals.first().copied().unwrap_or(2),
            vals.get(1).copied().unwrap_or(0),
        )
    }
}

/// A recv arg is a *match* (not a store) when it is a const or an `eval(...)`
/// (`v->lft->ntyp == CONST || == EVAL`, pangen2.c). C keeps these two together in
/// almost every recv branch (count `j`, skip in the set/backup loops, the match test).
fn is_const_eval(a: &RecvArg) -> bool {
    matches!(
        a,
        RecvArg::Const(_) | RecvArg::Eval(_) | RecvArg::EvalList(_)
    )
}

/// The expression a const/eval match arg tests against: the const value
/// (`Const(Const)`/`Const(Mtype)`) or the eval operand (`Eval(e)`) — C's `v->lft`
/// (CONST) / `v->lft->lft` (EVAL). `None` for a store `Var`.
///
/// Only the NON-random match test uses this (`cat3("if (", v->lft->lft, " != ")`,
/// pangen2.c:2805; the `TestOnly` twin at :2712; the event-trace twin at :2681). Those
/// three are exactly the sites where C has **no** `,`-chain case, so handing them a
/// struct `eval` reaches `putstmnt`'s `default:` and kills the run with `bad node type 44
/// (.m)` (pangen2.c:3310-3314). [`crate::structexp::unrenderable_struct_eval`] rejects such
/// a model up front, so an `EvalList` cannot arrive here.
fn match_expr(a: &RecvArg) -> Option<&Expr> {
    match a {
        RecvArg::Const(e) | RecvArg::Eval(e) => Some(e),
        RecvArg::EvalList(_) => unreachable!(
            "a non-random recv with a struct eval is refused before codegen \
             (C dies with `bad node type 44 (.m)`)"
        ),
        RecvArg::Var(_) => None,
    }
}

/// `simplify_name` (pangen2.c:3320): drop leading `_`/digits (new-scope default).
pub(crate) fn simplify_name(s: &str) -> &str {
    s.trim_start_matches(|c: char| c == '_' || c.is_ascii_digit())
}

/// One of the six predefined names (`_pid`/`_priority`/…), which C renders verbatim in
/// comments — `simplify_name` is gated on `type != PREDEF` (pangen2.c:3387).
pub(crate) fn is_predef_name(name: &str) -> bool {
    predef_kind(name).is_some()
}

/// The `withprocname` name styler for `logval` labels (pangen2.c:3386-3399): a
/// *local* renders as `ctx:simplified`, a global as `simplified`, and a PREDEF
/// (`_pid`, …) or unresolved name **verbatim** (no prefix, no simplify). This is
/// the single source of truth for `logval_name`'s whole `name[idx].field`.
struct WithProcname<'a> {
    syms: &'a SymbolTable,
    ctx: Option<&'a str>,
}

impl crate::comment::NameStyle for WithProcname<'_> {
    fn put(&self, b: &mut Vec<u8>, name: &str) {
        // PREDEF: verbatim — C gates the simplify+procname block on `type != PREDEF`
        // (pangen2.c:3387). Explicit, not relying on PREDEFs being absent from `syms`.
        if predef_kind(name).is_some() {
            b.extend_from_slice(name.as_bytes());
            return;
        }
        match self.syms.lookup(self.ctx, name) {
            Some(sym) => {
                // withprocname && context: `ctx:` prefix, then terse simplify (3388).
                if let Some(c) = &sym.context {
                    b.extend_from_slice(c.as_bytes());
                    b.push(b':');
                }
                b.extend_from_slice(simplify_name(name).as_bytes());
            }
            // Unresolved non-PREDEF: verbatim (defensive — C requires a sym here).
            None => b.extend_from_slice(name.as_bytes()),
        }
    }

    fn put_field(&self, b: &mut Vec<u8>, name: &str) {
        // Field position (`pre == "."`): never procname-prefixed (pangen2.c:3388),
        // but a non-PREDEF field is still terse-simplified (3394-3396).
        if predef_kind(name).is_some() {
            b.extend_from_slice(name.as_bytes());
        } else {
            b.extend_from_slice(simplify_name(name).as_bytes());
        }
    }
}

/// The rhs of the `i = (i ± 1)` assignment a `i++`/`i--` lowers to (spin.y:664-679).
pub(crate) fn incr_rhs(v: &VarRef, add: bool) -> Expr {
    Expr::Bin(
        if add { BinOp::Add } else { BinOp::Sub },
        Box::new(Expr::Var(v.clone())),
        Box::new(Expr::Const(1)),
    )
}

/// One of the six predefined names (`Src/main.c:1154-1159`), all type `PREDEF` and
/// absent from the symbol table — so `putname`/the read cast recognise them by name
/// (pangen2.c:3367-3377). `_p`/`_pid`/`_priority` are process-local
/// (`((Pn *)_this)->`); `_last`/`_nr_pr` are globals (`now.`); `_` is the write-only
/// sink (no prefix).
#[derive(PartialEq, Clone, Copy)]
enum Predef {
    Local,
    Global,
    Sink,
}

fn predef_kind(name: &str) -> Option<Predef> {
    match name {
        "_p" | "_pid" | "_priority" => Some(Predef::Local),
        "_last" | "_nr_pr" => Some(Predef::Global),
        "_" => Some(Predef::Sink),
        _ => None,
    }
}

/// `plunk_inline(fd, s, how, gencode)` (spinlex.c:991) with `how == 1`: `{ ` + the
/// `[precondition]` guard + the raw C body + ` }\n`, with an `sv_save()` inserted before
/// the body when NOT generating d_step code. `dln` is the body `{`'s line
/// (`IType.dln`, spinlex.c:1230), printed in the failure `uerror`.
///
/// Shared by the pan.m/pan.b renderer (`putstmnt`'s `C_CODE`, pangen2.c:3265, which passes
/// `GenCode`) and [`crate::reprosrc`] (`spin -I`, reprosrc.c:98, always `1`). NOT by the
/// simulator's `c_code` echo, which is C's third call site and the only `how == 0` one
/// (`run.c:452` — `how == 0` SUPPRESSES the precondition block); the simulator renders it
/// separately, so folding it onto this helper would need the `how` parameter too.
pub(crate) fn plunk_inline(
    b: &mut Vec<u8>,
    body: &str,
    prec: Option<&str>,
    dln: u32,
    gencode: bool,
) {
    b.extend_from_slice(b"{ ");
    if let Some(p) = prec {
        write!(
            b,
            "if (!({p})) {{ if (!readtrail) {{ uerror(\"c_code line {dln} precondition \
             false: {p}\"); continue; }} else {{ printf(\"pan: precondition false: \
             {p}\\n\"); _m = 3; goto P999; }} }} "
        )
        .unwrap();
    }
    if !gencode {
        b.extend_from_slice(b"\n\t\tsv_save();");
    }
    b.extend_from_slice(body.as_bytes());
    b.extend_from_slice(b" }\n");
}

#[cfg(test)]
mod tests {
    use super::*;
    use spin_ast::{BinOp, Program, UnOp};
    use spin_flow::{ElNode, FlowGraph};

    fn parse(src: &str) -> Program {
        let pre = src.to_string();
        spin_parser::parse_program(&pre).expect("parse")
    }

    // A fresh `CaseBackup` (multi_oval = 0) gives the simple, un-merged backup forms
    // (`(trpt+1)->bup.oval`, `= trpt->bup.oval`) the fragment tests pin.
    fn render<F: FnOnce(&mut PutCtx, &mut CaseBackup, &mut Vec<u8>)>(src: &str, f: F) -> String {
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        let mut ctx = PutCtx::new(&syms, 0, Some("A"), false, false, &meta);
        let mut bup = CaseBackup::default();
        let mut b = Vec::new();
        f(&mut ctx, &mut bup, &mut b);
        String::from_utf8(b).unwrap()
    }

    // The p95.2 proctype: a byte local `state`, a short local `set`.
    const P95_2: &str =
        "proctype A(byte state; short set)\n{\t(state == 1) -> state = set\n}\n\ninit { run A(1, 3) }\n";

    fn var(name: &str) -> VarRef {
        VarRef::scalar(name)
    }
    fn eq(l: Expr, r: Expr) -> Expr {
        Expr::Bin(BinOp::Eq, Box::new(l), Box::new(r))
    }

    #[test]
    fn read_local_byte_gets_int_cast() {
        // `state` is a byte (< SHORT) local of A → `((int)((P0 *)_this)->state)`.
        let out = render(P95_2, |c, _bup, b| c.expr(b, &Expr::Var(var("state"))));
        assert_eq!(out, "((int)((P0 *)_this)->state)");
    }

    #[test]
    fn read_local_short_has_no_cast() {
        // `set` is a short (== SHORT, not <) → no `(int)` cast.
        let out = render(P95_2, |c, _bup, b| c.expr(b, &Expr::Var(var("set"))));
        assert_eq!(out, "((P0 *)_this)->set");
    }

    #[test]
    fn guard_eq_matches_golden_fragment() {
        // p95.2 pan.m case 5: `if (!((((int)((P0 *)_this)->state)==1)))`.
        let out = render(P95_2, |c, bup, b| {
            c.stmt(
                b,
                bup,
                &Stmt::Expr(Box::new(eq(Expr::Var(var("state")), Expr::Const(1)))),
            )
        });
        assert_eq!(
            out,
            "if (!((((int)((P0 *)_this)->state)==1)))\n\t\t\tcontinue"
        );
    }

    #[test]
    fn assert_source_text_is_putstmnt_terse() {
        // `assert(!(state == 1))` with `state` a byte local. The executable arg uses
        // the runtime prefix + `(int)` cast; the source-text arg is putstmnt under
        // terse=nocast=1 — plain name, no cast — with the space-prefixed `!`. (comwork
        // would render neither the cast-split nor, for mtype/enabled operands, the
        // value/`II` forms — hence putstmnt-terse, not comwork.)
        let out = render(P95_2, |c, bup, b| {
            c.stmt(
                b,
                bup,
                &Stmt::Assert(Box::new(Expr::Un(
                    UnOp::Not,
                    Box::new(eq(Expr::Var(var("state")), Expr::Const(1))),
                ))),
            )
        });
        assert_eq!(
            out,
            "spin_assert( !((((int)((P0 *)_this)->state)==1)), \" !((state==1))\", II, tt, t)"
        );
    }

    #[test]
    fn assign_core_matches_golden_fragment() {
        // The assignment + bup + logval, in the simple (un-merged) shape. The
        // name/expr forms are byte-identical to p95.2's merged golden lines
        // (`((P0 *)_this)->state = ((P0 *)_this)->set;`, `logval("A:state", …)`).
        let out = render(P95_2, |c, bup, b| {
            c.stmt(
                b,
                bup,
                &Stmt::Assign(var("state"), Box::new(Expr::Var(var("set")))),
            )
        });
        let expected = concat!(
            "(trpt+1)->bup.oval = ((int)((P0 *)_this)->state);\n\t\t",
            "((P0 *)_this)->state = ((P0 *)_this)->set",
            ";\n#ifdef VAR_RANGES\n\t\t",
            "logval(\"A:state\", ((int)((P0 *)_this)->state));\n#endif\n\t\t",
        );
        assert_eq!(out, expected);
        // Pin the sub-fragments that DO appear verbatim in the merged golden.
        assert!(out.contains("((P0 *)_this)->state = ((P0 *)_this)->set;"));
        assert!(out.contains("logval(\"A:state\", ((int)((P0 *)_this)->state))"));
    }

    #[test]
    fn logval_index_locals_get_procname_prefix() {
        // #5 withprocname (pangen2.c:3388): a *local* in a logval array index
        // renders `ctx:name` (life's `board[...(cell:x*5))+cell:y)]`), while a
        // global base/index var stays plain. The label is otherwise terse.
        let src = "byte board[25];\nproctype cell(int x; int y) { board[(x*5)+y] = 1 }\ninit { run cell(0,0) }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        let ctx = PutCtx::new(&syms, 0, Some("cell"), false, false, &meta);
        let vr = VarRef {
            name: "board".into(),
            index: Some(Box::new(Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Bin(
                    BinOp::Mul,
                    Box::new(Expr::Var(var("x"))),
                    Box::new(Expr::Const(5)),
                )),
                Box::new(Expr::Var(var("y"))),
            ))),
            field: None,
        };
        let mut b = Vec::new();
        ctx.logval_name(&mut b, &vr);
        assert_eq!(String::from_utf8(b).unwrap(), "board[((cell:x*5)+cell:y)]");
    }

    #[test]
    fn logval_index_predef_stays_verbatim() {
        // §1 PREDEF (pangen2.c:3387): `_pid` in a logval index stays `_pid` — never
        // simplified to `pid`, never prefixed. (The first C.1 attempt simplified it
        // and regressed pan.m 26->24; this pins the contract.)
        let src = "byte a[4];\nproctype cell() { a[_pid] = 1 }\ninit { run cell() }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        let ctx = PutCtx::new(&syms, 0, Some("cell"), false, false, &meta);
        let vr = VarRef {
            name: "a".into(),
            index: Some(Box::new(Expr::Var(var("_pid")))),
            field: None,
        };
        let mut b = Vec::new();
        ctx.logval_name(&mut b, &vr);
        assert_eq!(String::from_utf8(b).unwrap(), "a[_pid]");
    }

    #[test]
    fn logval_index_struct_field_is_not_procname_prefixed() {
        // §2 field position (pangen2.c:3388 `pre != "."`): a struct field inside a
        // styled logval index is terse-simplified but NEVER procname-prefixed, even
        // when the field name collides with a proctype local — the base struct local
        // `s` IS prefixed (`cell:s`) but the field `x` is not (`a[cell:s.x]`, not the
        // buggy `a[cell:s.cell:x]`). The field name `x` deliberately shadows the
        // param `x` to prove the suppression is positional, not name-based.
        let src = "typedef Pt { int x };\nbyte a[10];\nproctype cell(int x) { Pt s; a[s.x] = 1 }\ninit { run cell(0) }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        let ctx = PutCtx::new(&syms, 0, Some("cell"), false, false, &meta);
        let vr = VarRef {
            name: "a".into(),
            index: Some(Box::new(Expr::Var(VarRef {
                name: "s".into(),
                index: None,
                field: Some(Box::new(var("x"))),
            }))),
            field: None,
        };
        let mut b = Vec::new();
        ctx.logval_name(&mut b, &vr);
        assert_eq!(String::from_utf8(b).unwrap(), "a[cell:s.x]");
    }

    #[test]
    fn undo_assign_restores_from_bup_oval() {
        // p95.2 pan.b: `((P0 *)_this)->state = trpt->bup.ovals[...]` — the simple
        // (un-merged) form restores from the scalar `bup.oval`.
        let out = render(P95_2, |c, bup, b| {
            c.undostmnt(
                b,
                bup,
                &Stmt::Assign(var("state"), Box::new(Expr::Var(var("set")))),
            )
        });
        assert_eq!(out, "((P0 *)_this)->state = trpt->bup.oval");
    }

    #[test]
    fn guard_and_assign_from_parsed_flow_graph() {
        // Validate the AST/flow shape too: walk A's real body and render its leaf
        // elements, confirming the `'c'` guard and `ASGN` reproduce the fragments.
        let prog = parse(P95_2);
        let syms = spin_sym::build(&prog);
        let g: FlowGraph = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        // A is declared first → proctype index 0.
        let (tn, p) = g
            .procs
            .iter()
            .enumerate()
            .find(|(_, p)| p.name == "A")
            .expect("proctype A");
        let mut ctx = PutCtx::new(&syms, tn as i32, Some(&p.name), false, false, &meta);
        let mut bup = CaseBackup::default();

        let mut guard = None;
        let mut assign = None;
        let mut cur = g.seq(p.body).frst;
        while let Some(eid) = cur {
            if let ElNode::Stmt(s) = &g.el(eid).node {
                match s {
                    Stmt::Expr(_) if guard.is_none() => {
                        let mut b = Vec::new();
                        ctx.stmt(&mut b, &mut bup, s);
                        guard = Some(String::from_utf8(b).unwrap());
                    }
                    Stmt::Assign(..) => {
                        let mut b = Vec::new();
                        ctx.stmt(&mut b, &mut bup, s);
                        assign = Some(String::from_utf8(b).unwrap());
                    }
                    _ => {}
                }
            }
            cur = g.el(eid).nxt;
        }

        assert_eq!(
            guard.expect("guard element"),
            "if (!((((int)((P0 *)_this)->state)==1)))\n\t\t\tcontinue"
        );
        assert!(assign
            .expect("assign element")
            .contains("((P0 *)_this)->state = ((P0 *)_this)->set;"));
    }

    #[test]
    fn send_async_emits_qfull_and_qsend() {
        // ex_1f case 3: a local async channel send `dummy!85`.
        let src = "init { chan dummy = [2] of { byte }; dummy!85 }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        let mut ctx = PutCtx::new(&syms, 0, Some(":init:"), false, false, &meta)
            .with_chans(1, 1, 0, false, false);
        let mut bup = CaseBackup::default();
        let send = Stmt::Send {
            chan: var("dummy"),
            args: vec![Expr::Const(85)],
            sorted: false,
        };
        let mut b = Vec::new();
        ctx.stmt(&mut b, &mut bup, &send);
        let out = String::from_utf8(b).unwrap();
        assert!(
            out.starts_with("if (q_full(((P0 *)_this)->dummy))\n\t\t\tcontinue;"),
            "got: {out}"
        );
        assert!(out.contains("sprintf(simvals, \"%d!\", ((P0 *)_this)->dummy);\n"));
        assert!(
            out.ends_with("qsend(((P0 *)_this)->dummy, 0, 85, 1)"),
            "got: {out}"
        );
        // Tpe: send -> (2 + getNid(dummy=1), 0) = (3, 0).
        assert_eq!(ctx.tpe(&ElNode::Stmt(send)), (3, 0));
    }

    #[test]
    fn recv_store_emits_qlen_and_qrecv() {
        // p104.1 case 5: `inp?cargo` — global short chan, local short store var.
        let src = "chan inp = [16] of { short };\nproctype split() { short cargo; inp?cargo }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        let mut ctx = PutCtx::new(&syms, 0, Some("split"), false, false, &meta)
            .with_chans(1, 1, 0, false, false);
        let mut bup = CaseBackup::default();
        let recv = Stmt::Recv {
            chan: var("inp"),
            args: vec![RecvArg::Var(var("cargo"))],
            random: false,
            poll: false,
        };
        let mut b = Vec::new();
        ctx.stmt(&mut b, &mut bup, &recv);
        let out = String::from_utf8(b).unwrap();
        assert!(
            out.starts_with("if (q_len(now.inp) == 0) continue;\n\n\t\tXX=1"),
            "got: {out}"
        );
        assert!(out.contains("(trpt+1)->bup.oval = ((P0 *)_this)->cargo;"));
        assert!(out.contains("((P0 *)_this)->cargo = qrecv(now.inp, XX-1, 0, 1);"));
        assert!(out.contains("char simtmp[32];"));
        // Tpe: recv -> (2 + DELTA(500) + getNid(inp=1), 0) = (503, 0).
        assert_eq!(ctx.tpe(&ElNode::Stmt(recv)), (503, 0));
    }

    #[test]
    fn tpe_guard_probes_and_non_mixing() {
        // Two channels so probes carry distinct Nids (a=1, b=2), plus a proctype for ctx.
        let src = "chan a = [1] of { byte };\nchan b = [1] of { byte };\nproctype A() { skip }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        let ctx = PutCtx::new(&syms, 0, Some("A"), false, false, &meta);

        const D: i32 = 500;
        let guard = |e: Expr| ElNode::Stmt(Stmt::Expr(Box::new(e)));
        let probe = |k: ProbeKind, ch: &str| Expr::Probe(k, var(ch));
        let and = |l: Expr, r: Expr| Expr::Bin(BinOp::And, Box::new(l), Box::new(r));

        // A probe-free guard is local: (2, 0).
        assert_eq!(ctx.tpe(&guard(Expr::Const(1))), (2, 0));
        // valTpe of each single probe (base + chan Nid): full=2+3D, empty=2+2D,
        // nempty=2+D, nfull=2 (pangen2.c:1126-1131).
        assert_eq!(
            ctx.tpe(&guard(probe(ProbeKind::Full, "a"))),
            (2 + 3 * D + 1, 0)
        );
        assert_eq!(
            ctx.tpe(&guard(probe(ProbeKind::Empty, "a"))),
            (2 + 2 * D + 1, 0)
        );
        assert_eq!(
            ctx.tpe(&guard(probe(ProbeKind::Nempty, "b"))),
            (2 + D + 2, 0)
        );
        assert_eq!(ctx.tpe(&guard(probe(ProbeKind::Nfull, "b"))), (2 + 2, 0));
        // timeout -> 6*DELTA.
        assert_eq!(ctx.tpe(&guard(Expr::Timeout)), (6 * D, 0));
        // Two probes -> the (EPT[0], EPT[1]) pair, in source order.
        let two = and(probe(ProbeKind::Full, "a"), probe(ProbeKind::Empty, "b"));
        assert_eq!(ctx.tpe(&guard(two)), (2 + 3 * D + 1, 2 + 2 * D + 2));
        // More than two probes -> non-mixing (5*DELTA, 0) (typ_seq/Tpe:1152).
        let three = and(
            probe(ProbeKind::Full, "a"),
            and(probe(ProbeKind::Empty, "b"), probe(ProbeKind::Nfull, "a")),
        );
        assert_eq!(ctx.tpe(&guard(three)), (5 * D, 0));
        // `len()` is deliberately NOT a probe (C's hidden omits LEN) -> stays local.
        assert_eq!(ctx.tpe(&guard(Expr::Len(var("a")))), (2, 0));
        // Stop (`@`, process deletion) -> 7*DELTA.
        assert_eq!(ctx.tpe(&ElNode::Stop), (7 * D, 0));
    }

    #[test]
    fn channel_status_ops_render_executable() {
        // Oracle-confirmed forms (`Src/spin -a`, pangen2.c:2508-2565): a global chan
        // `q` renders `now.q`; len/full/empty/nfull/nempty map to the q_len/q_full C
        // predicates.
        let src = "chan q = [2] of { byte };\nproctype A() { skip }\n";
        let go = |e: Expr| render(src, |c, _bup, b| c.expr(b, &e));
        assert_eq!(go(Expr::Len(var("q"))), "q_len(now.q)");
        assert_eq!(go(Expr::Probe(ProbeKind::Full, var("q"))), "q_full(now.q)");
        assert_eq!(
            go(Expr::Probe(ProbeKind::Empty, var("q"))),
            "(q_len(now.q)==0)"
        );
        assert_eq!(
            go(Expr::Probe(ProbeKind::Nfull, var("q"))),
            "(!q_full(now.q))"
        );
        assert_eq!(
            go(Expr::Probe(ProbeKind::Nempty, var("q"))),
            "(q_len(now.q)>0)"
        );

        // A LOCAL channel renders through the process pointer (oracle-confirmed).
        let local = "proctype A() { chan c = [1] of { byte }; skip }\n";
        assert_eq!(
            render(local, |c, _bup, b| c.expr(b, &Expr::Len(var("c")))),
            "q_len(((P0 *)_this)->c)"
        );

        // A channel-array element carries its index through putname: `now.a[1]`.
        let arr = "chan a[2] = [1] of { byte };\nproctype A() { skip }\n";
        let a1 = VarRef {
            name: "a".into(),
            index: Some(Box::new(Expr::Const(1))),
            field: None,
        };
        assert_eq!(
            render(arr, |c, _bup, b| c.expr(b, &Expr::Len(a1.clone()))),
            "q_len(now.a[1])"
        );
    }

    #[test]
    fn remote_pc_and_labelnum_render_executable() {
        // Oracle-confirmed (`Src/spin -a`): `p[0]@L` decomposes to
        // `(((int)((P0 *)Pptr(BASE+0))->_p)==1)` (L is seqno 1); `p@L` (no pid) uses
        // `f_pid(0)`. RemotePc/RemoteLabelNum are the decomposed halves.
        let src = "byte x;\nactive [2] proctype p() { L: x = 1; goto L }\n";
        let pc = Expr::RemotePc {
            proc: "p".into(),
            index: Some(Box::new(Expr::Const(0))),
        };
        assert_eq!(
            render(src, |c, _bup, b| c.expr(b, &pc)),
            "((int)((P0 *)Pptr(BASE+0))->_p)"
        );
        let pc_nopid = Expr::RemotePc {
            proc: "p".into(),
            index: None,
        };
        assert_eq!(
            render(src, |c, _bup, b| c.expr(b, &pc_nopid)),
            "((int)((P0 *)Pptr(f_pid(0)))->_p)"
        );
        let ln = Expr::RemoteLabelNum {
            proc: "p".into(),
            label: "L".into(),
            line: 1,
        };
        assert_eq!(render(src, |c, _bup, b| c.expr(b, &ln)), "1");
        // Full decomposed EQ renders the whole predicate.
        let eq = Expr::Bin(BinOp::Eq, Box::new(pc), Box::new(ln));
        assert_eq!(
            render(src, |c, _bup, b| c.expr(b, &eq)),
            "(((int)((P0 *)Pptr(BASE+0))->_p)==1)"
        );
    }

    #[test]
    fn builtin_expr_renderers_match_oracle() {
        // Oracle-confirmed executable forms (`Src/spin -a`, pangen2.c:2422-2506,
        // separate != 2 / !old_priority_rules). These renderers predate 8.E13 but were
        // untested and have no corpus user, so lock them here.
        let src = "proctype A() { skip }\n";
        let go = |e: Expr| render(src, |c, _bup, b| c.expr(b, &e));
        assert_eq!(go(Expr::Timeout), "((trpt->tau)&1)");
        assert_eq!(
            go(Expr::Nonprogress),
            "(!(trpt->o_pm&4) && !(trpt->tau&128))"
        );
        assert_eq!(
            go(Expr::Enabled(Box::new(Expr::Const(0)))),
            "enabled(II, 0)"
        );
        assert_eq!(
            go(Expr::PcValue(Box::new(Expr::Const(0)))),
            "((P0 *) Pptr(0+BASE))->_p"
        );
        assert_eq!(
            go(Expr::GetPriority(Box::new(Expr::Const(0)))),
            "get_priority(0)"
        );
    }

    #[test]
    fn recv_all_const_emits_match_test_and_qflds() {
        // abp-style `ch?7` (all const, no store var, `j == 0`): a match test against
        // the queue front, the `q_flds` field-count check, then a bare dequeue qrecv —
        // and NO value backup (nothing settable).
        let src = "chan ch = [1] of { byte };\nproctype P() { ch?7 }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        let mut ctx =
            PutCtx::new(&syms, 0, Some("P"), false, false, &meta).with_chans(1, 1, 0, false, false);
        let mut bup = CaseBackup::default();
        let recv = Stmt::Recv {
            chan: var("ch"),
            args: vec![RecvArg::Const(Box::new(Expr::Const(7)))],
            random: false,
            poll: false,
        };
        let mut b = Vec::new();
        ctx.stmt(&mut b, &mut bup, &recv);
        let out = String::from_utf8(b).unwrap();
        assert!(
            out.contains("if (7 != qrecv(now.ch, 0, 0, 0)) continue"),
            "match test missing: {out}"
        );
        assert!(
            out.contains("if (q_flds[((Q0 *)qptr(now.ch-1))->_t] != 1)\n\t\t\tUerror(\"wrong nr of msg fields in rcv\")"),
            "q_flds check missing: {out}"
        );
        assert!(
            out.contains("qrecv(now.ch, XX-1, 0, 1)"),
            "dequeue missing: {out}"
        );
        assert!(
            !out.contains("bup.oval"),
            "no value should be backed up: {out}"
        );
        assert!(
            out.contains("sprintf(simtmp, \"%d\", 7)"),
            "echo missing: {out}"
        );
    }

    // A non-destructive poll STATEMENT `s?<x>` on a rendezvous channel is a runtime error
    // (pangen2.c:2760, now->val>=2): C emits `uerror("polling rv chan")` (mixed: only at
    // rendezvous, q_zero) + IfNotBlocked, NOT the boq handshake. Verified vs ./Src/spin -a.
    // Closes train pan.m.
    #[test]
    fn poll_statement_on_rendezvous_emits_uerror() {
        let src = "chan s = [0] of { byte };\nchan a = [1] of { byte };\nproctype P() { byte x; s?<x> }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        // mixed model: u_sync=1 (s), u_async=1 (a).
        let mut ctx =
            PutCtx::new(&syms, 0, Some("P"), false, false, &meta).with_chans(1, 1, 1, false, false);
        let mut bup = CaseBackup::default();
        let recv = Stmt::Recv {
            chan: var("s"),
            args: vec![RecvArg::Var(var("x"))],
            random: false,
            poll: true,
        };
        let mut b = Vec::new();
        ctx.stmt(&mut b, &mut bup, &recv);
        let out = String::from_utf8(b).unwrap();
        assert!(
            out.contains("if (q_zero(now.s))\n\t\t{\tuerror(\"polling rv chan\");\n\t\t\tcontinue;\n\t\t}\n\t\tIfNotBlocked"),
            "poll-rv uerror missing:\n{out}"
        );
        // the poll branch replaces the boq *pre-guard* handshake (the `boq = -1` release
        // tail is separate and still correct — matches the oracle).
        assert!(
            !out.contains("if (boq !="),
            "poll-rv must not emit boq pre-guard:\n{out}"
        );
    }

    #[test]
    fn recv_const_and_store_matches_p107_shape() {
        // p107 `chin?nak,i` shape (const-match field + store var), with a numeric const
        // to stay mtype-value-independent: match the const field, back up + store the
        // var (const field skipped in the set loop — dequeued by the last field's
        // fully=1), no q_flds (a store var makes `j != 0`).
        let src = "chan ch = [1] of { byte, byte };\nproctype P() { byte i; ch?7,i }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        let mut ctx =
            PutCtx::new(&syms, 0, Some("P"), false, false, &meta).with_chans(2, 1, 0, false, false);
        let mut bup = CaseBackup::default();
        bup.begin_case(1); // one settable field -> scalar bup.oval
        let recv = Stmt::Recv {
            chan: var("ch"),
            args: vec![
                RecvArg::Const(Box::new(Expr::Const(7))),
                RecvArg::Var(var("i")),
            ],
            random: false,
            poll: false,
        };
        let mut fwd = Vec::new();
        ctx.stmt(&mut fwd, &mut bup, &recv);
        let fwd = String::from_utf8(fwd).unwrap();
        assert!(
            fwd.contains("if (7 != qrecv(now.ch, 0, 0, 0)) continue"),
            "{fwd}"
        );
        assert!(
            fwd.contains("(trpt+1)->bup.oval = ((int)((P0 *)_this)->i);"),
            "{fwd}"
        );
        assert!(
            fwd.contains("((P0 *)_this)->i = qrecv(now.ch, XX-1, 1, 1);"),
            "{fwd}"
        );
        assert!(!fwd.contains("q_flds"), "no q_flds with a store var: {fwd}");
        assert!(
            fwd.contains("logval(\"P:i\""),
            "VAR_RANGES for the store var: {fwd}"
        );

        // Undo: re-enqueue both fields (const 7 with fully=1 on field 0, the var with
        // fully=0), then restore the store var from its backup.
        let mut back = Vec::new();
        ctx.undostmnt(&mut back, &mut bup, &recv);
        let back = String::from_utf8(back).unwrap();
        assert_eq!(
            back,
            "XX = 1;\n\t\t\
             unrecv(now.ch, XX-1, 0, 7, 1);\n\t\t\
             unrecv(now.ch, XX-1, 1, ((int)((P0 *)_this)->i), 0);\n\t\t\
             ((P0 *)_this)->i = trpt->bup.oval;\n\t\t"
        );
    }

    #[test]
    fn recv_sink_backs_up_and_reenqueues_from_backup() {
        // `ch?_`: the `_` sink has nowhere to store, so the forward backs up the
        // *received value* (`qrecv(..., 0)`) and stores nothing; the undo re-enqueues
        // that backed-up value and restores nothing. No clean corpus model exercises an
        // async sink recv, so this is the gate for the sink path (pangen2.c:2900 /
        // pangen4.c:116).
        let src = "chan ch = [1] of { byte };\nproctype P() { ch?_ }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        let mut ctx =
            PutCtx::new(&syms, 0, Some("P"), false, false, &meta).with_chans(1, 1, 0, false, false);
        let mut bup = CaseBackup::default();
        bup.begin_case(1);
        let recv = Stmt::Recv {
            chan: var("ch"),
            args: vec![RecvArg::Var(var("_"))],
            random: false,
            poll: false,
        };
        let mut fwd = Vec::new();
        ctx.stmt(&mut fwd, &mut bup, &recv);
        let fwd = String::from_utf8(fwd).unwrap();
        // Backup is the received value, not a variable; the set loop dequeues with no
        // `= ` store prefix.
        assert!(
            fwd.contains("(trpt+1)->bup.oval = qrecv(now.ch, XX-1, 0, 0);"),
            "{fwd}"
        );
        assert!(fwd.contains("\t\tqrecv(now.ch, XX-1, 0, 1)"), "{fwd}");
        assert!(!fwd.contains("_ = qrecv"), "sink stores nowhere: {fwd}");
        assert!(!fwd.contains("q_flds"), "sink is settable (j!=0): {fwd}");

        let mut back = Vec::new();
        ctx.undostmnt(&mut back, &mut bup, &recv);
        let back = String::from_utf8(back).unwrap();
        assert_eq!(
            back,
            "XX = 1;\n\t\tunrecv(now.ch, XX-1, 0, trpt->bup.oval, 1);\n\t\t"
        );
    }

    // A1 (review Critical): a two-store-var recv `c?x,y` in a *merged* case must
    // restore from ascending `bup.ovals[]` slots in source order — x from the slot
    // the forward backup wrote x into, y from y's — matching pangen4.c:127-150. The
    // old code reused the descending ASGN restore, swapping x/y. (Latent in the
    // corpus today: multi-store recv is otherwise gated, so this unit test is the
    // gate.)
    #[test]
    fn recv_multi_field_undo_restores_in_source_order() {
        let src = "chan c = [2] of { int, int };\nproctype P() { int x, y; c?x,y }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        let mut ctx =
            PutCtx::new(&syms, 0, Some("P"), false, false, &meta).with_chans(2, 1, 0, false, false);
        let recv = Stmt::Recv {
            chan: var("c"),
            args: vec![RecvArg::Var(var("x")), RecvArg::Var(var("y"))],
            random: false,
            poll: false,
        };
        // Merged case: two backups -> `bup.ovals[]`.
        let mut bup = CaseBackup::default();
        bup.begin_case(2);
        // Forward writes x -> ovals[0], y -> ovals[1].
        let mut fwd = Vec::new();
        ctx.stmt(&mut fwd, &mut bup, &recv);
        let fwd = String::from_utf8(fwd).unwrap();
        assert!(
            fwd.contains("(trpt+1)->bup.ovals[0] = ((P0 *)_this)->x;"),
            "forward x backup: {fwd}"
        );
        assert!(
            fwd.contains("(trpt+1)->bup.ovals[1] = ((P0 *)_this)->y;"),
            "forward y backup: {fwd}"
        );
        // Undo must restore x from ovals[0] and y from ovals[1] (ascending), not
        // swapped.
        let mut undo = Vec::new();
        ctx.undostmnt(&mut undo, &mut bup, &recv);
        let undo = String::from_utf8(undo).unwrap();
        assert!(
            undo.contains("((P0 *)_this)->x = trpt->bup.ovals[0];"),
            "undo x: {undo}"
        );
        assert!(
            undo.contains("((P0 *)_this)->y = trpt->bup.ovals[1];"),
            "undo y: {undo}"
        );
    }

    #[test]
    fn assert_renders_spin_assert_with_exec_and_terse() {
        // ex_3c case 13: `spin_assert((((int)now.cnt)==1), "(cnt==1)", II, tt, t)`
        // — global byte `cnt` reads with `(int)`, then the terse echo string.
        let src = "byte cnt;\ninit { assert(cnt == 1) }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        let mut ctx = PutCtx::new(&syms, 0, Some(":init:"), false, false, &meta);
        let mut bup = CaseBackup::default();
        let assert = Stmt::Assert(Box::new(eq(Expr::Var(var("cnt")), Expr::Const(1))));
        let mut b = Vec::new();
        ctx.stmt(&mut b, &mut bup, &assert);
        assert_eq!(
            String::from_utf8(b).unwrap(),
            "spin_assert((((int)now.cnt)==1), \"(cnt==1)\", II, tt, t)"
        );
    }

    #[test]
    fn pid_is_process_local_predef_with_cast() {
        // `_pid` is a predefined PREDEF process-local: read form
        // `((int)((P0 *)_this)->_pid)`, lvalue (nocast) form `((P0 *)_this)->_pid`.
        // `flag` is read (the assert), so it is a visible global — not `chanaccess`-hidden.
        let src =
            "bool flag[2];\nactive [2] proctype user() { flag[_pid] = true; assert(flag[0]) }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let g = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &g, &syms, false, true);
        let mut ctx = PutCtx::new(&syms, 0, Some("user"), false, false, &meta);

        let mut b = Vec::new();
        ctx.expr(&mut b, &Expr::Var(var("_pid")));
        assert_eq!(String::from_utf8(b).unwrap(), "((int)((P0 *)_this)->_pid)");

        // As an lvalue (nocast), no cast — the form used inside `Index(...)` on a
        // write and as an assignment target.
        ctx.nocast = true;
        let mut b = Vec::new();
        ctx.expr(&mut b, &Expr::Var(var("_pid")));
        assert_eq!(String::from_utf8(b).unwrap(), "((P0 *)_this)->_pid");
        ctx.nocast = false;

        // `flag[_pid]` read: the index `_pid` casts; the array uses `Index`.
        let flag_pid = VarRef {
            name: "flag".into(),
            index: Some(Box::new(Expr::Var(var("_pid")))),
            field: None,
        };
        let mut b = Vec::new();
        ctx.expr(&mut b, &Expr::Var(flag_pid));
        assert_eq!(
            String::from_utf8(b).unwrap(),
            "((int)now.flag[ Index(((int)((P0 *)_this)->_pid), 2) ])"
        );
    }

    #[test]
    fn global_byte_read_uses_now_with_cast() {
        // A global byte → `((int)now.g)`; a global short → `now.h` (no cast). g/h are
        // read (the assert), so they are visible globals — not `chanaccess`-hidden.
        let src = "byte g; short h;\ninit { g = 1; h = 2; assert(g + h > 0) }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let gr = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &gr, &syms, false, true);
        let mut ctx = PutCtx::new(&syms, 0, Some(":init:"), false, false, &meta);
        let mut b = Vec::new();
        ctx.expr(&mut b, &Expr::Var(var("g")));
        assert_eq!(String::from_utf8(b).unwrap(), "((int)now.g)");
        let mut b = Vec::new();
        ctx.expr(&mut b, &Expr::Var(var("h")));
        assert_eq!(String::from_utf8(b).unwrap(), "now.h");
    }

    #[test]
    fn global_array_const_index_vs_index_macro() {
        // Const in-bounds → `now.a[2]`; a variable index → `Index(...)`. a/i are read
        // (the assert), so they are visible globals — not `chanaccess`-hidden.
        let src = "byte a[3]; byte i;\ninit { a[0] = 1; assert(a[i] > 0) }\n";
        let prog = parse(src);
        let syms = spin_sym::build(&prog);
        let gr = spin_flow::build(&prog);
        let meta = ProcMeta::build(&prog, &gr, &syms, false, true);
        let mut ctx = PutCtx::new(&syms, 0, Some(":init:"), false, false, &meta);

        let const_ref = VarRef {
            name: "a".into(),
            index: Some(Box::new(Expr::Const(2))),
            field: None,
        };
        let mut b = Vec::new();
        ctx.expr(&mut b, &Expr::Var(const_ref));
        assert_eq!(String::from_utf8(b).unwrap(), "((int)now.a[2])");

        let var_ref = VarRef {
            name: "a".into(),
            index: Some(Box::new(Expr::Var(var("i")))),
            field: None,
        };
        let mut b = Vec::new();
        ctx.expr(&mut b, &Expr::Var(var_ref));
        assert_eq!(
            String::from_utf8(b).unwrap(),
            "((int)now.a[ Index(((int)now.i), 3) ])"
        );
    }
}
