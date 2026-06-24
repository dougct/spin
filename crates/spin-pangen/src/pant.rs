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
//! `'c'` guards incl. `run`, `else`-free `ASGN`) and the `@` end state — enough for
//! the non-merged leaf models (hello, p94, p95.1, p96.1, p96.2). Branches, atomic,
//! goto, channel ops, and *local-var* merge chains (the FSM merger, 8.F1/8.F2)
//! still bail.

use spin_ast::{Expr, Program, Stmt};
use spin_flow::{ElId, ElNode, FlowGraph};
use spin_sym::SymbolTable;

use crate::emit::{ntimes, Buffers};
use crate::facts::ModelFacts;
use crate::fsm::MergeFacts;
use crate::globals::ProcMeta;
use crate::putstmnt::PutCtx;
use crate::templates::TAIL;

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

    // C iterates the `ready` list (reverse declaration order); g.procs is in
    // declaration order, so walk it reversed. tn = the declaration index.
    for (tn, p) in g.procs.iter().enumerate().rev() {
        // `AllGlobal`: a `provided` clause makes every transition global-marked.
        let all_global = p.provided.is_some();
        let mut ctx = PutCtx::new(syms, tn as i32, Some(&p.name), tst_only, all_global, &meta);
        putproc(
            b, &g, &merge, &mut ctx, p.body, &p.name, tn as i32, &mut uniq,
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
        Stmt::Assign(_, rhs) => expr_supported(rhs),
        Stmt::Print { args, .. } => args.iter().all(expr_supported),
        Stmt::Printm(e) => expr_supported(e),
        _ => false,
    }
}

fn expr_supported(e: &Expr) -> bool {
    match e {
        Expr::Const(_) | Expr::Mtype(_) | Expr::Var(_) | Expr::Timeout | Expr::Nonprogress => true,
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

#[allow(clippy::too_many_arguments)]
fn putproc(
    b: &mut Buffers,
    g: &FlowGraph,
    merge: &MergeFacts,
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
        put_el(b, g, merge, ctx, eid, tn, uniq);
        cur = g.el(eid).nxt;
    }
}

fn put_el(
    b: &mut Buffers,
    g: &FlowGraph,
    merge: &MergeFacts,
    ctx: &mut PutCtx,
    eid: ElId,
    tn: i32,
    uniq: &mut i32,
) {
    let e = g.el(eid);
    let a = e.nxt.map(|n| g.el(n).seqno).unwrap_or(0); // next state seqno
    if case_cache(b, g, merge, ctx, eid, a, tn, uniq) {
        return; // unreachable merge-chain state: full stub settr already emitted
    }

    // settr tail (put_el 1938-1956): comment, glob, tpe. `Global_ref` is the
    // `(status&I_GLOB)?1:has_global(e->n)` flag; I_GLOB (remote refs) is 0 for the
    // supported leaf kinds, so it reduces to has_global here.
    let glob = ctx.has_global(&e.node) as i32;
    comment_node(&mut b.tt, &e.node);
    b.tt.extend_from_slice(format!("\", {glob}, ").as_bytes());
    let (tpe0, tpe1) = (valtpe(&e.node), 0); // put_seq Tt0=2 -> Tpe()
    b.tt.extend_from_slice(format!("{tpe0}, {tpe1});\n").as_bytes());
}

#[allow(clippy::too_many_arguments)]
fn case_cache(
    b: &mut Buffers,
    g: &FlowGraph,
    merge: &MergeFacts,
    ctx: &mut PutCtx,
    eid: ElId,
    a: i32,
    tn: i32,
    uniq: &mut i32,
) -> bool {
    let e = g.el(eid);
    let m = merge.get(eid);
    let casenr = *uniq;
    let mark = e.status & 2; // ATOM
    let file = e.file.as_deref().unwrap_or("-");

    // Nominally-unreachable merge-chain state (pangen2.c:1689-1708). The supported
    // kinds (printf/@) are never '.'/GOTO, so this is the generic stub branch. In
    // the no-op merge pass `merge_in` is always 1, so this is never taken yet.
    if m.merge_mark > 0 || (merge.merger && m.merge_in == 0) {
        b.tt.extend_from_slice(
            format!("\ttrans[{tn}][{}]\t= settr(0,0,0,0,0,\"", e.seqno).as_bytes(),
        );
        comment_node(&mut b.tt, &e.node);
        b.tt.extend_from_slice(b"\",0,0,0);\n");
        return true;
    }

    b.tt.extend_from_slice(format!("\ttrans[{tn}][{}]\t= ", e.seqno).as_bytes());

    // pan.m case header (non-cache path).
    b.tm.extend_from_slice(
        format!(
            "\tcase {casenr}: // STATE {} - {file}:{} - [",
            e.seqno, e.line
        )
        .as_bytes(),
    );
    *uniq += 1;
    comment_node(&mut b.tm, &e.node);
    let nrbups = nr_bup(&e.node);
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
    b.tm.extend_from_slice(format!("reached[{tn}][{}] = 1;\n\t\t", e.seqno).as_bytes());
    // doforward: putstmnt + ";\n\t\t".
    putstmnt(&mut b.tm, ctx, &e.node);
    b.tm.extend_from_slice(b";\n\t\t");
    b.tm.extend_from_slice(format!("_m = {}; goto P999; /* 0 */\n", getweight(&e.node)).as_bytes());

    // dobackward + the trailing pan.b bookkeeping.
    let mut bupcase = 0;
    if any_undo(&e.node) {
        b.tb.extend_from_slice(format!("\n\tcase {casenr}: // STATE {}\n\t\t", e.seqno).as_bytes());
        b.tb.extend_from_slice(b";\n\t\t");
        undostmnt(&mut b.tb, ctx, &e.node);
        b.tb.extend_from_slice(b";\n\t\t;\n\t\tgoto R999;\n");
        bupcase = casenr;
    } else {
        b.tb.extend_from_slice(b";\n\t\t;\n\t\t");
    }

    // settr opening (case_cache 1870): settr(Seqno, mark, j, casenr, bupcase, "
    b.tt.extend_from_slice(
        format!("settr({},{mark},{a},{casenr},{bupcase},\"", e.global).as_bytes(),
    );
    false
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
/// the settr `"txt"` field and the pan.m `// STATE` comment. The `'c'`/ASGN arms
/// are reached once the merger wires those kinds through the walker; the supported
/// subset today is printf/`@`.
fn comment_node(b: &mut Vec<u8>, node: &ElNode) {
    match node {
        ElNode::Stmt(Stmt::Print { fmt, .. }) => {
            b.extend_from_slice(b"printf('");
            for &c in fmt.as_bytes() {
                match c {
                    b'\\' => b.extend_from_slice(b"\\\\"),
                    b'"' => b.push(b'\''),
                    _ => b.push(c),
                }
            }
            b.extend_from_slice(b"')");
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
/// undoes (`p_restor`); ASGN restores its old value; a `'c'` guard undoes only
/// when it contains a `run` (`any_oper(lft, RUN)`); printf/else/goto do not.
fn any_undo(node: &ElNode) -> bool {
    match node {
        ElNode::Stop => true,
        ElNode::Stmt(Stmt::Assign(..)) => true,
        ElNode::Stmt(Stmt::Expr(e)) => expr_has_run(e),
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

/// `valTpe` (pangen2.c) — the settr type tag. `@` -> 7*DELTA, else local (2).
fn valtpe(node: &ElNode) -> i32 {
    match node {
        ElNode::Stop => 7 * 500,
        _ => 2,
    }
}

/// `getweight` (pangen2.c:3501): only non-zero matters; default 3.
fn getweight(_node: &ElNode) -> i32 {
    3
}

/// `nr_bup` (pangen2.c:1436): the number of value backups a step needs. An ASGN
/// backs up its old lvalue (1); recv/dead-var backups land with the merger/recv
/// stages, so for the supported non-merged kinds it is 1 for ASGN, else 0.
fn nr_bup(node: &ElNode) -> i32 {
    match node {
        ElNode::Stmt(Stmt::Assign(..)) => 1,
        _ => 0,
    }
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
}
