//! Control-flow-graph shape tests via the PUBLIC `spin_flow::build` API.
//!
//! These complement the in-crate `#[cfg(test)]` cases (which pin linear/`if`
//! seqno numbering) by covering: `do`-loop structure and loop-back wiring,
//! `atomic`/`d_step` status bits, `goto` target resolution, per-proctype seqno
//! restart with a continuous *global* counter, `if` option counts, and the
//! `ProcEntry` metadata (`kind`/`active`). The exact numbers were captured from
//! the built graph and cross-checked against the oracle's `(state N)` numbers via
//! the simulator gate.

use spin_flow::{build, BranchKind, ElNode, ProcKind, SeqKind};
use spin_parser::parse_program;

fn graph(src: &str) -> spin_flow::FlowGraph {
    build(&parse_program(src).expect("parse"))
}

// Status bits from spin.h (ATOM=2, L_ATOM=4, D_ATOM=0x20, ENDSTATE=0x40).
const ATOM: u32 = 0x2;
const L_ATOM: u32 = 0x4;
const D_ATOM: u32 = 0x20;
const ENDSTATE: u32 = 0x40;

// ---- do-loop structure ----------------------------------------------------

#[test]
fn do_loop_branch_and_loopback() {
    // do :: x<3 -> x++ :: else -> break od
    let g = graph(
        "byte x;\nactive proctype P() {\n  do\n  :: x < 3 -> x++\n  :: else -> break\n  od\n}\n",
    );
    // seqno is dense 1..=N.
    let nums: Vec<i32> = g.els.iter().map(|e| e.seqno).collect();
    assert_eq!(nums, vec![1, 2, 3, 4, 5, 6, 7, 8]);
    // Exactly one Do branch with two options.
    let do_branches: Vec<&ElNode> = g
        .els
        .iter()
        .map(|e| &e.node)
        .filter(|n| {
            matches!(
                n,
                ElNode::Branch {
                    kind: BranchKind::Do,
                    ..
                }
            )
        })
        .collect();
    assert_eq!(do_branches.len(), 1);
    if let ElNode::Branch { options, .. } = do_branches[0] {
        assert_eq!(options.len(), 2);
    }
    // The terminal element is a Stop marked ENDSTATE.
    let last = g.els.last().unwrap();
    assert!(matches!(last.node, ElNode::Stop));
    assert_eq!(last.status & ENDSTATE, ENDSTATE);
}

// ---- select desugaring line attribution -----------------------------------

#[test]
fn select_expansion_lines_follow_the_select() {
    // `select(v : lo..hi)` with EXPRESSION bounds desugars to
    // `v=lo; do :: v<hi -> v++ :: break od`. C's sel_index/for_body build every
    // node from the select's tokens (var/lo/hi, all on the select's line) or with
    // `nn(ZN,..)` that falls back to `lineno` (the select line) — so the WHOLE
    // expansion carries the select's line, not the following statement's.
    // (Drives pan.c `src_ln`; e.g. salesman1/2.)
    //
    // select on line 3, the following `skip` on line 4, the `}` on line 5.
    let g = graph("byte x; byte y;\nactive proctype P() {\n  select(x : 0 .. y);\n  skip\n}\n");
    // seqnos 1..=7 are the expansion: init (x=0), condition (x<y), increment
    // (x++), break, do-guard, loop-back join, break-target — all line 3.
    for i in 0..7 {
        assert_eq!(
            g.els[i].line, 3,
            "select-expansion el {i} (seqno {}) should be the select's line 3",
            g.els[i].seqno
        );
    }
    // the trailing `skip` keeps its own line (4); the terminal `}` is line 5.
    assert_eq!(g.els[7].line, 4, "skip");
    assert_eq!(g.els[8].line, 5, "terminal Stop");
}

#[test]
fn if_join_target_line_is_next_stmt_head() {
    // An integer `select` -> `if`. The if's `.` join target takes C's `lineno` at
    // if_seq (flow.c:394 `new_el(nn(ZN,'.',ZN,ZN))`) = the HEAD (first-token) line
    // of the FOLLOWING statement, NOT that statement's own state line (its nn
    // line). Here the next statement is a multi-line `assert` whose head is line 4
    // but whose nn line (the rightmost `&&` operand `b`) is line 5. Verified
    // against `Src/spin -a`. (Drives pan.c `src_ln`; e.g. sat.)
    let g =
        graph("active proctype P() {\n  bool a, b\n  select(a: 0..1)\n  assert(a &&\n     b)\n}\n");
    // a=0 (3), a=1 (3), if-guard (3), `.` join (4 = assert HEAD), assert (5 = nn),
    // Stop (6 = `}`).
    let lines: Vec<u32> = g.els.iter().map(|e| e.line).collect();
    assert_eq!(lines, vec![3, 3, 3, 4, 5, 6]);
}

// ---- atomic / d_step status bits ------------------------------------------

#[test]
fn atomic_block_sets_atom_bits() {
    let g = graph("byte x;\ninit { atomic { x = 1; x = 2 } }\n");
    // First inner stmt carries ATOM, last carries L_ATOM; neither carries D_ATOM.
    assert_eq!(g.els[0].status & ATOM, ATOM);
    assert_eq!(g.els[0].status & D_ATOM, 0);
    assert_eq!(g.els[1].status & L_ATOM, L_ATOM);
    assert_eq!(g.els[1].status & D_ATOM, 0);
}

#[test]
fn d_step_block_sets_d_atom_bits() {
    let g = graph("byte x;\ninit { d_step { x = 1; x = 2 } }\n");
    // d_step adds D_ATOM on top of the atomic bits.
    assert_eq!(g.els[0].status & (D_ATOM | ATOM), D_ATOM | ATOM);
    assert_eq!(g.els[1].status & (D_ATOM | L_ATOM), D_ATOM | L_ATOM);
    // The wrapper node itself is a Seq(DStep).
    assert!(g.els.iter().any(|e| matches!(
        e.node,
        ElNode::Seq {
            kind: SeqKind::DStep,
            ..
        }
    )));
}

// ---- goto target resolution -----------------------------------------------

#[test]
fn goto_target_is_resolved() {
    let g = graph("init {\n  goto done;\n  skip;\ndone:\n  skip\n}\n");
    let goto = g
        .els
        .iter()
        .find_map(|e| match &e.node {
            ElNode::Goto { label, target } => Some((label.clone(), *target)),
            _ => None,
        })
        .expect("a goto element");
    assert_eq!(goto.0, "done");
    assert!(goto.1.is_some(), "goto target must be resolved to an ElId");
}

// ---- multi-proctype seqno restart, continuous global ----------------------

#[test]
fn per_proc_seqno_restarts_global_is_continuous() {
    let g = graph("active proctype A() { skip }\nactive proctype B() { skip }\n");
    // Two procs, each: stmt(seqno 1) + Stop(seqno 2). seqno restarts per proc.
    let seqnos: Vec<i32> = g.els.iter().map(|e| e.seqno).collect();
    assert_eq!(seqnos, vec![1, 2, 1, 2]);
    // The global counter is dense and monotonic across all proctypes.
    let globals: Vec<i32> = g.els.iter().map(|e| e.global).collect();
    assert_eq!(globals, vec![0, 1, 2, 3]);
}

// ---- ProcEntry metadata ---------------------------------------------------

#[test]
fn proc_entries_record_kind_and_active_count() {
    let g = graph(
        "active proctype A() { skip }\nactive [3] proctype B() { skip }\nproctype C() { skip }\ninit { skip }\n",
    );
    let entries: Vec<(&str, ProcKind, i32)> = g
        .procs
        .iter()
        .map(|p| (p.name.as_str(), p.kind, p.active))
        .collect();
    assert_eq!(
        entries,
        vec![
            ("A", ProcKind::Proctype, 1),
            ("B", ProcKind::Proctype, 3),
            ("C", ProcKind::Proctype, 0), // passive: only via run
            (":init:", ProcKind::Init, 1),
        ]
    );
}

#[test]
fn if_branch_has_one_option_per_arm() {
    let g = graph("byte x;\ninit { if :: x>0 -> skip :: x<0 -> skip :: else -> skip fi }\n");
    let opts = g
        .els
        .iter()
        .find_map(|e| match &e.node {
            ElNode::Branch {
                kind: BranchKind::If,
                options,
            } => Some(options.len()),
            _ => None,
        })
        .expect("an if branch");
    assert_eq!(opts, 3);
}
