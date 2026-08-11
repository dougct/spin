//! Stage E — the transition-table walker: pan.t (`settr` topology), pan.m
//! (forward `putstmnt`), pan.b (backward `undostmnt`). Ported from `gensrc`'s
//! prologue (`Src/pangen2.c:517-600`), the `putproc`/`put_seq`/`put_el`/
//! `case_cache` walk (967-2089), and `tm_predef_np`/`tt_predef_np` (165-195) +
//! the `Tail` template.
//!
//! These three files share the `uniq` case counter and the per-element `Seqno`
//! (plan D3), so one walk emits all three. Coverage grows one statement kind at a
//! time; the walker **bails to empty** (emitting nothing) on any element kind it
//! cannot yet render (see [`node_supported`]), so unfinished models stay at their
//! `FLOOR_PAN_*` and never panic.
//!
//! **Supported (byte-exact) today:** leaf statements (`printf`, `'c'` guards incl.
//! `run`, `ASGN`/`incr`/`decr`, `assert` → `spin_assert(...)`) and the `@` end
//! state; **local-var `(cond) -> stmt` merge chains** (the FSM merger via
//! [`crate::fsm`]: `merge`/`dead` drive `case_cache`'s merge loop, `doforward`'s
//! dead-var resets, and `lastfirst`/`dobackward`); the **generic-case routing**
//! (`else`, a `'c'` skip/true `(1)` guard, and the `.`/`do`-break/`goto`/`break`
//! control elements via the predefined moves 1/2 — see [`generic_casenr`]); the
//! `_pid`/`_p`/`_priority` predef locals; **`if`/`do` branches** (recursive
//! [`Walk::put_seq`] + multi-edge [`Walk::put_branch`] + `huntele` + `DONE`);
//! **async channel send** (`ch!val` → `q_full`/`qsend`/`unsend`) and the **full async
//! receive** (`ch?…` → `q_len`/`qrecv`/`unrecv`: store vars, const/eval *match* fields,
//! and the `_` sink); the **channel poll expression** `ch?[args]` / `ch??[args]`
//! (8.E11, C's `'R'` node — the guard/boolean form, distinct from the recv
//! statement); and **atomic / `{…}` blocks** ([`Walk::put_sub`]).
//!
//! d_step (`crate::dstep` `putcode`, W9), all recv modes (normal / non-destructive
//! `?<…>` / *random* `??`, [`stmt_supported`]'s `Stmt::Recv`), `unless` (W9), and
//! `return e` inside an inline-as-r-value (rewritten to `x = e` at parse time, A3) are
//! now handled. **Still gated (bail):** whole-STRUCT send/recv args (need C's parse-time
//! field expansion — bailed at the *model* level by [`seq_has_struct_chan_arg`]).
//!
//! Rendezvous (`u_sync`) send/recv now emit the full `boq` handshake (8.E10), so
//! rendezvous models match pan.t/pan.b/pan.m; only models with other unported
//! features (remote refs, mtype-const-by-value, …) still emit-but-diverge on pan.m.

use std::cell::RefCell;
use std::collections::HashMap;

use spin_ast::{Expr, Program, RecvArg, Stmt, VarRef};
use spin_flow::{BranchKind, ElId, ElNode, FlowGraph, SeqId, SeqKind, ATOM, D_ATOM, L_ATOM};

/// `RATHERSMALL` (spin.h:253): the status bit `find_min` (guided.c:79) sets on every
/// reachable element while it computes each proctype's `minseq` (`#define minseq%d`,
/// pangen2.c:999). That header emission runs *before* the transition-table walk, so by
/// the time `scan_seq` prints its mark-down every element in the proc already carries it.
const RATHERSMALL: u32 = 512;
/// `CHECK3` (spin.h:232): the "atomic jump check" bit `seq_has_el` (pangen2.c:2190) ORs
/// onto each element it walks (persisting, never cleared) as it probes whether a `goto`'s
/// target is internal to the atomic. A `goto` that escapes has been walked (so tagged)
/// by the time its failing `seq_has_el` returns and the mark-down prints.
const CHECK3: u32 = 256;
use spin_sym::{SymbolTable, STRUCT};

use crate::emit::{ntimes, Buffers};
use crate::facts::ModelFacts;
use crate::fsm::{DeadVar, MergeFacts};
use crate::globals::{self, ProcMeta};
use crate::putstmnt::{ept_pair, CaseBackup, PutCtx};
use crate::templates::TAIL;

/// Per-element data the guided-trail simulator ([`spin_sim`], `-t`) needs to replay a
/// `.trail` without re-running the whole generator: the statement-merge linkage and
/// whether the model embeds C code.
#[derive(Debug, Clone)]
pub struct TrailInfo {
    /// `(e->merge, e->merge_start)` per [`ElId`] (indexed by position in
    /// `flow.els`) — the seqno the replay's `keepgoing` loop huntele's toward
    /// (`match_trail`, guided.c:349-351). All-zero when the model does not merge.
    pub merge: Vec<(i32, i32)>,
    /// `has_code` (pangen2.c:58): the spec contains embedded C — `match_trail` prints
    /// the "statements will not be executed" warning (guided.c:128-137).
    pub has_code: bool,
}

/// Whether the model embeds C code (`has_code`, pangen2.c:58 — any `c_code`/`c_expr`/
/// `c_decl`/`c_state`/`c_track`). The simulator ([`spin_sim`], both `-n` and `-t`) uses
/// it to print the "c_code fragments remain uninterpreted" warning (sched.c:637), since
/// embedded C is NOT executed in a `spin` simulation. Delegates to [`ModelFacts`] so the
/// value is identical to the generator's.
pub fn model_has_code(program: &Program) -> bool {
    ModelFacts::analyze(program, &crate::opts::GenOpts::default()).has_code
}

/// Compute the [`TrailInfo`] for guided-trail replay — the port of C's `match_trail`
/// → `ana_src(0, 1)` (guided.c:212), which recomputes the statement-merge linkage on
/// replay. Runs `MergeFacts` with `merger=1, dataflow=0` (the exact arguments
/// guided.c passes) over the SAME `flow` the simulator drives, so the returned
/// `merge`/`merge_start` are indexed by the simulator's `ElId`. The model force-offs
/// (`provided`/remote-var ref) are honored inside `MergeFacts` — a proc that never
/// merges yields all-zero linkage, which matches a trail that carries no `-4` record.
pub fn trail_info(program: &Program, flow: &FlowGraph, sym: &SymbolTable) -> TrailInfo {
    // `ModelFacts` supplies `u_sync` (rendezvous eligibility) + `has_code`/`deadvar`
    // for `ProcMeta`. Default `GenOpts` = the flags `spin -t` runs with.
    let facts = ModelFacts::analyze(program, &crate::opts::GenOpts::default());
    let check2 = collect_check2(program, flow);
    let meta = ProcMeta::build(
        program,
        flow,
        sym,
        facts.has_code,
        facts.deadvar && facts.separate == 0,
    );
    // `ana_src(0, 1)`: dataflow=0 (guided.c passes 0 — replay does not dead-reset),
    // merger=1. The merge linkage is populated by the merger pass regardless of the
    // dataflow flag, so only `merge`/`merge_start` are read below.
    let merge = MergeFacts::analyze(flow, sym, &meta, true, false, facts.u_sync, &check2);
    let links = (0..flow.els.len())
        .map(|eid| {
            let f = merge.get(eid);
            (f.merge, f.merge_start)
        })
        .collect();
    TrailInfo {
        merge: links,
        has_code: facts.has_code,
    }
}

/// Emit pan.t/pan.m/pan.b for the model, or leave them empty if any element kind
/// is not yet supported. Returns the final `uniq` (the post-walk transition-case
/// counter, `3 + #transitions`) so the caller can emit pan.h's `_T5`/`_T2` (H6a);
/// `None` when the walk bailed on an unsupported kind (no reliable count, so no H6a).
pub fn emit_tables(
    b: &mut Buffers,
    facts: &ModelFacts,
    syms: &SymbolTable,
    program: &Program,
) -> Option<i32> {
    let mut g = spin_flow::build(program);
    if !g.els.iter().all(|e| node_supported(&e.node)) {
        return None; // unsupported kind -> leave pan.t/m/b empty (no regression)
    }
    // A STRUCT-typed send/recv argument (`ch!structvar` / `ch?structvar`) is expanded
    // to one arg per scalar leaf by [`crate::structexp`] before flow build (C's
    // `Expand_Ok`/`mk_explicit`, spin.y:588/structs.c:576) — `ch!foo` becomes
    // `ch!foo.b,foo.i,foo.c`. This gate is now a defensive fallback: if any struct arg
    // survived expansion (an unresolvable type, or a `trace` body — `spin_sym`/`structexp`
    // do not model trace locals), bail rather than emit a wrong field count
    // (`qsend`/`qrecv` arity, `q_flds`, `nr_bup`, undo). No corpus model reaches it.
    for p in &g.procs {
        if seq_has_struct_chan_arg(&g, syms, Some(&p.name), p.body) {
            return None;
        }
    }
    let check2 = collect_check2(program, &g);
    let badelse = collect_badelse(&g);
    // sym.c:676 also gates the deadvar auto-hide on `!separate`.
    let meta = ProcMeta::build(
        program,
        &g,
        syms,
        facts.has_code,
        facts.deadvar && facts.separate == 0,
    );
    // `meta` feeds `has_global`'s `proc_is_safe` for `run` targets, used by both the
    // merge analysis and the settr `g` flag — build it before `analyze` so the two
    // agree (C runs `ana_src` with the same `has_global`, main.c:1188).
    let merge = MergeFacts::analyze(
        &g,
        syms,
        &meta,
        facts.merger,
        facts.dataflow,
        facts.u_sync,
        &check2,
    );
    // `patch_atomic` (pangen2.c:2091, called from put_sub): a `goto`/`break` leaving an
    // atomic chain becomes the atomicity BOUNDARY (L_ATOM). C runs it during codegen,
    // AFTER `ana_src`/the merge analysis (which must see the un-patched status), so it
    // lands here — after `MergeFacts::analyze`, before the walk reads status for the
    // settr marks + huntele. Codegen-only (the sim's flow is built separately).
    patch_atomic(&mut g);
    // `has_enabled || has_priority` gates the `if (TstOnly) return 1` guards a few
    // statement kinds emit before mutating state (pangen2.c, e.g. the ASGN T3).
    let tst_only = facts.has_enabled || facts.has_priority > 0;

    prologue(b, facts.nr_rdy, merge.merger, facts.separate);
    // The walk state: graph/merge facts + the shared `uniq` case counter (3 after the
    // predefined moves 0/1/2) + the `merge_mark` map (persists across elements).
    let mut walk = Walk {
        g: &g,
        merge: &merge,
        has_code: facts.has_code,
        m_loss: facts.m_loss,
        deadvar: facts.deadvar,
        marks: HashMap::new(),
        uniq: 3,
        tn: 0,
        det: false,
        is_claim: false,
        is_event: false,
        done: std::collections::HashSet::new(),
        check2,
        badelse,
        iglob_forced: std::collections::HashSet::new(),
        iglob: std::collections::HashSet::new(),
        dstep: crate::dstep::Dstep::new(&g),
        srcmap: crate::srcmap::SrcMap::default(),
        check3: RefCell::new(std::collections::HashSet::new()),
    };

    // C iterates the `ready` list (reverse declaration order); g.procs is in
    // declaration order, so walk it reversed. tn = the declaration index.
    for (tn, p) in g.procs.iter().enumerate().rev() {
        // `AllGlobal`: a `provided` clause makes every transition global-marked.
        let all_global = p.provided.is_some();
        let is_event = matches!(
            p.kind,
            spin_flow::ProcKind::ETrace | spin_flow::ProcKind::NTrace
        );
        let is_claim = matches!(p.kind, spin_flow::ProcKind::Never);
        // `-S1`: the claim proctype is compiled separately (pan_t.*); the model side
        // skips it entirely — no transitions to pan.t/m/b, no `uniq` (putproc's
        // separate==1 early return, pangen2.c:971-986). Its pan.h extern stubs come from
        // `panh::states`; the remaining procs shift down to the vacated case numbers.
        if facts.separate == 1 && is_claim {
            continue;
        }
        // `-S2` (claim side): the mirror — the walk emits ONLY the claim's tables; every
        // non-claim proc's `putproc` returns early (pangen2.c:987-991) after emitting its
        // `extern src_ln{tn}[]`/`loopstate{tn}` pan.h stubs (owned by `panh::states`), so
        // it contributes no transitions/`uniq`/source-map here.
        if facts.separate == 2 && !is_claim {
            continue;
        }
        let mut ctx = PutCtx::new(syms, tn as i32, Some(&p.name), tst_only, all_global, &meta)
            .with_chans(
                facts.mpars,
                facts.u_async,
                facts.u_sync,
                facts.rvopt,
                facts.m_loss,
            )
            .with_event(is_event)
            .with_claim(is_claim)
            .with_random(facts.has_random > 0)
            .with_separate(facts.separate);
        walk.tn = tn as i32;
        // `Det = p->det` (pangen2.c:969), set at the top of `putproc` for every
        // proctype — including the ones the `-S1`/`-S2` early returns above skip.
        walk.det = p.det;
        // `Walk::iglob` (C's `mark_seq` set) is accumulated inline during the walk —
        // `put_sub`/`put_dstep` mark each global-referencing atomic/d_step body as they
        // reach it (exactly C's `put_sub` timing, pangen2.c:1199-1202), so `check3`
        // accumulates in C's order and no separate precompute is needed. Reset per proc.
        walk.iglob.clear();
        walk.putproc(b, &mut ctx, p.body, &p.name, is_claim, is_event);
    }
    // Final transition count for pan.h `_T5`/`_T2` (C reads `uniq` here, after the
    // walk, before tm_predef_np's two `uniq++`s).
    let final_uniq = walk.uniq;

    // pan.c C7 post-loop (pangen2.c:614-630): the np_ `reached`/`loopstate`, then
    // `src_all[]`/`flref[]`, in `ready` (reverse-declaration) order. `-S2` emits only
    // the `extern` np_ `reached` (the model side owns the tables).
    let ready_tns: Vec<i32> = (0..g.procs.len() as i32).rev().collect();
    crate::srcmap::post_loop(&mut b.tc, &ready_tns, g.procs.len() as i32, facts.separate);

    // pan.c C7 (file order: right after the source-map): the `code_lookup[]` table
    // (gencodetable) + `Air[]`/`procname[]`/`btypes`/`Btypes[]` (genheader fd_tc). `-S2`
    // skips BOTH: `gencodetable` returns early (spinlex.c:240) and `genheader`'s `goto
    // here` (pangen1.c:80-82) jumps past the Air/procname/btypes emission.
    if facts.separate != 2 {
        crate::panc::code_lookup_and_air(&mut b.tc, &g, facts.nclaims, &facts.c_codes);
    }

    // post-loop: np_ demon (tm/tt_predef_np), switch/settable closes, Tail. The np_
    // demon is gated `separate != 1` (pangen2.c:645) — it lives on the claim side; under
    // `-S2` its forward move reads bare `o_pm`/`tau` (the `step_claim` params).
    if facts.separate != 1 {
        np_demon(b, facts.separate);
    }
    b.tt.extend_from_slice(b"}\n\n");
    b.tm.extend_from_slice(b"#undef rand\n\t}\n\n");
    b.tb.extend_from_slice(b"\t}\n\n");
    // `-S2`: no `Tail` template — pan_t.t ends at `set_claim`'s closing brace
    // (`ntimes(fd_tt, 0, 1, Tail)` is `separate != 2`, pangen2.c:655-656).
    if facts.separate != 2 {
        ntimes(&mut b.tt, 0, 1, TAIL);
    }

    // The `provided()` enabler at the pan.t tail (pangen1.c:289 `if (has_provided)`):
    // gated on an actual `provided` clause, NOT merely `merger==0` — a remote-var ref
    // also forces `merger=0` (main.c:1450) but must not emit this function. `-S2`
    // (claim side) skips it entirely: `genaddproc`'s `goto shortcut` (pangen1.c:257)
    // jumps past the `provided()` header, and the `separate == 2` early return
    // (pangen1.c:303) skips the footer — `provided()` belongs to the model side. (A
    // provided proctype + claim under `-S2` is a documented residual: C emits dangling
    // `put_pinit` provided cases with no enclosing function; the port emits none.)
    if facts.has_provided && facts.separate != 2 {
        emit_provided(b, &g, syms, &meta, tst_only, facts.separate);
    }
    Some(final_uniq)
}

/// `provided(int II, …)` (pangen1.c:289-308): one `case <tn>:` per proctype, in
/// `ready` (reverse-declaration) order. A proctype with a `provided (expr)` clause
/// emits `if (<expr>) return 1; break;`; one without emits a bare `return 1;`; the
/// `default` returns 1 (a claim). Emitted at the pan.t tail only for `has_provided`.
fn emit_provided(
    b: &mut Buffers,
    g: &FlowGraph,
    syms: &SymbolTable,
    meta: &ProcMeta,
    tst_only: bool,
    separate: u8,
) {
    b.tt.extend_from_slice(
        b"\nint\nprovided(int II, unsigned char ot, int tt, Trans *t)\n{\n\tswitch(ot) {\n",
    );
    for (tn, p) in g.procs.iter().enumerate().rev() {
        // `-S1`: put_pinit returns early for the claim (pangen1.c:1125-1130) BEFORE the
        // provided-case emission (pangen1.c:1156), so the claim gets no `provided()` case
        // on the model side — the `default: return 1` handles it.
        if separate == 1 && matches!(p.kind, spin_flow::ProcKind::Never) {
            continue;
        }
        b.tt.extend_from_slice(format!("\tcase {tn}: /* {} */\n\t\t", p.name).as_bytes());
        if let Some(prov) = &p.provided {
            let mut ctx = PutCtx::new(syms, tn as i32, Some(&p.name), tst_only, true, meta);
            b.tt.extend_from_slice(b"if (");
            ctx.expr(&mut b.tt, prov);
            b.tt.extend_from_slice(b")\n\t\t\t");
        }
        b.tt.extend_from_slice(b"return 1;\n");
        if p.provided.is_some() {
            b.tt.extend_from_slice(b"\t\tbreak;\n");
        }
    }
    b.tt.extend_from_slice(b"\tdefault: return 1; /* e.g., a claim */\n\t}\n\treturn 0;\n}\n");
}

/// `fix_dest` (flow.c:726/768): a `proc[i]@label` remote reference marks the target
/// label's element `CHECK2` ("treat as if global"). Collect those element ids so the
/// walker can emit the settr `Global_ref` (I_GLOB bit) for elements *at* or *entering*
/// a remotely-referenced state (pangen2.c:1890/2029/2062). References come from the
/// decomposed `RemoteLabelNum { proc, label }` nodes (C's `rem_lab` 'q'), which live in
/// the lowered claim/proctype guards; the label→element map is `ProcEntry::labels`.
///
/// A remote ref to an *accept/end/progress* label on a `goto` is handled correctly:
/// `spin-flow`'s `add_el` skip (flow.c:559) runs during flow build and turns that goto
/// into a labeled `(1)` skip, so by the time `fix_dest` would look, `l->e` is a skip
/// (not a goto) → C only marks it CHECK2, no remote split. The label→skip mapping here
/// then marks the right element (verified vs `./Src/spin -a`).
///
/// DEFERRED: a remote ref to a PLAIN (non-special) label on a `goto` still needs C's
/// `fix_dest` split (flow.c:750: a labeled skip + a NEW goto with a LATE `Unique`), which
/// spin-flow's remote-label branch approximates (skip-first, wrong seqno) — the p123
/// case, tracked separately. No corpus remote ref targets a plain goto label besides
/// p123, so this only mis-numbers p123 (already a known miss), never mis-emits elsewhere.
/// `patch_atomic` (pangen2.c:2091-2118): fix up `goto`/`break` elements that jump out
/// of (or between) atomic chains. A goto that is itself atomic (`ATOM|L_ATOM`) but whose
/// target is NOT atomic becomes the atomic BOUNDARY — C clears `ATOM` and sets `L_ATOM`,
/// so the leaf settr's `status&ATOM` mark reads 0 while the merge-chain "last step wins"
/// `status&(ATOM|L_ATOM)` mark reads `L_ATOM`. The bridge rule re-atomicises a goto whose
/// target IS atomic. Only atomic gotos are touched (non-atomic gotos have no `ATOM|L_ATOM`
/// bit), so a flat scan matches C's per-atomic-body recursion. Codegen-only (the sim's
/// flow is built separately), matching C running this in `put_sub` during `gensrc`.
fn patch_atomic(g: &mut FlowGraph) {
    for eid in 0..g.els.len() {
        let target = match &g.els[eid].node {
            ElNode::Goto {
                target: Some(t), ..
            } => *t,
            _ => continue,
        };
        let fstatus = g.els[eid].status;
        if fstatus & (ATOM | L_ATOM) == 0 {
            continue; // goto not inside an atomic chain
        }
        // (C also calls `cross_dsteps(f, g)` here, flow.c:87 — a fatal `jump into
        // d_step sequence` when a goto crosses a d_step boundary. That is an
        // invalid-input diagnostic, not a byte-for-byte concern; no corpus model has
        // such a jump, so it is not ported — codex review MINOR.)
        let gstatus = g.els[target].status;
        // goto atomic, target not atomic -> the goto ends the chain (L_ATOM boundary).
        if gstatus & (ATOM | L_ATOM) == 0 {
            g.els[eid].status &= !ATOM;
            g.els[eid].status |= L_ATOM;
        }
        // bridge atomics: a boundary goto whose target IS atomic stays inside the chain.
        if g.els[eid].status & L_ATOM != 0 && gstatus & (ATOM | L_ATOM) != 0 {
            g.els[eid].status &= !L_ATOM;
            g.els[eid].status |= ATOM;
        }
    }
}

fn collect_check2(program: &Program, g: &FlowGraph) -> std::collections::HashSet<ElId> {
    let mut refs: Vec<(String, String)> = Vec::new();
    let mut collect = |body: &spin_ast::Sequence| {
        crate::walk::seq_visit(body, &mut |e| {
            if let Expr::RemoteLabelNum { proc, label, .. } = e {
                refs.push((proc.clone(), label.clone()));
            }
        });
    };
    for u in &program.0 {
        // A remote ref can appear in ANY body-bearing unit — C's `rem_lab`/`fix_dest`
        // fire wherever the expression parses (proctype, init, trace, or the lowered
        // never claim). Scan them all (the same unit set `ModelFacts` counts over).
        match u {
            spin_ast::Unit::Proc(p) => collect(&p.body),
            spin_ast::Unit::Init(i) => collect(&i.body),
            spin_ast::Unit::Trace(t) => collect(&t.body),
            spin_ast::Unit::Never(nv) => collect(&nv.body),
            _ => {}
        }
    }
    // Inline call-site actuals (W20, M6, `program.3`): C's `rem_lab` marks the referenced
    // label globally (`c->type = LABEL`) at PARSE time even when the inline body ignores
    // the actual, so a `Q[0]@L` passed to an unused formal still makes Q's `L` a CHECK2
    // (Global_ref) state. These actuals are un-decomposed (`RemoteLabel`), disjoint from
    // the decomposed body refs above. The target label is caller-independent.
    for (_ctx, actuals) in &program.3 {
        for a in actuals {
            crate::walk::expr_visit(a, &mut |e| {
                if let Expr::RemoteLabel { proc, label, .. } = e {
                    refs.push((proc.clone(), label.clone()));
                }
            });
        }
    }
    let mut check2 = std::collections::HashSet::new();
    for (proc, label) in refs {
        if let Some(pe) = g.procs.iter().find(|pe| pe.name == proc) {
            if let Some(&elid) = pe.labels.get(&label) {
                check2.insert(elid);
            }
        }
    }
    check2
}

/// The `else` elements that are "bad else"es (`if_seq`, flow.c:424): an if/do with an
/// `else` option AND a non-else option whose guard (its first element) references a
/// channel (`stmt_has_chanref`). C sets such an else's `n->val = 1`, so `has_global(ELSE)`
/// (pangen2.c:2286) returns 1 and the else transition is Global-marked. Mirrors
/// [`crate::facts::ModelFacts`]'s `opts_are_bad_else` count on the flow graph.
fn collect_badelse(g: &FlowGraph) -> std::collections::HashSet<ElId> {
    let mut out = std::collections::HashSet::new();
    for e in &g.els {
        let ElNode::Branch { options, .. } = &e.node else {
            continue;
        };
        let mut else_el: Option<ElId> = None;
        let mut ref_chans = false;
        for &opt in options {
            let Some(frst) = g.seq(opt).frst else {
                continue;
            };
            match &g.el(frst).node {
                ElNode::Stmt(Stmt::Else) => else_el = Some(frst),
                ElNode::Stmt(s) => ref_chans |= crate::walk::stmt_has_chanref(s),
                _ => {}
            }
        }
        if ref_chans {
            if let Some(el) = else_el {
                out.insert(el);
            }
        }
    }
    out
}

/// Which element kinds the walker can emit byte-exactly: leaf statements whose every
/// sub-expression the renderer handles, the `@` end state, the `if`/`do` branch nodes
/// and their generic control elements (`.` join, `do` break-target, `goto`/`break`).
/// Unsupported leaf statements (see [`stmt_supported`]) still bail, keeping the
/// ratchet honest; all control-flow node kinds are now walked.
fn node_supported(node: &ElNode) -> bool {
    match node {
        ElNode::Stmt(s) => stmt_supported(s),
        ElNode::Stop | ElNode::Nop | ElNode::Break | ElNode::Goto { .. } => true,
        ElNode::Branch { .. } => true,
        // atomic/`{…}` blocks are walked via `put_sub`; d_step via `put_dstep`
        // (the `crate::dstep` `putcode`/`putCode` port). The inner elements self-gate
        // (they appear separately in `g.els`).
        ElNode::Seq { .. } => true,
        // `unless`: the walker recurses into `normal` (put_seq) and emits the escape
        // clauses via `put_escp`; the flow already attached the escapes (§3.4).
        ElNode::Unless { .. } => true,
    }
}

fn stmt_supported(s: &Stmt) -> bool {
    match s {
        Stmt::Expr(e) => expr_supported(e),
        // The lvalue's index/field sub-exprs are rendered too, so they must be
        // renderable as well (C6).
        Stmt::Assign(lhs, rhs) => varref_supported(lhs) && expr_supported(rhs),
        // `i++`/`i--` are rendered as `i = (i ± 1)`.
        Stmt::Incr(v) | Stmt::Decr(v) => varref_supported(v),
        Stmt::Print { args, .. } => args.iter().all(expr_supported),
        // printm renders its (mtype) expr as `printm(<arg>, "<list>"|0)`.
        Stmt::Printm(e) => expr_supported(e),
        // assert renders its expr (`spin_assert(...)`).
        Stmt::Assert(e) => expr_supported(e),
        // channel send: the chan ref and each message arg must be renderable.
        Stmt::Send { chan, args, .. } => varref_supported(chan) && args.iter().all(expr_supported),
        // channel recv (async `val == 0`, or a rendezvous `u_sync` recv): store vars,
        // const/eval *match* args, and the `_` sink — but no `??` random / `?<…>` poll
        // *statement* (`val != 0`), whose `Q_has`/`XX` backup is a separate path. (The
        // bracketed poll *expression* `ch?[…]` is C's `'R'` node, handled in
        // [`expr_supported`]/`putstmnt::expr` — 8.E11, not this recv-statement arm.) The
        // rendezvous boq handshake (pre-guard + release) is now emitted by the recv
        // renderer (8.E10), gated on `u_sync`, so rendezvous models match pan.m too.
        // A STRUCT-typed arg IS gated, but at the model level in [`emit_tables`]
        // (`seq_has_struct_chan_arg`) since it needs per-proctype symbol resolution.
        Stmt::Recv { chan, args, .. } => {
            // All recv modes are supported: normal (`ch?…`), non-destructive poll
            // (`ch?<…>`), and the random `??` recv/poll (the `Q_has` scan path, §3.2).
            varref_supported(chan)
                && args.iter().all(|a| match a {
                    spin_ast::RecvArg::Var(v) => varref_supported(v),
                    spin_ast::RecvArg::Const(e) | spin_ast::RecvArg::Eval(e) => expr_supported(e),
                    spin_ast::RecvArg::EvalList(es) => es.iter().all(expr_supported),
                })
        }
        // `else` is generic-routed (case 2). (`break`/`goto` statements are lowered
        // to `ElNode::Goto`, so they don't appear here.)
        Stmt::Else => true,
        // `set_priority(a, b)` (8.E9, C's SET_P): both args must be renderable.
        Stmt::SetPriority(a, b) => expr_supported(a) && expr_supported(b),
        // `c_code { ... }` embedded-C statement: rendered verbatim (§3.5), both outside
        // a `d_step` and inside one (the d_step walk emits the GenCode plunk form via
        // `crate::dstep`). Unconditionally supported.
        Stmt::CCode { .. } => true,
        // Other leaf kinds (send/recv, …) have no renderer arm yet; admitting one
        // would panic the walker (C1). Gate them out.
        _ => false,
    }
}

fn expr_supported(e: &Expr) -> bool {
    match e {
        // `CommaList` is a codegen'd inline array-init RHS (renders its first element).
        Expr::Const(_)
        | Expr::Mtype(_)
        | Expr::Timeout
        | Expr::Nonprogress
        | Expr::CommaList(_) => true,
        Expr::Var(v) => varref_supported(v),
        Expr::Bin(_, l, r) => expr_supported(l) && expr_supported(r),
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
            expr_supported(x)
        }
        Expr::Cond(c, t, f) => expr_supported(c) && expr_supported(t) && expr_supported(f),
        Expr::Run { args, .. } => args.iter().all(expr_supported),
        // `len(ch)` and channel-status probes (8.E12) render as q_len/q_full; the
        // channel ref must itself be renderable. The has_xu XUSAFE prefix (8.E12b) is
        // pan.m-only, so a has_xu model emits-but-diverges there (pan.t/pan.b match) —
        // not gated (see the `expr()` Len/Probe arm).
        Expr::Len(v) | Expr::Probe(_, v) => varref_supported(v),
        // Remote label ref, decomposed form (8.E13b): `proc[i]._p == <seqno>`. The
        // remote `_p` access needs its pid index renderable; the label-number is a
        // constant. The undecomposed `RemoteLabel` should not survive the pre-flow
        // decomposition pass — keep it gated as a safety net.
        Expr::RemotePc { index, .. } => index.as_deref().is_none_or(expr_supported),
        Expr::RemoteLabelNum { .. } => true,
        // Remote var ref `proc[i]:var[j]` (8.E13): its pid index and target array index
        // must both be renderable.
        Expr::RemoteVar {
            index, var_index, ..
        } => {
            index.as_deref().is_none_or(expr_supported)
                && var_index.as_deref().is_none_or(expr_supported)
        }
        // Channel poll `ch?[args]` / `ch??[args]` (8.E11), C's `'R'` node: the channel
        // ref and every match arg must be renderable (var stores, const/eval matches).
        Expr::Recv { chan, args, .. } => {
            varref_supported(chan)
                && args.iter().all(|a| match a {
                    spin_ast::RecvArg::Var(v) => varref_supported(v),
                    spin_ast::RecvArg::Const(e) | spin_ast::RecvArg::Eval(e) => expr_supported(e),
                    spin_ast::RecvArg::EvalList(es) => es.iter().all(expr_supported),
                })
        }
        // The undecomposed remote-label ref should not survive the pre-flow
        // decomposition pass — keep it gated as a safety net.
        Expr::RemoteLabel { .. } => false,
        // `Expr::Ltl` only occurs in a parsed `ltl {}` echo tree; a proctype body
        // (what this gate walks) never contains one. Gate it out as a safety net.
        Expr::Ltl(_) => false,
        // c_expr renders `( body )`; a precondition (`c_expr [p] { ... }`) emits the
        // `preruse` check in the guard (§3.5).
        Expr::CExpr { .. } => true,
    }
}

/// A varref is renderable iff its array index and struct field sub-references are
/// (the renderer walks the index through `expr()`, which would otherwise reach a
/// channel-op `unreachable!` — C6).
fn varref_supported(v: &VarRef) -> bool {
    v.index.as_deref().is_none_or(expr_supported) && v.field.as_deref().is_none_or(varref_supported)
}

/// The transition-table walk state (`Src/pangen2.c` global `Pid_nr` and the `uniq`
/// case counter, plus the per-element `merge_mark` map): the immutable per-model
/// graph/merge facts and the mutable counters threaded through the walk. Bundling
/// them (S2) drops the long argument lists and puts the `uniq`/`marks` mutation
/// points in one auditable place; `g`/`merge` are `&'a`, so reading them stays
/// independent of `&mut self`, and `b`/`ctx` are passed alongside as separate sinks.
struct Walk<'a> {
    g: &'a FlowGraph,
    merge: &'a MergeFacts,
    /// `has_code` (pangen2.c:58): any `c_code`/`c_expr`/`c_state`/`c_track` sets it
    /// model-wide. C gates the entire dead-variable reset loop on `deadvar &&
    /// !has_code` (pangen2.c:1537): embedded C may read any variable, so SPIN cannot
    /// prove liveness and disables the dead-var dataflow optimization everywhere.
    has_code: bool,
    /// `m_loss` (`-m`): a send appends `+delta_m; delta_m = 0` to its settr weight
    /// (pangen2.c:1826/1228) — the lost-message count feeds the transition weight. Off
    /// by default; set from `facts.m_loss`. (T5.2)
    m_loss: bool,
    /// `deadvar` (`-o2`): gates the local dead-variable RESET loop emission (`doforward`)
    /// on C's `deadvar && !has_code` (pangen2.c:1537). `-o1` (dataflow) instead empties
    /// the `dead` SET via `MergeFacts`; `-o2` skips the RESET even when the set is
    /// non-empty (the backup count is unchanged). On by default; from `facts.deadvar`. (T5.4b)
    deadvar: bool,
    /// `merge_mark`: incremented while emitting a merge chain, read when the
    /// merged-away step's own `case_cache` turns it into a stub (so it must persist
    /// across elements).
    marks: HashMap<ElId, i32>,
    /// `uniq`: the shared pan.m/pan.b `case` counter (3 after the predefined 0/1/2).
    uniq: i32,
    /// `Pid_nr`: the current proctype's declaration index (set per proctype).
    tn: i32,
    /// `Det = p->det` (pangen2.c:969): the current proctype was declared
    /// `D_proctype`. Every forward move it emits — except a bare `else` — is followed
    /// by the runtime non-determinism check (`doforward`, pangen2.c:1533-1536). Set
    /// per proctype, like `tn`/`is_claim`.
    det: bool,
    /// `pid_is_claim(Pid_nr)`: the current proctype is a never claim (N_CLAIM only,
    /// pangen2.c:136). Set per proctype; drives the per-state claim reporting block
    /// and suppresses `IfNotBlocked` (pangen2.c:1741/1757).
    is_claim: bool,
    /// `Pid_nr == eventmapnr`: the current proctype is the `trace`/`notrace` event
    /// monitor. Like a claim it heads with `/* CLAIM */` and suppresses the
    /// reporting block / `IfNotBlocked` (pangen2.c:1714/1741), but it is NOT
    /// `pid_is_claim`.
    is_event: bool,
    /// `e->status & DONE` (pangen2.c): elements emitted once. A `do` loop-back or a
    /// join reached from several branches must not re-emit; element ids are unique
    /// across proctypes, so one set spans the whole walk.
    done: std::collections::HashSet<ElId>,
    /// `fix_dest`'s CHECK2 set (flow.c:768): elements that are the target of a
    /// `proc[i]@label` remote reference. An element at (or resolving into) one of these
    /// states carries the settr `Global_ref` I_GLOB bit (pangen2.c:1890/2029/2062).
    check2: std::collections::HashSet<ElId>,
    /// "bad else" elements (`if_seq`, flow.c:424): an `else` combined with channel i/o in
    /// the same if/do. C sets `n->val = 1` so `has_global(ELSE)` returns 1 (pangen2.c:2286)
    /// — the else transition is Global-marked. Built by [`collect_badelse`].
    badelse: std::collections::HashSet<ElId>,
    /// Elements with a directly-forced I_GLOB that is NOT propagated to predecessors
    /// (unlike CHECK2). Set by `put_sub` for the first element of an atomic/block whose
    /// wrapper (or huntstart child) is CHECK2 (C's `s->frst->status |= I_GLOB`,
    /// pangen2.c:1260/1262) — that element's own settr is global, but an edge *into* it
    /// is not (that is the CHECK2 rule, kept separate).
    iglob_forced: std::collections::HashSet<ElId>,
    /// C's `mark_seq` (pangen2.c:2121) `I_GLOB` set: every element inside a
    /// global-referencing `atomic`/`d_step` body — the persistent per-element property
    /// C stores as a status bit, needed because a purely walk-time flag is
    /// emission-order-dependent and therefore wrong for an atomic-body element swept into
    /// an `unless` escape's `put_seq` walk (via nxt-chain sharing), or for an escape-clause
    /// leaf that would inherit the enclosing atomic's mark. Populated INLINE during the
    /// walk: `put_sub`/`put_dstep` call [`Walk::mark_seq_into`] on each global-referencing
    /// (`scan_seq`) body as they reach it — exactly C's `put_sub` timing
    /// (pangen2.c:1199-1202), so it is set before any inner element is emitted. The settr
    /// `Global_ref` reads this. `mark_seq` recurses into nested
    /// atomic/d_step/block bodies and branch/`unless` operands (`f->sub`) but NEVER an
    /// escape list (`f->esc`) — so an escape whose `unless` sits at top level keeps
    /// I_GLOB 0 while one nested in a marked atomic inherits 1, exactly as C.
    iglob: std::collections::HashSet<ElId>,
    /// The d_step emitter, owned at `Walk` scope so its `bno` counter, `Mopup`-trimmed
    /// exit-labels, and `DONE2` set persist across **every** `put_dstep` — mirroring
    /// C's `putCode` file-statics (`Tojump`/`Special`/`bno`, dstep.c). A second d_step's
    /// blocking-sel is then `nr.1`, not a re-reset `nr.0` (G.2).
    dstep: crate::dstep::Dstep<'a>,
    /// The pan.c C7 source-map accumulator (C's per-proc `frst`/`skip` lists): the
    /// current proctype's state→line/file records (`putsrc`) and reached pre-marks
    /// (`putskip`), flushed by `dump` after each `putproc`.
    srcmap: crate::srcmap::SrcMap,
    /// `seq_has_el`'s persistent `CHECK3` set (pangen2.c:2190). C never clears it, so a
    /// `goto`-escape probe that ran earlier suppresses re-descending into an element's
    /// branch sub-options on a later probe. It is set *only* during `gensrc` (never in
    /// `ana_src` — `ana_seq` recurses atomics but does not call `has_global`/`scan_seq`),
    /// so the walk order (procs in `ready` order, `put_seq` recursion) reproduces C's
    /// accumulation exactly. `RefCell` so the `&self` `scan_seq`/`seq_has_el` can mutate it
    /// while the wrapper element (`&self.g`) is still borrowed.
    check3: RefCell<std::collections::HashSet<ElId>>,
}

impl Walk<'_> {
    fn putproc(
        &mut self,
        b: &mut Buffers,
        ctx: &mut PutCtx,
        body: usize,
        name: &str,
        is_claim: bool,
        is_event: bool,
    ) {
        self.is_claim = is_claim;
        self.is_event = is_event;
        let tn = self.tn;
        let maxel = self.g.seq(body).maxel;
        b.tt.extend_from_slice(format!("\n\t/* proctype {tn}: {name} */\n\n").as_bytes());
        b.tt.extend_from_slice(
            format!("\ttrans[{tn}] = (Trans **) emalloc({maxel}*sizeof(Trans *));\n\n").as_bytes(),
        );
        // pangen2.c:1009-1015: a claim (N_CLAIM / E_TRACE / N_TRACE) heads its pan.m
        // and pan.b blocks with `/* CLAIM name */`, every other proctype with `/* PROC
        // name */`.
        let kind = if is_claim || is_event {
            "CLAIM"
        } else {
            "PROC"
        };
        b.tm.extend_from_slice(format!("\n\t\t /* {kind} {name} */\n").as_bytes());
        b.tb.extend_from_slice(format!("\n\t\t /* {kind} {name} */\n").as_bytes());

        // Top-level transitions are local: Tt0=2, Tt1=0 (pangen2.c put_seq call from
        // putproc). `put_sub` re-passes the atomic's TPE to the inner walk.
        self.put_seq(b, ctx, body, 2, 0);

        // Event-trace RECV-scope macro (pangen2.c:1023/2690): the walk collected each
        // monitored recv channel; emit `in_r_scope` to fd_tc between the walk and the
        // source-map dump (C emits the `0` before put_seq and the `\n\n` after — no
        // other fd_tc write happens during the walk, so this assembles the same bytes).
        if is_event {
            b.tc.extend_from_slice(b"\n#define in_r_scope(x_y3_)\t0");
            for cref in &ctx.in_r_clauses {
                b.tc.extend_from_slice(b" || (x_y3_ == ");
                b.tc.extend_from_slice(cref);
                b.tc.push(b')');
            }
            b.tc.extend_from_slice(b"\n\n");
        }

        // dumpsrc/dumpskip (pangen2.c:1030): the pan.c C7 source-map arrays for this
        // proctype, emitted after its transition walk (clears `srcmap` for the next).
        self.srcmap.dump(&mut b.tc, tn, maxel, is_claim);
    }

    /// `put_seq` (pangen2.c:1994): walk a sequence (frst→nxt, stop after `last`, skip
    /// `DONE`), dispatching each element. A branch node fans out a multi-edge `settr`
    /// chain then recurses its options; leaves go through `put_el`.
    fn put_seq(&mut self, b: &mut Buffers, ctx: &mut PutCtx, seq: usize, tt0: i32, tt1: i32) {
        let last = self.g.seq(seq).last;
        let mut cur = self.g.seq(seq).frst;
        while let Some(eid) = cur {
            if self.done.contains(&eid) {
                if Some(eid) == last {
                    break;
                }
                cur = self.g.el(eid).nxt;
                continue;
            }
            self.done.insert(eid);

            // putsrc(e) (pangen2.c:2011): record this state's source line/file for the
            // pan.c `src_ln`/`src_file` arrays (C guards on a nonzero line).
            let (seqno, line, file) = {
                let e = self.g.el(eid);
                (e.seqno, e.line, e.file.clone())
            };
            if line != 0 {
                self.srcmap.putsrc(seqno, line, file);
            }

            match &self.g.el(eid).node {
                ElNode::Branch { options, .. } => {
                    let options = options.clone();
                    self.put_branch(b, ctx, eid, &options, tt0, tt1);
                }
                // atomic / `{…}` block: the `put_sub` wrapper (d_step still bails in
                // `node_supported`).
                ElNode::Seq { .. } => self.put_sub(b, ctx, eid, tt0, tt1),
                // `unless` element (pangen2.c:2014-2017): emit nothing for the guard
                // itself, just walk the NORMAL sequence. Each normal leaf carries the
                // escape in its `esc`, emitted by `put_escp` from `put_el`.
                ElNode::Unless { normal, .. } => {
                    let normal = *normal;
                    self.put_seq(b, ctx, normal, tt0, tt1);
                }
                _ => self.put_el(b, ctx, eid, tt0, tt1),
            }

            if Some(eid) == last {
                break;
            }
            cur = self.g.el(eid).nxt;
        }
    }

    /// `put_seq`'s branch case (pangen2.c:2018-2071): the `if`/`do` node emits a
    /// multi-edge `settr` chain — a head `T = trans[..] = settr(Seqno,atom,0,0,0,..)`
    /// plus one `T->nxt = settr(Seqno,atom,opt_start,0,0,..)` per option (all sharing
    /// the `IF`/`DO` comment) — then the option bodies are emitted by recursion. The
    /// branch node consumes no pan.m/pan.b case.
    fn put_branch(
        &mut self,
        b: &mut Buffers,
        ctx: &mut PutCtx,
        eid: ElId,
        options: &[usize],
        tt0: i32,
        tt1: i32,
    ) {
        let tn = self.tn;
        let e = self.g.el(eid);
        let mark = e.status & ATOM;
        // Branch head/option `g` is the `I_GLOB` bit ONLY (pangen2.c:2030-2031,
        // 2061-2065 use `(status&I_GLOB)?1:0`, NOT `has_global`). `self.iglob` is C's
        // persistent `mark_seq` bit: 1 inside a global-referencing atomic, 0 otherwise —
        // so a `provided` clause (which sets `AllGlobal` for *leaves* via `has_global`,
        // not for branch heads) correctly does NOT mark these. The head also carries
        // I_GLOB when it *is* a remotely-referenced (CHECK2) state (pangen2.c:2029), and
        // each option edge when its `huntstart` start is CHECK2 (pangen2.c:2062).
        let glob = (self.iglob.contains(&eid)
            || self.check2.contains(&eid)
            || self.iglob_forced.contains(&eid)) as i32;
        b.tt.extend_from_slice(format!("\tT = trans[{tn}][{}] = ", e.seqno).as_bytes());
        b.tt.extend_from_slice(format!("settr({},{mark},0,0,0,\"", e.global).as_bytes());
        comment_node(&mut b.tt, &e.node, ctx.syms(), ctx.context(), true); // "IF" / "DO"
        b.tt.extend_from_slice(format!("\", {glob}, {tt0}, {tt1});\n").as_bytes());
        self.blurb(&mut b.tt, eid); // pangen2.c:2032

        let n = options.len();
        for (i, &os) in options.iter().enumerate() {
            let Some(f) = self.g.seq(os).frst else {
                continue;
            };
            // putskip(h->this->frst->seqno) (pangen2.c:2034): the option's RAW first
            // state (before `huntstart`) need not be reached.
            self.srcmap.putskip(self.g.el(f).seqno);
            let gel = crate::fsm::huntstart(self.g, f);
            let a = self.g.el(gel).seqno;
            // Dead link (pangen2.c:2040-2050): an option whose `huntstart` start is a
            // constant-false condition (`'c'` with CONST 0) and has no `unless` escape
            // is an always-dead edge. C wraps its settr in `#if 0 / * dead link: */
            // … #endif` (dead code kept for FSM-structure fidelity). The `verbose&32`
            // "condition is always false" warning is stdout-only under `-v`, so `spin
            // -a` (no verbose) emits nothing extra to gen.txt.
            let deadlink = self.g.el(gel).esc.is_empty()
                && matches!(
                    &self.g.el(gel).node,
                    ElNode::Stmt(Stmt::Expr(x)) if matches!(**x, Expr::Const(0))
                );
            if deadlink {
                b.tt.extend_from_slice(b"#if 0\n\t/* dead link: */\n");
            }
            // Option edge I_GLOB: 1 when this option's `huntstart` start is a CHECK2
            // (remotely-referenced) state, or the branch is inside a marked atomic
            // (`self.iglob`, C's persistent `mark_seq` bit on the option start `gel`).
            let oglob = (self.iglob.contains(&gel) || self.check2.contains(&gel)) as i32;
            // `T = T->nxt =` for every option but the last, which uses `    T->nxt =`.
            if i + 1 < n {
                b.tt.extend_from_slice(b"\tT = T->nxt\t= ");
            } else {
                b.tt.extend_from_slice(b"\t    T->nxt\t= ");
            }
            b.tt.extend_from_slice(format!("settr({},{mark},{a},0,0,\"", e.global).as_bytes());
            comment_node(&mut b.tt, &e.node, ctx.syms(), ctx.context(), true); // same "IF"/"DO" comment
            b.tt.extend_from_slice(format!("\", {oglob}, {tt0}, {tt1});\n").as_bytes());
            self.blurb(&mut b.tt, eid); // pangen2.c:2066
            if deadlink {
                b.tt.extend_from_slice(b"#endif\n");
            }
        }

        for &os in options {
            self.put_seq(b, ctx, os, tt0, tt1);
        }
    }

    /// `put_sub` (pangen2.c:1187), the ATOMIC / NON_ATOMIC path: emit a 2-edge head
    /// (a skip-into edge with `st=0`, then an edge to the first inner state `a`),
    /// then walk the inner sequence. The wrapper consumes no pan.m/pan.b case (both
    /// edges have `forw=back=0`). ATOMIC passes the inner sequence's `TPE` op-class
    /// down to the inner walk (so the inner leaves inherit it); NON_ATOMIC passes the
    /// inherited Tt0/Tt1. d_step (which uses `putcode`, dstep.c) stays gated out.
    fn put_sub(&mut self, b: &mut Buffers, ctx: &mut PutCtx, eid: ElId, tt0: i32, tt1: i32) {
        let tn = self.tn;
        let e = self.g.el(eid);
        let (kind, body) = match &e.node {
            ElNode::Seq { kind, body } => (*kind, *body),
            _ => unreachable!("put_sub on non-Seq"),
        };
        // d_step is emitted as one inline block (a single case) — a different shape
        // from atomic/`{…}`, so it routes to its own emitter.
        if kind == SeqKind::DStep {
            self.put_dstep(b, ctx, eid, body);
            return;
        }
        // putskip(s->frst->seqno) (pangen2.c:1193): the atomic/block sub-sequence's
        // first state need not be reached. (d_step does this too — `put_dstep` above
        // handles the d_step putskip itself, since its `unskip` timing depends on the
        // `unless`-first case.)
        if let Some(f) = self.g.seq(body).frst {
            let sub_first = self.g.el(f).seqno;
            self.srcmap.putskip(sub_first);
        }
        let (seqno, global) = (e.seqno, e.global);
        // `(e->n->ntyp == ATOMIC) ? ATOM : 0` — NON_ATOMIC has no atom bit.
        let atom = if kind == SeqKind::Atomic {
            ATOM as i32
        } else {
            0
        };
        // a = huntstart(s->frst): the first real inner state.
        let a = self
            .g
            .seq(body)
            .frst
            .map(|f| self.g.el(crate::fsm::huntstart(self.g, f)).seqno)
            .unwrap_or(0);
        // mark_seq: an ATOMIC (or d_step) containing a global reference marks every
        // inner element I_GLOB, so the head `g` flag is 1 and the inner statements are
        // forced global. NON_ATOMIC is never marked (pangen2.c:1199). Mirroring C's
        // `put_sub` (pangen2.c:1199-1202), mark the body into `self.iglob` HERE — before
        // the head settr and the body walk — so every inner element (and any swept into an
        // `unless` escape's `put_seq` walk via nxt-chain sharing) reads its persistent
        // I_GLOB bit, not an emission-order-dependent walk flag.
        let scan = kind == SeqKind::Atomic && self.scan_seq(ctx, &mut b.tt, body);
        if scan {
            let mut marks = std::collections::HashSet::new();
            self.mark_seq_into(body, &mut marks);
            self.iglob.extend(marks);
        }
        // CHECK2 propagation (pangen2.c:1260-1262): if the wrapper element itself, or its
        // `huntstart` child, is a remotely-referenced (CHECK2) state, C sets `s->frst`
        // I_GLOB (so the head + the first inner element are global). A CHECK2 on a deeper
        // inner element instead trips `scan_seq` above -> the whole body is marked.
        let head_check2 = self.check2.contains(&eid)
            || self
                .g
                .seq(body)
                .frst
                .map(|f| self.check2.contains(&crate::fsm::huntstart(self.g, f)))
                .unwrap_or(false);
        if head_check2 && !scan {
            if let Some(f) = self.g.seq(body).frst {
                self.iglob_forced.insert(f);
            }
        }
        // Head `g` is the `I_GLOB` bit: this atomic's own mark (`scan`) OR the inherited
        // mark of an enclosing atomic — `mark_seq` recursively marks nested wrapper heads
        // too (pangen2.c:2125-2134). `self.iglob.contains(&eid)` is that inherited mark
        // (this wrapper element sits in an outer marked body); a top-level wrapper is not
        // in the set, so it relies on `scan` (its own global reference).
        let iglob = (self.iglob.contains(&eid) || scan || head_check2) as i32;
        // typ_seq -> TPE: the op-class passed to the inner walk (ATOMIC) and used for
        // the second head edge; NON_ATOMIC inherits Tt0/Tt1.
        let (tpe0, tpe1) = self.typ_seq(ctx, body);
        let (e0, e1) = if kind == SeqKind::Atomic {
            (tpe0, tpe1)
        } else {
            (tt0, tt1)
        };

        // head edge 1 (skip-into, st=0): note `trans[ %d]` has a leading space, unlike
        // the branch head (pangen2.c:1255). tpe = the inherited Tt0/Tt1.
        b.tt.extend_from_slice(format!("\tT = trans[ {tn}][{seqno}] = ").as_bytes());
        b.tt.extend_from_slice(format!("settr({global},{atom},0,0,0,\"").as_bytes());
        comment_node(&mut b.tt, &e.node, ctx.syms(), ctx.context(), true); // "ATOMIC" / "sub-sequence"
        b.tt.extend_from_slice(format!("\", {iglob}, {tt0}, {tt1});\n").as_bytes());
        self.blurb(&mut b.tt, eid); // pangen2.c:1265
                                    // head edge 2 (to the first inner state a): tpe = TPE (ATOMIC) / Tt0,Tt1.
        b.tt.extend_from_slice(format!("\tT->nxt\t= settr({global},{atom},{a},0,0,\"").as_bytes());
        comment_node(&mut b.tt, &e.node, ctx.syms(), ctx.context(), true);
        b.tt.extend_from_slice(format!("\", {iglob}, {e0}, {e1});\n").as_bytes());
        self.blurb(&mut b.tt, eid); // pangen2.c:1275/1279

        // Inner walk. The body's elements were marked into `self.iglob` above, so each
        // leaf/head reads its own persistent I_GLOB bit — no walk-time mark needed.
        self.put_seq(b, ctx, body, e0, e1);
    }

    /// `put_sub`'s D_STEP branch (pangen2.c:1207-1252): a d_step is emitted as ONE
    /// inline pan.m case (the `crate::dstep` `putcode`/`putCode` port), a pan.b
    /// `sv_restor()`/`goto R999` case, and a single `/*->*/` pan.t settr carrying the
    /// `D_ATOM` bit. It consumes one `uniq` case (forw == back == casenr).
    fn put_dstep(&mut self, b: &mut Buffers, ctx: &mut PutCtx, eid: ElId, body: SeqId) {
        let tn = self.tn;
        let (seqno, global, line, file, estatus, enxt) = {
            let e = self.g.el(eid);
            (
                e.seqno,
                e.global,
                e.line,
                e.file.as_deref().unwrap_or("-").to_string(),
                e.status,
                e.nxt,
            )
        };
        // `D_ATOM | (e->status & (ATOM|L_ATOM))`: the settr atom bits (inherit a
        // surrounding atomic's bit; 0 for a top-level d_step).
        let atom = (D_ATOM | (estatus & (ATOM | L_ATOM))) as i32;
        // next state: huntele(e->nxt) (else 0).
        let a = enxt
            .map(|n| self.g.el(crate::fsm::huntele(self.g, n, estatus, -1)).seqno)
            .unwrap_or(0);
        // mark_seq applies to a d_step that references a global -> head I_GLOB. Mark the
        // body into `self.iglob` (C's put_sub, pangen2.c:1199-1202 covers ATOMIC || D_STEP)
        // and the head reads the inherited mark (nested in an outer marked atomic) OR this
        // d_step's own `scan`. (No mark-down can be emitted here: every element of a d_step
        // body carries `D_ATOM`, so `scan_seq`'s goto-escape check — gated on `!D_ATOM` —
        // never fires.)
        let scan = self.scan_seq(ctx, &mut b.tt, body);
        if scan {
            let mut marks = std::collections::HashSet::new();
            self.mark_seq_into(body, &mut marks);
            self.iglob.extend(marks);
        }
        let iglob = (self.iglob.contains(&eid) || scan) as i32;
        let (tpe0, tpe1) = self.typ_seq(ctx, body);
        let weight = self
            .g
            .seq(body)
            .frst
            .map(|f| getweight(&self.g.el(f).node))
            .unwrap_or(3);
        // `-m` message loss (pangen2.c:1228): a d_step whose FIRST node is a send carries
        // the lost-message delta on its settr weight, exactly as a bare send does.
        let frst_is_send = self.m_loss
            && self
                .g
                .seq(body)
                .frst
                .is_some_and(|f| matches!(&self.g.el(f).node, ElNode::Stmt(Stmt::Send { .. })));
        let delta_m = if frst_is_send {
            "+delta_m; delta_m = 0"
        } else {
            ""
        };
        let casenr = self.uniq;
        self.uniq += 1;

        // putskip(s->frst->seqno) (pangen2.c:1193): C's `put_sub` putskips the sub-
        // sequence's first state for EVERY wrapper type, d_step included. `putcode`
        // (dstep.c:310) then `unskip`s it because a d_step's entry state IS reached —
        // a net no-op for a plain d_step, which is why the port historically omitted
        // both. But when the d_step body's first element is an `unless`, `putcode`'s
        // UNLESS case tail-recurses into the NORMAL sequence and returns BEFORE that
        // `unskip` (dstep.c:215) — so the unless-guard frst stays skipped (need-not-be-
        // reached), i.e. `reached[frst] = 1`. Do the putskip here so the recursion's
        // early return leaves the exact skip set C produces; the outer `putcode` (only
        // the non-UNLESS path) still unskips this same frst, keeping the plain-d_step
        // net no-op intact.
        if let Some(f) = self.g.seq(body).frst {
            self.srcmap.putskip(self.g.el(f).seqno);
        }

        // pan.m: case header, the inline d_step body, then the `_m = …; goto P999`
        // tail unless the body ended in a goto (LastGoto).
        b.tm.extend_from_slice(
            format!("\tcase {casenr}: // STATE {seqno} - {file}:{line} - [D_STEP{line}]\n\t\t")
                .as_bytes(),
        );
        let last_goto = self.dstep.putcode(
            &mut b.tm,
            ctx,
            &mut self.srcmap,
            body,
            enxt,
            seqno,
            line,
            false,
        );
        if !last_goto {
            b.tm.extend_from_slice(
                b"\n#if defined(C_States) && (HAS_TRACK==1)\n\t\tc_update((uchar *) &(now.c_state[0]));\n#endif\n\t\t",
            );
            b.tm.extend_from_slice(format!("_m = {weight}{delta_m}; goto P999;\n\n").as_bytes());
        }

        // pan.b: the whole step is undone by `sv_restor()`.
        b.tb.extend_from_slice(
            format!("\tcase {casenr}: // STATE {seqno}\n\t\tsv_restor();\n\t\tgoto R999;\n")
                .as_bytes(),
        );

        // pan.t: the tr_map source map (merger=0 only, before the line — pangen2.c:1241),
        // then the single `/*->*/` settr (D_ATOM, forw == back == casenr).
        self.tr_map(&mut b.tt, casenr, eid);
        b.tt.extend_from_slice(
            format!(
                "/*->*/\ttrans[{tn}][{seqno}]\t= settr({global},{atom},{a},{casenr},{casenr},\"D_STEP{line}\", {iglob}, {tpe0}, {tpe1});\n"
            )
            .as_bytes(),
        );
        // put_escp(e) (pangen2.c:1251): a d_step used as an `unless` normal body has the
        // escape clause(s) attached to its HEAD element — emit the `->escp[]` edges and
        // walk each escape sequence (shape 2, `d_step {…} unless …`). No-op for a plain
        // d_step (empty `esc`).
        self.put_escp(b, ctx, eid);
    }

    /// `blurb` (pangen2.c:19-20): the `/* file:ln */` source annotation emitted after
    /// a branch/atomic settr **when `!merger`** (a `provided` model). The settr line's
    /// trailing `\n` is already emitted by the caller, so this adds only the comment
    /// line; a no-op (byte-identical) for merged models.
    fn blurb(&self, tt: &mut Vec<u8>, eid: ElId) {
        if !self.merge.merger {
            let e = self.g.el(eid);
            let file = e.file.as_deref().unwrap_or("-");
            tt.extend_from_slice(format!("\t\t/* {file}:{} */\n", e.line).as_bytes());
        }
    }

    /// `tr_map` (pangen2.c:21-22): the `tr_2_src(m, "file", ln)` transition→source map
    /// entry emitted **when `!merger`** — after a leaf settr (`m = casenr`, pangen2.c:
    /// 1959) or before a d_step settr (`m = uniq-1`, 1241). No-op for merged models.
    fn tr_map(&self, tt: &mut Vec<u8>, m: i32, eid: ElId) {
        if !self.merge.merger {
            let e = self.g.el(eid);
            let file = e.file.as_deref().unwrap_or("-");
            tt.extend_from_slice(
                format!("\t\ttr_2_src({m}, \"{file}\", {});\n", e.line).as_bytes(),
            );
        }
    }

    /// C's `mark_seq` (pangen2.c:2121): stamp `I_GLOB` on every element of `seq`, then
    /// recurse into nested atomic/d_step/non-atomic bodies and `f->sub` (branch options /
    /// `unless` operands) — the union captured by [`child_seqs`]. Never descends `f->esc`.
    fn mark_seq_into(&self, seq: SeqId, set: &mut std::collections::HashSet<ElId>) {
        let last = self.g.seq(seq).last;
        let mut cur = self.g.seq(seq).frst;
        let mut seen = std::collections::HashSet::new();
        while let Some(eid) = cur {
            if !seen.insert(eid) {
                break; // do-loop back-edge guard
            }
            set.insert(eid);
            for sub in child_seqs(&self.g.el(eid).node) {
                self.mark_seq_into(sub, set);
            }
            if Some(eid) == last {
                break;
            }
            cur = self.g.el(eid).nxt;
        }
    }

    /// `scan_seq` (pangen2.c:2198): should this atomic/d_step body be treated as
    /// globally-referencing (so `mark_seq` forces every inner element `I_GLOB`)? Three
    /// triggers, checked per element in flow order, first-wins:
    /// 1. `f->status & CHECK2 || has_global(f->n)` — a remotely-referenced label or a
    ///    direct global reference (returns true, no mark-down).
    /// 2. **the `goto`-escape rule** (pangen2.c:2207-2224): a `goto` (not in a `d_step`
    ///    — can't jump out of one) whose [`find_target`] chain lands on an element that
    ///    is NOT [`seq_has_el`]-internal to this body escapes the atomic. C assumes the
    ///    worst case (the jump may reach a global-touching atomic), marks the body
    ///    global, and prints `/* mark-down line N status S = D */` to `fd_tt` — emitted
    ///    right before the wrapper's head `settr`. This closes dtp/cambridge.
    /// 3. a nested branch option (or block/atomic body) recurses via [`child_seqs`].
    ///
    /// The escape decision hinges on [`seq_has_el`] walking the raw `nxt` chain (which
    /// `loose_ends` extends past the atomic into the proc continuation) — so a *forward*
    /// jump is internal, a *backward* jump escapes. `find_target` follows GOTO/BREAK
    /// chains (the earlier flat direct-label port over-fired 14 vs C's 9). The printed
    /// status is `f->status | RATHERSMALL | CHECK3` = `L_ATOM`(4, from [`patch_atomic`])
    /// | 512 (find_min) | 256 (seq_has_el) = 772 for a plain escaping goto.
    fn scan_seq(&self, ctx: &PutCtx, tt: &mut Vec<u8>, seq: SeqId) -> bool {
        let s = self.g.seq(seq);
        let last = s.last;
        let seq_frst = s.frst;
        let mut cur = s.frst;
        while let Some(eid) = cur {
            let e = self.g.el(eid);
            // (1) `f->status & CHECK2 || has_global(f->n)` (pangen2.c:2204-2206). C's
            // `has_global` (pangen2.c:2267) is a pure node predicate with NO walk mark, so
            // use the mark-free form — otherwise a nested atomic inside a marked one would
            // short-circuit here and skip the goto-escape (mark-down) rule below.
            if self.check2.contains(&eid) || ctx.has_global_nomark(&e.node) {
                return true;
            }
            // (2) `f->n->ntyp == GOTO && !(f->status & D_ATOM)` (pangen2.c:2207-2208):
            // an escaping goto marks the body global. A `break` statement is a GOTO in C
            // too (spin.y:625 `BREAK -> nn(ZN, GOTO, ...)`), so [`ElNode::Goto`] covering
            // both matches — its target is the innermost loop's break element.
            if matches!(e.node, ElNode::Goto { .. }) && (e.status & D_ATOM) == 0 {
                let g = self.find_target(eid, 0);
                // `g && !seq_has_el(s, g)` (pangen2.c:2215): target not internal → escape.
                let internal = g
                    .zip(seq_frst)
                    .is_some_and(|(g, frst)| self.seq_has_el(frst, g));
                if g.is_some() && !internal {
                    // The failing `seq_has_el` above tagged this goto CHECK3; `find_min`
                    // tagged it RATHERSMALL; `patch_atomic` set its L_ATOM. `f->status &
                    // D_ATOM` is 0 here (guarded above), so the `= D` field prints 0.
                    let status = e.status | RATHERSMALL | CHECK3;
                    tt.extend_from_slice(
                        format!(
                            "\t/* mark-down line {} status {} = {} */\n",
                            e.line,
                            status,
                            status & D_ATOM
                        )
                        .as_bytes(),
                    );
                    return true;
                }
            }
            // (3) recurse branch options / nested block+atomic bodies (pangen2.c:2225).
            for sub in child_seqs(&e.node) {
                if self.scan_seq(ctx, tt, sub) {
                    return true;
                }
            }
            if Some(eid) == last {
                break;
            }
            cur = e.nxt;
        }
        false
    }

    /// `find_target` (pangen2.c:2140): follow GOTO/BREAK chains to the real element a
    /// jump lands on. GOTO → its direct label target (C's `get_lab`), recurse. BREAK
    /// (the loop break-target element, C's `BREAK` ntyp) → `find_target(huntele(nxt))`.
    /// Anything else (leaf/branch/atomic/`.`) is the landing element.
    ///
    /// `depth > 32` mirrors C's `t_cyc > 32` guard (`target()` resets `t_cyc`), which C
    /// fatals as "cycle of goto jumps" — reached only by a cyclic/absurdly-deep goto
    /// chain (e.g. `goto A; A: goto A`, which C also rejects upstream with "infinite goto
    /// loop"). That is an invalid-input diagnostic on a model C refuses to generate at
    /// all, so — like the `cross_dsteps` "jump into d_step" fatal (see [`patch_atomic`])
    /// — it is NOT ported as a fatal; returning `None` makes the escape check treat the
    /// goto as non-firing (codex review MAJOR, zero-corpus). Every valid model resolves
    /// well under 32, so this never affects real output.
    fn find_target(&self, e: ElId, depth: u32) -> Option<ElId> {
        if depth > 32 {
            return None;
        }
        match &self.g.el(e).node {
            ElNode::Goto { target, .. } => target.and_then(|t| self.find_target(t, depth + 1)),
            ElNode::Break => match self.g.el(e).nxt {
                Some(n) => {
                    let h = crate::fsm::huntele(self.g, n, self.g.el(e).status, -1);
                    self.find_target(h, depth + 1)
                }
                None => Some(e),
            },
            _ => Some(e),
        }
    }

    /// `seq_has_el` (pangen2.c:2178): is `target` reachable from `frst` by following the
    /// raw `nxt` chain (which — post-`loose_ends`/`ana_seq` — runs through the wrapper's
    /// `last` into the proc continuation) and descending into branch/`unless` sub-options
    /// ([`sub_seqs`], C's `f->sub`)? It does NOT descend into nested atomic/d_step bodies
    /// (those are not `f->sub`) and does NOT stop at `s->last`. The persistent `CHECK3`
    /// set gates re-descending a sub already probed, breaking `do`-loop `nxt` cycles.
    fn seq_has_el(&self, frst: ElId, target: ElId) -> bool {
        let mut cur = Some(frst);
        while let Some(f) = cur {
            if f == target {
                return true;
            }
            // `if (f->status & CHECK3) continue;` — skip the sub-recursion (but keep
            // walking `nxt`), then `f->status |= CHECK3`.
            if !self.check3.borrow().contains(&f) {
                self.check3.borrow_mut().insert(f);
                for sub in sub_seqs(&self.g.el(f).node) {
                    if let Some(sf) = self.g.seq(sub).frst {
                        if self.seq_has_el(sf, target) {
                            return true;
                        }
                    }
                }
            }
            cur = self.g.el(f).nxt;
        }
        false
    }

    /// `typ_seq`/`cnt_seq`/`addTpe` (pangen2.c:1033-1072): the atomic's `TPE`
    /// op-class. Each element contributes its `valTpe` (EPT[0]; EPT[1] is 0 without
    /// channel-status mixing). Distinct values `> 2` accumulate; the shared
    /// [`ept_pair`] collapse then applies the `> 2 distinct → 5*DELTA` non-mixing rule.
    /// Local-only atomics (every value `== 2`) yield `(2, 0)`.
    fn typ_seq(&self, ctx: &PutCtx, seq: SeqId) -> (i32, i32) {
        let mut seen: Vec<i32> = Vec::new();
        self.cnt_seq(ctx, seq, &mut seen);
        ept_pair(&seen)
    }

    fn cnt_seq(&self, ctx: &PutCtx, seq: SeqId, seen: &mut Vec<i32>) {
        let s = self.g.seq(seq);
        let last = s.last;
        let mut cur = s.frst;
        while let Some(eid) = cur {
            let e = self.g.el(eid);
            // addTpe(EPT[0]); addTpe(EPT[1]): keep distinct values > 2 (pangen2.c:1053).
            let (t0, t1) = ctx.tpe(&e.node);
            for x in [t0, t1] {
                if x > 2 && !seen.contains(&x) {
                    seen.push(x);
                }
            }
            // `cnt_seq` recurses ONLY into `f->sub` (pangen2.c:1055) — if/do branch
            // options and `unless` operands — NEVER into a nested atomic/d_step/block
            // body (those hang off `f->n->sl`, not `f->sub`). So a recv/send buried in a
            // nested `{…}`/`atomic` does not contribute its type to the enclosing
            // sequence's TPE; that inner sequence keeps the outer's passed-in Tt0/Tt1
            // (pangen2.c:1274 `put_seq(s, Tt0, Tt1)`). `child_seqs` would wrongly descend
            // into the block and pick up the inner op's type.
            for sub in sub_seqs(&e.node) {
                self.cnt_seq(ctx, sub, seen);
            }
            if Some(eid) == last {
                break;
            }
            cur = e.nxt;
        }
    }

    fn put_el(&mut self, b: &mut Buffers, ctx: &mut PutCtx, eid: ElId, tt0: i32, tt1: i32) {
        let tn = self.tn;
        let e = self.g.el(eid);
        // next state seqno: a `goto`/`break` follows its label target, else `nxt`;
        // either way `huntele` skips intervening `.`/goto/break (put_el 1881-1890).
        // `tgt` keeps the resolved successor element (C's `g`) for the CHECK2 test below.
        let tgt: Option<ElId> = match &e.node {
            ElNode::Goto {
                target: Some(t), ..
            } => Some(crate::fsm::huntele(self.g, *t, e.status, -1)),
            ElNode::Goto { target: None, .. } => None,
            _ => e.nxt.map(|n| crate::fsm::huntele(self.g, n, e.status, -1)),
        };
        let a = tgt.map(|t| self.g.el(t).seqno).unwrap_or(0);
        // I_GLOB (pangen2.c:1890): an element that *is* a remotely-referenced state, or
        // whose resolved successor `g` is one, is treated as global — so its settr
        // `Global_ref` is 1 regardless of `has_global`. `iglob_forced` adds the
        // atomic-first-element case (pangen2.c:1260, propagated only to the element itself).
        let iglob = self.check2.contains(&eid)
            || self.iglob_forced.contains(&eid)
            || tgt.is_some_and(|t| self.check2.contains(&t));

        // C4 generic-case routing (pangen2.c:1896-1936): `else` and a `'c'` skip/true
        // guard use the two predefined moves — case 1 (generic goto/skip) / case 2
        // (generic else) — instead of a per-state pan.m/pan.b case, and so do NOT
        // consume a `uniq` case number. A merge-chain step is never generic (the C does
        // `goto non_generic` before the switch). `.`/goto/break also route here in the C
        // but need `huntele` for their next-state `a`, so they land with branches (8.E8).
        let generic = {
            let m = self.merge.get(eid);
            if m.merge_start != 0 || m.merge != 0 {
                None
            } else {
                generic_casenr(&e.node)
            }
        };
        let casenr = match generic {
            Some(casenr) => {
                // putskip(e.seqno): the state needs no `reached[]`/pan.m/pan.b case; it
                // is added to the C `skip` list (feeds pan.c C9, not emitted here).
                b.tt.extend_from_slice(format!("\ttrans[{tn}][{}]\t= ", e.seqno).as_bytes());
                b.tt.extend_from_slice(
                    format!("settr({},{},{a},{casenr},0,\"", e.global, e.status & ATOM).as_bytes(),
                );
                casenr
            }
            None => match self.case_cache(b, ctx, eid, a) {
                None => return, // unreachable merge-chain state: full stub settr emitted
                Some(casenr) => casenr,
            },
        };

        // settr tail (put_el 1938-1956): comment, glob, tpe. `Global_ref` is the
        // `(status&I_GLOB)?1:has_global(e->n)` flag: 1 when the element is at/into a
        // remotely-referenced (CHECK2) state or inside a marked atomic (`self.iglob`,
        // C's persistent `mark_seq` bit), else `has_global`. Using `self.iglob` here
        // rather than the walk-time `mark` is what keeps an escape-clause leaf (never in
        // the set) at glob 0 while a marked atomic-body leaf swept into the escape's
        // `put_seq` walk stays glob 1 — the walk-time `mark` gets both wrong.
        let glob = if iglob || self.badelse.contains(&eid) || self.iglob.contains(&eid) {
            // A "bad else" is Global-marked (`has_global(ELSE) = n->val`, pangen2.c:2286).
            1
        } else {
            ctx.has_global_nomark(&e.node) as i32
        };
        comment_node(&mut b.tt, &e.node, ctx.syms(), ctx.context(), true);
        b.tt.extend_from_slice(format!("\", {glob}, ").as_bytes());
        // `if (Tt0 != 2) {Tt0,Tt1} else {Tpe(e->n)}` (pangen2.c put_el:1943): inside an
        // atomic the inherited TPE wins; at top level (Tt0=2) each leaf uses its own Tpe.
        let (tpe0, tpe1) = if tt0 != 2 {
            (tt0, tt1)
        } else {
            ctx.tpe(&e.node)
        };
        b.tt.extend_from_slice(format!("{tpe0}, {tpe1});").as_bytes());

        // `/* m: a -> merge_start, merge */` + the `reached%d[a]` line when a merge
        // redirects the next state away from `a` (pangen2.c:1958-1962).
        let m = self.merge.get(eid);
        if (m.merge_start != 0 && m.merge_start != a) || (m.merge != 0 && m.merge != a) {
            b.tt.extend_from_slice(
                format!(" /* m: {a} -> {},{} */\n", m.merge_start, m.merge).as_bytes(),
            );
            b.tt.extend_from_slice(format!("\treached{tn}[{a}] = 1;").as_bytes());
        }
        b.tt.extend_from_slice(b"\n");
        // tr_map(casenr, e) for a real case (pangen2.c:1958-1959): the transition->
        // source map entry, emitted only when !merger (so a no-op for merged models).
        if casenr > 2 {
            self.tr_map(&mut b.tt, casenr, eid);
        }

        // putskip(e->seqno) (pangen2.c:1904/1910/1926): the generic-case states
        // (else / `.` / goto / break / skip-true, non-merged) need no `reached[]` mark.
        // `generic.is_some()` is exactly that condition (it already excludes merged ones).
        if generic.is_some() {
            self.srcmap.putskip(e.seqno);
        }

        // put_escp(e) (pangen2.c:1960): if this leaf carries `unless` escapes, emit its
        // escp[] entries and walk the escape sequences. (The unreachable-stub path
        // returned early above, matching C's `casenr<0` return before put_escp.)
        self.put_escp(b, ctx, eid);
    }

    /// put_escp (pangen2.c:1164): an element of an `unless` normal sequence carries the
    /// escape clause(s) in its `esc` list. Emit, per escape `n`:
    ///   `trans[tn][seqno]->escp[n] = <target>;` + `reached[tn][target] = 1;`
    /// where `target` is the escape sequence's first real state (`huntele`), then walk
    /// each escape sequence (`/* escape #n: t */` + `put_seq`, at top-level TPE 2,0).
    /// Skipped for the `.` join target (C's `e->n->ntyp != '.'`). The `done` set in
    /// `put_seq` ensures a shared escape body is emitted once even when several normal
    /// states reference it.
    fn put_escp(&mut self, b: &mut Buffers, ctx: &mut PutCtx, eid: ElId) {
        let e = self.g.el(eid);
        if e.esc.is_empty() || matches!(e.node, ElNode::Nop) {
            return;
        }
        let tn = self.tn;
        let (seqno, status) = (e.seqno, e.status);
        let esc = e.esc.clone();
        // Escape targets (first real state of each escape sequence, via huntele).
        let targets: Vec<i32> = esc
            .iter()
            .map(|&s| {
                let frst = self.g.seq(s).frst.expect("unless escape sequence is empty");
                self.g
                    .el(crate::fsm::huntele(self.g, frst, status, -1))
                    .seqno
            })
            .collect();
        for (n, &i) in targets.iter().enumerate() {
            b.tt.extend_from_slice(
                format!("\ttrans[{tn}][{seqno}]->escp[{n}] = {i};\n").as_bytes(),
            );
            b.tt.extend_from_slice(format!("\treached{tn}[{i}] = 1;\n").as_bytes());
        }
        // An `unless` escape is reached via the normal element's `->esc` list, which
        // C's `mark_seq` NEVER descends (pangen2.c:2121-2137 recurses only into
        // atomic/d_step bodies and `f->sub` branch/unless operands, never `f->esc`). So an
        // escape whose enclosing normal body is a global-referencing atomic is NOT
        // I_GLOB-marked — its `g` flag is each leaf's own `has_global` (`self.iglob` never
        // contains these elements). A nested atomic INSIDE the escape re-marks its own body
        // via `put_sub`. This is now driven entirely by the persistent `self.iglob`, so the
        // escape walk needs no walk-mark reset.
        for (n, (&s, &i)) in esc.iter().zip(targets.iter()).enumerate() {
            b.tt.extend_from_slice(format!("\t/* escape #{n}: {i} */\n").as_bytes());
            self.put_seq(b, ctx, s, 2, 0);
        }
        b.tt.extend_from_slice(b"\t/* end-escapes */\n");
    }

    /// Emit the settr prefix for a non-generic leaf, returning the case number for
    /// the caller's `tr_map` (or `None` if the state is unreachable and a full stub
    /// settr was emitted — the caller then returns).
    fn case_cache(&mut self, b: &mut Buffers, ctx: &mut PutCtx, eid: ElId, a: i32) -> Option<i32> {
        let tn = self.tn;
        let e = self.g.el(eid);
        let m = self.merge.get(eid);
        let mut mark = e.status & ATOM;
        let file = e.file.as_deref().unwrap_or("-");
        let merge_mark = self.marks.get(&eid).copied().unwrap_or(0);

        // Nominally-unreachable merge-chain state (pangen2.c:1689-1708): a step merged
        // into its predecessor's case (`merge_mark`) or otherwise unreachable.
        if merge_mark > 0 || (self.merge.merger && m.merge_in == 0) {
            // A `.`(Nop) or GOTO in this position still emits a REAL transition —
            // the "mhs/pakula example" (pangen2.c:1700-1705): `casenr=1; j=a; goto
            // haveit`. It emits only the settr opening `settr(Seqno,status&ATOM,a,1,0,"`
            // (no pan.m/pan.b case) and returns to put_el, which appends the comment,
            // the `/* m: */` annotation, and the `reached` line. Any other kind is
            // truly unreachable and gets the `settr(0,...)` stub.
            if matches!(&e.node, ElNode::Nop | ElNode::Goto { .. }) {
                b.tt.extend_from_slice(format!("\ttrans[{tn}][{}]\t= ", e.seqno).as_bytes());
                b.tt.extend_from_slice(format!("settr({},{mark},{a},1,0,\"", e.global).as_bytes());
                return Some(1); // casenr=1 (a goto/`.`), so no tr_map
            }
            b.tt.extend_from_slice(
                format!("\ttrans[{tn}][{}]\t= settr(0,0,0,0,0,\"", e.seqno).as_bytes(),
            );
            comment_node(&mut b.tt, &e.node, ctx.syms(), ctx.context(), true);
            b.tt.extend_from_slice(b"\",0,0,0);\n");
            return None; // unreachable stub — caller returns
        }

        let casenr = self.uniq;
        b.tt.extend_from_slice(format!("\ttrans[{tn}][{}]\t= ", e.seqno).as_bytes());

        // pan.m case header. A merged step's backup count is the chain total (nrhops),
        // which C computes WHILE writing the comment — so a "bad hop" note lands inline
        // between the `[<comment>` and the `] (…)` (pangen2.c:1503-1509). Write the
        // header + comment first, then run `nrhops` (emitting any bad-hop note), then
        // close with `] (merge_start:merge:nrbups - merge_in)`.
        let in_chain = m.merge != 0 || m.merge_start != 0;
        b.tm.extend_from_slice(
            format!(
                "\tcase {casenr}: // STATE {} - {file}:{} - [",
                e.seqno, e.line
            )
            .as_bytes(),
        );
        self.uniq += 1;
        comment_node(&mut b.tm, &e.node, ctx.syms(), ctx.context(), false);
        let nrbups = if in_chain {
            nrhops(
                self.g,
                self.merge,
                eid,
                &mut b.tm,
                ctx.syms(),
                ctx.context(),
            )
        } else {
            let is_track = node_is_struct_track(&e.node, ctx.syms(), ctx.context());
            nr_bup(&e.node, &m.dead, is_track)
        };
        b.tm.extend_from_slice(
            format!(
                "] ({}:{}:{nrbups} - {})\n\t\t",
                m.merge_start, m.merge, m.merge_in
            )
            .as_bytes(),
        );
        // IfNotBlocked (pangen2.c:1741): NOT for a recv (`ntyp == 'r'`), a claim
        // state, or the event-map monitor proc (`Pid_nr != eventmapnr`).
        if !is_recv(&e.node) && !self.is_claim && !self.is_event {
            b.tm.extend_from_slice(b"IfNotBlocked\n\t\t");
        }

        let mut bup = CaseBackup::default();
        bup.begin_case(nrbups);

        // A claim state heads its case with the verbose reporting block (pangen2.c:
        // 1757-1780), keyed on `e.seqno` for its `reported<seqno>` static.
        if self.is_claim {
            put_claim_report(&mut b.tm, e.seqno);
        }
        b.tm.extend_from_slice(format!("reached[{tn}][{}] = 1;\n\t\t", e.seqno).as_bytes());
        self.doforward(&mut b.tm, ctx, &mut bup, eid);

        // Merge loop: walk the chain to `ntarget`, folding each step's forward move
        // into this case (pangen2.c:1808-1835).
        let ntarget = if m.merge_start != 0 {
            m.merge_start
        } else {
            m.merge
        };
        if ntarget != 0 {
            let mut chain = MergeChain::new(self.g, self.merge, eid, ntarget);
            for f in chain.by_ref() {
                let fe = self.g.el(f);
                let fm = self.merge.get(f);
                b.tm.extend_from_slice(b"/* merge: ");
                comment_node(&mut b.tm, &fe.node, ctx.syms(), ctx.context(), false);
                b.tm.extend_from_slice(
                    format!("({}, {}, {ntarget}) */\n\t\t", fm.merge, fe.seqno).as_bytes(),
                );
                b.tm.extend_from_slice(
                    format!("reached[{tn}][{}] = 1;\n\t\t", fe.seqno).as_bytes(),
                );
                bup.yzcnt += 1;
                mark = fe.status & (ATOM | L_ATOM); // last step wins
                self.doforward(&mut b.tm, ctx, &mut bup, f);
                if self.merge.get(f).merge_in == 1 {
                    *self.marks.entry(f).or_insert(0) += 1;
                }
            }
            if let Some(badel) = chain.bad_hop {
                let badseq = self.g.el(badel).seqno;
                b.tm.extend_from_slice(
                    format!("/* stop at bad hop {badseq}, {ntarget} */\n\t\t").as_bytes(),
                );
            }
        }

        // `-m` message loss (pangen2.c:1826): a send's settr weight carries the lost-
        // message delta (`+delta_m; delta_m = 0`), zeroed after use. Sends only.
        let delta_m = if self.m_loss && matches!(&e.node, ElNode::Stmt(Stmt::Send { .. })) {
            "+delta_m; delta_m = 0"
        } else {
            ""
        };
        b.tm.extend_from_slice(
            format!(
                "_m = {}{delta_m}; goto P999; /* {} */\n",
                getweight(&e.node),
                bup.yzcnt
            )
            .as_bytes(),
        );

        // pan.b: the merged steps' undo (reversed) then the original step's.
        if ntarget != 0 {
            self.lastfirst(&mut b.tb, ctx, &mut bup, ntarget, eid, casenr);
        }
        self.dobackward(&mut b.tb, ctx, &mut bup, eid, casenr);
        b.tb.extend_from_slice(b";\n\t\t");
        if in_chain {
            if !bup.didcase {
                b.tb.extend_from_slice(
                    format!("\n\tcase {casenr}: // STATE {}", e.seqno).as_bytes(),
                );
                bup.didcase = true;
            } else {
                b.tb.extend_from_slice(b";");
            }
        } else {
            b.tb.extend_from_slice(b";");
        }
        b.tb.extend_from_slice(b"\n\t\t");
        let mu = bup.take_multi_undo();
        if mu != 0 {
            b.tb.extend_from_slice(format!("ungrab_ints(trpt->bup.ovals, {mu});\n\t\t").as_bytes());
        }
        let mut bupcase = 0;
        if bup.didcase {
            b.tb.extend_from_slice(b"goto R999;\n");
            bupcase = casenr;
        }

        // settr opening (case_cache 1870): the next-state arg `j` is the merge target
        // when this step starts/joins a chain, else the plain successor `a`.
        let j = if m.merge_start != 0 {
            m.merge_start
        } else if m.merge != 0 {
            m.merge
        } else {
            a
        };
        b.tt.extend_from_slice(
            format!("settr({},{mark},{j},{casenr},{bupcase},\"", e.global).as_bytes(),
        );
        Some(casenr)
    }

    /// `doforward` (pangen2.c:1527): the element's forward C (`putstmnt`), the
    /// `D_proctype` non-determinism check, then the dead-variable reset loop (back up
    /// dead-after-read locals, zero dead locals). `node`/`dead` are borrowed from
    /// `self.g`/`self.merge` (lifetime independent of `&mut self`), so no per-element
    /// clone is needed (S1).
    fn doforward(&mut self, tm: &mut Vec<u8>, ctx: &mut PutCtx, bup: &mut CaseBackup, eid: ElId) {
        let node = &self.g.el(eid).node;
        putstmnt(tm, ctx, bup, node);
        // C (pangen2.c:1533-1536):
        //     if (e->n->ntyp != ELSE && Det)
        //     {   fprintf(tm_fd, ";\n\t\tif (trpt->o_pm&1)\n\t\t");
        //         fprintf(tm_fd, "\tuerror(\"non-determinism in D_proctype\")");
        //     }
        // A `D_proctype` promises that at most one option of any selection is
        // executable. `trpt->o_pm&1` is the bit `do_transit` sets when a SECOND option
        // of the same selection was also executable (pangen4.c:277), so the generated
        // verifier reports the broken promise at run time. `else` is exempt: it is
        // executable exactly when no sibling is, so it can never be the second option.
        // Note C uses `trpt->o_pm` unconditionally here — unlike `else`/`timeout`/`np_`
        // (pangen2.c:2423/2499/3120) there is no bare-`o_pm` `-S2` variant, and none is
        // reachable: `-S2` compiles only the claim, and a claim is never a D_proctype.
        // A d_step body is emitted by `putcode`, not `doforward`, so it is unaffected.
        if self.det && !matches!(node, ElNode::Stmt(Stmt::Else)) {
            tm.extend_from_slice(
                b";\n\t\tif (trpt->o_pm&1)\n\t\t\tuerror(\"non-determinism in D_proctype\")",
            );
        }
        // C: `if (deadvar && !has_code)` (pangen2.c:1537). `deadvar` (`-o2`) is on by
        // default; `has_code` (any embedded C) disables the dead-var optimization
        // model-wide (embedded C may read any variable). `-o1` (dataflow) instead empties
        // the `dead` SET in `fsm.rs`; `-o2` skips EMISSION even when the set is non-empty.
        // The `nrbups` count (nr_bup, read from `m.dead` above) is deliberately NOT gated
        // here: a `special 2` (dead-after-write) var's backup is the ASGN's own — skipping
        // this loop drops only the RESET, so the oracle's `-o2` keeps the same backup
        // count (grab_ints), which the port matches. Only a `special 1` (dead-after-read)
        // var's OWN backup lives in this loop and disappears with it.
        let dead: &[_] = if self.has_code || !self.deadvar {
            &[]
        } else {
            &self.merge.get(eid).dead
        };
        for u in dead {
            tm.extend_from_slice(b";\n\t\t");
            tm.extend_from_slice(b"if (TstOnly) return 1; /* TT */\n");
            tm.extend_from_slice(format!("\t\t/* dead {}: {} */  ", u.special, u.name).as_bytes());
            // C (pangen2.c:1544-1576): special 2 (dead after write) zeroes only — the
            // lvalue was already bupped by the ASGN — EXCEPT a recv, which has no such
            // self-backup and so falls through to case 1 (backup + zero); and an ASGN
            // `= 0` is skipped entirely (already zero). Special 1 (dead after read)
            // always backs up then zeroes.
            let fall_through_1 = match u.special {
                2 => match node {
                    ElNode::Stmt(Stmt::Assign(_, rhs)) if matches!(**rhs, Expr::Const(0)) => {
                        continue; // already 0 — comment only, no reset
                    }
                    ElNode::Stmt(Stmt::Recv { .. }) => true, // recv: fall through to case 1
                    _ => {
                        tm.extend_from_slice(
                            b"\n#ifdef HAS_CODE\n\t\tif (!readtrail)\n#endif\n\t\t\t",
                        );
                        ctx.name_ref(tm, &u.name, " = 0");
                        false
                    }
                },
                1 => true,
                _ => false,
            };
            if fall_through_1 {
                *bup.cnt(bup.yzcnt) += 1;
                bup.bup_target(tm);
                ctx.name_ref(tm, &u.name, ";\n");
                tm.extend_from_slice(b"#ifdef HAS_CODE\n\t\tif (!readtrail)\n#endif\n\t\t\t");
                ctx.name_ref(tm, &u.name, " = 0");
                bup.yz.push(u.name.clone());
            }
        }
        tm.extend_from_slice(b";\n\t\t");

        // putskip(m) (pangen2.c:3293, putstmnt's `.`/BREAK/GOTO case): a control state's
        // forward move emits no code but marks it need-not-be-reached. This is how a
        // merge-chain-internal `.` join / goto / break (folded into a case body via
        // `doforward`, here and at the chain-walk site) lands in the `skip` list —
        // distinct from `put_el`'s generic-case putskip, which fires only for a
        // NON-merged control state (one routed to the predefined case 1/2).
        if matches!(
            self.g.el(eid).node,
            ElNode::Nop | ElNode::Break | ElNode::Goto { .. }
        ) {
            let seqno = self.g.el(eid).seqno;
            self.srcmap.putskip(seqno);
        }
    }

    /// `lastfirst` (pangen2.c:1618): undo the merged steps in reverse chain order
    /// before the original step, so backtracking restores values last-written-first.
    /// The C recursion (walk to the chain tail, then `dobackward` on the unwind) is
    /// just the merge chain iterated in reverse — collect it forward, undo it backward.
    fn lastfirst(
        &mut self,
        tb: &mut Vec<u8>,
        ctx: &mut PutCtx,
        bup: &mut CaseBackup,
        stopat: i32,
        fin: ElId,
        casenr: i32,
    ) {
        let chain: Vec<ElId> = MergeChain::new(self.g, self.merge, fin, stopat).collect();
        for &f in chain.iter().rev() {
            self.dobackward(tb, ctx, bup, f, casenr);
        }
    }

    /// `dobackward` (pangen2.c:1581): emit one step's backward move — restore any
    /// dead-after-read locals it backed up, then `undostmnt`. Returns whether a case
    /// body was emitted.
    fn dobackward(
        &mut self,
        tb: &mut Vec<u8>,
        ctx: &mut PutCtx,
        bup: &mut CaseBackup,
        eid: ElId,
        casenr: i32,
    ) -> bool {
        let node = &self.g.el(eid).node;
        let seqno = self.g.el(eid).seqno;
        if !any_undo(node) && *bup.cnt(bup.yzcnt) == 0 {
            bup.yzcnt -= 1;
            return false;
        }
        if !bup.didcase {
            tb.extend_from_slice(format!("\n\tcase {casenr}: // STATE {seqno}\n\t\t").as_bytes());
            bup.didcase = true;
        }
        // Undo the dead-variable resets this step added (LIFO).
        while *bup.cnt(bup.yzcnt) > 0 {
            *bup.cnt(bup.yzcnt) -= 1;
            let name = bup.yz.pop().expect("YZ underflow in dobackward");
            tb.extend_from_slice(format!(";\n\t/* {} */\t", bup.yz.len()).as_bytes());
            ctx.name_ref(tb, &name, "");
            bup.bup_restore_suffix(tb);
        }
        // ntyp != '.' : emit the statement's own undo.
        if !matches!(node, ElNode::Nop) {
            tb.extend_from_slice(b";\n\t\t");
            undostmnt(tb, ctx, bup, node);
        }
        bup.yzcnt -= 1;
        true
    }
}

/// The sub-sequences hanging off an element (branch options / atomic-block body /
/// unless normal+escape), for the recursive `scan_seq`/`cnt_seq` walks (mirrors
/// `spin-flow`'s internal `child_seqs`).
fn child_seqs(node: &ElNode) -> Vec<SeqId> {
    match node {
        ElNode::Branch { options, .. } => options.clone(),
        ElNode::Unless { normal, escape } => vec![*normal, *escape],
        ElNode::Seq { body, .. } => vec![*body],
        _ => Vec::new(),
    }
}

/// C's `f->sub` (`e->sub` set only in `if_seq`/`unless_seq`, flow.c:441/519) — branch
/// options and `unless` operands, but NOT atomic/d_step/block bodies (those hang off
/// `f->n->sl`, never `f->sub`). This is the recursion `seq_has_el` uses (pangen2.c:2191):
/// it steps over a nested atomic wrapper via its `nxt` (the continuation), never peering
/// inside it — so a `goto` into a *different* atomic is correctly seen as an escape.
fn sub_seqs(node: &ElNode) -> Vec<SeqId> {
    match node {
        ElNode::Branch { options, .. } => options.clone(),
        ElNode::Unless { normal, escape } => vec![*normal, *escape],
        _ => Vec::new(),
    }
}

/// Does `seq` (recursively) contain a struct-channel feature the walker cannot yet
/// render faithfully? [`crate::structexp`] expands the common case (a struct-typed
/// send/recv arg -> one arg per scalar leaf) before flow build, so this defensive gate
/// bails only on what expansion deliberately leaves behind — (a) a STRUCT-typed
/// send/recv arg that survived expansion (an unexpandable array-of-struct shape, which
/// C's `Cnt_flds` fatals on, structs.c:258, or an unresolvable type); (b) a send/recv on
/// a struct-FIELD channel (`foo.c!…`), where chan-field-as-channel needs the per-field
/// queue machinery (`qmake`/NQS/ASYNC) that is unported (the `chan_nid` descent handles
/// only its settr `tpe`); (c) a `run` with a STRUCT-typed argument, which C expands (with
/// the callee's formal params) via `Expand_Ok` (spin.y:830), also unported.
///
/// Bailing (empty pan.t/m/b, truncated pan.h) is always correct — never wrong bytes. No
/// corpus model reaches any of these.
fn seq_has_struct_chan_arg(
    g: &FlowGraph,
    syms: &SymbolTable,
    ctx: Option<&str>,
    seq: SeqId,
) -> bool {
    let is_struct = |vr: &VarRef| syms.resolve(ctx, vr).is_some_and(|r| r.type_code == STRUCT);
    // A send/recv ON a struct-field channel (`foo.c!x`) is now supported (§3.6): the
    // field's per-instance queue is registered (`facts::scan_decl_struct_chans`) and
    // `getNid`/`name` descend to the leaf field, so it is NOT a reason to bail.
    let s = g.seq(seq);
    let last = s.last;
    let mut cur = s.frst;
    while let Some(eid) = cur {
        let e = g.el(eid);
        let hit = match &e.node {
            ElNode::Stmt(Stmt::Send { args, .. }) => args
                .iter()
                .any(|a| matches!(a, Expr::Var(vr) if is_struct(vr))),
            ElNode::Stmt(Stmt::Recv { args, .. }) => args
                .iter()
                .any(|a| matches!(a, RecvArg::Var(vr) if is_struct(vr))),
            // `run P(structvar)` (a 'c'-guard `Stmt::Expr(Run)` or a run-valued rhs).
            ElNode::Stmt(s) => stmt_has_struct_run_arg(s, &is_struct),
            _ => false,
        };
        if hit {
            return true;
        }
        for sub in child_seqs(&e.node) {
            if seq_has_struct_chan_arg(g, syms, ctx, sub) {
                return true;
            }
        }
        if Some(eid) == last {
            break;
        }
        cur = e.nxt;
    }
    false
}

/// Does a statement contain a `run P(args)` where any arg is a STRUCT var? C expands
/// such args (and the callee's formal params) at parse time via `Expand_Ok`
/// (spin.y:830); that is unported, so the walker bails. Checks the statement's
/// top-level expressions (a bare `run …` guard is `Stmt::Expr(Run)`; a captured pid is
/// `Stmt::Assign(_, Run)`).
fn stmt_has_struct_run_arg(s: &Stmt, is_struct: &dyn Fn(&VarRef) -> bool) -> bool {
    let run_args = |e: &Expr| {
        matches!(e, Expr::Run { args, .. }
        if args.iter().any(|a| matches!(a, Expr::Var(vr) if is_struct(vr))))
    };
    match s {
        Stmt::Expr(e) | Stmt::Assign(_, e) => run_args(e),
        _ => false,
    }
}

/// The forward successor's element id when walking a merge chain toward `stopat`
/// (the chain's `merge_start`/`merge` target). A `goto` follows its label target,
/// then `huntele`s through any `.`/goto/break to `stopat` (so break-targets and
/// join `.`s the chain passes through are skipped, not landed on) — C's `more:`
/// walk shared by the merge loop, `nrhops`, and `lastfirst` (pangen2.c:1493-1500 /
/// 1622-1629 / 1796-1801). A non-goto follows `nxt`.
fn next_el(g: &FlowGraph, eid: ElId, stopat: i32) -> Option<ElId> {
    match &g.el(eid).node {
        ElNode::Goto {
            target: Some(t), ..
        } => {
            let t = *t;
            if g.el(t).seqno == stopat {
                Some(t)
            } else {
                Some(crate::fsm::huntele(g, t, g.el(eid).status, stopat))
            }
        }
        _ => g.el(eid).nxt,
    }
}

/// Forward walk of a merge chain from `start` toward `stopat`, yielding each merged
/// step in order (`start` itself is never yielded). This is the single place that
/// owns C's shared `more:` chain rule (pangen2.c:1492-1500 / 1622-1629 /
/// 1796-1801): advance with [`next_el`] (a `goto` `huntele`s through control-flow
/// elements toward `stopat`), then stop *before* reaching `stopat`, before a "bad
/// hop" (a step that neither merges nor is a `merge_single` — cannot happen for a
/// well-formed chain), or when the chain runs out. The three consumers — the
/// `case_cache` merge loop, [`nrhops`], and [`Walk::lastfirst`] — all drive this
/// instead of re-rolling the loop. After the walk, `bad_hop` holds the ELEMENT that
/// triggered a bad-hop stop (if any), so `case_cache` can emit its `/* stop at bad
/// hop */` diagnostic and [`nrhops`] can emit the `// bad hop … <unless> looking for
/// N -- merge …` STATE-comment note (pangen2.c:1503-1509).
struct MergeChain<'a> {
    g: &'a FlowGraph,
    merge: &'a MergeFacts,
    cur: ElId,
    stopat: i32,
    bad_hop: Option<ElId>,
    done: bool,
}

impl<'a> MergeChain<'a> {
    fn new(g: &'a FlowGraph, merge: &'a MergeFacts, start: ElId, stopat: i32) -> Self {
        MergeChain {
            g,
            merge,
            cur: start,
            stopat,
            bad_hop: None,
            done: false,
        }
    }
}

impl Iterator for MergeChain<'_> {
    type Item = ElId;

    fn next(&mut self) -> Option<ElId> {
        if self.done {
            return None;
        }
        let Some(f) = next_el(self.g, self.cur, self.stopat) else {
            self.done = true;
            return None;
        };
        // Reaching `stopat` ends the chain: the target itself is not a merged step.
        // (Checked before the bad-hop test, matching C — `stopat` is never a bad hop.)
        if self.g.el(f).seqno == self.stopat {
            self.done = true;
            return None;
        }
        // A step that neither merges nor is a merge_single is a "bad hop": stop and
        // record its seqno (cannot happen for a well-formed chain; case_cache notes it).
        let fm = self.merge.get(f);
        if fm.merge == 0 && fm.merge_single == 0 {
            self.bad_hop = Some(f);
            self.done = true;
            return None;
        }
        self.cur = f;
        Some(f)
    }
}

/// `nrhops` (pangen2.c:1476): total backups over the merge chain from `e` to its
/// `merge_start`/`merge` target — the start element plus every merged step.
fn nrhops(
    g: &FlowGraph,
    merge: &MergeFacts,
    eid: ElId,
    tm: &mut Vec<u8>,
    syms: &SymbolTable,
    context: Option<&str>,
) -> i32 {
    let m = merge.get(eid);
    let stopat = if m.merge_start != 0 {
        m.merge_start
    } else {
        m.merge
    };
    let mut cnt = nr_bup(
        &g.el(eid).node,
        &merge.get(eid).dead,
        node_is_struct_track(&g.el(eid).node, syms, context),
    );
    let mut chain = MergeChain::new(g, merge, eid, stopat);
    for f in chain.by_ref() {
        cnt += nr_bup(
            &g.el(f).node,
            &merge.get(f).dead,
            node_is_struct_track(&g.el(f).node, syms, context),
        );
    }
    // A bad hop (the chain reaches an element that neither merges nor is a
    // merge_single before `stopat`): C emits an inline STATE-comment note
    // (pangen2.c:1503-1509) — `// bad hop <file>:<ln> -- at <seqno>, <<comment>>
    // looking for <stopat> -- merge <merge>:<merge_start>:<merge_single>`.
    if let Some(badel) = chain.bad_hop {
        let fe = g.el(badel);
        let fm = merge.get(badel);
        let file = fe.file.as_deref().unwrap_or("-");
        tm.extend_from_slice(
            format!("\n\t\t// bad hop {file}:{} -- at {}, <", fe.line, fe.seqno).as_bytes(),
        );
        comment_node(tm, &fe.node, syms, context, false);
        tm.extend_from_slice(
            format!(
                "> looking for {stopat} -- merge {}:{}:{} ",
                fm.merge, fm.merge_start, fm.merge_single
            )
            .as_bytes(),
        );
    }
    cnt
}

/// `tm_predef_np`/`tt_predef_np` (pangen2.c:165-195). The `#define _T5/_T2` go to
/// pan.h (not emitted here — pan.t/pan.m reference the symbols).
fn np_demon(b: &mut Buffers, separate: u8) {
    // `-S2`: the np_ demon's forward move lives in `step_claim`, which reads bare
    // `o_pm`/`tau` params rather than `trpt->o_pm`/`tau` (tm_predef_np, pangen2.c:172-176).
    // Only that one guard line differs, so branch on the prefix (like `putstmnt`'s else).
    b.tm.extend_from_slice(b"\tcase  _T5:\t/* np_ */\n");
    if separate == 2 {
        b.tm.extend_from_slice(b"\t\tif (!((!(o_pm&4) && !(tau&128))))\n");
    } else {
        b.tm.extend_from_slice(b"\t\tif (!((!(trpt->o_pm&4) && !(trpt->tau&128))))\n");
    }
    b.tm.extend_from_slice(
        b"\t\t\tcontinue;\n\
          \t\t/* else fall through */\n\
          \tcase  _T2:\t/* true */\n\
          \t\t_m = 3; goto P999;\n",
    );
    b.tt.extend_from_slice(
        b"\t/* np_ demon: */\n\
          \ttrans[_NP_] = (Trans **) emalloc(3*sizeof(Trans *));\n\
          \tT = trans[_NP_][0] = settr(9997,0,1,_T5,0,\"(np_)\", 1,2,0);\n\
          \t    T->nxt\t  = settr(9998,0,0,_T2,0,\"(1)\",   0,2,0);\n\
          \tT = trans[_NP_][1] = settr(9999,0,1,_T5,0,\"(np_)\", 1,2,0);\n",
    );
}

fn prologue(b: &mut Buffers, nr_rdy: i32, merger: bool, separate: u8) {
    // `-S2` (claim side): a DISTINCT prologue (gensrc's else branch, pangen2.c:561-576).
    // pan_t.t heads `set_claim(void)` with an `extern` `trans`/`settr` (the model side
    // owns and allocates `trans`); pan_t.m switches on the BARE `forw`, with no
    // `IfNotBlocked` (case 1) and a bare `o_pm` (case 2); pan_t.b's `switch (t->back)`
    // has no `if (II == 0) goto R999`. `merger`/`nr_rdy` are not consulted here.
    if separate == 2 {
        b.tt.extend_from_slice(
            b"#ifndef PEG\n\
              \t#define tr_2_src(m,f,l)\n\
              #endif\n\
              void\n\
              set_claim(void)\n\
              {\tTrans *T;\n\
              \textern Trans ***trans;\n\
              \textern Trans *settr(int, int, int, int, int, char *, int, int, int);\n\n",
        );
        b.tm.extend_from_slice(
            b"#define rand\tpan_rand\n\
              #define pthread_equal(a,b)\t((a)==(b))\n\
              #if defined(HAS_CODE) && defined(VERBOSE)\n\
              \tcpu_printf(\"Pr: %d Tr: %d\\n\", II, forw);\n\
              #endif\n\
              \tswitch (forw) {\n\
              \tdefault: Uerror(\"bad forward move\");\n\
              \tcase 0:\t/* if without executable clauses */\n\
              \t\tcontinue;\n\
              \tcase 1: /* generic 'goto' or 'skip' */\n\
              \t\t_m = 3; goto P999;\n\
              \tcase 2: /* generic 'else' */\n\
              \t\tif (o_pm&1) continue;\n\
              \t\t_m = 3; goto P999;\n",
        );
        b.tb.extend_from_slice(
            b"\tswitch (t->back) {\n\
              \tdefault: Uerror(\"bad return move\");\n\
              \tcase  0: goto R999; /* nothing to undo */\n",
        );
        return;
    }

    b.tt.extend_from_slice(
        b"#ifdef PEG\n\
          struct T_SRC {\n\
          \tchar *fl; int ln;\n\
          } T_SRC[NTRANS];\n\n\
          void\n\
          tr_2_src(int m, char *file, int ln)\n\
          {\tT_SRC[m].fl = file;\n\
          \tT_SRC[m].ln = ln;\n\
          }\n\n\
          void\n\
          putpeg(int n, int m)\n\
          {\tprintf(\"%5d\ttrans %4d \", m, n);\n\
          \tprintf(\"%s:%d\\n\",\n\
          \t\tT_SRC[n].fl, T_SRC[n].ln);\n\
          }\n",
    );
    // merger=0 (a `provided` model): the settr tails emit `tr_2_src(...)` calls, so
    // when PEG is off they need a no-op macro (pangen2.c:531-534). Merged models emit
    // no such calls, so the `#else` is omitted.
    if !merger {
        b.tt.extend_from_slice(b"#else\n#define tr_2_src(m,f,l)\n");
    }
    b.tt.extend_from_slice(
        b"#endif\n\n\
          void\n\
          settable(void)\n\
          {\tTrans *T;\n\
          \tTrans *settr(int, int, int, int, int, char *, int, int, int);\n\n",
    );
    b.tt.extend_from_slice(
        format!(
            "\ttrans = (Trans ***) emalloc({}*sizeof(Trans **));\n",
            nr_rdy + 1
        )
        .as_bytes(),
    );

    // `-S1`: the model side dispatches transition 0 (the claim) into the separately
    // compiled `step_claim()` before the normal forward-move switch (pangen2.c:543-549).
    if separate == 1 {
        b.tm.extend_from_slice(
            b"\tif (II == 0)\n\
              \t{ _m = step_claim(trpt->o_pm, trpt->tau, tt, ot, t);\n\
              \t  if (_m) goto P999; else continue;\n\
              \t} else\n",
        );
    }
    b.tm.extend_from_slice(
        b"#define rand\tpan_rand\n\
          #define pthread_equal(a,b)\t((a)==(b))\n\
          #if defined(HAS_CODE) && defined(VERBOSE)\n\
          \t#ifdef BFS_PAR\n\
          \t\tbfs_printf(\"Pr: %d Tr: %d\\n\", II, t->forw);\n\
          \t#else\n\
          \t\tcpu_printf(\"Pr: %d Tr: %d\\n\", II, t->forw);\n\
          \t#endif\n\
          #endif\n\
          \tswitch (t->forw) {\n\
          \tdefault: Uerror(\"bad forward move\");\n\
          \tcase 0:\t/* if without executable clauses */\n\
          \t\tcontinue;\n\
          \tcase 1: /* generic 'goto' or 'skip' */\n\
          \t\tIfNotBlocked\n\
          \t\t_m = 3; goto P999;\n\
          \tcase 2: /* generic 'else' */\n\
          \t\tIfNotBlocked\n\
          \t\tif (trpt->o_pm&1) continue;\n\
          \t\t_m = 3; goto P999;\n",
    );

    // `-S1`: the claim's backward moves live in `step_claim`, so `rev_move` skips
    // transition 0 up front (pangen2.c:595-596).
    if separate == 1 {
        b.tb.extend_from_slice(b"\tif (II == 0) goto R999;\n");
    }
    b.tb.extend_from_slice(
        b"\tswitch (t->back) {\n\
          \tdefault: Uerror(\"bad return move\");\n\
          \tcase  0: goto R999; /* nothing to undo */\n",
    );
}

// ---- per-element renderers ----
//
// The executable-C side (`putstmnt`/`undostmnt`) lives in `putstmnt.rs` (the
// `PutCtx` methods); these are the thin element-level dispatchers plus the
// human-readable `comment` side.

/// `comment`/`comwork` for an element node (pangen3.c) — human-readable text for
/// the settr `"txt"` field and the pan.m `// STATE` comment. `syms`/`context` resolve
/// the `printm` mtype-list name; `in_settr` is true for the settr `"txt"` (quotes the
/// list with `'`) and false for the `// STATE` comment (quotes with `"`), matching C's
/// `in_settr` global (pangen3.c:482-486).
/// C's `check_track(now) == STRUCT` (pangen2.c:113): the synthetic decl-init node a
/// bare struct/typedef declaration builds (`foo = 0`, `keep_track_off`, spin.y:442)
/// renders as a NO-CODE element — empty label, empty body, no backup. In valid
/// Promela the ONLY assignment whose lvalue is a whole struct-typed variable (bare
/// name, no field, no index) is that synthetic node — a user-written whole-struct
/// assignment fatals in the parser — so this structural test is an exact, faithful
/// stand-in for C's pointer-identity `keep_track` list.
pub(crate) fn is_struct_track(lhs: &VarRef, syms: &SymbolTable, context: Option<&str>) -> bool {
    lhs.field.is_none()
        && lhs.index.is_none()
        && syms
            .lookup(context, &lhs.name)
            .is_some_and(|s| s.type_code == STRUCT)
}

/// [`is_struct_track`] lifted to an element node.
fn node_is_struct_track(node: &ElNode, syms: &SymbolTable, context: Option<&str>) -> bool {
    matches!(node, ElNode::Stmt(Stmt::Assign(lhs, _)) if is_struct_track(lhs, syms, context))
}

pub(crate) fn comment_node(
    b: &mut Vec<u8>,
    node: &ElNode,
    syms: &SymbolTable,
    context: Option<&str>,
    in_settr: bool,
) {
    match node {
        // printf: `printf('<fmt>',arg,...)` — the format with `"`->`'` and doubled
        // backslashes, then each argument terse, comma-joined (pangen3.c:448-467).
        ElNode::Stmt(Stmt::Print { fmt, args }) => {
            b.extend_from_slice(b"printf('");
            for &c in fmt.as_bytes() {
                match c {
                    b'\\' => b.extend_from_slice(b"\\\\"),
                    b'"' => b.push(b'\''),
                    _ => b.push(c),
                }
            }
            b.push(b'\'');
            for a in args {
                b.push(b',');
                crate::comment::comwork(b, a, &syms.mtypes);
            }
            b.push(b')');
        }
        // 'c' guard: `Cat3("(", lft, ")")` wraps comwork in one extra paren — e.g.
        // `(state==1)` becomes `((state==1))`, and `run A(1,3)` becomes
        // `(run A(1,3))` (pangen3.c:429).
        ElNode::Stmt(Stmt::Expr(e)) => {
            b.push(b'(');
            crate::comment::comwork(b, e, &syms.mtypes);
            b.push(b')');
        }
        // ASGN: `lhs = rhs`, both terse (pangen3.c:441). A tracked whole-struct
        // decl-init (`check_track == STRUCT`, pangen3.c:442) renders NOTHING — an
        // empty label — so the settr/pan.m comment is blank.
        ElNode::Stmt(Stmt::Assign(lhs, rhs)) => {
            if is_struct_track(lhs, syms, context) {
                return;
            }
            // A bare array LHS (the inline array-list init's `zx`) renders `a[0]`, like
            // C's `putname` (pangen2.c:3331); `array_base_zero` is a no-op otherwise.
            let lhs = crate::comment::array_base_zero(lhs, syms, context);
            crate::comment::comwork(b, &Expr::Var(lhs.into_owned()), &syms.mtypes);
            b.extend_from_slice(b" = ");
            crate::comment::comwork(b, rhs, &syms.mtypes);
        }
        // `i++`/`i--`: rendered as the `i = (i ± 1)` assign they lower to.
        ElNode::Stmt(Stmt::Incr(v)) | ElNode::Stmt(Stmt::Decr(v)) => {
            let add = matches!(node, ElNode::Stmt(Stmt::Incr(_)));
            crate::comment::comwork(b, &Expr::Var(v.clone()), &syms.mtypes);
            b.extend_from_slice(b" = ");
            crate::comment::comwork(b, &crate::putstmnt::incr_rhs(v, add), &syms.mtypes);
        }
        // channel send: `ch!arg,arg` (`!!` when sorted) (pangen3.c:365).
        ElNode::Stmt(Stmt::Send { chan, args, sorted }) => {
            crate::comment::comwork(b, &Expr::Var(chan.clone()), &syms.mtypes);
            b.extend_from_slice(if *sorted { b"!!" } else { b"!" });
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    b.push(b',');
                }
                crate::comment::comwork(b, a, &syms.mtypes);
            }
        }
        // channel recv: `ch?arg,arg` (`??` random, `<…>` poll) (pangen3.c:372).
        ElNode::Stmt(Stmt::Recv {
            chan,
            args,
            random,
            poll,
        }) => {
            crate::comment::comwork(b, &Expr::Var(chan.clone()), &syms.mtypes);
            b.push(b'?');
            if *random {
                b.push(b'?');
            }
            if *poll {
                b.push(b'<');
            }
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    b.push(b',');
                }
                match a {
                    spin_ast::RecvArg::Var(v) => {
                        crate::comment::comwork(b, &Expr::Var(v.clone()), &syms.mtypes)
                    }
                    // Const-match renders its constant bare (number or mtype name), like
                    // comment.rs `rarg` — never `eval(...)`.
                    spin_ast::RecvArg::Const(e) => crate::comment::comwork(b, e, &syms.mtypes),
                    spin_ast::RecvArg::Eval(e) => {
                        b.extend_from_slice(b"eval(");
                        crate::comment::comwork(b, e, &syms.mtypes);
                        b.push(b')');
                    }
                    // A struct `eval` prints its FIRST leaf only (pangen3.c:415-418) —
                    // see `comment::rarg`.
                    spin_ast::RecvArg::EvalList(es) => {
                        b.extend_from_slice(b"eval(");
                        crate::comment::comwork(b, &es[0], &syms.mtypes);
                        b.push(b')');
                    }
                }
            }
            if *poll {
                b.push(b'>');
            }
        }
        // assert: `assert(<terse-expr>)` (pangen3.c:515).
        ElNode::Stmt(Stmt::Assert(e)) => {
            b.extend_from_slice(b"assert(");
            crate::comment::comwork(b, e, &syms.mtypes);
            b.push(b')');
        }
        // printm: `printm(<arg>, '<list>')` (settr) / `printm(<arg>, "<list>")` (STATE),
        // or `printm(<arg>, 0)` for a non-mtype arg (pangen3.c:468-489). A bare mtype
        // constant renders as its number (like putstmnt's ismtyp); a variable is terse.
        ElNode::Stmt(Stmt::Printm(e)) => {
            b.extend_from_slice(b"printm(");
            if let Expr::Mtype(name) = e.as_ref() {
                let v = syms.mtypes.value_of(name).unwrap_or(0);
                b.extend_from_slice(v.to_string().as_bytes());
            } else {
                crate::comment::comwork(b, e, &syms.mtypes);
            }
            match crate::comment::printm_list_name(syms, context, e) {
                Some(list) if in_settr => b.extend_from_slice(format!(", '{list}')").as_bytes()),
                Some(list) => b.extend_from_slice(format!(", \"{list}\")").as_bytes()),
                None => b.extend_from_slice(b", 0)"),
            }
        }
        ElNode::Stmt(Stmt::Else) => b.extend_from_slice(b"else"),
        // c_code / c_expr settr echo: `{name}` (pangen3.c:512-513, `{%s}`).
        ElNode::Stmt(Stmt::CCode { name, .. }) => {
            b.push(b'{');
            b.extend_from_slice(name.as_bytes());
            b.push(b'}');
        }
        // Branch / control elements (pangen3.c:517-527).
        ElNode::Branch {
            kind: BranchKind::If,
            ..
        } => b.extend_from_slice(b"IF"),
        ElNode::Branch {
            kind: BranchKind::Do,
            ..
        } => b.extend_from_slice(b"DO"),
        // atomic/`{…}` wrapper text (pangen3.c:523-525). D_STEP appends the line
        // number (`D_STEP%d`) but d_step is gated out of the walker for now.
        ElNode::Seq {
            kind: SeqKind::Atomic,
            ..
        } => b.extend_from_slice(b"ATOMIC"),
        ElNode::Seq {
            kind: SeqKind::Block,
            ..
        } => b.extend_from_slice(b"sub-sequence"),
        ElNode::Seq {
            kind: SeqKind::DStep,
            ..
        } => b.extend_from_slice(b"D_STEP"),
        // `unless` wrapper (pangen3.c:528) — reached e.g. by the `nrhops` bad-hop note
        // when the merge chain hops onto an `unless` escape element.
        ElNode::Unless { .. } => b.extend_from_slice(b"unless"),
        ElNode::Nop => b.extend_from_slice(b".(goto)"),
        ElNode::Break => b.extend_from_slice(b"break"),
        ElNode::Goto { label, .. } => {
            b.extend_from_slice(b"goto ");
            b.extend_from_slice(label.as_bytes());
        }
        ElNode::Stop => b.extend_from_slice(b"-end-"),
        // set_priority(a, b) source form (pangen3.c:406), both args terse.
        ElNode::Stmt(Stmt::SetPriority(a, bexpr)) => {
            b.extend_from_slice(b"set_priority(");
            crate::comment::comwork(b, a, &syms.mtypes);
            b.extend_from_slice(b", ");
            crate::comment::comwork(b, bexpr, &syms.mtypes);
            b.push(b')');
        }
        _ => {}
    }
}

/// `putstmnt` (pangen2.c:2389) at the element level: dispatch the leaf node to the
/// `PutCtx` statement renderer, or emit the `@` end-state inline (it is not a
/// `Stmt`).
fn putstmnt(b: &mut Vec<u8>, ctx: &mut PutCtx, bup: &mut CaseBackup, node: &ElNode) {
    match node {
        ElNode::Stmt(s) => ctx.stmt(b, bup, s),
        // @ end state (pangen2.c:3296): optional TstOnly guard, then Bailout
        // (GenCode off -> "continue").
        ElNode::Stop => {
            // The event-trace monitor's end state returns 0 (pangen2.c:3297) — it is
            // never a runnable process, so it does not delproc.
            if ctx.is_event {
                b.extend_from_slice(b"return 0");
            } else {
                if ctx.tst_only() {
                    b.extend_from_slice(b"if (TstOnly)\n\t\t\treturn (II+1 == now._nr_pr);\n\t\t");
                }
                b.extend_from_slice(b"if (!delproc(1, II)) continue");
            }
        }
        _ => {}
    }
}

/// `undostmnt` (pangen4.c:21) at the element level.
fn undostmnt(b: &mut Vec<u8>, ctx: &mut PutCtx, bup: &mut CaseBackup, node: &ElNode) {
    match node {
        ElNode::Stmt(s) => ctx.undostmnt(b, bup, s),
        ElNode::Stop => b.extend_from_slice(b"p_restor(II);\n\t\t"), // pangen4.c:155
        _ => {}
    }
}

/// `any_undo` (pangen4.c:208) — does the backward move need a case? `@` always
/// undoes (`p_restor`); ASGN restores its old value; a `'c'` guard, `printf`, or
/// `assert` undoes only when it contains a `run` (`any_oper(now, RUN)` — the spawned
/// process must be deleted on backtrack); `else`/goto do not.
fn any_undo(node: &ElNode) -> bool {
    match node {
        ElNode::Stop => true,
        // ASGN/incr/decr restore the old value; send -> `unsend`, recv -> `unrecv`;
        // set_priority -> restore the target's priority from `o_priority`.
        ElNode::Stmt(
            Stmt::Assign(..)
            | Stmt::Incr(_)
            | Stmt::Decr(_)
            | Stmt::Send { .. }
            | Stmt::Recv { .. }
            | Stmt::SetPriority(..),
        ) => true,
        ElNode::Stmt(Stmt::Expr(e)) => globals::expr_has_run(e),
        ElNode::Stmt(Stmt::Print { args, .. }) => args.iter().any(globals::expr_has_run),
        ElNode::Stmt(Stmt::Assert(e)) => globals::expr_has_run(e),
        // c_code: C's `any_undo` default arm returns 1 — the whole step is undone
        // by `sv_restor()` (pangen4.c:185-187/221).
        ElNode::Stmt(Stmt::CCode { .. }) => true,
        _ => false,
    }
}

/// C4 generic-case routing (pangen2.c:1901-1929): the predefined move number for a
/// transition that needs no per-state pan.m/pan.b case — `else` -> 2 (generic else),
/// a `'c'` skip/true guard (`(1)`) -> 1 (generic goto/skip) — or `None` for a
/// statement that needs a real `case_cache` case. `.`/goto/break are also generic in
/// the C (case 1) but defer to 8.E8 since they need `huntele` for their next state.
fn generic_casenr(node: &ElNode) -> Option<i32> {
    match node {
        ElNode::Stmt(Stmt::Else) => Some(2),
        // `.` join, `do` break-target, and `goto`/`break` (case 1 generic goto/skip).
        ElNode::Nop | ElNode::Break | ElNode::Goto { .. } => Some(1),
        ElNode::Stmt(Stmt::Expr(e)) if matches!(**e, Expr::Const(1)) => Some(1),
        _ => None,
    }
}

/// `getweight` (pangen2.c:3501): the `_m = <weight>` value. `'r'` (recv) weighs 4,
/// `'s'` (send) 2, a `'c'` guard containing `timeout` 1 (`has_typ(lft, TIMEOUT)`);
/// everything else is the default 3.
fn getweight(node: &ElNode) -> i32 {
    match node {
        ElNode::Stmt(Stmt::Recv { .. }) => 4,
        ElNode::Stmt(Stmt::Send { .. }) => 2,
        ElNode::Stmt(Stmt::Expr(e)) if expr_has_timeout(e) => 1,
        _ => 3,
    }
}

/// `has_typ(now, TIMEOUT)` (pangen2.c:3516) — does an expression contain `timeout`?
fn expr_has_timeout(e: &Expr) -> bool {
    match e {
        Expr::Timeout => true,
        Expr::Bin(_, l, r) => expr_has_timeout(l) || expr_has_timeout(r),
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
            expr_has_timeout(x)
        }
        Expr::Cond(c, t, f) => expr_has_timeout(c) || expr_has_timeout(t) || expr_has_timeout(f),
        _ => false,
    }
}

/// `nr_bup` (pangen2.c:1436): the number of value backups a step needs — its own
/// lvalue backup (1 for an ASGN) plus one per dead-variable reset. (`good_dead`
/// already excluded the `x = 0` special-2 case from `dead`, so each entry counts.)
fn nr_bup(node: &ElNode, dead: &[DeadVar], is_track: bool) -> i32 {
    let mut nr = 0;
    // `check_track == STRUCT` (pangen2.c:1443): a tracked whole-struct decl-init
    // has no value to back up (its forward move emits nothing).
    if !is_track
        && matches!(
            node,
            ElNode::Stmt(Stmt::Assign(..) | Stmt::Incr(_) | Stmt::Decr(_))
        )
    {
        nr += 1;
    }
    // recv backs up each store var, plus one extra when `now->val >= 1` — i.e. a random
    // (`??`) OR a poll (`?<…>`) receive (pangen2.c:1446-1450). The `random || poll` bump
    // is why a poll statement's backup uses the vector `bup.ovals[]` slots.
    if let ElNode::Stmt(Stmt::Recv {
        args, random, poll, ..
    }) = node
    {
        if *random || *poll {
            nr += 1;
        }
        nr += args
            .iter()
            .filter(|a| matches!(a, spin_ast::RecvArg::Var(_)))
            .count() as i32;
    }
    nr += dead.len() as i32;
    nr
}

fn is_recv(node: &ElNode) -> bool {
    matches!(node, ElNode::Stmt(Stmt::Recv { .. }))
}

/// The per-claim-state verbose reporting block (pangen2.c:1757-1780): a
/// `#if defined(VERI) && !defined(NP)` guard that, under `verbose`, prints the
/// claim's current state number and source line exactly once (a `reported<seqno>`
/// static). The `#if NCLAIMS>1` arm names the claim (`procname[spin_c_typ[nn]]`);
/// the `#else` arm is the single-claim form. Emitted before `reached[..]` for every
/// claim state; keyed on the element `seqno`.
fn put_claim_report(b: &mut Vec<u8>, seqno: i32) {
    b.extend_from_slice(b"\n#if defined(VERI) && !defined(NP)\n");
    b.extend_from_slice(b"#if NCLAIMS>1\n\t\t");
    b.extend_from_slice(format!("{{\tstatic int reported{seqno} = 0;\n\t\t").as_bytes());
    b.extend_from_slice(format!("\tif (verbose && !reported{seqno})\n\t\t").as_bytes());
    b.extend_from_slice(b"\t{\tint nn = (int) ((Pclaim *)pptr(0))->_n;\n\t\t");
    b.extend_from_slice(b"\t\tprintf(\"depth %ld: Claim %s (%d), state %d (line %d)\\n\",\n\t\t");
    b.extend_from_slice(b"\t\t\tdepth, procname[spin_c_typ[nn]], nn, ");
    b.extend_from_slice(
        b"(int) ((Pclaim *)pptr(0))->_p, src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);\n\t\t",
    );
    b.extend_from_slice(format!("\t\treported{seqno} = 1;\n\t\t").as_bytes());
    b.extend_from_slice(b"\t\tfflush(stdout);\n\t\t");
    b.extend_from_slice(b"}\t}\n");
    b.extend_from_slice(b"#else\n\t\t");
    b.extend_from_slice(format!("{{\tstatic int reported{seqno} = 0;\n\t\t").as_bytes());
    b.extend_from_slice(format!("\tif (verbose && !reported{seqno})\n\t\t").as_bytes());
    b.extend_from_slice(b"\t{\tprintf(\"depth %d: Claim, state %d (line %d)\\n\",\n\t\t");
    b.extend_from_slice(b"\t\t\t(int) depth, (int) ((Pclaim *)pptr(0))->_p, ");
    b.extend_from_slice(b"src_claim[ (int) ((Pclaim *)pptr(0))->_p ]);\n\t\t");
    b.extend_from_slice(format!("\t\treported{seqno} = 1;\n\t\t").as_bytes());
    b.extend_from_slice(b"\t\tfflush(stdout);\n\t\t");
    b.extend_from_slice(b"}\t}\n");
    b.extend_from_slice(b"#endif\n");
    b.extend_from_slice(b"#endif\n\t\t");
}

#[cfg(test)]
mod tests {
    use super::*;
    use spin_ast::{BinOp, VarRef};

    fn comment(node: &ElNode) -> String {
        let mut b = Vec::new();
        comment_node(&mut b, node, &SymbolTable::default(), None, false);
        String::from_utf8(b).unwrap()
    }

    // The settr `"txt"` (and pan.m `// STATE` comment) forms for the kinds the
    // merger will wire through, pinned to p95.2's pan.t golden:
    // `"((state==1))"`, `"state = set"`, `"(run A(1,3))"`.
    #[test]
    fn comment_guard_double_parens() {
        let guard = Stmt::Expr(Box::new(Expr::Bin(
            BinOp::Eq,
            Box::new(Expr::Var(VarRef::scalar("state"))),
            Box::new(Expr::Const(1)),
        )));
        assert_eq!(comment(&ElNode::Stmt(guard)), "((state==1))");
    }

    #[test]
    fn comment_assign_terse() {
        let asgn = Stmt::Assign(
            VarRef::scalar("state"),
            Box::new(Expr::Var(VarRef::scalar("set"))),
        );
        assert_eq!(comment(&ElNode::Stmt(asgn)), "state = set");
    }

    #[test]
    fn comment_run_guard() {
        // `run A(1,3)` is a 'c'-wrapped RUN: comwork renders the run, the 'c'
        // wrapper adds the outer parens.
        let run = Stmt::Expr(Box::new(Expr::Run {
            name: "A".into(),
            args: vec![Expr::Const(1), Expr::Const(3)],
            priority: None,
            line: 1,
        }));
        assert_eq!(comment(&ElNode::Stmt(run)), "(run A(1,3))");
    }

    // C2: printf comment appends terse, comma-joined args (matches the golden form
    // `printf('MSC: %d is prime\\n',prime)`).
    #[test]
    fn comment_printf_with_args() {
        let p = Stmt::Print {
            fmt: "val %d".into(),
            args: vec![Expr::Var(VarRef::scalar("x"))],
        };
        assert_eq!(comment(&ElNode::Stmt(p)), "printf('val %d',x)");
    }

    // 8.E6: printm carries the arg's mtype-list name — `'list'` in the settr `"txt"`,
    // `"list"` in the `// STATE` comment (C `in_settr`), and `, 0` for a non-mtype arg.
    #[test]
    fn comment_printm_list_name_and_settr_quotes() {
        use spin_ast::Vis;
        let mk = |name: &str, mt: Option<&str>| spin_sym::Symbol {
            name: name.into(),
            type_code: if mt.is_some() {
                spin_sym::MTYPE
            } else {
                spin_sym::BYTE
            },
            nbits: 0,
            nel: 1,
            is_array: false,
            context: None,
            user_type: None,
            mtype_name: mt.map(str::to_string),
            vis: Vis::None,
            nid: 0,
            no_init: false,
        };
        let mut syms = SymbolTable::new();
        syms.syms.push(mk("x", Some("colors"))); // mtype:colors x
        syms.syms.push(mk("y", None)); // plain byte y
        let render = |v: &str, in_settr: bool| {
            let mut b = Vec::new();
            let node = ElNode::Stmt(Stmt::Printm(Box::new(Expr::Var(VarRef::scalar(v)))));
            comment_node(&mut b, &node, &syms, None, in_settr);
            String::from_utf8(b).unwrap()
        };
        assert_eq!(render("x", true), "printm(x, 'colors')"); // settr "txt"
        assert_eq!(render("x", false), "printm(x, \"colors\")"); // // STATE
        assert_eq!(render("y", true), "printm(y, 0)"); // non-mtype -> 0
    }

    // C6: the gate must reject statements the renderer cannot handle, or the
    // walker would panic (`unreachable!`) over the whole corpus.
    #[test]
    fn gate_admits_printm_rejects_unsupported_index() {
        // 8.E6: printm is now supported (renders `printm(<arg>, "<list>"|0)`).
        assert!(node_supported(&ElNode::Stmt(Stmt::Printm(Box::new(
            Expr::Const(1)
        )))));
        // C6: an array index that is a still-unrenderable expr (an undecomposed remote
        // label ref, the safety-net `=> false` arm) is unrenderable.
        let remote_idx = VarRef {
            name: "a".into(),
            index: Some(Box::new(Expr::RemoteLabel {
                proc: "P".into(),
                index: None,
                label: "L".into(),
                line: 1,
            })),
            field: None,
        };
        assert!(!node_supported(&ElNode::Stmt(Stmt::Assign(
            remote_idx,
            Box::new(Expr::Const(1))
        ))));
        // 8.E11: a poll `q?[..]` index IS now renderable (C's `'R'` node).
        let poll_idx = VarRef {
            name: "a".into(),
            index: Some(Box::new(Expr::Recv {
                chan: VarRef::scalar("q"),
                args: vec![],
                random: false,
            })),
            field: None,
        };
        assert!(node_supported(&ElNode::Stmt(Stmt::Assign(
            poll_idx,
            Box::new(Expr::Const(1))
        ))));
        // 8.E12: a `len(ch)` index IS now renderable (channel-status ops supported).
        let len_idx = VarRef {
            name: "a".into(),
            index: Some(Box::new(Expr::Len(VarRef::scalar("q")))),
            field: None,
        };
        assert!(node_supported(&ElNode::Stmt(Stmt::Assign(
            len_idx,
            Box::new(Expr::Const(1))
        ))));
        // sanity: a plain assign and a const-index assign are supported.
        assert!(node_supported(&ElNode::Stmt(Stmt::Assign(
            VarRef::scalar("x"),
            Box::new(Expr::Const(1))
        ))));
        let const_idx = VarRef {
            name: "a".into(),
            index: Some(Box::new(Expr::Const(0))),
            field: None,
        };
        assert!(node_supported(&ElNode::Stmt(Stmt::Assign(
            const_idx,
            Box::new(Expr::Const(1))
        ))));
    }

    // C3: a guard containing `timeout` weighs 1, else 3 (pangen2.c getweight).
    #[test]
    fn getweight_timeout_guard_is_one() {
        let bare = ElNode::Stmt(Stmt::Expr(Box::new(Expr::Timeout)));
        assert_eq!(getweight(&bare), 1);
        let combined = ElNode::Stmt(Stmt::Expr(Box::new(Expr::Bin(
            BinOp::And,
            Box::new(Expr::Timeout),
            Box::new(Expr::Var(VarRef::scalar("x"))),
        ))));
        assert_eq!(getweight(&combined), 1);
        let normal = ElNode::Stmt(Stmt::Expr(Box::new(Expr::Var(VarRef::scalar("x")))));
        assert_eq!(getweight(&normal), 3);
    }

    // Atomic/block wrapper comments (pangen3.c:523-525): the settr `"txt"` for a
    // `put_sub` head. d_step appends a line number in C but is gated out here.
    #[test]
    fn comment_seq_wrappers() {
        let atomic = ElNode::Seq {
            kind: spin_flow::SeqKind::Atomic,
            body: 0,
        };
        assert_eq!(comment(&atomic), "ATOMIC");
        let block = ElNode::Seq {
            kind: spin_flow::SeqKind::Block,
            body: 0,
        };
        assert_eq!(comment(&block), "sub-sequence");
    }

    // review A2: an `atomic` that references a global and contains an inner `if`
    // gets `mark_seq` — so the branch head + option `settr` carry g=1 (the I_GLOB
    // stand-in via forced AllGlobal), not the previously hard-coded 0. Latent in the
    // corpus (no passing model has this shape yet), so this is the gate.
    #[test]
    fn atomic_inner_branch_emits_global_flag() {
        let src = "bool flag;\ninit { atomic { flag -> if :: flag -> skip :: else fi } }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let t = String::from_utf8(pan.pan_t).unwrap();
        assert!(
            t.contains("\"IF\", 1,"),
            "branch g=1 inside marked atomic:\n{t}"
        );
        assert!(!t.contains("\"IF\", 0,"), "no branch g=0 expected:\n{t}");
    }

    // fix_dest CHECK2 (flow.c:768) -> settr I_GLOB (pangen2.c:1890): a `proc@label`
    // remote reference marks the label's state global. A *local* assignment `y = 1`
    // (has_global=0) at a remotely-referenced label — and a `goto` entering it — carry
    // Global_ref=1. Verified against `./Src/spin -a` on this exact model.
    #[test]
    fn remote_label_ref_marks_state_global() {
        let src = "active proctype P() { byte y; L: y = 1; goto L }\nltl { [] P@L }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let t = String::from_utf8(pan.pan_t).unwrap();
        assert!(t.contains("\"y = 1\", 1,"), "labeled local is global:\n{t}");
        assert!(
            t.contains("\"goto L\", 1,"),
            "goto into CHECK2 state is global:\n{t}"
        );

        // Negative control: no remote ref -> the same local assignment is NOT global.
        let src2 = "active proctype P() { byte y; L: y = 1; goto L }\n";
        let prog2 = spin_parser::parse_program(src2).expect("parse");
        let pan2 = crate::generate(&prog2, "t.pml").expect("generate");
        let t2 = String::from_utf8(pan2.pan_t).unwrap();
        assert!(
            t2.contains("\"y = 1\", 0,"),
            "no ref -> local is not global:\n{t2}"
        );
        assert!(
            t2.contains("\"goto L\", 0,"),
            "no ref -> goto not global:\n{t2}"
        );
    }

    // Review fix #3 (codex): a remote ref in an INIT body also marks the target state
    // CHECK2 — C's rem_lab/fix_dest fire wherever the ref parses (not just proctypes/claims).
    #[test]
    fn remote_ref_in_init_marks_state_global() {
        let src = "active proctype P() { byte y; L: y = 1; goto L }\ninit { assert(P@L) }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let t = String::from_utf8(crate::generate(&prog, "t.pml").expect("gen").pan_t).unwrap();
        assert!(
            t.contains("\"y = 1\", 1,"),
            "init ref marks label global:\n{t}"
        );
    }

    // Review fix #4 (codex): a remote ref to a label ON an atomic marks the ATOMIC head
    // and its first inner element global (C's `s->frst->status |= I_GLOB`, pangen2.c:1260),
    // but NOT the merged tail elements. Verified against `./Src/spin -a`.
    #[test]
    fn remote_ref_on_atomic_marks_head_and_first() {
        let src =
            "active proctype P() { byte y; L: atomic { y = 1; y = 2 }; goto L }\nltl f { [] (P@L) }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let t = String::from_utf8(crate::generate(&prog, "t.pml").expect("gen").pan_t).unwrap();
        // The user-proctype ATOMIC first element (y=1) is global; y=2 is a merged stub.
        assert!(
            t.contains("\"y = 1\", 1,"),
            "atomic first element global:\n{t}"
        );
        assert!(
            t.contains("\"y = 2\",0,0,0)"),
            "atomic merged tail is a stub:\n{t}"
        );
    }

    // 8.E10: a rendezvous (`u_sync`) send/recv emits the `boq` handshake. Pure
    // rendezvous (u_sync>0, u_async==0): the send appends `{ boq = <ch>; }` after
    // qsend (unguarded, pangen2.c:2655); the recv gains a `if (boq != <ch>)
    // continue;` pre-guard before its `q_len` block (2760) and a `if (q_zero(<ch>))
    // { boq = -1; ...fairness }` release tail (3012).
    #[test]
    fn rendezvous_send_recv_emit_boq_handshake() {
        let src = "chan c = [0] of { int };\n\
                   active proctype S() { c!1 }\n\
                   active proctype R() { int x; c?x }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        // send-side handshake (pure form: no q_zero guard).
        assert!(
            m.contains("qsend(now.c, 0, 1, 1);\n\t\t{ boq = now.c; }"),
            "pure send boq:\n{m}"
        );
        assert!(
            !m.contains("if (q_zero(now.c)) { boq = now.c; }"),
            "pure send must not use the mixed q_zero guard:\n{m}"
        );
        // recv-side pre-guard (pure form) directly precedes the q_len block.
        assert!(
            m.contains("if (boq != now.c) continue;\n\t\tif (q_len(now.c) == 0) continue"),
            "pure recv boq pre-guard:\n{m}"
        );
        // recv-side release tail.
        assert!(
            m.contains("if (q_zero(now.c))\n\t\t{\tboq = -1;"),
            "recv boq release:\n{m}"
        );
    }

    // 8.E11: a channel *poll* used as a guard expression `ch?[const]` is C's `'R'`
    // node (pangen2.c:3039), distinct from the `'r'` recv statement. In an async model
    // the non-random poll takes the IF branch: `(q_len(ch) > 0 && qrecv(ch,0,i,0) ==
    // <const>)`, wrapped by the `'c'` guard (`if (!(…)) continue`). The pan.t comment
    // renders the source form `(ch?[const])` (comwork already handles it), so admitting
    // the poll lets the whole model walk instead of bailing to empty.
    #[test]
    fn poll_guard_expr_emits_r_node() {
        // mtype numbering is reverse-declaration (a=2, b=1), so `c?[a]` matches 2.
        let src = "mtype = { a, b };\n\
                   chan c = [1] of { mtype };\n\
                   active proctype P() { do :: c?[a] -> break od }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        let t = String::from_utf8(pan.pan_t).unwrap();
        // executable poll (IF branch, async, no xu/sync prefix), wrapped by the `'c'`
        // guard.
        assert!(
            m.contains("if (!((q_len(now.c) > 0 \\\n\t\t&& qrecv(now.c, 0, 0, 0) == 2)))"),
            "poll IF-branch executable:\n{m}"
        );
        // pan.t settr comment keeps the source form.
        assert!(t.contains("(c?[a])"), "poll settr comment:\n{t}");
    }

    // 8.E11 (review fix): the poll `'R'` node's has_xu prefix (q_R_check/q_S_check) is
    // gated by C on `!terse && !TestOnly && has_xu` (pangen2.c:3040) — NOT on the
    // has_enabled/has_priority runtime-guard flag. An earlier cut wrongly suppressed it
    // for a has_xu poll in a `priority` proctype; the prefix must still appear.
    #[test]
    fn poll_expr_xu_prefix_ignores_priority() {
        let src = "mtype = { red };\n\
                   chan c = [1] of { mtype };\n\
                   active proctype P() priority 2 { xr c; do :: c?[red] -> break od }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        assert!(
            m.contains("q_R_check(now.c, II)) &&\n\t\t(!(q_claim[now.c]&2) || q_S_check(now.c, II)) &&\n#endif\n\t\t(q_len(now.c) > 0"),
            "has_xu poll must emit the xu prefix even with priority:\n{m}"
        );
    }

    // 8.E11 (review fix): a *random* poll `ch??[args]` selects the branch by C's
    // `now->val == 0 || i == j` where `i`=total args, `j`=var args — so `i == j` means
    // ALL args are var. A random poll with a CONST arg (i != j) takes the ELSE branch
    // (`Q_has`); a random poll with only VAR args (i == j) takes the IF branch
    // (`(q_len > 0)`, vars dropped). No corpus model uses `??[`, so this locks the
    // faithful mechanism directly against the C oracle's rendering.
    #[test]
    fn random_poll_branch_matches_val_eq_ij() {
        // random poll with a const arg -> ELSE (Q_has), a=2, Mpars=1 (no padding).
        let src_c = "mtype = { a, b };\n\
                     chan c = [1] of { mtype };\n\
                     active proctype P() { do :: c??[a] -> break od }\n";
        let prog = spin_parser::parse_program(src_c).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        assert!(
            m.contains("if (!(Q_has(now.c, 1, 2)))"),
            "random poll const arg -> Q_has:\n{m}"
        );

        // random poll with only a var arg -> IF branch (`(q_len > 0)`, var dropped).
        let src_v = "chan c = [1] of { int };\n\
                     active proctype P() { int x; do :: c??[x] -> break od }\n";
        let prog = spin_parser::parse_program(src_v).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        assert!(
            m.contains("if (!((q_len(now.c) > 0)))"),
            "random poll var arg -> (q_len > 0):\n{m}"
        );
    }

    // 8.E11 (LTL claim): an mtype poll arg inside an `ltl {}` formula must classify as
    // a `Const(Mtype)` match (like an explicit `never {}` does), so the lowered claim's
    // poll renders the `qrecv(...) == <val>` field check — not drop it as a bound var.
    // The claim is re-parsed from the translator's `never {…}` text, which lacks the
    // mtype decls, so the re-parse must be seeded with the program's mtype names (C
    // keeps its mtype table across the `_spin_nvr.tmp` re-read).
    #[test]
    fn ltl_poll_mtype_arg_is_const_match() {
        // red=2, white=1 (reverse-declaration). The claim from `<> c?[red]` polls `c`.
        let src = "mtype = { red, white };\n\
                   chan c = [1] of { mtype };\n\
                   active proctype P() { c!red }\n\
                   ltl { <> c?[red] }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        assert!(
            m.contains("qrecv(now.c, 0, 0, 0) == 2"),
            "ltl poll mtype arg must render the qrecv match:\n{m}"
        );
    }

    // 8.E9: `set_priority(a, b)` is C's SET_P node. pan.m: `if (TstOnly) return 1;
    // /* T30 */` + `set_priority(a, b)` (pangen2.c:2487, always under the default new
    // priority rules). pan.t comment: `set_priority(a, b)` (pangen3.c:406). pan.b undo:
    // the fixed `((P0 *)pptr((trpt->o_priority >> 8)))->_priority = trpt->o_priority &
    // 255` (pangen4.c:158).
    #[test]
    fn set_priority_renders_all_three() {
        let src = "byte cnt;\n\
                   active proctype p() priority 5 { set_priority(0, 8); cnt++ }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        let t = String::from_utf8(pan.pan_t).unwrap();
        let bb = String::from_utf8(pan.pan_b).unwrap();
        assert!(
            m.contains("if (TstOnly) return 1; /* T30 */\n\t\tset_priority(0, 8);"),
            "set_priority pan.m:\n{m}"
        );
        assert!(t.contains("set_priority(0, 8)"), "set_priority pan.t:\n{t}");
        assert!(
            bb.contains(
                "((P0 *)pptr((trpt->o_priority >> 8)))->_priority = trpt->o_priority & 255"
            ),
            "set_priority pan.b:\n{bb}"
        );
    }

    // 8.E11 finish: the non-destructive poll receive *statement* `ch?<vars>` (C's 'r'
    // node with val>=2 and a store var). It copies the head into the var WITHOUT
    // dequeuing, so the store `qrecv` uses the keep flag (last arg 0), never the dequeue
    // flag (1) a normal recv's last field uses; and the undo skips the `unrecv`
    // re-enqueue (nothing was removed).
    #[test]
    fn nondestructive_poll_statement_keeps_message() {
        let src = "chan c = [1] of { int };\n\
                   active proctype P() { int x; c?<x> }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        let bb = String::from_utf8(pan.pan_b).unwrap();
        // store keeps the message: last arg 0 (not the dequeue 1 a normal recv uses).
        assert!(
            m.contains("qrecv(now.c, XX-1, 0, 0)"),
            "poll-stmt keep qrecv:\n{m}"
        );
        assert!(
            !m.contains("qrecv(now.c, XX-1, 0, 1)"),
            "poll-stmt must not dequeue:\n{m}"
        );
        // undo restores the var but does NOT re-enqueue (no unrecv, nothing removed).
        assert!(
            !bb.contains("unrecv(now.c"),
            "poll-stmt undo must not unrecv:\n{bb}"
        );
    }

    // pan.h per-channel `Q{qid}` structs (genaddqueue, pangen1.c:1365): one struct per
    // channel in reverse declaration order (qid = declaration index+1; qtab is reversed),
    // field widths from `{types}` (byte/mtype/chan→uchar, short, int), `contents[max(1,
    // nslots)]`. Verified byte-for-byte against `./Src/spin -a`.
    #[test]
    fn panh_channel_q_structs() {
        let src = "chan a = [2] of { byte };\n\
                   chan b = [0] of { int, short };\n\
                   active proctype P() { a!1; b!2,3 }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let h = String::from_utf8(pan.pan_h).unwrap();
        assert!(
            h.contains(
                "#define NQS\t2\n\
                 typedef struct Q2 {\n\
                 \tuchar Qlen;\t/* q_size */\n\
                 \tuchar _t;\t/* q_type */\n\
                 \tstruct {\n\
                 \t\tint fld0;\n\
                 \t\tshort fld1;\n\
                 \t} contents[1];\n\
                 } Q2;\n\
                 typedef struct Q1 {\n\
                 \tuchar Qlen;\t/* q_size */\n\
                 \tuchar _t;\t/* q_type */\n\
                 \tstruct {\n\
                 \t\tuchar fld0;\n\
                 \t} contents[2];\n\
                 } Q1;\n\
                 typedef struct Q0 {"
            ),
            "pan.h Q structs:\n{h}"
        );
    }

    // pan.h `has_io && !nrqs` (pangen1.c:1372, review fix): a model that does channel I/O
    // but declares no queue (an uninitialized `chan STDIN;`) still gets `#define NQS 1`.
    #[test]
    fn panh_has_io_no_queue_nqs_one() {
        let src = "chan STDIN;\n\
                   active proctype P() { byte c; STDIN?c }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let h = String::from_utf8(pan.pan_h).unwrap();
        assert!(
            h.contains("#define NQS\t1 /* nrqs=0, but has_io */"),
            "has_io && !nrqs -> NQS 1:\n{h}"
        );
    }

    // 8.E11 (review fix #9): an all-const poll statement `ch?<const>` is side-effect-free
    // (`j == 0 && val >= 2`), so C emits NO pan.b undo (pangen4.c:64-69 break). Its case
    // body must not start with the `XX = 1;` recv undo.
    #[test]
    fn allconst_poll_statement_has_no_undo() {
        let src = "mtype = { red };\n\
                   chan c = [1] of { mtype };\n\
                   active proctype P() { c?<red> }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let bb = String::from_utf8(pan.pan_b).unwrap();
        assert!(
            !bb.contains("XX = 1;"),
            "all-const poll must have no undo:\n{bb}"
        );
    }

    // 8.E13: remote variable reference `proc[i]:var` (C's `'p'` node, main.c:1444),
    // verified byte-for-byte against the frozen C oracle on this model. Executable via
    // putremote (`((int)((P0 *)Pptr(BASE+i))->x)`, always cast); the assert *source-text*
    // arg is the terse form `P[i].x` (putremote's `if (terse)` branch); the settr comment
    // is `proc[i].x` (dot). A remote-var ref forces merger=0 (so pan.t carries the
    // `tr_2_src` PEG map) and dataflow=0, but does NOT emit the `provided()` function
    // (that is gated on an actual `provided` clause).
    #[test]
    fn remote_var_ref_renders_like_oracle() {
        let src = "int g;\n\
                   active [2] proctype P() { int x; x = 1 }\n\
                   active proctype Q() { g = P[0]:x; assert(P[1]:x == 0) }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        let t = String::from_utf8(pan.pan_t).unwrap();
        // executable read via putremote (always cast).
        assert!(
            m.contains("g = ((int)((P0 *)Pptr(BASE+0))->x);"),
            "remote-var executable:\n{m}"
        );
        // assert's executable arg + TERSE source-text arg (`P[1].x`), not the exec form.
        assert!(
            m.contains(
                "spin_assert((((int)((P0 *)Pptr(BASE+1))->x)==0), \"(P[1].x==0)\", II, tt, t);"
            ),
            "remote-var assert terse arg:\n{m}"
        );
        // settr comment: the dot source form.
        assert!(
            t.contains("\"g = P[0].x\""),
            "remote-var settr comment:\n{t}"
        );
        // merger=0 -> the PEG source map is present.
        assert!(
            t.contains("tr_2_src("),
            "remote-var forces merger=0 (tr_2_src):\n{t}"
        );
        // ...but no `provided()` function (no `provided` clause in this model).
        assert!(
            !t.contains("provided(int II"),
            "remote-var must NOT emit provided():\n{t}"
        );
    }

    // Batch F (#4): a `provided` clause turns merging off (merger=0). The pan.t then
    // carries the `#else #define tr_2_src` PEG prelude, per-settr `blurb`/`tr_2_src`
    // source annotations, and a `provided()` enabler tail. Crucially the branch head
    // `g` is the I_GLOB bit (0 here, NOT forced by `provided` — that only makes the
    // *leaf* `has_global` 1, pangen2.c:2272), while the `provided()` body renders the
    // clause expr (`now.x==0`).
    #[test]
    fn provided_model_merger0_annotations_and_tail() {
        let src = "byte x;\nactive proctype P() provided (x == 0) { do :: x = 1 od }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let t = String::from_utf8(pan.pan_t).unwrap();
        // merger=0 PEG prelude.
        assert!(
            t.contains("#else\n#define tr_2_src(m,f,l)\n#endif"),
            "merger=0 tr_2_src prelude:\n{t}"
        );
        // tr_map source annotation on the (non-merged) `x = 1` leaf.
        assert!(t.contains("tr_2_src("), "leaf tr_map:\n{t}");
        // The DO branch head is g=0 (I_GLOB only) — `provided` does NOT force it.
        assert!(
            t.contains("\"DO\", 0,"),
            "DO branch g=0 under provided:\n{t}"
        );
        assert!(!t.contains("\"DO\", 1,"), "DO must not be g=1:\n{t}");
        // provided() enabler tail with the rendered clause and the claim default.
        assert!(
            t.contains("provided(int II, unsigned char ot, int tt, Trans *t)")
                && t.contains("case 0: /* P */")
                && t.contains("if ((((int)now.x)==0))") // byte read -> (int) cast
                && t.contains("default: return 1; /* e.g., a claim */"),
            "provided() tail:\n{t}"
        );
    }

    // #1 / case_cache (pangen2.c:1689-1708): a nominally-unreachable `.`(Nop) or
    // GOTO that carries a merge target is NOT emitted as the `settr(0,...)` stub —
    // C special-cases it (`casenr=1; j=a; goto haveit`, the "mhs/pakula" example)
    // to a REAL transition so its `/* m: */` annotation + `reached` line survive.
    // `sat.pml` is the clean witness (its `.(goto)` join folds into the trailing
    // assert chain: merge=14, merge_in=0). Before this fix the join was stubbed.
    #[test]
    fn nominally_unreachable_dot_join_emits_real_settr() {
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
        let model = format!("{root}/Examples/sat.pml");
        let pre = spin_lexer::preprocess(Path::new(&model), &[]).expect("preprocess");
        let prog = spin_parser::parse_program(&pre).expect("parse");
        let pan = crate::generate(&prog, "sat.pml").expect("generate");
        let t = String::from_utf8(pan.pan_t).unwrap();
        // The merged `.(goto)` join keeps its real transition + merge annotation.
        assert!(
            t.contains("settr(11,0,13,1,0,\".(goto)\", 0, 2, 0); /* m: 13 -> 0,14 */"),
            "merged .(goto) join must be a real transition:\n{t}"
        );
        // ...and is never the unreachable stub.
        assert!(
            !t.contains("settr(0,0,0,0,0,\".(goto)\""),
            "merged .(goto) join wrongly stubbed unreachable:\n{t}"
        );
    }

    // chanaccess auto-hide end-to-end: a write-only global renders BARE (no `now.`),
    // matching SPIN's hidden-variable demotion (pangen1.c:855). `g` is only ever
    // assigned, so it is hidden; its bup read, assignment, and logval drop `now.`.
    #[test]
    fn write_only_global_renders_bare() {
        let src = "byte g;\nactive proctype P() { do :: g = 1 od }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        assert!(m.contains("\t\tg = 1;"), "assign renders bare:\n{m}");
        // The bup read still gets the sub-`short` `(int)` cast, but on a bare `g`.
        assert!(
            m.contains("(trpt+1)->bup.oval = ((int)g);"),
            "bup reads bare (no now.):\n{m}"
        );
        assert!(
            !m.contains("now.g"),
            "write-only global must not be now.-qualified:\n{m}"
        );
    }

    // G.2 review A1: two d_steps as `if` options share a successor (`x = 3`). C's
    // `Mopup` rewrites a retained exit-label to `Special=2` so a later d_step's
    // `FirstTime()` does not re-emit it (dstep.c:79-98); without that rewrite the
    // shared `S_NNN_0: /* 1 */` label is emitted TWICE — an invalid duplicate C
    // label. LATENT (no corpus model has this shape); verified once vs `spin -a`.
    #[test]
    fn dstep_shared_successor_exit_label_emitted_once() {
        let src = "byte x;\ninit {\n\tif\n\t:: d_step { x == 0 -> x = 1 }\n\
                   \t:: d_step { x == 1 -> x = 2 }\n\tfi;\n\tx = 3\n}\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        let mut counts: HashMap<String, i32> = HashMap::new();
        for line in m.lines() {
            let l = line.trim();
            if l.ends_with(": /* 1 */") {
                *counts.entry(l.to_string()).or_insert(0) += 1;
            }
        }
        assert!(!counts.is_empty(), "expected a d_step exit label:\n{m}");
        assert!(
            counts.values().all(|&c| c == 1),
            "a d_step exit label was emitted more than once: {counts:?}\n{m}"
        );
    }

    // G.2: `bno` ("blocking sel in d_step nr.N") is a `putCode` function-static in
    // C, so it continues across ALL d_steps in the file (dstep.c). The Walk owns one
    // persistent Dstep, so a second d_step's blocking `if` is `nr.1`, not a re-reset
    // `nr.0`. LATENT (the corpus has a single d_step); pinned against the oracle,
    // which emits `nr.0` then `nr.1` for this exact 2-d_step model.
    #[test]
    fn dstep_bno_continues_across_two_dsteps() {
        let src = "byte x;\ninit {\n\td_step { x == 0 -> x = 1; if :: x == 1 -> x = 2 fi };\n\
                   \td_step { x == 2 -> x = 3; if :: x == 3 -> x = 4 fi }\n}\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        assert!(
            m.contains("blocking sel in d_step (nr.0,"),
            "first d_step blocking-sel is nr.0:\n{m}"
        );
        assert!(
            m.contains("blocking sel in d_step (nr.1,"),
            "second d_step bno must continue to nr.1 (not reset to nr.0):\n{m}"
        );
    }

    // Branch / control-element comments (pangen3.c:517-527) and the `i++`/`i--`
    // lowering to `i = (i ± 1)`.
    #[test]
    fn comment_branch_and_control_and_incr() {
        let do_node = ElNode::Branch {
            kind: BranchKind::Do,
            options: vec![],
        };
        assert_eq!(comment(&do_node), "DO");
        let if_node = ElNode::Branch {
            kind: BranchKind::If,
            options: vec![],
        };
        assert_eq!(comment(&if_node), "IF");
        assert_eq!(comment(&ElNode::Nop), ".(goto)");
        assert_eq!(comment(&ElNode::Break), "break");
        assert_eq!(
            comment(&ElNode::Goto {
                label: "C1".into(),
                target: None
            }),
            "goto C1"
        );
        assert_eq!(
            comment(&ElNode::Stmt(Stmt::Incr(VarRef::scalar("i")))),
            "i = (i+1)"
        );
        assert_eq!(
            comment(&ElNode::Stmt(Stmt::Decr(VarRef::scalar("p1")))),
            "p1 = (p1-1)"
        );
    }

    // Generic routing for the control elements: `.` join / `do` break-target /
    // `goto`/`break` all take the predefined case 1.
    #[test]
    fn generic_casenr_control_elements() {
        assert_eq!(generic_casenr(&ElNode::Nop), Some(1));
        assert_eq!(generic_casenr(&ElNode::Break), Some(1));
        assert_eq!(
            generic_casenr(&ElNode::Goto {
                label: "L".into(),
                target: None
            }),
            Some(1)
        );
    }

    // C4: generic-case routing — a `'c'` skip/true guard `(1)` uses the predefined
    // case 1, `else` uses case 2, and everything that needs a real case (a non-`(1)`
    // guard, an assign) returns None so it flows to `case_cache`.
    #[test]
    fn generic_casenr_skip_true_and_else() {
        let skip = ElNode::Stmt(Stmt::Expr(Box::new(Expr::Const(1))));
        assert_eq!(generic_casenr(&skip), Some(1));
        assert_eq!(generic_casenr(&ElNode::Stmt(Stmt::Else)), Some(2));
        // `(2)` is a real guard, not skip/true.
        let two = ElNode::Stmt(Stmt::Expr(Box::new(Expr::Const(2))));
        assert_eq!(generic_casenr(&two), None);
        // a comparison guard needs a real case.
        let guard = ElNode::Stmt(Stmt::Expr(Box::new(Expr::Bin(
            BinOp::Eq,
            Box::new(Expr::Var(VarRef::scalar("x"))),
            Box::new(Expr::Const(1)),
        ))));
        assert_eq!(generic_casenr(&guard), None);
        // an assign always needs a real case.
        let asgn = ElNode::Stmt(Stmt::Assign(VarRef::scalar("x"), Box::new(Expr::Const(1))));
        assert_eq!(generic_casenr(&asgn), None);
    }

    // C7: a printf/assert whose args contain a `run` needs a backward case.
    #[test]
    fn any_undo_run_in_printf() {
        let with_run = Stmt::Print {
            fmt: "x".into(),
            args: vec![Expr::Run {
                name: "P".into(),
                args: vec![],
                priority: None,
                line: 1,
            }],
        };
        assert!(any_undo(&ElNode::Stmt(with_run)));
        let plain = Stmt::Print {
            fmt: "x".into(),
            args: vec![],
        };
        assert!(!any_undo(&ElNode::Stmt(plain)));
    }

    /// ROADMAP 4.3 / PD-B: `doforward` (pangen2.c:1533-1536) follows every forward
    /// move of a `D_proctype` with `if (trpt->o_pm&1) uerror("non-determinism in
    /// D_proctype")`. This is verifier SEMANTICS — without it the generated pan cannot
    /// detect the condition at all — so the counts are pinned against the oracle's
    /// `spin -a` output rather than asserted as "at least one".
    ///
    /// Both directions, and both halves of C's predicate:
    ///   * `Det` — a plain `proctype` (and `:init:`, which is never a D_proctype) must
    ///     emit ZERO. The same model spelled `proctype` is the negative control.
    ///   * per-proctype scope — the 3 guards belong to `W`, not to `:init:`, so the
    ///     pan.m is split at the `PROC W` banner and each half counted.
    #[test]
    fn d_proctype_forward_moves_carry_the_nondeterminism_check() {
        const GUARD: &str = "if (trpt->o_pm&1)\n\t\t\tuerror(\"non-determinism in D_proctype\")";
        let body = "byte g;\n%%% W() { g = 1; g = g + 1 }\ninit { run W() }\n";

        let src = body.replace("%%%", "D_proctype");
        let prog = spin_parser::parse_program(&src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        // Oracle: `spin -a` on this model emits exactly 3, all inside `PROC W`.
        let (init_half, w_half) = m.split_once("/* PROC W */").expect("PROC W banner");
        assert_eq!(
            w_half.matches(GUARD).count(),
            3,
            "D_proctype W must carry 3 non-determinism checks:\n{m}"
        );
        assert_eq!(
            init_half.matches(GUARD).count(),
            0,
            ":init: is not a D_proctype and must carry none:\n{m}"
        );

        // Negative control: the identical model as a plain `proctype` emits none.
        let src = body.replace("%%%", "proctype");
        let prog = spin_parser::parse_program(&src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        assert_eq!(
            m.matches(GUARD).count(),
            0,
            "a plain proctype must carry no non-determinism check:\n{m}"
        );
    }

    /// ROADMAP 4.3 / PD-C: inside the `has_xu` receive prefix, C emits
    /// `uerror("rand receive on xr channel violates po reduction")` when
    /// `has_random && now->val != 0` (pangen2.c:2755-2756). Verifier SEMANTICS again:
    /// without it the generated pan silently accepts a partial-order-unsound receive.
    ///
    /// The predicate is a MIXTURE and each half is pinned separately, because a port
    /// that read only one of them would still pass a single positive case:
    ///   * `has_random` is MODEL-WIDE (`??` appears somewhere), not per-statement —
    ///     `xr` + a plain `?` alone emits none, and adding a `??` on an unrelated
    ///     channel does not retro-fit one onto the plain `?`.
    ///   * `now->val != 0` is this receive's own kind — a NON-random fifo poll
    ///     `q?<v>` (val 2) DOES trip it once some other statement uses `??`. A port
    ///     keyed on the random bit alone would emit 1 there where C emits 2.
    ///
    /// Counts are the oracle's (`spin -a` on each model, grep pan.m).
    #[test]
    fn rand_recv_on_xr_chan_uerror_tracks_has_random_and_val() {
        const UERR: &str = "uerror(\"rand receive on xr channel violates po reduction\")";
        let count = |src: &str| -> usize {
            let prog = spin_parser::parse_program(src).expect("parse");
            let pan = crate::generate(&prog, "t.pml").expect("generate");
            String::from_utf8(pan.pan_m).unwrap().matches(UERR).count()
        };

        // `xr` + a random receive: one, and placed inside the `q_claim&1` body.
        let src = "chan q = [2] of { byte };\n\
                   active proctype P() { byte v; xr q; q!1; q??v }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let m = String::from_utf8(pan.pan_m).unwrap();
        assert_eq!(m.matches(UERR).count(), 1, "xr + `??` emits one:\n{m}");
        assert!(
            m.contains(&format!(
                "{{\tq_R_check(now.q, II);\n\t\t\t{UERR};\n\t\t}}\n#endif"
            )),
            "the uerror sits inside the q_claim&1 body, one tab deeper:\n{m}"
        );

        // has_random OFF: the same `xr` channel with a plain `?` emits none...
        assert_eq!(
            count(
                "chan q = [2] of { byte };\n\
                 active proctype P() { byte v; xr q; q!1; q?v }\n"
            ),
            0,
            "no `??` anywhere -> has_random is 0 -> no uerror"
        );
        // ...and neither does a NON-random poll, while has_random is still 0.
        assert_eq!(
            count(
                "chan q = [2] of { byte };\n\
                 active proctype P() { byte v; xr q; q!1; q?<v> }\n"
            ),
            0,
            "a fifo poll without any `??` in the model emits none"
        );

        // val == 0: a plain `?` stays clean even once `??` appears elsewhere — the one
        // uerror belongs to the `r??v`, not to the `q?v`.
        assert_eq!(
            count(
                "chan q = [2] of { byte };\n\
                 chan r = [2] of { byte };\n\
                 active proctype P() { byte v; xr q; q!1; q?v; r??v }\n"
            ),
            1,
            "a plain `?` does not trip the check even with `??` elsewhere"
        );

        // val == 2: the non-random fifo poll DOES, once has_random is on -> 2 total.
        assert_eq!(
            count(
                "chan q = [2] of { byte };\n\
                 chan r = [2] of { byte };\n\
                 active proctype P() { byte v; xr q; q!1; if :: q?<v> :: r??v fi }\n"
            ),
            2,
            "a fifo poll trips the check once the model has a `??` somewhere"
        );

        // has_xu OFF: no `xr`/`xs` at all -> the whole prefix, and the uerror, vanish.
        assert_eq!(
            count(
                "chan q = [2] of { byte };\n\
                 active proctype P() { byte v; q!1; q??v }\n"
            ),
            0,
            "without xr/xs there is no q_claim prefix to hang the uerror on"
        );
    }
}
