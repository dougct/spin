//! Regression tests for bugs surfaced by the Phase 7 code review (PHASE7_REVIEW.md)
//! that the corpus did not exercise. Each expectation is ground truth captured
//! from the C oracle (`spin -n1 -u200 <model>`).

fn run(fname: &str, src: &str) -> String {
    let prog = spin_parser::parse_program(src).expect("parse");
    spin_sim::simulate(&prog, 1, 200, fname)
}

// R5: an inline argument that is itself a compound ref (`a.b`) used in the body
// with a further field (`x.y`) must expand to `a.b.y` — C textual substitution
// appends the suffix; the port previously dropped it.
#[test]
fn inline_arg_with_field_appends_subfield() {
    let out = run(
        "r5.pml",
        "typedef Inner { byte y };\ntypedef Outer { Inner b };\n\
         inline setit(x) { x.y = 5 }\n\
         init { Outer a; setit(a.b); printf(\"y=%d\\n\", a.b.y) }\n",
    );
    assert_eq!(out, "      y=5\n1 process created\n");
}

// Bug 3 (claimed): the review said C fatals on a rendezvous send inside `d_step`.
// In SIMULATION it does not — the handshake completes normally (the `d_step`
// `illegal()` restrictions are verifier-time and don't include rendezvous, and
// `complete_rendez` has no `D_ATOM` fatal). This pins the real behavior (oracle:
// "got 5"), so the finding does not apply to our simulator.
#[test]
fn rendezvous_inside_d_step_completes() {
    let out = run(
        "rvds.pml",
        "chan c = [0] of { byte };\n\
         active proctype rcv() { byte v; c?v -> printf(\"got %d\\n\", v) }\n\
         init { d_step { c!5 } }\n",
    );
    assert_eq!(out, "      got 5\n2 processes created\n");
}
