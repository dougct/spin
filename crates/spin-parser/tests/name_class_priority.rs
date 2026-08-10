//! `check_name`'s four name lists are INDEPENDENT, and a collision resolves by
//! priority — not by which declaration came last.
//!
//! `check_name` (`spinlex.c`) asks four questions in a fixed order and returns on the
//! first hit: `ismtype` (`:1837-1842`, → `CONST`), `isutype` (`:1894`, → `UNAME`),
//! `isproctype` (`:1896`, → `PNAME`), `iseqname` (`:1898`, → `INAME`). Each reads its
//! own list — `Mtypes` (`sym.c:480-493`), `Unames`/`Pnames` (`structs.c:23-24`),
//! `seqnames` (`spinlex.c:202`) — and no declaration ever removes a name from a list it
//! is already in: `setuname` and `setptype` only prepend, and `def_inline`
//! (`spinlex.c:232-233`) only prepends to `seqnames`.
//!
//! The port flattens those four lists into one `HashMap<String, NameKind>`, so
//! `Parser::declare` has to keep the highest-priority entry. It used to `insert`, which
//! let a later declaration ERASE an earlier one.
//!
//! ## What the oracle does with these models, measured
//!
//! Every collision below is rejected by C at the SECOND DECLARATION, because the
//! productions that introduce a name (`ns : INLINE nm`, `utype : TYPEDEF NAME`,
//! `proc : … PROCTYPE NAME`, the `mtype` name list) all want a plain `NAME` and the
//! lexer hands them a `UNAME`/`PNAME`/`INAME`/`CONST` instead. Measured with
//! `tools/oracle/spin-oracle -a`, each in its own scratch dir — all nine orderings of
//! the four kinds give `rc 1` with a single line on STDOUT:
//!
//! ```text
//! typedef T; inline T     spin: m.pml:2, Error: syntax error   saw 'a typename'
//! typedef T; proctype T   spin: m.pml:2, Error: syntax error   saw 'a typename'
//! inline T; typedef T     spin: m.pml:2, Error: syntax error   saw 'inline name'
//! inline Q; proctype Q    spin: m.pml:2, Error: syntax error   saw 'inline name'
//! proctype Q; typedef Q   spin: m.pml:2, Error: syntax error   saw 'process name'
//! proctype Q; inline Q    spin: m.pml:2, Error: syntax error   saw 'process name'
//! mtype={red}; proctype red   spin: m.pml:2, … saw 'a constant' near 'red'
//! mtype={red}; inline red     spin: m.pml:2, … saw 'a constant' near 'red'
//! mtype={red}; typedef red    spin: m.pml:2, … saw 'a constant' near 'red'
//! ```
//!
//! **The port has no declaration-position reject at all** — `yyerror` is a `non_fatal`,
//! so C carries on and still writes six `pan.*` after printing that line, and modelling
//! that is a separate (and much larger) finding: every `NAME` production in the grammar
//! would have to refuse an already-classified name, which reaches ordinary variable
//! declarations too (`byte T;` with `T` a typedef is the same syntax error in C). It is
//! reported alongside this change and is NOT attempted here.
//!
//! So what these tests lock is the CLASSIFICATION, which is the half that is in scope:
//! after a collision the port must still answer what `check_name` answers. That is what
//! stops the divergence from compounding into a silent accept — see
//! `phase1_implied_semi_classified_name.rs`, where losing the `UNAME` let `T ()` be read
//! as an inline call and the port shipped a verifier for a model the oracle rejects.

use spin_ast::{Expr, StepKind, Stmt, Unit};
use spin_parser::parse_program;

/// The right-hand side of the first `x = <expr>` in the program's only proctype — the
/// observable that separates a name classified as an mtype value (`Expr::Mtype`, C's
/// `CONST`) from one that fell through to a plain variable reference (`Expr::Var`).
fn first_assign_rhs(src: &str) -> Expr {
    let prog = parse_program(src).expect("model should parse");
    for u in &prog.0 {
        let body = match u {
            Unit::Proc(p) => &p.body,
            Unit::Init(i) => &i.body,
            _ => continue,
        };
        for step in &body.0 {
            if let StepKind::Stmt(Stmt::Assign(_, rhs)) = &step.kind {
                return (**rhs).clone();
            }
        }
    }
    panic!("model should contain an assignment");
}

#[test]
fn an_inline_does_not_displace_an_earlier_typedef() {
    // `isutype` is asked before `iseqname`, and `def_inline` leaves `Unames` alone, so
    // `T` is still a `UNAME` and `T s;` is still a declaration. With the old `insert`
    // the port answered `spin: expected '}', found Name("s")` — it had forgotten `T`
    // was a type. Note there is no newline inside the body: this is the classification
    // on its own, with the implied-semicolon rule kept out of it.
    assert!(
        parse_program(
            "typedef T { byte a };\ninline T() { skip }\nactive proctype P() { T s; s.a = 1 }\n"
        )
        .is_ok(),
        "a typedef name survives a later inline of the same name"
    );
}

#[test]
fn a_proctype_does_not_displace_an_earlier_typedef() {
    // `isutype` (`:1894`) is asked before `isproctype` (`:1896`), so the typedef wins
    // here too, in both declaration orders.
    assert!(
        parse_program(
            "typedef T { byte a };\nproctype T() { skip }\nactive proctype P() { T s; s.a = 1 }\n"
        )
        .is_ok(),
        "typedef then proctype"
    );
    assert!(
        parse_program(
            "proctype T() { skip }\ntypedef T { byte a };\nactive proctype P() { T s; s.a = 1 }\n"
        )
        .is_ok(),
        "proctype then typedef — priority, not recency"
    );
}

#[test]
fn a_proctype_does_not_displace_an_earlier_mtype_value() {
    // `ismtype` is asked FIRST (`:1837`), before the `lookup(s)` at `:1893` and all three
    // list walks, so `red` is a `CONST` no matter what else claims the name. Before this
    // change the later `proctype red` won and `red` became a plain variable reference.
    assert_eq!(
        first_assign_rhs(
            "mtype = { red };\nproctype red() { skip }\nactive proctype P() { byte x; x = red }\n"
        ),
        Expr::Mtype("red".into())
    );
}

#[test]
fn an_inline_does_not_displace_an_earlier_mtype_value() {
    // Same rule against the lowest-priority list. This one also has to beat
    // `prescan_inline_names`, which seeds every inline name into the map BEFORE parsing
    // starts — so `red` is registered as an inline before the `mtype` line is even read,
    // and only priority (not order) gets this right.
    assert_eq!(
        first_assign_rhs(
            "mtype = { red };\ninline red() { skip }\nactive proctype P() { byte x; x = red }\n"
        ),
        Expr::Mtype("red".into())
    );
}

#[test]
fn no_collision_still_classifies_by_the_one_list_the_name_is_in() {
    // The regression guard in the other direction: priority must not reclassify a name
    // that is only ever in ONE list. An inline that collides with nothing is still an
    // inline (its call expands), and an mtype value that collides with nothing is still
    // a constant.
    assert!(
        parse_program("inline f() { skip }\nactive proctype P() { f() }\n").is_ok(),
        "an uncontested inline still resolves as an inline call"
    );
    assert_eq!(
        first_assign_rhs("mtype = { red };\nactive proctype P() { byte x; x = red }\n"),
        Expr::Mtype("red".into())
    );
}
