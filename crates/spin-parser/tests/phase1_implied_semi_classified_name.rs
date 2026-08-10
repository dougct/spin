//! ROADMAP 1.1 (B22) — the implied semicolon is decided on the CLASSIFIED token.
//!
//! C's automatic semicolon insertion tests `last_token` against `specials[]`
//! (`spinlex.c:1348-1361`, used at `:1504-1530`), and `last_token` is set to
//! **whatever `check_name` returned** (`spinlex.c:1659`). `specials[]` lists `NAME`;
//! `check_name` (`spinlex.c:1893-1901`) returns `NAME` only when `isutype`,
//! `isproctype` and `iseqname` have all said no, handing back `UNAME`
//! (`structs.c:72-79`), `PNAME` (`structs.c:673-680`) or `INAME`
//! (`spinlex.c:288-296`) otherwise. None of those three is special, so C implies no
//! semicolon after a `typedef` / `proctype` / `inline` name.
//!
//! The port classified names in the parser but keyed the ASI decision on the raw
//! `Tok::Name(_)`, so it inserted a semicolon C does not, and REJECTED valid input:
//! a false reject, the one failure mode with no user workaround.
//!
//! Measured against `tools/oracle/spin-oracle` under `-a`, each in its own scratch
//! directory: every model below went from port rc 1 with an empty CWD to rc 0 with
//! six pan.* files byte-identical to the oracle's.
//!
//! An `mtype` value is the case that must NOT change: `check_name` returns `CONST`
//! for it (`spinlex.c:1837-1842`) and `CONST` *is* in `specials[]`, as is the plain
//! `NAME` of an ordinary variable. Both still imply a semicolon.
//!
//! The classification this reads has to be the one `check_name` would reach FIRST when
//! a name is in more than one of C's four lists — see `name_class_priority.rs`, which
//! this file composes with: without it, `typedef T {…}; inline T() {…}` classified `T`
//! as an INAME, and dropping the implied semicolon then let `T ()` be read as an inline
//! call, turning a model the oracle rejects into a silent accept.

use spin_ast::Unit;
use spin_parser::parse_program;

/// The number of steps in the program's `init` body — the observable for "was a
/// semicolon implied here?", since each implied `SEMI` splits one more step off.
fn init_steps(src: &str) -> usize {
    let prog = parse_program(src).expect("model should parse");
    prog.0
        .iter()
        .find_map(|u| match u {
            Unit::Init(i) => Some(i.body.0.len()),
            _ => None,
        })
        .expect("model should have an init")
}

/// The same count for a named proctype's body.
fn proctype_steps(src: &str, name: &str) -> usize {
    let prog = parse_program(src).expect("model should parse");
    prog.0
        .iter()
        .find_map(|u| match u {
            Unit::Proc(p) if p.name == name => Some(p.body.0.len()),
            _ => None,
        })
        .expect("model should have that proctype")
}

#[test]
fn a_newline_after_an_inline_name_implies_no_semicolon() {
    // `iseqname` -> INAME. Before the fix: `spin: expected an expression, found
    // Char(')')`, because the call was split into `foo ;` and `()`.
    assert_eq!(
        init_steps("inline foo()\n{\n\tskip\n}\n\ninit\n{\n\tfoo\n\t()\n}\n"),
        1
    );
}

#[test]
fn a_newline_after_a_typedef_name_implies_no_semicolon() {
    // `isutype` -> UNAME. Before the fix: `spin: expected a name, found Semi`, because
    // the declaration was split into `T ;` and `s ;`.
    assert_eq!(
        init_steps("typedef T { byte a };\n\ninit\n{\n\tT\n\ts;\n\ts.a = 1\n}\n"),
        2
    );
}

#[test]
fn a_newline_after_a_proctype_name_in_a_remote_ref_implies_no_semicolon() {
    // `isproctype` -> PNAME. Before the fix: `spin: expected an expression, found
    // Char('[')`, because `y = Q` was closed off before the `[0]@L`.
    assert_eq!(
        init_steps("proctype Q()\n{\nL:\tskip\n}\n\ninit\n{\n\tbyte y;\n\ty = Q\n\t[0]@L\n}\n"),
        2
    );
}

#[test]
fn a_newline_after_a_proctype_name_in_a_run_implies_no_semicolon() {
    // The other place a PNAME can appear. `run P\n()` is one `run`, not two steps.
    assert_eq!(
        init_steps("proctype P()\n{\n\tskip\n}\n\ninit\n{\n\trun P\n\t()\n}\n"),
        1
    );
}

#[test]
fn a_newline_after_a_typedef_name_in_a_struct_field_implies_no_semicolon() {
    // A `typedef` body raises `in_seq` too (its fields are newline-separable), so the
    // UNAME case has to hold inside one as well: `A\n y` is one field of `B`.
    let prog = parse_program(
        "typedef A { byte q };\n\ntypedef B {\n\tA\n\ty\n};\n\nB s;\n\nactive proctype P()\n{\n\ts.y.q = 1\n}\n",
    )
    .expect("a UNAME-typed struct field split across a newline");
    let fields = prog
        .0
        .iter()
        .find_map(|u| match u {
            Unit::Typedef(t) if t.name == "B" => Some(t.fields.len()),
            _ => None,
        })
        .expect("typedef B");
    assert_eq!(fields, 1);
}

#[test]
fn a_newline_after_a_plain_name_still_implies_a_semicolon() {
    // `NAME` is in `specials[]`: `x = g` and `x = 2` stay two steps.
    assert_eq!(
        init_steps("byte g;\n\ninit\n{\n\tbyte x;\n\tx = g\n\tx = 2\n}\n"),
        3
    );
}

#[test]
fn a_newline_after_a_name_whose_inline_comes_later_still_implies_a_semicolon() {
    // `iseqname` reads `seqnames`, which `def_inline` appends to only once a definition's
    // BODY has been scanned (`spinlex.c:232-233`, from `prep_inline`'s call at `:1266`) —
    // so at `g = foo` the `inline foo` below does not exist yet, `foo` is a plain `NAME`,
    // and the semicolon
    // IS implied. The oracle accepts this model (rc 0, six pan.*, byte-identical to the
    // port's).
    //
    // This is why the decision reads `inline_defs` and not `syms`: `syms`' `Inline`
    // entries are pre-seeded for the whole file by `prescan_inline_names`, which models a
    // different moment (C re-lexes an inline BODY at its call site, when every inline is
    // defined). Keyed on those, this model becomes a NEW false reject —
    // `spin: expected '}', found Name("g")`.
    assert_eq!(
        proctype_steps(
            "proctype P()\n{\n\tbyte foo, g;\n\tg = foo\n\tg = 2\n}\n\ninit\n{\n\trun P()\n}\n\ninline foo()\n{\n\tskip\n}\n",
            "P",
        ),
        3
    );
}

#[test]
fn a_newline_after_an_mtype_value_still_implies_a_semicolon() {
    // An mtype value lexes as `CONST`, which is in `specials[]` — so unlike the three
    // classifications above, this one keeps implying a semicolon.
    assert_eq!(
        init_steps("mtype = { red, blue };\n\ninit\n{\n\tmtype m;\n\tm = red\n\tm = blue\n}\n"),
        3
    );
}

#[test]
fn a_name_in_two_lists_is_not_an_inline_call_just_because_the_semicolon_went_away() {
    // The composition that has to stay closed. Dropping the implied semicolon is only
    // safe while the CLASSIFICATION is C's, and `T` here is in `Unames` AND `seqnames`.
    // `isutype` is asked first (`spinlex.c:1894`), so C says `UNAME`: `T` opens a
    // declaration, `(` is not a name, reject.
    //
    // Measured (`-a`, separate scratch dirs). Oracle: rc 1, NOTHING on disk,
    //   spin: m.pml:2, Error: syntax error   saw 'a typename'
    //   spin: m.pml:4, Error: syntax error   saw ''(' = 40'
    //   spin: m.pml:5, Error: aborting (ana_stmnt)
    // — the FIRST error is the `inline T` declaration on line 2, which the port does not
    // model (see `name_class_priority.rs`); it is the second one, at the call, that both
    // sides agree on. Port: rc 1, nothing on disk. `exit` and `fileset` agree; the
    // message text and its stream are ROADMAP 1.3/8.4.
    //
    // With the name-list priority of `name_class_priority.rs` reverted, this model is
    // instead ACCEPTED with six pan.* — a silent accept, the failure class 1.1 exists to
    // remove, in the opposite direction.
    let err = parse_program(
        "typedef T { byte a };\ninline T() { skip }\nactive proctype P() { T\n() }\n",
    )
    .expect_err("`T` is a typedef, so `T (` is a declaration and must be rejected");
    assert!(err.contains("expected a name"), "{err}");
}
