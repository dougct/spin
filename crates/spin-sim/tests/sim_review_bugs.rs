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

// Bug 4: receiving a struct message into a GLOBAL struct must update the global
// fields (the receive must resolve the struct type even when it is not a local).
#[test]
fn receive_into_global_struct() {
    let out = run(
        "gstruct.pml",
        "typedef T { byte a; byte b };\nchan c = [1] of { T };\nT g;\n\
         active proctype snd() { T m; m.a = 3; m.b = 4; c!m }\n\
         init { c?g; printf(\"g.a=%d g.b=%d\\n\", g.a, g.b) }\n",
    );
    assert_eq!(out, "          g.a=3 g.b=4\n2 processes created\n");
}

// Bug 6: a struct containing an array field sent/received over a channel must
// round-trip every leaf (the array elements too), not desync the layout.
#[test]
fn struct_with_array_field_over_channel() {
    let out = run(
        "sarr.pml",
        "typedef T { byte arr[2]; byte x };\nchan c = [1] of { T };\n\
         active proctype snd() { T m; m.arr[0]=1; m.arr[1]=2; m.x=3; c!m }\n\
         init { T g; c?g; printf(\"%d %d %d\\n\", g.arr[0], g.arr[1], g.x) }\n",
    );
    assert_eq!(out, "          1 2 3\n2 processes created\n");
}

// Bug 5: a struct message with an `mtype` field must render that field by name
// in the queue dump (`[green,7]`, not `[2,7]`).
#[test]
fn struct_mtype_field_renders_in_queue_dump() {
    let out = run(
        "smt.pml",
        "mtype = { red, green };\ntypedef T { mtype col; byte n };\nchan c = [1] of { T };\n\
         active proctype P() { T m; m.col = green; m.n = 7; c!m; (false) }\n\
         init { (false) }\n",
    );
    assert_eq!(
        out,
        "      timeout\n#processes: 2\n\t\tqueue 1 (c): [green,7]\n  3:\tproc  1 \
         (:init::1) smt.pml:5 (state 1)\n  3:\tproc  0 (P:1) smt.pml:4 (state 4)\n\
         2 processes created\n"
    );
}

// B6p1 (integration): a `const_expr` array bound like `2*3` is accepted and folds
// to the right size end-to-end (here a[5] is valid in the 6-element array).
#[test]
fn const_expr_array_bound_folds() {
    let out = run(
        "cbound.pml",
        "byte a[2*3];\ninit { a[5] = 7; printf(\"v=%d\\n\", a[5]) }\n",
    );
    assert_eq!(out, "      v=7\n1 process created\n");
}

// S1p1 (integration): inline parameter substitution reaches the `for` loop var
// AND its range bounds (previously the loop var was never substituted).
#[test]
fn inline_for_substitutes_var_and_range() {
    let out = run(
        "inlfor.pml",
        "inline loop3(v, lo, hi) { for (v : lo .. hi) { printf(\"n=%d\\n\", v) } }\n\
         init { byte i; loop3(i, 1, 3) }\n",
    );
    assert_eq!(out, "      n=1\n      n=2\n      n=3\n1 process created\n");
}
