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
//! `FLOOR_PAN_*` and never panic. Supported today: leaf statements (`printf`,
//! `'c'` guards incl. `run`, `ASGN`) and the `@` end state, **including local-var
//! `(cond) -> stmt` merge chains** (the FSM merger via [`crate::fsm`]: the
//! `merge`/`dead` facts drive `case_cache`'s merge loop, `doforward`'s dead-var
//! resets, and `lastfirst`/`dobackward`), plus the **generic-case routing** (C4:
//! `else` and a `'c'` skip/true `(1)` guard use the predefined moves 1/2 instead of
//! a per-state case — see [`generic_casenr`]) and the `_pid`/`_p`/`_priority` predef
//! locals. Enough for hello, p94, p95.1, p95.2, p96.1, p96.2, ex_3b. `if`/`do`
//! branches, atomic, `goto`/`break`, and channel ops still bail.

use std::collections::HashMap;

use spin_ast::{Expr, Program, Stmt, VarRef};
use spin_flow::{ElId, ElNode, FlowGraph, ATOM, L_ATOM};
use spin_sym::SymbolTable;

use crate::emit::{ntimes, Buffers};
use crate::facts::ModelFacts;
use crate::fsm::{DeadVar, MergeFacts};
use crate::globals::ProcMeta;
use crate::putstmnt::PutCtx;
use crate::templates::TAIL;

/// Per-merged-case backward-move bookkeeping (`YZ[]`/`CnT[]`/`YZcnt`/`didcase` in
/// `Src/pangen2.c`): the stack of dead-after-read locals to restore on backtrack,
/// the per-chain-step count of those, the current chain step, and whether the
/// pan.b `case` header has been written yet.
#[derive(Default)]
struct Bup {
    /// `YZ[]`: dead-after-read local names, restored LIFO in `dobackward`.
    yz: Vec<String>,
    /// `CnT[]`: how many `yz` pushes each chain step made (indexed by `yzcnt`).
    cnt: Vec<i32>,
    /// `YZcnt`: the current chain step.
    yzcnt: i32,
    /// `didcase`: has the pan.b `case` label been emitted for this case?
    didcase: bool,
}

impl Bup {
    /// `CnT[i]` — grown with zeros on demand (i is always >= 0 when accessed).
    fn cnt(&mut self, i: i32) -> &mut i32 {
        let i = i as usize;
        while self.cnt.len() <= i {
            self.cnt.push(0);
        }
        &mut self.cnt[i]
    }
}

/// Emit pan.t/pan.m/pan.b for the model, or leave them empty if any element kind
/// is not yet supported.
pub fn emit_tables(b: &mut Buffers, facts: &ModelFacts, syms: &SymbolTable, program: &Program) {
    let g = spin_flow::build(program);
    if !g.els.iter().all(|e| node_supported(&e.node)) {
        return; // unsupported kind -> leave pan.t/m/b empty (no regression)
    }
    let merge = MergeFacts::analyze(&g, syms, facts.merger);
    let meta = ProcMeta::build(program, &g);
    // `has_enabled || has_priority` gates the `if (TstOnly) return 1` guards a few
    // statement kinds emit before mutating state (pangen2.c, e.g. the ASGN T3).
    let tst_only = facts.has_enabled || facts.has_priority > 0;

    prologue(b, facts.nr_rdy);
    let mut uniq = 3;
    // `merge_mark` is set while emitting a merge chain and read when the merged-away
    // step's own `put_el` turns it into a stub (so it must persist across elements).
    let mut marks: HashMap<ElId, i32> = HashMap::new();

    // C iterates the `ready` list (reverse declaration order); g.procs is in
    // declaration order, so walk it reversed. tn = the declaration index.
    for (tn, p) in g.procs.iter().enumerate().rev() {
        // `AllGlobal`: a `provided` clause makes every transition global-marked.
        let all_global = p.provided.is_some();
        let mut ctx = PutCtx::new(syms, tn as i32, Some(&p.name), tst_only, all_global, &meta);
        putproc(
            b, &g, &merge, &mut marks, &mut ctx, p.body, &p.name, tn as i32, &mut uniq,
        );
    }

    // post-loop: np_ demon (tm/tt_predef_np), switch/settable closes, Tail.
    np_demon(b);
    b.tt.extend_from_slice(b"}\n\n");
    b.tm.extend_from_slice(b"#undef rand\n\t}\n\n");
    b.tb.extend_from_slice(b"\t}\n\n");
    ntimes(&mut b.tt, 0, 1, TAIL);
}

/// Which element kinds the (non-merger) linear walker can emit byte-exactly: leaf
/// statements whose every sub-expression the renderer handles, plus the `@` end
/// state. Branches/atomic/unless/goto and channel ops still bail (they need the
/// merger or generic routing), keeping the corpus ratchet honest.
fn node_supported(node: &ElNode) -> bool {
    match node {
        ElNode::Stmt(s) => stmt_supported(s),
        ElNode::Stop => true,
        _ => false,
    }
}

fn stmt_supported(s: &Stmt) -> bool {
    match s {
        Stmt::Expr(e) => expr_supported(e),
        // The lvalue's index/field sub-exprs are rendered too, so they must be
        // renderable as well (C6).
        Stmt::Assign(lhs, rhs) => varref_supported(lhs) && expr_supported(rhs),
        Stmt::Print { args, .. } => args.iter().all(expr_supported),
        // `printm` has no renderer/comment arm yet; admitting it would panic the
        // walker (C1). Gate it out to keep the `admitted => renderable` invariant.
        _ => false,
    }
}

fn expr_supported(e: &Expr) -> bool {
    match e {
        Expr::Const(_) | Expr::Mtype(_) | Expr::Timeout | Expr::Nonprogress => true,
        Expr::Var(v) => varref_supported(v),
        Expr::Bin(_, l, r) => expr_supported(l) && expr_supported(r),
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
            expr_supported(x)
        }
        Expr::Cond(c, t, f) => expr_supported(c) && expr_supported(t) && expr_supported(f),
        Expr::Run { args, .. } => args.iter().all(expr_supported),
        // Channel ops / remote refs land with their own stages.
        Expr::Len(_) | Expr::Probe(..) | Expr::Recv { .. } | Expr::RemoteLabel { .. } => false,
    }
}

/// A varref is renderable iff its array index and struct field sub-references are
/// (the renderer walks the index through `expr()`, which would otherwise reach a
/// channel-op `unreachable!` — C6).
fn varref_supported(v: &VarRef) -> bool {
    v.index.as_deref().is_none_or(expr_supported) && v.field.as_deref().is_none_or(varref_supported)
}

#[allow(clippy::too_many_arguments)]
fn putproc(
    b: &mut Buffers,
    g: &FlowGraph,
    merge: &MergeFacts,
    marks: &mut HashMap<ElId, i32>,
    ctx: &mut PutCtx,
    body: usize,
    name: &str,
    tn: i32,
    uniq: &mut i32,
) {
    let maxel = g.seq(body).maxel;
    b.tt.extend_from_slice(format!("\n\t/* proctype {tn}: {name} */\n\n").as_bytes());
    b.tt.extend_from_slice(
        format!("\ttrans[{tn}] = (Trans **) emalloc({maxel}*sizeof(Trans *));\n\n").as_bytes(),
    );
    b.tm.extend_from_slice(format!("\n\t\t /* PROC {name} */\n").as_bytes());
    b.tb.extend_from_slice(format!("\n\t\t /* PROC {name} */\n").as_bytes());

    // Linear walk (frst -> nxt). Branch/atomic elements are unsupported and would
    // have bailed above, so every element reachable here is a leaf.
    let mut cur = g.seq(body).frst;
    while let Some(eid) = cur {
        put_el(b, g, merge, marks, ctx, eid, tn, uniq);
        cur = g.el(eid).nxt;
    }
}

#[allow(clippy::too_many_arguments)]
fn put_el(
    b: &mut Buffers,
    g: &FlowGraph,
    merge: &MergeFacts,
    marks: &mut HashMap<ElId, i32>,
    ctx: &mut PutCtx,
    eid: ElId,
    tn: i32,
    uniq: &mut i32,
) {
    let e = g.el(eid);
    let a = e.nxt.map(|n| g.el(n).seqno).unwrap_or(0); // next state seqno

    // C4 generic-case routing (pangen2.c:1896-1936): `else` and a `'c'` skip/true
    // guard use the two predefined moves — case 1 (generic goto/skip) / case 2
    // (generic else) — instead of a per-state pan.m/pan.b case, and so do NOT
    // consume a `uniq` case number. A merge-chain step is never generic (the C does
    // `goto non_generic` before the switch). `.`/goto/break also route here in the C
    // but need `huntele` for their next-state `a`, so they land with branches (8.E8).
    let generic = {
        let m = merge.get(eid);
        if m.merge_start != 0 || m.merge != 0 {
            None
        } else {
            generic_casenr(&e.node)
        }
    };
    match generic {
        Some(casenr) => {
            // putskip(e.seqno): the state needs no `reached[]`/pan.m/pan.b case; it
            // is added to the C `skip` list (feeds pan.c C9, not emitted here).
            b.tt.extend_from_slice(format!("\ttrans[{tn}][{}]\t= ", e.seqno).as_bytes());
            b.tt.extend_from_slice(
                format!("settr({},{},{a},{casenr},0,\"", e.global, e.status & ATOM).as_bytes(),
            );
        }
        None => {
            if case_cache(b, g, merge, marks, ctx, eid, a, tn, uniq) {
                return; // unreachable merge-chain state: full stub settr already emitted
            }
        }
    }

    // settr tail (put_el 1938-1956): comment, glob, tpe. `Global_ref` is the
    // `(status&I_GLOB)?1:has_global(e->n)` flag; I_GLOB (remote refs) is 0 for the
    // supported leaf kinds, so it reduces to has_global here.
    let glob = ctx.has_global(&e.node) as i32;
    comment_node(&mut b.tt, &e.node);
    b.tt.extend_from_slice(format!("\", {glob}, ").as_bytes());
    let (tpe0, tpe1) = (valtpe(&e.node), 0); // put_seq Tt0=2 -> Tpe()
    b.tt.extend_from_slice(format!("{tpe0}, {tpe1});").as_bytes());

    // `/* m: a -> merge_start, merge */` + the `reached%d[a]` line when a merge
    // redirects the next state away from `a` (pangen2.c:1958-1962).
    let m = merge.get(eid);
    if (m.merge_start != 0 && m.merge_start != a) || (m.merge != 0 && m.merge != a) {
        b.tt.extend_from_slice(
            format!(" /* m: {a} -> {},{} */\n", m.merge_start, m.merge).as_bytes(),
        );
        b.tt.extend_from_slice(format!("\treached{tn}[{a}] = 1;").as_bytes());
    }
    b.tt.extend_from_slice(b"\n");
}

#[allow(clippy::too_many_arguments)]
fn case_cache(
    b: &mut Buffers,
    g: &FlowGraph,
    merge: &MergeFacts,
    marks: &mut HashMap<ElId, i32>,
    ctx: &mut PutCtx,
    eid: ElId,
    a: i32,
    tn: i32,
    uniq: &mut i32,
) -> bool {
    let e = g.el(eid);
    let m = merge.get(eid);
    let mut mark = e.status & ATOM;
    let file = e.file.as_deref().unwrap_or("-");
    let merge_mark = marks.get(&eid).copied().unwrap_or(0);

    // Nominally-unreachable merge-chain state (pangen2.c:1689-1708): a step merged
    // into its predecessor's case (`merge_mark`) or otherwise unreachable.
    if merge_mark > 0 || (merge.merger && m.merge_in == 0) {
        b.tt.extend_from_slice(
            format!("\ttrans[{tn}][{}]\t= settr(0,0,0,0,0,\"", e.seqno).as_bytes(),
        );
        comment_node(&mut b.tt, &e.node);
        b.tt.extend_from_slice(b"\",0,0,0);\n");
        return true;
    }

    let casenr = *uniq;
    b.tt.extend_from_slice(format!("\ttrans[{tn}][{}]\t= ", e.seqno).as_bytes());

    // pan.m case header. A merged step's backup count is the chain total (nrhops).
    let in_chain = m.merge != 0 || m.merge_start != 0;
    let nrbups = if in_chain {
        nrhops(g, merge, eid)
    } else {
        nr_bup(&e.node, &m.dead)
    };
    b.tm.extend_from_slice(
        format!(
            "\tcase {casenr}: // STATE {} - {file}:{} - [",
            e.seqno, e.line
        )
        .as_bytes(),
    );
    *uniq += 1;
    comment_node(&mut b.tm, &e.node);
    b.tm.extend_from_slice(
        format!(
            "] ({}:{}:{nrbups} - {})\n\t\t",
            m.merge_start, m.merge, m.merge_in
        )
        .as_bytes(),
    );
    if !is_recv(&e.node) {
        b.tm.extend_from_slice(b"IfNotBlocked\n\t\t");
    }

    ctx.begin_case(nrbups);
    let mut bup = Bup::default();

    b.tm.extend_from_slice(format!("reached[{tn}][{}] = 1;\n\t\t", e.seqno).as_bytes());
    doforward(&mut b.tm, g, merge, ctx, &mut bup, eid);

    // Merge loop: walk the chain to `ntarget`, folding each step's forward move
    // into this case (pangen2.c:1808-1835).
    let ntarget = if m.merge_start != 0 {
        m.merge_start
    } else {
        m.merge
    };
    if ntarget != 0 {
        let mut f = eid;
        loop {
            f = match next_el(g, f) {
                Some(n) => n,
                None => break,
            };
            let fe = g.el(f);
            if fe.seqno == ntarget {
                break;
            }
            let fm = merge.get(f);
            if fm.merge == 0 && fm.merge_single == 0 {
                b.tm.extend_from_slice(
                    format!("/* stop at bad hop {}, {ntarget} */\n\t\t", fe.seqno).as_bytes(),
                );
                break;
            }
            b.tm.extend_from_slice(b"/* merge: ");
            comment_node(&mut b.tm, &fe.node);
            b.tm.extend_from_slice(
                format!("({}, {}, {ntarget}) */\n\t\t", fm.merge, fe.seqno).as_bytes(),
            );
            b.tm.extend_from_slice(format!("reached[{tn}][{}] = 1;\n\t\t", fe.seqno).as_bytes());
            bup.yzcnt += 1;
            mark = fe.status & (ATOM | L_ATOM); // last step wins
            doforward(&mut b.tm, g, merge, ctx, &mut bup, f);
            if merge.get(f).merge_in == 1 {
                *marks.entry(f).or_insert(0) += 1;
            }
        }
    }

    b.tm.extend_from_slice(
        format!(
            "_m = {}; goto P999; /* {} */\n",
            getweight(&e.node),
            bup.yzcnt
        )
        .as_bytes(),
    );

    // pan.b: the merged steps' undo (reversed) then the original step's.
    if ntarget != 0 {
        lastfirst(&mut b.tb, g, merge, ctx, &mut bup, ntarget, eid, casenr);
    }
    dobackward(&mut b.tb, g, ctx, &mut bup, eid, casenr);
    b.tb.extend_from_slice(b";\n\t\t");
    if in_chain {
        if !bup.didcase {
            b.tb.extend_from_slice(format!("\n\tcase {casenr}: // STATE {}", e.seqno).as_bytes());
            bup.didcase = true;
        } else {
            b.tb.extend_from_slice(b";");
        }
    } else {
        b.tb.extend_from_slice(b";");
    }
    b.tb.extend_from_slice(b"\n\t\t");
    let mu = ctx.take_multi_undo();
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
    false
}

/// The forward successor's element id: a `goto`'s target, else `nxt` (`None` at the
/// end). Used to walk a merge chain.
fn next_el(g: &FlowGraph, eid: ElId) -> Option<ElId> {
    match &g.el(eid).node {
        ElNode::Goto {
            target: Some(t), ..
        } => Some(*t),
        _ => g.el(eid).nxt,
    }
}

/// `doforward` (pangen2.c:1527): the element's forward C (`putstmnt`) followed by
/// the dead-variable reset loop (back up dead-after-read locals, zero dead locals).
fn doforward(
    tm: &mut Vec<u8>,
    g: &FlowGraph,
    merge: &MergeFacts,
    ctx: &mut PutCtx,
    bup: &mut Bup,
    eid: ElId,
) {
    let node = g.el(eid).node.clone();
    putstmnt(tm, ctx, &node);
    // deadvar is on, has_code is off for the corpus: emit the dead-var resets.
    let dead: Vec<DeadVar> = merge.get(eid).dead.clone();
    for u in &dead {
        tm.extend_from_slice(b";\n\t\t");
        tm.extend_from_slice(b"if (TstOnly) return 1; /* TT */\n");
        tm.extend_from_slice(format!("\t\t/* dead {}: {} */  ", u.special, u.name).as_bytes());
        match u.special {
            // dead after write: zero it (the lvalue was already backed up).
            2 => {
                tm.extend_from_slice(b"\n#ifdef HAS_CODE\n\t\tif (!readtrail)\n#endif\n\t\t\t");
                ctx.name_ref(tm, &u.name, " = 0");
            }
            // dead after read: back up the old value, then zero it.
            1 => {
                *bup.cnt(bup.yzcnt) += 1;
                ctx.bup_target(tm);
                ctx.name_ref(tm, &u.name, ";\n");
                tm.extend_from_slice(b"#ifdef HAS_CODE\n\t\tif (!readtrail)\n#endif\n\t\t\t");
                ctx.name_ref(tm, &u.name, " = 0");
                bup.yz.push(u.name.clone());
            }
            _ => {}
        }
    }
    tm.extend_from_slice(b";\n\t\t");
}

/// `lastfirst` (pangen2.c:1618): undo the merged steps in reverse chain order
/// before the original step, so backtracking restores values last-written-first.
#[allow(clippy::too_many_arguments)]
fn lastfirst(
    tb: &mut Vec<u8>,
    g: &FlowGraph,
    merge: &MergeFacts,
    ctx: &mut PutCtx,
    bup: &mut Bup,
    stopat: i32,
    fin: ElId,
    casenr: i32,
) {
    let Some(f) = next_el(g, fin) else { return };
    let fm = merge.get(f);
    if g.el(f).seqno == stopat || (fm.merge == 0 && fm.merge_single == 0) {
        return;
    }
    lastfirst(tb, g, merge, ctx, bup, stopat, f, casenr);
    dobackward(tb, g, ctx, bup, f, casenr);
}

/// `dobackward` (pangen2.c:1581): emit one step's backward move — restore any
/// dead-after-read locals it backed up, then `undostmnt`. Returns whether a case
/// body was emitted.
fn dobackward(
    tb: &mut Vec<u8>,
    g: &FlowGraph,
    ctx: &mut PutCtx,
    bup: &mut Bup,
    eid: ElId,
    casenr: i32,
) -> bool {
    let node = g.el(eid).node.clone();
    let seqno = g.el(eid).seqno;
    if !any_undo(&node) && *bup.cnt(bup.yzcnt) == 0 {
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
        ctx.bup_restore_suffix(tb);
    }
    // ntyp != '.' : emit the statement's own undo.
    if !matches!(node, ElNode::Nop) {
        tb.extend_from_slice(b";\n\t\t");
        undostmnt(tb, ctx, &node);
    }
    bup.yzcnt -= 1;
    true
}

/// `nrhops` (pangen2.c:1476): total backups over the merge chain from `e` to its
/// `merge_start`/`merge` target.
fn nrhops(g: &FlowGraph, merge: &MergeFacts, eid: ElId) -> i32 {
    let m = merge.get(eid);
    let stopat = if m.merge_start != 0 {
        m.merge_start
    } else {
        m.merge
    };
    let mut cnt = 0;
    let mut f = eid;
    loop {
        cnt += nr_bup(&g.el(f).node, &merge.get(f).dead);
        f = match next_el(g, f) {
            Some(n) => n,
            None => break,
        };
        let fm = merge.get(f);
        let fseq = g.el(f).seqno;
        if fm.merge == 0 && fm.merge_single == 0 && fseq != stopat {
            break; // bad hop (cannot happen for a well-formed chain)
        }
        if fseq == stopat {
            break;
        }
    }
    cnt
}

/// `tm_predef_np`/`tt_predef_np` (pangen2.c:165-195). The `#define _T5/_T2` go to
/// pan.h (not emitted here — pan.t/pan.m reference the symbols).
fn np_demon(b: &mut Buffers) {
    b.tm.extend_from_slice(
        b"\tcase  _T5:\t/* np_ */\n\
          \t\tif (!((!(trpt->o_pm&4) && !(trpt->tau&128))))\n\
          \t\t\tcontinue;\n\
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

fn prologue(b: &mut Buffers, nr_rdy: i32) {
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
          }\n\
          #endif\n\n\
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
/// the settr `"txt"` field and the pan.m `// STATE` comment.
fn comment_node(b: &mut Vec<u8>, node: &ElNode) {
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
                crate::comment::comwork(b, a);
            }
            b.push(b')');
        }
        // 'c' guard: `Cat3("(", lft, ")")` wraps comwork in one extra paren — e.g.
        // `(state==1)` becomes `((state==1))`, and `run A(1,3)` becomes
        // `(run A(1,3))` (pangen3.c:429).
        ElNode::Stmt(Stmt::Expr(e)) => {
            b.push(b'(');
            crate::comment::comwork(b, e);
            b.push(b')');
        }
        // ASGN: `lhs = rhs`, both terse (pangen3.c:441).
        ElNode::Stmt(Stmt::Assign(lhs, rhs)) => {
            crate::comment::comwork(b, &Expr::Var(lhs.clone()));
            b.extend_from_slice(b" = ");
            crate::comment::comwork(b, rhs);
        }
        ElNode::Stop => b.extend_from_slice(b"-end-"),
        _ => {}
    }
}

/// `putstmnt` (pangen2.c:2389) at the element level: dispatch the leaf node to the
/// `PutCtx` statement renderer, or emit the `@` end-state inline (it is not a
/// `Stmt`).
fn putstmnt(b: &mut Vec<u8>, ctx: &mut PutCtx, node: &ElNode) {
    match node {
        ElNode::Stmt(s) => ctx.stmt(b, s),
        // @ end state (pangen2.c:3296): optional TstOnly guard, then Bailout
        // (GenCode off -> "continue").
        ElNode::Stop => {
            if ctx.tst_only() {
                b.extend_from_slice(b"if (TstOnly)\n\t\t\treturn (II+1 == now._nr_pr);\n\t\t");
            }
            b.extend_from_slice(b"if (!delproc(1, II)) continue");
        }
        _ => {}
    }
}

/// `undostmnt` (pangen4.c:21) at the element level.
fn undostmnt(b: &mut Vec<u8>, ctx: &mut PutCtx, node: &ElNode) {
    match node {
        ElNode::Stmt(s) => ctx.undostmnt(b, s),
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
        ElNode::Stmt(Stmt::Assign(..)) => true,
        ElNode::Stmt(Stmt::Expr(e)) => expr_has_run(e),
        ElNode::Stmt(Stmt::Print { args, .. }) => args.iter().any(expr_has_run),
        ElNode::Stmt(Stmt::Assert(e)) => expr_has_run(e),
        _ => false,
    }
}

/// `any_oper(now, RUN)` (pangen4.c:218) restricted to the run operator.
fn expr_has_run(e: &Expr) -> bool {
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

/// C4 generic-case routing (pangen2.c:1901-1929): the predefined move number for a
/// transition that needs no per-state pan.m/pan.b case — `else` -> 2 (generic else),
/// a `'c'` skip/true guard (`(1)`) -> 1 (generic goto/skip) — or `None` for a
/// statement that needs a real `case_cache` case. `.`/goto/break are also generic in
/// the C (case 1) but defer to 8.E8 since they need `huntele` for their next state.
fn generic_casenr(node: &ElNode) -> Option<i32> {
    match node {
        ElNode::Stmt(Stmt::Else) => Some(2),
        ElNode::Stmt(Stmt::Expr(e)) if matches!(**e, Expr::Const(1)) => Some(1),
        _ => None,
    }
}

/// `valTpe` (pangen2.c) — the settr type tag. `@` -> 7*DELTA, else local (2).
fn valtpe(node: &ElNode) -> i32 {
    match node {
        ElNode::Stop => 7 * 500,
        _ => 2,
    }
}

/// `getweight` (pangen2.c:3501): the `_m = <weight>` value. A `'c'` guard whose
/// expression contains a `timeout` weighs 1 (`has_typ(lft, TIMEOUT)`); 'r'/'s'
/// (4/2) are gated out; everything else is the default 3.
fn getweight(node: &ElNode) -> i32 {
    match node {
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
fn nr_bup(node: &ElNode, dead: &[DeadVar]) -> i32 {
    let mut nr = 0;
    if matches!(node, ElNode::Stmt(Stmt::Assign(..))) {
        nr += 1;
    }
    nr += dead.len() as i32;
    nr
}

fn is_recv(node: &ElNode) -> bool {
    matches!(node, ElNode::Stmt(Stmt::Recv { .. }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use spin_ast::{BinOp, VarRef};

    fn comment(node: &ElNode) -> String {
        let mut b = Vec::new();
        comment_node(&mut b, node);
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
            priority: 0,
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

    // C1/C6: the gate must reject statements the renderer cannot handle, or the
    // walker would panic (`unreachable!`) over the whole corpus.
    #[test]
    fn gate_rejects_printm_and_unsupported_index() {
        // C1: printm has no renderer arm.
        assert!(!node_supported(&ElNode::Stmt(Stmt::Printm(Box::new(
            Expr::Const(1)
        )))));
        // C6: an array index that is a channel op (len) is unrenderable.
        let chan_idx = VarRef {
            name: "a".into(),
            index: Some(Box::new(Expr::Len(VarRef::scalar("q")))),
            field: None,
        };
        assert!(!node_supported(&ElNode::Stmt(Stmt::Assign(
            chan_idx,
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
                priority: 0,
            }],
        };
        assert!(any_undo(&ElNode::Stmt(with_run)));
        let plain = Stmt::Print {
            fmt: "x".into(),
            args: vec![],
        };
        assert!(!any_undo(&ElNode::Stmt(plain)));
    }
}
