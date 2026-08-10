//! ROADMAP 1.4 — a self-referential `typedef` made the PORT die, not the oracle.
//!
//! `typedef T { T a }; T s;` used to be ACCEPTED by the parser, which left a cyclic
//! field graph behind; the first downstream walk that follows `Field::user_type`
//! (generation and the simulator both do) then recursed forever and the process died with
//! `thread 'main' has overflowed its stack` / `fatal runtime error: stack overflow,
//! aborting` — rc 134, nothing on stdout, no artifacts. It is the only place in the tree
//! where the port, rather than the oracle, is the one that crashes.
//!
//! C rejects it in the grammar. `setuname` — the only thing that appends to `Unames`,
//! which is the list `isutype` consults — runs in the CLOSING action of `utype`
//! (`spin.y:261-271`, `structs.c:31-49`, `:72-79`). So a typedef's own name is a plain
//! `NAME` throughout its own body, `one_decl` admits only a `TYPE` or a `UNAME` as the
//! type, and the oracle answers `spin: m.pml:1, Error: syntax error saw 'an identifier'`.
//! The port now classifies the name at the same point and rejects for the same reason.
//!
//! The consequence worth stating: a typedef body can only name typedefs that are already
//! closed, so the typedef graph is a DAG by construction and the recursion is
//! unreachable. C has no depth guard either, and neither does this port.

use spin_ast::Unit;
use spin_parser::parse_program;

#[test]
fn a_typedef_may_not_reference_itself() {
    // The checked-in fixture, `tests/reject/models/new_typedef_self_reference.pml`.
    // Measured after the fix: rc 1 (was 134/SIGABRT), no artifacts, no abort.
    let err = parse_program("typedef T { T a };\nT s;\nactive proctype P() { skip }\n")
        .expect_err("a self-referential typedef is a syntax error");
    assert!(err.contains("expected a type"), "{err}");
}

#[test]
fn the_typedef_alone_is_already_the_reject() {
    // The two-line form is enough — the roadmap's note that it "needs the whole
    // three-line model" was about the CRASH being masked by an earlier reject, and the
    // variable declaration is the part that actually matters.
    assert!(parse_program("typedef T { T a };\nT s;\n").is_err());
    assert!(parse_program("typedef T { T a };\n").is_err());
}

#[test]
fn mutually_recursive_typedefs_are_rejected_too() {
    // `typedef A { B x }` forward-references a typedef that has not been closed, so `B`
    // is a plain NAME here as well. The oracle rejects both lines with a syntax error.
    assert!(parse_program(
        "typedef A { B x };\ntypedef B { A y };\nA s;\nactive proctype P(){skip}\n"
    )
    .is_err());
}

#[test]
fn a_typedef_may_still_reference_an_earlier_one() {
    // The other direction has to keep working: `setuname` has run for `A` by the time
    // `B`'s body is parsed, so `A` is a UNAME there. Verified byte-identical against the
    // oracle under `-a` (rc 0, six identical pan.*).
    let prog = parse_program(
        "typedef A { byte x };\ntypedef B { A y };\nB s;\nactive proctype P(){s.y.x=1}\n",
    )
    .expect("a typedef may use a previously declared typedef");
    let typedefs: Vec<_> = prog
        .0
        .iter()
        .filter_map(|u| match u {
            Unit::Typedef(t) => Some(t.name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(typedefs, ["A", "B"]);
}

#[test]
fn a_plain_typedef_and_its_use_are_unaffected() {
    // The name is registered after the body, but still before anything that could refer
    // to it — the whole observable change is confined to the body itself.
    let prog = parse_program("typedef T { byte a; byte b };\nT s;\nactive proctype P(){s.a=1}\n")
        .expect("an ordinary typedef");
    assert_eq!(prog.0.len(), 3);
}
