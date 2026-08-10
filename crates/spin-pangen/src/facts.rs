//! Per-model analysis facts that drive the pan.h feature `#define`s and counts.
//! These mirror the pangen global flags C sets during parse/analysis (`has_sorted`,
//! `has_ltl`, `merger`, `nrRdy`, …) and reads back in `gensrc()` (`Src/pangen2.c`).
//!
//! Only the fields needed by the implemented pan.h sections are populated so far;
//! the rest default to 0/`false` (which is correct for the "simple" corpus models
//! that exercise none of those features) and are filled in by later Phase-8 steps.

use spin_ast::{Expr, Program, Sequence, Stmt, Unit, Vis};
use spin_sym::{MTYPE, STRUCT};

use crate::walk::{seq_visit, seq_visit_stmts};

/// Analysis flags/counts for one model. Field names track the C globals.
#[derive(Debug, Default, Clone)]
pub struct ModelFacts {
    /// Count of ready processes (proctypes + init + never + ltl-claims + trace).
    /// Drives `VERI` under `#ifdef NP` (`Src/pangen2.c:434`).
    pub nr_rdy: i32,
    /// Any `run` operator present → `NRUNS 1` (`pangen2.c:250`).
    pub runstmnts: bool,
    /// Any proctype with a `provided(...)` clause.
    pub has_provided: bool,
    /// `merger` is on by default and forced off by `has_provided` (D7/D7b) or a
    /// remote-var ref (`main.c:1450`); drives `#define MERGED 1` (`pangen2.c:414`).
    pub merger: bool,
    /// `dataflow` (dead-variable resets) is on by default and forced off by a
    /// remote-var ref (`main.c:1449`). Feeds `MergeFacts::analyze`.
    pub dataflow: bool,
    /// `deadvar` (`-o2`, main.c:722; default 1): the auto-hide of a write-only global
    /// (`chanaccess`, sym.c:678). `-o2` clears it, keeping otherwise-dead globals in the
    /// state vector. Set from `GenOpts.deadvar`; gates `globals::hidden_globals`. (T5.4b)
    pub deadvar: bool,
    /// `separate` (`-S1`=1 / `-S2`=2, main.c:1001; default 0): separate compilation.
    /// `1` = the model side (all proctypes EXCEPT the claim; emits `pan_s.*` + the
    /// `ini_claim`/`step_claim` glue); `2` = the claim side only (`pan_t.*`). `0` = the
    /// default single-file `pan.*`. Set from `GenOpts.separate`; threaded through every
    /// emit module (T5.1). Also suppresses the `deadvar` auto-hide (sym.c:676). (T5.1)
    pub separate: u8,
    /// Any `ltl { }` property → `HAS_LTL 1` (`pangen2.c:383`).
    pub has_ltl: bool,
    /// `timeout` exprs parsed outside a claim body → `ETIM` (`pangen2.c:361`). A timeout
    /// in a claim body is charged to `n_timeouts`/`NTIM` instead (`main.c:1382-1385`); one
    /// in an `ltl` FORMULA stays here, because `nn()` returns at `if (!context)`
    /// (main.c:1364) before it can reach that arm.
    pub e_timeouts: i32,
    /// Any `enabled()` (in a parsed process body) → `HAS_ENABLED 1`
    /// (`pangen2.c:393`; also set by `has_priority`).
    pub has_enabled: bool,

    // ---- claim block (pangen2.c:440-448): emitted when claimproc is set ----
    /// A `never`/`ltl` claim is present (claimproc != NULL in C).
    pub has_claim: bool,
    /// Number of never claims (`never` + `ltl`) → `NCLAIMS`.
    pub nclaims: i32,
    /// Process index (`tn`) of the default claim = the *last* claim declared →
    /// claim `VERI` under `#ifndef NP` (`claimnr = fproc(claimproc)`).
    pub claimnr: i32,
    /// Process index (`tn`) of the `trace`/`notrace` event monitor, if any
    /// (`eventmapnr = fproc(eventmap)`, pangen2.c:450). `None` = no trace block.
    pub eventmapnr: Option<i32>,
    /// The trace block is a `notrace` (`eventmap[2] == 'o'`) → `NEGATED_TRACE 1`.
    pub event_negated: bool,

    // ---- computed by later steps; default 0/false (absent for simple models) ----
    pub n_timeouts: i32,  // NTIM
    pub has_remvar: bool, // REM_VARS
    pub has_remote: i32,  // REM_REFS
    pub has_hidden: i32,  // HAS_HIDDEN
    pub has_last: i32,    // HAS_LAST
    pub has_priority: i32,
    pub has_sorted: i32,
    pub m_loss: bool,
    /// `rvopt` (`-o4`, main.c:737; default 0): the rendezvous optimization. Emits the
    /// `no_recvs()` helper into pan.c (pangen5.c:792) and an early `continue` in the
    /// send codegen for a pure-rendezvous model (pangen2.c:2622). Off by default; set
    /// from `GenOpts.rvopt`.
    pub rvopt: bool,
    pub has_random: i32,
    pub has_stack: i32,
    pub has_unless: i32,
    pub has_pcvalue: i32,
    pub has_badelse: i32,
    pub has_np: i32,

    // ---- embedded C (spin.y `c_fcts`/`ccode`/`cexpr`; spinlex.c) ----
    /// `has_code` (pangen2.c:58): the spec contains any `c_code`/`c_expr`/`c_decl`/
    /// `c_state`/`c_track`. Disables the `deadvar` auto-hide (sym.c:678) so a
    /// write-only global stays in the state vector, and enables `code_lookup`.
    pub has_code: bool,
    /// `has_state` (pangen1.c:34): the spec contains a `c_state`/`c_track`. Forces
    /// every proctype's `Air%d` to 0 (pangen1.c:1012) and sets `#define C_States 1`.
    pub has_state: bool,
    /// Every embedded-C code entry (`c_code`/`c_decl`/`c_expr` — global fragment,
    /// statement, or expression), for `gencodetable`/`plunk_c_fcts`/`plunk_c_decls`.
    pub c_codes: Vec<CCodeEntry>,
    /// `c_state`/`c_track` declarations (`c_added`/`c_tracked`), in SOURCE order (C
    /// prepends, so its lists are the reverse — emitters iterate `.rev()`).
    pub c_states: Vec<spin_ast::CState>,
    /// `has_track` — the `c_add_sv` return: any `c_track`, or any tracked (non
    /// Global/Hidden/Local) `c_state`. Drives `#define HAS_TRACK` and the c_state[]
    /// state-vector array.
    pub has_track: bool,

    // ---- channel facts (spin.y:495-505 `ch_init`) ----
    /// `Mpars` — max message-field count across all channel declarations; drives
    /// the `qsend`/`qrecv` argument padding.
    pub mpars: i32,
    /// `u_async` — number of buffered channels (`[N>0]`).
    pub u_async: i32,
    /// `u_sync` — number of rendezvous channels (`[0]`).
    pub u_sync: i32,
    /// Per-channel metadata for the pan.h `Q{qid}` structs (`genaddqueue`,
    /// pangen1.c:1365), in `qmake` qid order (qid = index+1): local queues first (ready/
    /// reverse-proctype order), then globals (declaration order), arrays expanded to one
    /// entry per element. The C `qtab` is the reverse of this, so emission walks it back
    /// to front.
    pub chans: Vec<ChanFacts>,
    /// `has_io` (spin.y:589…848): the model has at least one channel send/recv/poll.
    /// Drives the `has_io && !nrqs` special `#define NQS 1` (pangen1.c:1372).
    pub has_io: bool,

    /// Struct layouts (from the program's `typedef`s), used to expand a struct-typed
    /// channel message field `of { m }` into its scalar leaf type codes — C's
    /// parse-time `qmake`/`expand` (mesg.c:77, structs.c:576). Transient analysis input
    /// (populated at the top of [`analyze`]), not part of the emitted facts.
    structs: Vec<spin_sym::StructDef>,
}

/// One embedded-C code entry (`spinlex.c`'s `IType`, a `CODE_FRAG`/`CODE_DECL`
/// pseudo-inline). `num` is the parse-order `c_code<N>` counter (used to order
/// `code_lookup[]`, which C emits newest-first). `global` = declared at file scope
/// (context 0), so it is plunked verbatim into pan.c; a statement/expression inside
/// a proctype is local and only ever appears in `code_lookup[]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CCodeEntry {
    pub num: u32,
    pub name: String,
    pub body: String,
    /// `CODE_DECL` (`c_decl`, plunked before `#include "pan.h"`) vs `CODE_FRAG`.
    pub is_decl: bool,
    /// `!sym->context` — a top-level fragment (plunk-eligible).
    pub global: bool,
}

/// A `c_state` scope C treats as *not tracked* (kept in the state vector / a proc
/// struct, not the `c_state[]` tracking array): `Global`, `Hidden`, or `Local …`
/// (spinlex.c:604-611). Any other scope is the obsolete tracked-`c_state` variant.
pub(crate) fn is_std_scope(scope: &str) -> bool {
    scope == "Global" || scope == "Hidden" || scope.starts_with("Local")
}

/// Build a [`CCodeEntry`], deriving its parse-order `num` from the `c_code<N>` name.
fn mk_c_code(name: &str, body: &str, is_decl: bool, global: bool) -> CCodeEntry {
    let num = name
        .strip_prefix("c_code")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    CCodeEntry {
        num,
        name: name.to_string(),
        body: body.to_string(),
        is_decl,
        global,
    }
}

/// One declared channel queue (`Queue`, spin.y `ch_init` / `qmake`): its `[nslots]`
/// buffer size (0 for rendezvous), the per-field type-code widths from `{types}`,
/// the per-field mtype list name (`Some(list)` for a typed-mtype field, else `None`
/// → `_unnamed_`), and the declaring symbol's identity (name + context) used to map
/// a `chan` reference to its `qid` for the `addqueue` initializer. A `chan c[N]`
/// declaration produces N `ChanFacts` (one queue each) sharing name/context.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChanFacts {
    pub nslots: i32,
    pub fields: Vec<i32>,
    pub mtp: Vec<Option<String>>,
    pub name: String,
    pub context: Option<String>,
    pub is_array: bool,
}

impl ModelFacts {
    pub fn analyze(program: &Program, opts: &crate::GenOpts) -> Self {
        // Struct layouts, so a `chan … of { m }` message field expands into m's scalar
        // leaves (below). Same lowering as `spin_sym` so the widths can't drift.
        let structs = program
            .0
            .iter()
            .filter_map(|u| match u {
                Unit::Typedef(t) => Some(spin_sym::StructDef {
                    name: t.name.clone(),
                    fields: spin_sym::lower_fields(&t.fields),
                }),
                _ => None,
            })
            .collect();
        let mut f = ModelFacts {
            structs,
            ..Default::default()
        };
        // Proctype names, so an `ltl` formula's `P@L` / `P[i]:v` parses as a remote ref
        // rather than an unknown name (the re-parse below has no symbol table of its own).
        let proctypes = crate::gentxt::proctype_names(program);
        // `tn` is the process index assigned in definition order; each process
        // unit (proctype/init/never/ltl/trace) consumes one.
        for u in &program.0 {
            let tn = f.nr_rdy; // index of this process, if any
            match u {
                Unit::Proc(p) => {
                    f.nr_rdy += 1;
                    if p.provided.is_some() {
                        f.has_provided = true;
                    }
                    // `Opt_priority: PRIORITY CONST { has_priority++ }` on a proctype
                    // header (spin.y:876; via lines 142/192). The bump is on the
                    // clause's PRESENCE, so `priority 0` counts too. (B4)
                    if p.priority.is_some() {
                        f.has_priority += 1;
                    }
                    f.scan_body(&p.body, true, p.provided.as_deref());
                }
                Unit::Init(i) => {
                    f.nr_rdy += 1;
                    if i.priority.is_some() {
                        f.has_priority += 1;
                    }
                    f.scan_body(&i.body, true, None);
                }
                Unit::Never(n) => {
                    f.nr_rdy += 1;
                    f.note_claim(tn);
                    f.scan_body(&n.body, false, None); // claim body: timeouts -> Ntimeouts
                }
                Unit::Ltl(p) => {
                    f.nr_rdy += 1;
                    f.has_ltl = true;
                    f.note_claim(tn);
                    // The formula is NOT opaque to C's parser: `ltl_body: '{' full_expr
                    // OS '}'` (spin.y:207) runs it through the very grammar a process
                    // body goes through, so every parse-time counter fires over it once.
                    f.scan_formula(&p.formula, &proctypes);
                }
                Unit::Trace(t) => {
                    f.eventmapnr = Some(tn);
                    f.event_negated = t.notrace;
                    f.nr_rdy += 1;
                    f.scan_body(&t.body, true, None);
                }
                // Embedded-C: a `c_state`/`c_track` sets `has_state` (Air=0 +
                // `#define C_States`). The `c_code`/`c_decl` fragments and c_code
                // statements are collected below (`collect_c_codes`), which also
                // drives `has_code` (the deadvar-disable, sym.c:678).
                Unit::CState(c) => {
                    f.has_state = true;
                    f.c_states.push(c.clone());
                }
                // `has_hidden` (sym.c:284 / structs.c:118): each variable declared
                // with the explicit `hidden` keyword sets `hidden&1` and bumps this
                // counter, whose value is emitted as `#define HAS_HIDDEN <n>`
                // (pangen2.c:368). Auto-hidden dead scalars set the SAME bit
                // (`chanaccess`, sym.c:680) but do NOT bump this counter.
                Unit::Decl(d) => {
                    if d.vis == Vis::Hidden {
                        f.has_hidden += d.vars.len() as i32;
                    }
                }
                Unit::CFrag(_) | Unit::Typedef(_) | Unit::Mtype(_) | Unit::Inline(_) => {}
            }
        }
        // Embedded-C code entries (global c_code/c_decl fragments + c_code
        // statements), for gencodetable/plunk. `has_code` is set by ANY embedded C
        // (a c_state/c_track — has_state — counts too, sym.c:659/678).
        f.collect_c_codes(program);
        f.has_code = f.has_state || !f.c_codes.is_empty();
        // `has_stack` (spinlex.c:418): a `c_track` with an `[Un]Matched`/`StackOnly`
        // marker uses the unmatched stack. `has_track` (c_add_sv, spinlex.c:602-618):
        // any `c_track`, or a tracked (non Global/Hidden/Local) `c_state`.
        f.has_stack = f.c_states.iter().any(|c| {
            c.track
                && matches!(
                    c.ival.as_deref(),
                    Some("UnMatched" | "unMatched" | "StackOnly")
                )
        }) as i32;
        f.has_track = f
            .c_states
            .iter()
            .any(|c| c.track || !is_std_scope(&c.scope));
        // Channel facts: `[len] of {types}` initialisers, in C's `qmake` qid order
        // (mesg.c:77). C assigns LOCAL channel qids first — during genaddproc/put_pinit,
        // which iterate the `ready` list (REVERSE proctype-declaration order) — then
        // GLOBAL qids via iniglobals (forward declaration order). So scan the process-unit
        // bodies reversed (each body's own decls forward, recursing into nested seqs),
        // then the global `Unit::Decl`s forward. (Verified vs ./Src/spin -a: init/P2/P1
        // locals get qid 1/2/3, a global qid 4. No corpus model mixes scopes, so this is
        // faithfulness-only, but it fixes the cross-scope Q{n} ordering.)
        // NOTE (codex review #2/D): `spin_flow`/`spin_sym` do not yet model a `trace` as a
        // ready process, so a trace-LOCAL channel scanned here would produce a `Q{n}` fact
        // with no matching codegen. No corpus trace declares a local channel (leader_trace's
        // channels are global), so this is latent; when trace is fully supported the scan is
        // already in the right (ready) order.
        for u in program.0.iter().rev() {
            match u {
                Unit::Proc(p) => f.scan_seq_chans(&p.body, Some(&p.name)),
                Unit::Init(i) => f.scan_seq_chans(&i.body, Some(":init:")),
                Unit::Never(n) => f.scan_seq_chans(&n.body, Some(&n.name)),
                // A `trace`/`notrace` body is NOT scanned for local channels here:
                // `spin_flow`/`spin_sym`/`pang` do not yet model a trace as a ready
                // process (8.E17), so counting a trace-local channel's `qid` without a
                // matching `addqueue` in codegen would shift every later qid with no
                // initializer. No corpus trace declares a local channel (leader_trace's
                // are global, scanned below), so this stays consistent; when trace
                // becomes a ready process the scan + codegen land together.
                _ => {}
            }
        }
        for u in &program.0 {
            if let Unit::Decl(d) = u {
                f.scan_decl_chans(d, None);
            }
        }
        // Global struct-field channels form a SECOND qid group after all top-level
        // global chans: `doglobal` INIV (pangen1.c:833) iterates `Types[]` = {…, CHAN
        // (j=3), …, STRUCT (j=7)}, so every top-level global queue is `qmake`d before
        // any global struct chan field. (Locals differ — `dolocal` INIV, pangen1.c:568,
        // is pure declaration order — handled interleaved in `scan_seq_chans`.)
        for u in &program.0 {
            if let Unit::Decl(d) = u {
                f.scan_decl_struct_chans(d, None);
            }
        }
        // SYNC/ASYNC/Mpars for chan fields declared in `typedef` bodies (counted once
        // at parse, instantiation-independent).
        f.count_typedef_chans();

        // W20 (M6): the call-site feature accounting for inline actuals (`Program.3`). C
        // counts each parse-time-accounted feature in an actual ONCE per call regardless of
        // whether the body uses the parameter (additive with the per-use count the expanded
        // body already contributed above). Runs before the merger/dataflow finalization so
        // a `RemoteVar` actual's `has_remvar` takes effect. (Remote-ref COUNTS go through
        // `count_remote_refs`, which overrides `has_remote`.)
        f.scan_inline_actuals(&program.3);

        // merger/dataflow: the post-CLI base from `opts` (default both on), ANDed with
        // the model force-offs so the model always wins (§2.2): `merger` off iff a
        // `provided` clause (`main.c:1189-1190`) or a remote-var ref (`main.c:1450`);
        // `dataflow` (dead-var resets) off iff a remote-var ref (`main.c:1449`). With
        // `GenOpts::default()` (merger=dataflow=true) this reproduces the pre-Tier-5
        // expression exactly.
        f.merger = opts.merger && !f.has_provided && !f.has_remvar;
        f.dataflow = opts.dataflow && !f.has_remvar;
        // `-m` message loss (main.c:930); drives `#define M_LOSS` + the send codegen.
        f.m_loss = opts.m_loss;
        // `-o4` rendezvous optimization (main.c:737); drives the `no_recvs` helper + the
        // send-codegen early-continue (pangen5.c:792, pangen2.c:2622).
        f.rvopt = opts.rvopt;
        // `-o2` deadvar auto-hide (main.c:722); gates `globals::hidden_globals`. Unlike
        // merger/dataflow, deadvar has no model force-off — only `has_code` disables the
        // auto-hide, and that is handled inside `hidden_globals`.
        f.deadvar = opts.deadvar;
        // `-S1`/`-S2` separate compilation (main.c:1001); selects the pan_s.*/pan_t.*
        // emit mode and suppresses the deadvar auto-hide (sym.c:676 gates on `!separate`).
        f.separate = opts.separate;
        f
    }

    /// The call-site feature accounting for inline actuals (W20, `Program.3`): C counts
    /// each parse-time-accounted feature in an actual ONCE per call at parse time —
    /// `has_enabled++` (spin.y:841), `has_priority++` (`get_priority` spin.y:842 /
    /// `_priority` spinlex.c:1849), `has_last++` (`_last` spinlex.c:1846), remote refs
    /// (main.c:1423/1447) — whether or not the body uses the parameter. The per-use count
    /// comes from the expanded body (`scan_body` / `count_remote_refs`); this adds the
    /// once-per-call term. Remote COUNTS are handled by `count_remote_refs` (it overrides
    /// `has_remote`); here a `RemoteVar` actual only sets `has_remvar` (which forces
    /// merger/dataflow off, main.c:1447-1450).
    fn scan_inline_actuals(&mut self, calls: &[(String, Vec<Expr>)]) {
        for (_ctx, actuals) in calls {
            for a in actuals {
                crate::walk::expr_visit(a, &mut |e| match e {
                    Expr::Enabled(_) => self.has_enabled = true,
                    Expr::PcValue(_) => self.has_pcvalue += 1,
                    Expr::GetPriority(_) => self.has_priority += 1,
                    // `run X() priority N` as an ACTUAL: `Opt_priority` reduces while the
                    // actual is being parsed (spin.y:875-876), so `has_priority` is
                    // already bumped by the time the inline body decides whether to use
                    // the parameter — an ignored actual still counts. Keyed on the
                    // CLAUSE like every other `Opt_priority` site (B4).
                    Expr::Run {
                        priority: Some(_), ..
                    } => self.has_priority += 1,
                    Expr::Var(v) if v.name == "_priority" => self.has_priority += 1,
                    Expr::Var(v) if v.name == "_last" => self.has_last += 1,
                    Expr::RemoteVar { .. } => self.has_remvar = true,
                    _ => {}
                });
            }
        }
    }

    /// `has_remote` / REM_REFS (main.c:1423/1447, emitted pangen2.c:366): C increments
    /// this once per `proc@label` / `proc[i]:var` remote reference *at parse time* —
    /// both while parsing the `ltl` formula AND while parsing the never claim it lowers
    /// to. [`ModelFacts::analyze`] runs on the ORIGINAL program (the formula is raw text
    /// and the generated claims do not exist yet), so it cannot see either; this
    /// recomputes the true count once lowering + decomposition have run:
    /// - **formula refs** — the `RemoteLabel`/`RemoteVar` leaves of each `ltl` formula's
    ///   *parsed* tree (C's `rem_lab` fires per remote ref during the formula parse). A
    ///   formula that fails to parse contributes 0 — it would also fail to lower, and no
    ///   corpus formula fails. (A remote *variable* `:` in a formula is a `spin_parser`
    ///   parse gap, so it is not counted — no corpus case.)
    /// - **body refs** — the decomposed `RemoteLabelNum`/`RemoteVar` nodes in every
    ///   proctype / init / trace / never body of the *lowered* program (user claims,
    ///   generated claims, and any proctype-level remote ref, counted once each).
    ///
    /// The two sources never overlap (parsed formula vs. unit bodies), matching C's
    /// two-parse accounting. Overrides the `analyze`-time `has_remote` in `lib.rs`.
    pub(crate) fn count_remote_refs(program: &Program, lowered: &Program) -> i32 {
        let mut n = 0;
        let count_expr = |e: &Expr, n: &mut i32| {
            crate::walk::expr_visit(e, &mut |x| {
                if matches!(x, Expr::RemoteLabel { .. } | Expr::RemoteVar { .. }) {
                    *n += 1;
                }
            });
        };
        let proctypes = crate::gentxt::proctype_names(program);
        for u in &program.0 {
            if let Unit::Ltl(p) = u {
                if let Ok(tree) = spin_parser::parse_ltl_seeded(&p.formula, &proctypes) {
                    count_ltl_refs(&tree, &mut n, &count_expr);
                }
            }
        }
        for u in &lowered.0 {
            let body = match u {
                Unit::Proc(p) => Some(&p.body),
                Unit::Init(i) => Some(&i.body),
                Unit::Trace(t) => Some(&t.body),
                Unit::Never(nv) => Some(&nv.body),
                _ => None,
            };
            if let Some(b) = body {
                seq_visit(b, &mut |e| {
                    if matches!(e, Expr::RemoteLabelNum { .. } | Expr::RemoteVar { .. }) {
                        n += 1;
                    }
                });
            }
        }
        // Call-site inline actuals (W20, M6): C counts a remote ref in an actual once per
        // call at parse time, on top of the per-use count the expanded body contributed
        // above (additive 1+N). `program.3` holds the ORIGINAL parsed actuals (un-decomposed
        // → `RemoteLabel`/`RemoteVar`), disjoint from the body walk's decomposed nodes.
        for (_ctx, actuals) in &program.3 {
            for a in actuals {
                count_expr(a, &mut n);
            }
        }
        n
    }

    /// `ch_init` (spin.y:495-505): for each `[len] of {types}` initialiser, count
    /// `u_async`/`u_sync` (buffer >0 / ==0) and update `Mpars` (max field count).
    fn scan_decl_chans(&mut self, d: &spin_ast::Decl, context: Option<&str>) {
        for v in &d.vars {
            if let Some(spin_ast::Init::Chan(ci)) = &v.init {
                let nslots = const_eval(&ci.len).unwrap_or(0) as i32;
                // `ch_init` (spin.y:497) counts SYNC/ASYNC + Mpars once per *declaration*.
                self.count_chan_init(ci);
                let (fields, mtp) = self.msg_fields(&ci.msg);
                // A channel *array* `chan c[N] = […]` is N distinct queues (`qmake` is
                // called once per element — pangen1.c:925 / vars.c:149 — each an identical
                // `Q{qid}` struct). `u_sync`/`u_async` count the single *declaration*
                // (spin.y:497, so SYNC/ASYNC stay +1), but `nrqs`/NQS and the Q-struct
                // list count all N. A scalar channel is N=1.
                let arr = v.array.as_deref().and_then(const_eval);
                let nqueues = arr.unwrap_or(1).max(1);
                for _ in 0..nqueues {
                    self.chans.push(ChanFacts {
                        nslots,
                        fields: fields.clone(),
                        mtp: mtp.clone(),
                        name: v.name.clone(),
                        context: context.map(String::from),
                        is_array: arr.is_some(),
                    });
                }
            }
        }
    }

    /// `ch_init` (spin.y:497) SYNC/ASYNC + `Mpars` accounting for one channel
    /// initializer. C runs this once at *parse* time — for a top-level `chan c`
    /// declaration AND for a `chan c` field inside a `typedef` body (§3.6) — so it is
    /// independent of how many struct instances later materialize the queue.
    fn count_chan_init(&mut self, ci: &spin_ast::ChanInit) {
        if const_eval(&ci.len).unwrap_or(0) as i32 != 0 {
            self.u_async += 1;
        } else {
            self.u_sync += 1;
        }
        self.mpars = self.mpars.max(self.msg_fields(&ci.msg).0.len() as i32);
    }

    /// Expand a channel message list into (per-slot type codes, per-slot mtype list).
    /// A builtin's type code IS its width tag; a user (struct) message field expands
    /// into its scalar leaf type codes — C's `qmake` runs the list through
    /// `expand`/`Cnt_flds` so the queue holds one slot per leaf (structs.c:576/531),
    /// e.g. `of { m }` for `m{bool;int;chan}` -> [bit,int,uchar]. The parallel mtype
    /// list carries `Some(list)` for a typed `mtype:list` field, `None` otherwise
    /// (struct message leaves default to `None`).
    fn msg_fields(&self, msg: &[spin_ast::TypeSpec]) -> (Vec<i32>, Vec<Option<String>>) {
        let mut fields: Vec<i32> = Vec::new();
        let mut mtp: Vec<Option<String>> = Vec::new();
        for t in msg {
            match t {
                spin_ast::TypeSpec::Builtin { code, subtype } => {
                    fields.push(*code);
                    mtp.push(if *code == MTYPE {
                        subtype.clone()
                    } else {
                        None
                    });
                }
                spin_ast::TypeSpec::User(name) => {
                    let before = fields.len();
                    self.struct_leaf_codes(name, &mut fields);
                    mtp.resize(before, None);
                    mtp.resize(fields.len(), None);
                }
            }
        }
        (fields, mtp)
    }

    /// SYNC/ASYNC + `Mpars` for every `chan` field declared inside a `typedef` body
    /// (§3.6). C's `ch_init` fires when the typedef is parsed, once per field, whether
    /// or not the type is ever instantiated (verified: an uninstantiated typedef chan
    /// field still bumps `ASYNC`/`Mpars`). A nested struct field points at another
    /// typedef whose own fields are counted separately, so this scans only *direct*
    /// chan fields of each `StructDef`.
    fn count_typedef_chans(&mut self) {
        let inits: Vec<spin_ast::ChanInit> = self
            .structs
            .iter()
            .flat_map(|sd| sd.fields.iter())
            .filter_map(|fld| fld.chan_init.clone())
            .collect();
        for ci in &inits {
            self.count_chan_init(ci);
        }
    }

    /// Register a per-instance queue (`ChanFacts`) for each *initialized* `chan` field
    /// reachable from struct variables in declaration `d` (§3.6/§3.13). Each instance is
    /// a distinct queue (`ini_struct`/`cpnn`, structs.c:342) keyed by its full field path
    /// (`foo.c`, `foo.inner.c`). A struct ARRAY (`T foo[N]`) contributes one queue set
    /// per element (`foo[0].c`, `foo[1].c`, …), in element order — matching C's
    /// `ini_struct` per-element `for` loop (structs.c:313) that the INIV/LOGV/dump
    /// walkers replay with their `ix = 0..nel` loops.
    fn scan_decl_struct_chans(&mut self, d: &spin_ast::Decl, context: Option<&str>) {
        let spin_ast::TypeSpec::User(tyname) = &d.typ else {
            return;
        };
        for v in &d.vars {
            if v.array.is_some() {
                let nel = v.array.as_deref().and_then(const_eval).unwrap_or(1).max(1) as i32;
                for ix in 0..nel {
                    self.push_struct_chan_queues(tyname, &format!("{}[{ix}]", v.name), context);
                }
            } else {
                self.push_struct_chan_queues(tyname, &v.name, context);
            }
        }
    }

    /// Recurse typedef `tyname`'s fields (at instance path `path`) pushing a queue for
    /// each initialized chan field, in typedef declaration order — the order C's
    /// `walk_struct`/`do_init` (structs.c:435) materializes them during INIV emission.
    fn push_struct_chan_queues(&mut self, tyname: &str, path: &str, context: Option<&str>) {
        let Some(sd) = self.structs.iter().find(|s| s.name == tyname).cloned() else {
            return;
        };
        for fld in &sd.fields {
            let full = format!("{path}.{}", fld.name);
            if fld.type_code == STRUCT {
                if let Some(ut) = &fld.user_type {
                    // A nested struct-ARRAY field (`In inr[2]`) materializes one instance
                    // per element, in element order (C's `ini_struct` for-i, structs.c:313).
                    // Queue ids follow this WALK order (declaration order, depth-first,
                    // array-expanded — matching `do_var` INIV's `addqueue` sequence, unlike
                    // the two-phase Nid), so a plain per-element recursion is correct here.
                    if fld.nel > 1 || fld.is_array {
                        for ix in 0..fld.nel {
                            self.push_struct_chan_queues(ut, &format!("{full}[{ix}]"), context);
                        }
                    } else {
                        self.push_struct_chan_queues(ut, &full, context);
                    }
                }
            } else if let Some(ci) = &fld.chan_init {
                let nslots = const_eval(&ci.len).unwrap_or(0) as i32;
                let (fields, mtp) = self.msg_fields(&ci.msg);
                // A chan-ARRAY field (`chan c[N] = …`) is N distinct queues at consecutive
                // qids (`do_var` INIV loops `nel`, pangen1.c:925), like a top-level
                // `chan c[N]`. `is_array` marks them so the `Q{qid}` list counts all N.
                let is_array = fld.is_array || fld.nel > 1;
                for _ in 0..fld.nel.max(1) {
                    self.chans.push(ChanFacts {
                        nslots,
                        fields: fields.clone(),
                        mtp: mtp.clone(),
                        name: full.clone(),
                        context: context.map(String::from),
                        is_array,
                    });
                }
            }
        }
    }

    /// Append the scalar leaf type codes of struct type `name`, in declaration order
    /// (`Cnt_flds`/`qmake` expansion, structs.c:531). A nested struct recurses; a
    /// scalar array field contributes one code per element (`Cnt_flds` counts `nel`).
    fn struct_leaf_codes(&self, name: &str, out: &mut Vec<i32>) {
        let Some(sd) = self.structs.iter().find(|s| s.name == name) else {
            return;
        };
        for fld in &sd.fields {
            if let Some(ut) = &fld.user_type {
                self.struct_leaf_codes(ut, out);
            } else {
                let n = if fld.is_array || fld.nel > 1 {
                    fld.nel
                } else {
                    1
                };
                for _ in 0..n {
                    out.push(fld.type_code);
                }
            }
        }
    }

    /// Walk a sequence's steps for channel declarations, recursing into nested
    /// compound statements (if/do/atomic/d_step/{}/unless/for/label bodies).
    fn scan_seq_chans(&mut self, seq: &Sequence, context: Option<&str>) {
        use spin_ast::{StepKind, Stmt};
        for step in &seq.0 {
            match &step.kind {
                StepKind::Decl(d) => {
                    // Locals: `dolocal` INIV is pure declaration order (pangen1.c:568),
                    // so a struct var's chan-field queues interleave with plain chan
                    // decls at their source position. A decl is homogeneous (all-chan or
                    // all-struct), so exactly one of these produces queues.
                    self.scan_decl_chans(d, context);
                    self.scan_decl_struct_chans(d, context);
                }
                StepKind::Stmt(s) => match s {
                    Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
                        opts.iter().for_each(|o| self.scan_seq_chans(o, context))
                    }
                    Stmt::Atomic(b, ..) | Stmt::DStep(b, ..) | Stmt::Block(b, ..) => {
                        self.scan_seq_chans(b, context)
                    }
                    Stmt::Unless { body, escape } => {
                        self.scan_seq_chans_stmt(body, context);
                        self.scan_seq_chans_stmt(escape, context);
                    }
                    Stmt::For { body, .. } => self.scan_seq_chans(body, context),
                    Stmt::Label { body: Some(b), .. } => self.scan_seq_chans_stmt(b, context),
                    _ => {}
                },
                StepKind::Xu { .. } => {}
            }
        }
    }

    /// A single statement that may itself contain channel decls (the `unless`/label
    /// operands are statements, not sequences).
    fn scan_seq_chans_stmt(&mut self, s: &spin_ast::Stmt, context: Option<&str>) {
        use spin_ast::Stmt;
        match s {
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
                opts.iter().for_each(|o| self.scan_seq_chans(o, context))
            }
            Stmt::Atomic(b, ..) | Stmt::DStep(b, ..) | Stmt::Block(b, ..) => {
                self.scan_seq_chans(b, context)
            }
            // Mirror `scan_seq_chans`'s Unless/For arms (missing here — the sequence-
            // and statement-level walkers must agree, else a channel declared inside a
            // nested unless/for body is missed). Byte-identical on the corpus (no model
            // nests a chan decl this way); folded in with the E.1 channel-fact work.
            Stmt::Unless { body, escape } => {
                self.scan_seq_chans_stmt(body, context);
                self.scan_seq_chans_stmt(escape, context);
            }
            Stmt::For { body, .. } => self.scan_seq_chans(body, context),
            Stmt::Label { body: Some(b), .. } => self.scan_seq_chans_stmt(b, context),
            _ => {}
        }
    }

    /// Record a never/ltl claim at process index `tn`. `claimnr` keeps the *last*
    /// claim (claimproc is reassigned per claim in `spin.y:219`).
    fn note_claim(&mut self, tn: i32) {
        self.has_claim = true;
        self.nclaims += 1;
        self.claimnr = tn;
    }

    /// Collect every embedded-C code entry: global `c_code`/`c_decl` fragments
    /// (`Unit::CFrag`) and `c_code` statements inside process bodies (`Stmt::CCode`).
    /// A statement is local (context ≠ 0), so it only appears in `code_lookup[]`,
    /// never plunked. Order does not matter — consumers sort by `num` (parse order).
    fn collect_c_codes(&mut self, program: &Program) {
        for u in &program.0 {
            match u {
                Unit::CFrag(c) => self.c_codes.push(mk_c_code(
                    &c.name,
                    &c.body,
                    c.kind == spin_ast::CFragKind::Decl,
                    true,
                )),
                Unit::Proc(p) => self.push_body_c_codes(&p.body),
                Unit::Init(i) => self.push_body_c_codes(&i.body),
                Unit::Never(n) => self.push_body_c_codes(&n.body),
                Unit::Trace(t) => self.push_body_c_codes(&t.body),
                _ => {}
            }
        }
    }

    /// Push the local `CODE_FRAG`s of one process body: `c_code` statements
    /// (`Stmt::CCode`) and `c_expr` expressions (`Expr::CExpr`, wherever they appear
    /// — guards, rhs, if-options, …).
    fn push_body_c_codes(&mut self, seq: &Sequence) {
        let mut found = Vec::new();
        seq_visit_stmts(seq, &mut |s| {
            if let Stmt::CCode { name, body, .. } = s {
                found.push(mk_c_code(name, body, false, false));
            }
        });
        seq_visit(seq, &mut |e| {
            if let Expr::CExpr { name, body, .. } = e {
                found.push(mk_c_code(name, body, false, false));
            }
        });
        self.c_codes.extend(found);
    }

    /// Visit a process body, accumulating run/timeout/enabled flags. `countable`
    /// is false for claim bodies, whose timeouts are charged to `Ntimeouts` (NTIM)
    /// rather than `Etimeouts` (ETIM) -- see [`ModelFacts::commit`].
    /// `provided` is the proctype's `provided(expr)` clause, whose expression C also
    /// feature-scans at parse time (a remote ref / `enabled` there counts identically).
    fn scan_body(&mut self, body: &Sequence, countable: bool, provided: Option<&Expr>) {
        let mut c = ParseCounts::default();
        seq_visit(body, &mut |e| c.expr(e));
        if let Some(pe) = provided {
            crate::walk::expr_visit(pe, &mut |e| c.expr(e));
        }
        seq_visit_stmts(body, &mut |s| c.stmt(s));
        self.commit(c, countable);
    }

    /// Feature-scan one `ltl name { f }` FORMULA — C's third entry into the same
    /// grammar. `ltl_body: '{' full_expr OS '}'` (spin.y:207) parses `f` with the
    /// production a guard uses, so `nn()` and the grammar actions fire over it exactly
    /// as they do over a process body, once per occurrence.
    ///
    /// `countable` is true: the formula is parsed at file scope, where `context` is 0,
    /// and `nn()` returns at `if (!context) return n;` (main.c:1364) BEFORE the
    /// `context->name == claimproc` arm — so a formula `timeout` stays charged to
    /// `Etimeouts`, a formula `np_` does not hit `nn()`'s "using np_ outside never
    /// claim" fatal, and `enabled()`/`pc_value()` raise no warning (main.c:1406-1412).
    ///
    /// A formula that does not parse contributes nothing. That is not a silent loss:
    /// `claims::lower_ltl` renders from the same parse, so a formula the port cannot
    /// parse produces no claim either, and the model already diverges structurally.
    fn scan_formula(&mut self, formula: &str, proctypes: &[String]) {
        let Ok(tree) = spin_parser::parse_ltl_seeded(formula, proctypes) else {
            return;
        };
        let mut c = ParseCounts::default();
        crate::walk::ltl_visit(&tree, &mut |e| c.expr(e));
        self.commit(c, true);
    }

    /// Replay C's SECOND `yyparse()` — the one over `_spin_nvr.tmp` (`main.c:1164-1177`)
    /// — across the never claims `claims::lower_ltl` generated from the `ltl` units.
    ///
    /// C re-reads the generated claim text through the same lexer and parser as the
    /// model, so every parse-time counter fires again over the claim BODY: `Etimeouts`
    /// in `nn()` (main.c:1362, moved to `Ntimeouts` by the `claimproc` arm at :1382),
    /// `has_enabled`/`has_priority`/`has_np`/`has_pcvalue` in the grammar (spin.y:680,
    /// :841, :842, :861, :864, :876), `has_last`/`_priority` in the lexer
    /// (spinlex.c:1846/1849), and `has_remote`/`has_remvar` in `rem_lab`/`rem_var`
    /// (main.c:1423/1447). [`ModelFacts::analyze`] models the first parse only.
    ///
    /// `generated` must hold ONLY those claims — the units `lower_ltl` appended. A
    /// user's own `never { }` was in the model file, so `analyze` already counted it;
    /// re-scanning the whole lowered program would count every source body twice.
    ///
    /// NOT re-applied here: `rem_var`'s `dataflow = 0; merger = 0` (main.c:1449-1450),
    /// which `analyze` folds in at the end of the first parse. The second parse cannot
    /// contribute a `has_remvar` the first did not — `lower_ltl` only emits a claim for
    /// a formula that PARSED, and a formula holding `P[i]:v` sets the flag in
    /// [`ModelFacts::scan_formula`] first.
    pub(crate) fn rescan_claims(&mut self, generated: &[Unit]) {
        for u in generated {
            if let Unit::Never(n) = u {
                self.scan_body(&n.body, false, None);
            }
        }
    }

    /// Fold one grammar pass's [`ParseCounts`] into the model totals. `countable` is
    /// false only for a claim body: a `timeout` MOVES from `Etimeouts` to `Ntimeouts`
    /// there. `nn()` bumps `Etimeouts` for every timeout it builds (main.c:1362); the
    /// `context->name == claimproc` arm then undoes that and charges the claim counter
    /// instead -- `case TIMEOUT: ... Ntimeouts++; Etimeouts--;` (main.c:1382-1385). The
    /// port never charges `e_timeouts` for a claim body, so the move is exactly the
    /// `n_timeouts` bump; NTIM/ETIM are emitted from the two counters (pangen2.c:359-362).
    fn commit(&mut self, c: ParseCounts, countable: bool) {
        if c.run {
            self.runstmnts = true;
        }
        if c.en {
            self.has_enabled = true;
        }
        if c.remvar {
            self.has_remvar = true;
        }
        if c.io {
            self.has_io = true;
        }
        // C sets these to 1 on first occurrence (`has_sorted`/`has_random`, spin.y).
        if c.sorted {
            self.has_sorted = 1;
        }
        if c.random {
            self.has_random = 1;
        }
        self.has_priority += c.prio;
        self.has_last += c.last;
        self.has_pcvalue += c.pcval;
        self.has_np += c.np;
        self.has_remote += c.remote;
        self.has_unless += c.unless;
        self.has_badelse += c.badelse;
        if countable {
            self.e_timeouts += c.etim;
        } else {
            self.n_timeouts += c.etim;
        }
    }
}

/// What ONE pass of C's grammar over one body / `provided` clause / `ltl` formula
/// accumulates, before [`ModelFacts::commit`] folds it into the model totals. C keeps
/// these in globals that every `yyparse()` shares; the port splits them out per pass so
/// the claim-body `timeout` move (`countable`) has one place to happen, and so the three
/// entries into the grammar cannot drift apart.
#[derive(Default)]
struct ParseCounts {
    run: bool,
    etim: i32,
    en: bool,
    remote: i32,
    prio: i32,
    last: i32,
    pcval: i32,
    np: i32,
    remvar: bool,
    io: bool,
    sorted: bool,
    random: bool,
    unless: i32,
    badelse: i32,
}

impl ParseCounts {
    /// The expression-level counters (grammar actions on an `expr` production, plus the
    /// lexer's `_last`/`_priority` tokens).
    fn expr(&mut self, e: &Expr) {
        match e {
            // `run X() priority N` -> Opt_priority `has_priority++` (spin.y:876). The
            // bump is on the CLAUSE, not on its value: C reduces `Opt_priority` (and
            // counts) before the RUN action collapses absence and 0 into the same
            // `$$->val` (spin.y:837). So `run X() priority 0` counts. (B4)
            Expr::Run { priority, .. } => {
                self.run = true;
                if priority.is_some() {
                    self.prio += 1;
                }
            }
            Expr::Timeout => self.etim += 1,
            Expr::Enabled(_) => self.en = true,
            // `pc_value(e)` -> `has_pcvalue++` (spin.y:864), drives HAS_PCVALUE +
            // NOREDUCE (pangen2.c:399/405). `np_` -> `has_np++` (spin.y:861), drives
            // HAS_NP (pangen2.c:432). Counted per occurrence like C.
            Expr::PcValue(_) => self.pcval += 1,
            Expr::Nonprogress => self.np += 1,
            // `get_priority(x)` -> `has_priority++` (spin.y:842).
            Expr::GetPriority(_) => self.prio += 1,
            // an rvalue `_priority` reference -> `has_priority++` (spinlex.c:1849). The
            // *lvalue* `_priority` and the SET_P statement are counted separately by the
            // statement-level pass below (they are not `Expr::Var` rvalues here).
            Expr::Var(v) if v.name == "_priority" => self.prio += 1,
            // an rvalue `_last` reference -> `has_last++` (spinlex.c:1846), counted per
            // occurrence (C counts every lex). `_last` is read-only, so there is no lvalue
            // form to count at statement level.
            Expr::Var(v) if v.name == "_last" => self.last += 1,
            // `proc@label` remote-label ref -> has_remote++ (rem_lab, main.c:1423).
            Expr::RemoteLabel { .. } => self.remote += 1,
            // `proc[i]:var` remote-var ref -> has_remote++ AND has_remvar (rem_var,
            // main.c:1447-1448). has_remvar also flips off merger + dead-var dataflow
            // (main.c:1449-1450) — see [`crate::fsm::MergeFacts::analyse`].
            Expr::RemoteVar { .. } => {
                self.remote += 1;
                self.remvar = true;
            }
            // a poll expression `ch?[…]` is channel I/O (spin.y:844/848); the random
            // `ch??[…]` form sets `has_random` (spin.y:850).
            Expr::Recv { random: r, .. } => {
                self.io = true;
                self.random |= *r;
            }
            _ => {}
        }
    }

    /// Statement-level parse-time counters the expression visitor cannot see: the SET_P
    /// statement (spin.y:680 `has_priority++`) and an *lvalue* `_priority` (`_priority =
    /// e`, spinlex.c:1849 counts the token — the rvalue refs go through [`Self::expr`]).
    fn stmt(&mut self, s: &Stmt) {
        match s {
            Stmt::SetPriority(..) => self.prio += 1,
            Stmt::Assign(lhs, _) if lhs.name == "_priority" => self.prio += 1,
            Stmt::Incr(v) | Stmt::Decr(v) if v.name == "_priority" => self.prio += 1,
            // a send/recv statement is channel I/O (spin.y:589/594/688/706). A `!!`
            // sorted send sets `has_sorted` (spin.y:708); a `??` random receive (incl.
            // the `??<…>` poll statement) sets `has_random` (spin.y:690/702).
            Stmt::Send { sorted: s, .. } => {
                self.io = true;
                self.sorted |= *s;
            }
            Stmt::Recv { random: r, .. } => {
                self.io = true;
                self.random |= *r;
            }
            // Each `unless` statement -> has_unless++ (do_unless, flow.c:235). C uses
            // the total count as the `escp[HAS_UNLESS]` array size (pangen2.c:395), a
            // safe upper bound on the escapes any one element can carry (nested unless).
            Stmt::Unless { .. } => self.unless += 1,
            // A "bad else" (`if_seq`, flow.c:424): an if/do with an `else` option AND a
            // non-else option whose GUARD references a channel (send/recv/full/…) →
            // has_badelse++ (drives HAS_BADELSE + NOREDUCE). Counted per if/do.
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) if opts_are_bad_else(opts) => self.badelse += 1,
            _ => {}
        }
    }
}

/// A "bad else" if/do (`if_seq`, flow.c:424): it has an `else` option AND some other
/// option's GUARD (its first statement) references a channel (`stmt_has_chanref`). The
/// guard is the option's first statement (C: `z->this->frst->n`); a `Decl`-first option
/// has no guard statement and contributes nothing.
fn opts_are_bad_else(opts: &[Sequence]) -> bool {
    fn first_stmt(seq: &Sequence) -> Option<&Stmt> {
        seq.0.first().and_then(|step| match &step.kind {
            spin_ast::StepKind::Stmt(s) => Some(s),
            _ => None,
        })
    }
    let mut has_else = false;
    let mut ref_chans = false;
    for opt in opts {
        match first_stmt(opt) {
            Some(Stmt::Else) => has_else = true,
            Some(s) => ref_chans |= crate::walk::stmt_has_chanref(s),
            None => {}
        }
    }
    has_else && ref_chans
}

/// Evaluate a constant channel-length expression (cpp has already substituted
/// macros, so it is a literal or simple integer arithmetic). Returns `None` if it
/// is not a compile-time constant.
fn const_eval(e: &Expr) -> Option<i64> {
    use spin_ast::BinOp;
    match e {
        Expr::Const(v) => Some(*v),
        Expr::Bin(op, l, r) => {
            let (a, b) = (const_eval(l)?, const_eval(r)?);
            Some(match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div if b != 0 => a / b,
                BinOp::Mod if b != 0 => a % b,
                _ => return None,
            })
        }
        _ => None,
    }
}

/// Count `RemoteLabel`/`RemoteVar` refs in a parsed ltl formula tree, applying
/// `count_expr` to every propositional `Leaf`. Mirrors C walking the parsed formula.
fn count_ltl_refs(t: &spin_ast::Ltl, n: &mut i32, count_expr: &impl Fn(&Expr, &mut i32)) {
    match t {
        spin_ast::Ltl::Leaf(e) => count_expr(e, n),
        spin_ast::Ltl::Un(_, a) => count_ltl_refs(a, n, count_expr),
        spin_ast::Ltl::Bin(_, a, b) => {
            count_ltl_refs(a, n, count_expr);
            count_ltl_refs(b, n, count_expr);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T5.0 mechanism proof: `GenOpts::default()` reproduces the pre-Tier-5
    /// `merger`/`dataflow` expression exactly (`merger = !provided && !remvar`,
    /// `dataflow = !remvar`), and `m_loss` stays off. Covers all three force-off inputs
    /// of the AND: plain, `provided`, and remote-var. The refactor that threads the CLI
    /// base through `analyze` (§2.2) is a no-op on the default path.
    #[test]
    fn default_opts_reproduce_prior_merger_dataflow() {
        let d = crate::GenOpts::default();
        // A plain runnable model: no `provided`, no remote-var -> both on, no m_loss.
        let plain = spin_parser::parse_program("active proctype P() { skip }\n").expect("parse");
        let f = ModelFacts::analyze(&plain, &d);
        assert!(f.merger && f.dataflow && !f.m_loss && !f.has_provided);
        // A `provided` clause forces merger off but leaves dataflow on (main.c:1189-1190).
        let prov = spin_parser::parse_program("active proctype P() provided (1) { skip }\n")
            .expect("parse");
        let f = ModelFacts::analyze(&prov, &d);
        assert!(f.has_provided && !f.merger && f.dataflow);
        // A remote-var ref (`Q[0]:x`) forces BOTH merger and dataflow off (main.c:1449-1450).
        let remvar = spin_parser::parse_program(
            "proctype Q() { int x }\nactive proctype P() { int y; y = Q[0]:x }\n",
        )
        .expect("parse");
        let f = ModelFacts::analyze(&remvar, &d);
        assert!(f.has_remvar && !f.merger && !f.dataflow);
    }

    #[test]
    fn empty_program_has_no_processes_and_merger_on() {
        let f = ModelFacts::analyze(
            &Program(
                Vec::new(),
                Default::default(),
                Vec::new(),
                Vec::new(),
                Default::default(),
                Vec::new(),
                Vec::new(),
                0,
            ),
            &crate::GenOpts::default(),
        );
        assert_eq!(f.nr_rdy, 0);
        assert!(!f.runstmnts);
        assert!(f.merger);
        assert!(!f.has_ltl);
    }

    /// `has_priority` counts each `run X() priority N` (Opt_priority, spin.y:876) —
    /// e.g. priorities.pml's four runs -> `#define HAS_PRIORITY 4`. A bare `run`
    /// (priority 0) does not bump it.
    #[test]
    fn has_priority_counts_run_priorities() {
        let src = "proctype A() { skip }\n\
                   init {\n  run A() priority 1;\n  run A() priority 2;\n  run A()\n}\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let f = ModelFacts::analyze(&prog, &crate::GenOpts::default());
        assert_eq!(f.has_priority, 2); // two `priority N` runs; the bare run does not count
    }

    // A channel array `chan c[N] = [L] of {...}` is N queues (qmake per element), so
    // `chans` gets N entries (=> NQS N), but `u_async`/`u_sync` count the single
    // declaration (SYNC/ASYNC +1). Verified against sort.pml (N=7 -> NQS 7, ASYNC 1).
    #[test]
    fn chan_array_expands_to_n_queues() {
        let src = "chan q[3] = [1] of {byte};\nchan r = [2] of {int};\ninit { skip }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let f = ModelFacts::analyze(&prog, &crate::GenOpts::default());
        // 3 (array q) + 1 (scalar r) = 4 queues.
        assert_eq!(f.chans.len(), 4, "array q[3] -> 3 queues + r -> 1");
        // declarations: two async ch_inits -> ASYNC 2 (not 4).
        assert_eq!(f.u_async, 2, "two async declarations");
        assert_eq!(f.u_sync, 0);
        // each q slot has 1-slot buffer + a byte field; r has 2 slots + int.
        assert_eq!(f.chans[0].nslots, 1);
        assert_eq!(f.chans[3].nslots, 2);
    }

    // Review fix #7 (codex): cross-scope qid order — C assigns LOCAL channel qids first,
    // in `ready` (reverse proctype-declaration) order, then GLOBAL qids in declaration
    // order (mesg.c qmake). Distinct nslots tag each queue. Verified vs ./Src/spin -a:
    // init/P2/P1 locals get qid 1/2/3, the global qid 4. `chans` is in qid order.
    #[test]
    fn cross_scope_qid_order_locals_first() {
        let src = "chan G = [2] of { int };\n\
                   proctype P1() { chan L1 = [3] of { int }; L1!1; G!1 }\n\
                   proctype P2() { chan L2 = [4] of { int }; L2!1 }\n\
                   init { chan LI = [5] of { int }; LI!1; run P1(); run P2() }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let f = ModelFacts::analyze(&prog, &crate::GenOpts::default());
        // qid = index+1: LI([5],init) L2([4],P2) L1([3],P1) G([2],global).
        let sizes: Vec<i32> = f.chans.iter().map(|c| c.nslots).collect();
        assert_eq!(
            sizes,
            vec![5, 4, 3, 2],
            "locals reverse-decl first, global last"
        );
    }
}
