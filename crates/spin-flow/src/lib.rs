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
