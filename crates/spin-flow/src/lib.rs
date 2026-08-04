//! Control-flow graph (`spin-flow`) — ports `flow.c`.
//!
//! Builds the `Element`/`Sequence` graph the simulator walks, with per-proctype
//! `seqno` numbering identical to the C oracle (the `(state N)` numbers it
//! prints). See [`build`] for the numbering rules; they are validated against
//! `spin -p` traces in the tests below and end-to-end by the simulator gate.

#![allow(dead_code)]

mod build;
mod model;

pub use build::build;
pub use model::*;

/// C's `cross_dsteps` (flow.c:86-96): a `goto` whose target statement was parsed in a
/// different `d_step` scope is `fatal("jump into d_step sequence")`. The test is a bare
/// `a->indstep != b->indstep` on the two statement nodes, so it fires in BOTH directions
/// — jumping out of a `d_step` as well as into one — and equally between two sibling
/// `d_step`s, each of which has its own [`Element::indstep`] identity.
///
/// Returns the offending goto, if any. `Rjumpslocal` (see `Builder::check_rjumpslocal`)
/// has already rejected most boundary-crossing jumps at parse time with its own different
/// message; what reaches here is the residue it deliberately skips.
///
/// Crucially, NOT every mismatched goto is reported: C only ever tests one inside
/// `huntele` (pangen1.c:1246), so a goto is checked exactly when some `huntele` walk LANDS
/// on it — see [`cross_dstep_checked`]. `d_step { { goto L; skip }; skip }` is the case
/// that makes the difference: nothing hunts to that goto, and the oracle accepts it.
pub fn cross_dsteps_offender(g: &FlowGraph) -> Option<&Element> {
    let checked = cross_dstep_checked(g);
    g.els.iter().enumerate().find_map(|(i, e)| {
        let ElNode::Goto {
            target: Some(t), ..
        } = e.node
        else {
            return None;
        };
        (checked[i] && e.indstep != g.el(t).indstep).then_some(e)
    })
}

/// Which elements a `huntele` walk lands on, and therefore which gotos `cross_dsteps` is
/// ever applied to (pangen1.c:1246 is its only reachable call site before the oracle
/// commits to output — `ana_src` runs at main.c:1193, ahead of BOTH `gensrc` and `sched`).
///
/// This mirrors `ana_seq` (pangen5.c:809-883), the traversal `ana_src` drives, reduced to
/// its `huntele` call points:
///  * a `goto` hunts from its TARGET (:854), so the goto itself is not checked by its own
///    visit — only by whoever hunts onto it;
///  * any other leaf hunts from its successor (:860), which IS how most gotos get checked;
///  * an `if`/`do` option or a wrapper body is entered through `huntstart` (:828/:845),
///    which follows only `.` and `unless` links and never lands on a goto.
///
/// The upshot: a `goto` that is the FIRST element of an option or a block body, with no
/// predecessor hunting into it, is never checked. That is not a quirk worth smoothing
/// over — it is the difference between the oracle accepting `d_step { { goto L; skip } }`
/// and rejecting `d_step { skip; goto L }`.
pub fn cross_dstep_checked(g: &FlowGraph) -> Vec<bool> {
    // C's `DONE` status bit (pangen5.c:817-820): each element is analysed once.
    let mut done = vec![false; g.els.len()];
    let mut hit = vec![false; g.els.len()];
    for p in &g.procs {
        ana_seq(g, p.body, &mut done, &mut hit);
    }
    hit
}

fn ana_seq(g: &FlowGraph, sid: SeqId, done: &mut [bool], hit: &mut [bool]) {
    let last = g.seq(sid).last;
    let mut cur = g.seq(sid).frst;
    while let Some(e) = cur {
        if !done[e] {
            done[e] = true;
            let el = g.el(e);
            match &el.node {
                ElNode::Unless { normal, .. } => ana_seq(g, *normal, done, hit),
                ElNode::Branch { options, .. } => {
                    for &o in options {
                        ana_seq(g, o, done, hit);
                    }
                }
                ElNode::Seq { body, .. } => ana_seq(g, *body, done, hit),
                ElNode::Goto {
                    target: Some(t), ..
                } => huntele_hits(g, *t, el.status, hit),
                ElNode::Goto { target: None, .. } => {}
                _ => {
                    if let Some(n) = el.nxt {
                        huntele_hits(g, n, el.status, hit);
                    }
                }
            }
        }
        if Some(e) == last {
            break;
        }
        cur = g.el(e).nxt;
    }
}

/// `huntele` (pangen1.c:1229-1275) recording only what matters here: every GOTO element
/// the walk stands on, which is where it would call `get_lab` + `cross_dsteps`.
fn huntele_hits(g: &FlowGraph, start: ElId, o: u32, hit: &mut [bool]) {
    let mut e = start;
    for _ in 0..500 {
        let el = g.el(e);
        let next = match &el.node {
            ElNode::Goto { target, .. } => {
                hit[e] = true;
                match *target {
                    Some(t) => t,
                    None => return,
                }
            }
            ElNode::Nop | ElNode::Break => match el.nxt {
                Some(n) => n,
                None => return,
            },
            ElNode::Unless { normal, .. } => match g.seq(*normal).frst {
                // C recurses, so the atomic-boundary test below is skipped for this hop.
                Some(f) => {
                    e = f;
                    continue;
                }
                None => return,
            },
            _ => return,
        };
        if (o & ATOM != 0) && (g.el(next).status & ATOM == 0) {
            return;
        }
        e = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use spin_parser::parse_program;

    fn graph(src: &str) -> FlowGraph {
        build(&parse_program(src).expect("parse"))
    }

    #[test]
    fn linear_sequence_numbers_from_one() {
        // x=1; x=2; x=3 → seqno 1,2,3 then the terminal @ = 4.
        let g = graph("active proctype P() {\n  byte x;\n  x=1; x=2; x=3\n}\n");
        let nums: Vec<i32> = g.els.iter().map(|e| e.seqno).collect();
        assert_eq!(nums, vec![1, 2, 3, 4]);
        assert!(matches!(g.els.last().unwrap().node, ElNode::Stop));
    }

    #[test]
    fn proc_labels_map_to_element_seqno() {
        // `find_lab`/`remotelab` input: a user label resolves to its element's
        // per-proctype seqno. Oracle (`Src/spin -a`): L's seqno is 1 here.
        let g = graph("byte x;\nactive [2] proctype p() { L: x = 1; goto L }\n");
        let p = g.procs.iter().find(|pr| pr.name == "p").unwrap();
        let &elid = p.labels.get("L").expect("label L recorded");
        assert_eq!(g.el(elid).seqno, 1);
    }

    #[test]
    fn declarations_consume_no_seqno() {
        // `int a = 5;` is not a flow element; first state is `a = a+1`.
        // (Validated against `spin -p`: state 1 = [a = (a+1)], state 2 = printf.)
        let g = graph(
            "active proctype P() {\n  int a = 5;\n  byte b;\n  a = a + 1;\n  printf(\"%d\\n\", a)\n}\n",
        );
        // Two real statements + terminal @ = 3 elements, numbered 1,2,3.
        let nums: Vec<i32> = g.els.iter().map(|e| e.seqno).collect();
        assert_eq!(nums, vec![1, 2, 3]);
    }

    #[test]
    fn if_numbering_matches_oracle() {
        // Oracle `spin -p` for this model:
        //   1 [x=1], 2 [guard x>0], 3 [x=2], 4 [else], 5 [x=3], 6 IF, 7 ., 8 [x=4], @=9
        let g = graph(
            "byte x;\nactive proctype P() {\n  x = 1;\n  if\n  :: x > 0 -> x = 2\n  :: else -> x = 3\n  fi;\n  x = 4\n}\n",
        );
        let nums: Vec<i32> = g.els.iter().map(|e| e.seqno).collect();
        assert_eq!(nums, vec![1, 2, 3, 4, 5, 6, 7, 8, 9]);
        // Element 6 (index 5) is the IF branch; 7 (index 6) is the `.` join.
        assert!(matches!(
            g.els[5].node,
            ElNode::Branch {
                kind: BranchKind::If,
                ..
            }
        ));
        assert!(matches!(g.els[6].node, ElNode::Nop));
    }

    #[test]
    fn do_numbering_matches_oracle() {
        // Oracle `spin -p`:
        //   1 [x<3], 2 [x++], 3 [else], 4 [goto :b0], 5 DO, 6 . (loop), 7 . (break), 8 [x=9], @=9
        let g = graph(
            "byte x;\nactive proctype P() {\n  do\n  :: x < 3 -> x++\n  :: else -> break\n  od;\n  x = 9\n}\n",
        );
        let nums: Vec<i32> = g.els.iter().map(|e| e.seqno).collect();
        assert_eq!(nums, vec![1, 2, 3, 4, 5, 6, 7, 8, 9]);
        // Element 5 (index 4) = DO branch, 6 = loop-back `.`, 7 = break target.
        assert!(matches!(
            g.els[4].node,
            ElNode::Branch {
                kind: BranchKind::Do,
                ..
            }
        ));
        // The break (index 3) targets the break-target element (index 6).
        if let ElNode::Goto { label, target } = &g.els[3].node {
            assert_eq!(label, ":b0");
            assert_eq!(*target, Some(6));
        } else {
            panic!("element 4 should be a goto :b0");
        }
    }

    #[test]
    fn atomic_block_creates_wrapper_after_body() {
        // Oracle `spin -p`: 1 [x=1], 2 [x=2], 3 [x=3], (4 = atomic wrapper),
        // 5 [x=4], @=6. The wrapper sits at seqno 4, between body and continuation.
        let g = graph(
            "byte x;\nactive proctype P() {\n  x = 1;\n  atomic { x = 2; x = 3 };\n  x = 4\n}\n",
        );
        let nums: Vec<i32> = g.els.iter().map(|e| e.seqno).collect();
        assert_eq!(nums, vec![1, 2, 3, 4, 5, 6]);
        // Element seqno 4 (index 3) is the atomic wrapper; body elements carry ATOM.
        assert!(matches!(
            g.els[3].node,
            ElNode::Seq {
                kind: SeqKind::Atomic,
                ..
            }
        ));
        assert_ne!(g.els[1].status & ATOM, 0); // x=2 is inside the atomic
                                               // x=3 is the LAST atomic element: ATOM is cleared and L_ATOM set
                                               // (atomicity boundary, `make_atomic`).
        assert_eq!(g.els[2].status & ATOM, 0);
        assert_ne!(g.els[2].status & L_ATOM, 0);
        assert_eq!(g.els[4].status & (ATOM | L_ATOM), 0); // x=4 is outside
    }

    #[test]
    fn unless_numbering_matches_oracle() {
        // Oracle `spin -p`:
        //   1 [x=1], 2 [x=2], 3 [x=3] (normal block, no wrapper),
        //   4 [x>5], 5 [x=4] (escape), 6 UNLESS, 7 . , 8 [x=9], @=9
        let g = graph(
            "byte x;\nactive proctype P() {\n  x = 1;\n  { x = 2; x = 3 } unless { x > 5 -> x = 4 };\n  x = 9\n}\n",
        );
        let nums: Vec<i32> = g.els.iter().map(|e| e.seqno).collect();
        assert_eq!(nums, vec![1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert!(matches!(g.els[5].node, ElNode::Unless { .. })); // seqno 6
                                                                 // The escape sequence is attached to the normal body's elements (x=2,x=3).
        assert!(!g.els[1].esc.is_empty());
        assert!(!g.els[2].esc.is_empty());
    }

    #[test]
    fn for_range_expands_to_do_loop() {
        // Oracle `spin -p`:
        //   1 [i=1], 2 [i<=3], 3 [printf], 4 [i++], 5 [else], 6 [goto :b0],
        //   7 DO, 8 . (loop), 9 . (break), @=10
        let g = graph(
            "active proctype P() {\n  int i;\n  for (i : 1 .. 3) {\n    printf(\"%d\\n\", i)\n  }\n}\n",
        );
        let nums: Vec<i32> = g.els.iter().map(|e| e.seqno).collect();
        assert_eq!(nums, vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        assert!(matches!(
            g.els[6].node,
            ElNode::Branch {
                kind: BranchKind::Do,
                ..
            }
        )); // seqno 7
    }

    #[test]
    fn goto_resolves_to_label() {
        let g = graph("active proctype P() {\n  byte x;\nL: x = 1;\n  goto L\n}\n");
        let goto = g
            .els
            .iter()
            .find(|e| matches!(e.node, ElNode::Goto { .. }))
            .unwrap();
        if let ElNode::Goto { target, .. } = &goto.node {
            assert!(target.is_some(), "goto L should resolve");
        }
    }

    #[test]
    fn global_seqno_spans_proctypes() {
        // Two proctypes: each resets seqno to 1, but global Seqno keeps climbing.
        let g = graph("active proctype A() { skip }\nactive proctype B() { skip }\n");
        let a_seqnos: Vec<i32> = g.els[0..2].iter().map(|e| e.seqno).collect();
        let b_seqnos: Vec<i32> = g.els[2..4].iter().map(|e| e.seqno).collect();
        assert_eq!(a_seqnos, vec![1, 2]);
        assert_eq!(b_seqnos, vec![1, 2]);
        let globals: Vec<i32> = g.els.iter().map(|e| e.global).collect();
        assert_eq!(globals, vec![0, 1, 2, 3]);
    }
}
