//! Stage E — the transition-table walker: pan.t (`settr` topology), pan.m
//! (forward `putstmnt`), pan.b (backward `undostmnt`). Ported from `gensrc`'s
//! prologue (`Src/pangen2.c:517-600`), the `putproc`/`put_seq`/`put_el`/
//! `case_cache` walk (967-2089), and `tm_predef_np`/`tt_predef_np` (165-195) +
//! the `Tail` template.
//!
//! These three files share the `uniq` case counter and the per-element `Seqno`
//! (plan D3), so one walk emits all three. Coverage grows one statement kind at a
//! time; the walker **bails to empty** (emitting nothing) on any element kind it
//! cannot yet render, so unfinished models stay at `FLOOR_PAN_* = 0` and never
//! panic. Currently supported: `printf` (no args) and the `@` end state — enough
//! for `hello.pml`.

use spin_ast::{Program, Stmt};
use spin_flow::{ElId, ElNode, FlowGraph};

use crate::emit::{ntimes, Buffers};
use crate::facts::ModelFacts;
use crate::merge::MergeFacts;
use crate::templates::TAIL;

/// Emit pan.t/pan.m/pan.b for the model, or leave them empty if any element kind
/// is not yet supported.
pub fn emit_tables(b: &mut Buffers, facts: &ModelFacts, program: &Program) {
    let g = spin_flow::build(program);
    if !g.els.iter().all(|e| node_supported(&e.node)) {
        return; // unsupported kind -> leave pan.t/m/b empty (no regression)
    }
    let merge = MergeFacts::analyze(&g, facts.merger);

    prologue(b, facts.nr_rdy);
    let mut uniq = 3;

    // C iterates the `ready` list (reverse declaration order); g.procs is in
    // declaration order, so walk it reversed. tn = the declaration index.
    for (tn, p) in g.procs.iter().enumerate().rev() {
        putproc(b, &g, &merge, p.body, &p.name, tn as i32, &mut uniq);
    }

    // post-loop: np_ demon (tm/tt_predef_np), switch/settable closes, Tail.
    np_demon(b);
    b.tt.extend_from_slice(b"}\n\n");
    b.tm.extend_from_slice(b"#undef rand\n\t}\n\n");
    b.tb.extend_from_slice(b"\t}\n\n");
    ntimes(&mut b.tt, 0, 1, TAIL);
}

fn node_supported(node: &ElNode) -> bool {
    match node {
        ElNode::Stmt(Stmt::Print { args, .. }) => args.is_empty(),
        ElNode::Stop => true,
        _ => false,
    }
}

fn putproc(
    b: &mut Buffers,
    g: &FlowGraph,
    merge: &MergeFacts,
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
        put_el(b, g, merge, eid, tn, uniq);
        cur = g.el(eid).nxt;
    }
}

fn put_el(b: &mut Buffers, g: &FlowGraph, merge: &MergeFacts, eid: ElId, tn: i32, uniq: &mut i32) {
    let e = g.el(eid);
    let a = e.nxt.map(|n| g.el(n).seqno).unwrap_or(0); // next state seqno
    if case_cache(b, g, merge, eid, a, tn, uniq) {
        return; // unreachable merge-chain state: full stub settr already emitted
    }

    // settr tail (put_el 1938-1956): comment, glob, tpe.
    let glob = 0; // has_global == 0 for the supported kinds
    comment_node(&mut b.tt, &e.node);
    b.tt.extend_from_slice(format!("\", {glob}, ").as_bytes());
    let (tpe0, tpe1) = (valtpe(&e.node), 0); // put_seq Tt0=2 -> Tpe()
    b.tt.extend_from_slice(format!("{tpe0}, {tpe1});\n").as_bytes());
}

fn case_cache(
    b: &mut Buffers,
    g: &FlowGraph,
    merge: &MergeFacts,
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
    putstmnt(&mut b.tm, &e.node);
    b.tm.extend_from_slice(b";\n\t\t");
    b.tm.extend_from_slice(format!("_m = {}; goto P999; /* 0 */\n", getweight(&e.node)).as_bytes());

    // dobackward + the trailing pan.b bookkeeping.
    let mut bupcase = 0;
    if any_undo(&e.node) {
        b.tb.extend_from_slice(format!("\n\tcase {casenr}: // STATE {}\n\t\t", e.seqno).as_bytes());
        b.tb.extend_from_slice(b";\n\t\t");
        undostmnt(&mut b.tb, &e.node);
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

// ---- statement renderers (the hello subset; grow per Stage-E step) ----

/// `comment`/`comwork` for an element node (pangen3.c) — human-readable text for
/// the settr `"txt"` field and the pan.m `// STATE` comment.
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
        ElNode::Stop => b.extend_from_slice(b"-end-"),
        _ => {}
    }
}

/// `putstmnt` (pangen2.c:2389) — the pan.m executable C for an element.
fn putstmnt(b: &mut Vec<u8>, node: &ElNode) {
    match node {
        ElNode::Stmt(Stmt::Print { fmt, .. }) => {
            b.extend_from_slice(b"Printf(\"");
            b.extend_from_slice(fmt.as_bytes());
            b.extend_from_slice(b"\")");
        }
        // @ end state: Bailout with GenCode off -> "continue" (pangen2.c:3296).
        ElNode::Stop => b.extend_from_slice(b"if (!delproc(1, II)) continue"),
        _ => {}
    }
}

/// `undostmnt` (pangen4.c:21) — the pan.b undo for an element.
fn undostmnt(b: &mut Vec<u8>, node: &ElNode) {
    if let ElNode::Stop = node {
        b.extend_from_slice(b"p_restor(II);\n\t\t"); // pangen4.c:155
    }
}

/// `any_undo` (pangen4.c:208) — does the backward move need a case?
fn any_undo(node: &ElNode) -> bool {
    matches!(node, ElNode::Stop)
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

/// `nr_bup` (pangen2.c:1436): backups for the supported kinds is 0.
fn nr_bup(_node: &ElNode) -> i32 {
    0
}

fn is_recv(node: &ElNode) -> bool {
    matches!(node, ElNode::Stmt(Stmt::Recv { .. }))
}
