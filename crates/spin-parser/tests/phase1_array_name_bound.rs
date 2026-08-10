//! ROADMAP 1.0 / PD-A — `vardcl : NAME '[' NAME ']'` (`Src/spin.y:520-535`).
//!
//! C makes *"an exception for an initialized scalars"*: an array bound that is a bare
//! `NAME` is not a syntax error, it is folded to that symbol's `ini->val` (or to 1) and
//! warned about on stderr. The port used to reject it — `spin: expected a constant
//! expression, found Name("k")`, rc 1, no artifacts — which made every affected model
//! unusable under `-a`/`-d`/`-C`/`-I` and the simulator.
//!
//! These pin the *value* half (the folded bound, which is what reaches `pan.*`). The
//! stderr line itself is `fprintf(stderr, …)` straight out of the reduction, so it is
//! covered by the live-oracle differential rather than from in-process; each case below
//! records the oracle transcript that was measured for it.
//!
//! What C reads is `$3->sym->ini->val` *as it stands at that point in the parse* — not a
//! folded evaluation of the initialiser expression. Everything here follows from that one
//! fact.

use spin_ast::{Decl, Program, Sequence, Step, StepKind, Unit, VarDecl};
use spin_parser::parse_program;

/// The folded `nel` of the global array named `a` in `src` (every model here declares
/// its subject array as `a`, so a sibling declaration cannot be picked up by accident).
fn global_bound(src: &str) -> i64 {
    let prog = parse_program(src).unwrap_or_else(|e| panic!("parse_program({src:?}): {e}"));
    array_a(prog.0.iter().filter_map(|u| match u {
        Unit::Decl(d) => Some(d),
        _ => None,
    }))
}

/// The folded `nel` of the array named `a` declared in the first proctype body.
fn local_bound(src: &str) -> i64 {
    let prog = parse_program(src).unwrap_or_else(|e| panic!("parse_program({src:?}): {e}"));
    let body = prog
        .0
        .iter()
        .find_map(|u| match u {
            Unit::Proc(p) => Some(&p.body),
            _ => None,
        })
        .expect("a proctype");
    array_a(decls_of(body))
}

fn decls_of(seq: &Sequence) -> impl Iterator<Item = &Decl> {
    fn walk<'a>(seq: &'a Sequence, out: &mut Vec<&'a Decl>) {
        for Step { kind, .. } in &seq.0 {
            match kind {
                StepKind::Decl(d) => out.push(d),
                StepKind::Stmt(spin_ast::Stmt::Block(b, ..)) => walk(b, out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(seq, &mut out);
    out.into_iter()
}

fn array_a<'a>(decls: impl Iterator<Item = &'a Decl>) -> i64 {
    for d in decls {
        for VarDecl { name, array, .. } in &d.vars {
            // A nested-block declaration is scope-mangled `_<seq>_..._a` (`disambiguate`,
            // sym.c:50), so match the trailing source name.
            if name == "a" || name.ends_with("_a") {
                let a = array.as_ref().expect("`a` is declared as an array");
                return spin_ast::fold_const(a).expect("the bound folds to a constant") as i64;
            }
        }
    }
    panic!("no array `a` declared")
}

/// A parse that must FAIL — `const_expr` still admits nothing but constants.
fn must_reject(src: &str) -> String {
    match parse_program(src) {
        Ok(_) => panic!("expected a reject for {src:?}"),
        Err(e) => e,
    }
}

// ---- the value C folds to -------------------------------------------------

#[test]
fn initialised_global_scalar_supplies_the_bound() {
    // oracle: rc 0, six pan.*, stderr
    //   `spin: m.pml:2, warning: 'k' in array bound evaluated as 4`
    assert_eq!(
        global_bound("byte k = 4;\nbyte a[k];\nactive proctype P(){a[0]=1}\n"),
        4
    );
}

#[test]
fn initialised_local_at_the_head_of_a_body_supplies_the_bound() {
    // `initialization_ok` is still set for the leading run of declarations in a proctype
    // body (`open_seq(1)`, flow.c:44-46), so C keeps `sym->ini` here.
    // oracle: `spin: m.pml:1, warning: 'k' in array bound evaluated as 4`
    assert_eq!(
        local_bound("active proctype P(){byte k = 4; byte a[k]; a[0]=1}\n"),
        4
    );
}

#[test]
fn a_chan_bound_evaluates_to_its_buffer_size() {
    // `vardcl ASGN ch_init` stores the CHAN node as `ini` and its `val` is the buffer
    // size (spin.y:487 + :504) — so a channel name is a legal array bound.
    // oracle: `spin: m.pml:2, warning: 'q' in array bound evaluated as 3`
    assert_eq!(
        global_bound("chan q = [3] of {byte};\nbyte a[q];\nactive proctype P(){a[0]=1}\n"),
        3
    );
}

#[test]
fn a_single_element_array_initialiser_supplies_the_bound() {
    // `c_list : CONST` passes the CONST through, so `ini->val` is 3 (spin.y:451).
    // oracle: `spin: m.pml:2, warning: 'k' in array bound evaluated as 3`
    assert_eq!(
        global_bound("byte k[2] = 3;\nbyte a[k];\nactive proctype P(){a[0]=1}\n"),
        3
    );
}

#[test]
fn an_mtype_initialiser_supplies_its_mtype_number() {
    // `byte k = green` is a CONST whose `val` is `ismtype("green")`; mtype numbering runs
    // backwards over the list, so `green` is 1.
    // oracle: `spin: m.pml:3, warning: 'k' in array bound evaluated as 1`
    assert_eq!(
        global_bound(
            "mtype = {red, green};\nbyte k = green;\nbyte a[k];\nactive proctype P(){a[0]=1}\n"
        ),
        1
    );
}

// ---- every route to C's `evaluated as 1 by default (to avoid zero)` -------

#[test]
fn an_undeclared_bound_defaults_to_one() {
    // `sym->ini` is NULL. oracle: `… 'k' in array bound evaluated as 1 by default (to
    // avoid zero)`, rc 0, six pan.*.
    assert_eq!(global_bound("byte a[k];\nactive proctype P(){a[0]=1}\n"), 1);
}

#[test]
fn a_forward_reference_defaults_to_one() {
    // The bound is read at the point the array declaration reduces, so a `k` declared
    // afterwards has not set `ini` yet.
    assert_eq!(
        global_bound("byte a[k];\nbyte k = 4;\nactive proctype P(){a[0]=1}\n"),
        1
    );
}

#[test]
fn a_zero_initialiser_defaults_to_one() {
    // C's guard is `ini->val > 0`, hence the "(to avoid zero)".
    assert_eq!(
        global_bound("byte k = 0;\nbyte a[k];\nactive proctype P(){a[0]=1}\n"),
        1
    );
}

#[test]
fn a_non_constant_initialiser_defaults_to_one() {
    // `nn()` never sets `val`, so the `'+'` node C builds for `2+2` carries 0 — C does
    // NOT fold the initialiser here, and the bound is 1, not 4.
    assert_eq!(
        global_bound("byte k = 2+2;\nbyte a[k];\nactive proctype P(){a[0]=1}\n"),
        1
    );
}

#[test]
fn an_initialiser_inside_a_nested_block_defaults_to_one() {
    // `open_seq(0)` clears `initialization_ok` for a nested sequence (flow.c:47-48), so
    // C takes the `spin.y:484` branch and drops `ini` for this non-array scalar.
    // oracle: `spin: m.pml:1, warning: 'k' in array bound evaluated as 1 by default …`
    assert_eq!(
        local_bound("active proctype P(){ { byte k = 4; byte a[k]; a[0]=1 } }\n"),
        1
    );
}

#[test]
fn an_initialiser_after_a_statement_defaults_to_one() {
    // The first `stmnt` in the body clears `initialization_ok` (spin.y:572-573).
    assert_eq!(
        local_bound("active proctype P(){ skip; byte k = 4; byte a[k]; a[0]=1 }\n"),
        1
    );
}

// ---- C's `lookup` decides WHICH symbol the bound names ---------------------

#[test]
fn a_global_is_visible_as_a_bound_from_inside_a_proctype() {
    // `lookup`'s `if (context)` fallback (sym.c:143-148).
    // oracle: `spin: m.pml:2, warning: 'k' in array bound evaluated as 9`
    assert_eq!(
        local_bound("byte k = 9;\nactive proctype P(){byte a[k]; a[0]=1}\n"),
        9
    );
}

#[test]
fn a_bound_inside_a_typedef_body_cannot_see_a_global() {
    // EVERY arm of `lookup` requires `samename(sp->owner, owner)` — the global fallback
    // included — so inside a `typedef` body a name that is not a field of that same
    // typedef mints a brand-new owner-scoped Symbol with a NULL `ini`.
    // oracle: `spin: m.pml:2, warning: 'k' in array bound evaluated as 1 by default …`
    // (the port answered 3 until the owner was added to the key).
    let prog = parse_program(
        "byte k = 3;\ntypedef T { byte f[k] };\nT s;\nactive proctype P(){s.f[0]=1}\n",
    )
    .expect("a typedef field may take a name bound");
    let Some(Unit::Typedef(t)) = prog.0.get(1) else {
        panic!("expected the typedef")
    };
    assert_eq!(array_a_named(&t.fields, "f"), 1);
}

#[test]
fn a_bound_inside_a_typedef_body_does_see_a_sibling_field() {
    // Same owner, so `lookup` finds it and its `ini` is live.
    // oracle: `spin: m.pml:1, warning: 'k' in array bound evaluated as 3`
    let prog = parse_program(
        "typedef T { byte k = 3; byte f[k] };\nT s;\nactive proctype P(){s.f[0]=1}\n",
    )
    .expect("a sibling field supplies the bound");
    let Some(Unit::Typedef(t)) = prog.0.first() else {
        panic!("expected the typedef")
    };
    assert_eq!(array_a_named(&t.fields, "f"), 3);
}

/// The folded bound of the array field `want` in a declaration list.
fn array_a_named(decls: &[Decl], want: &str) -> i64 {
    for d in decls {
        for v in &d.vars {
            if v.name == want {
                let a = v.array.as_ref().expect("an array field");
                return spin_ast::fold_const(a).expect("the bound folds to a constant") as i64;
            }
        }
    }
    panic!("no array field {want}")
}

// ---- the exception is exactly one token wide ------------------------------

#[test]
fn an_mtype_bound_takes_the_const_expr_route_instead() {
    // `check_name` returns CONST for an mtype value (spinlex.c:1837-1842), so this is
    // `NAME '[' const_expr ']'` and draws NO warning. Measured: the oracle's stderr is
    // EMPTY for this model, and both sides write byte-identical pan.*.
    assert_eq!(
        global_bound("mtype = {red, green};\nbyte a[green];\nactive proctype P(){a[0]=1}\n"),
        1
    );
}

#[test]
fn an_mtype_is_also_a_constant_in_a_channel_length() {
    // Same lexer rule, a different `const_expr` site — `chan c = [green] of {byte}` is
    // accepted by the oracle (rc 0, six pan.*) and used to be rejected here.
    let prog = parse_program(
        "mtype = {red, green};\nchan c = [green] of {byte};\nactive proctype P(){c!1}\n",
    )
    .expect("an mtype is a constant in a chan length");
    assert!(matches!(prog.0.first(), Some(Unit::Mtype(_))));
}

#[test]
fn a_compound_bound_is_still_a_syntax_error() {
    // The exception is `NAME '[' NAME ']'` — nothing else derives from a NAME here, so
    // `a[k+1]` is a syntax error in C too (`spin: m.pml:2, Error: syntax error saw
    // ''+' = 43'`, rc 1, no artifacts).
    assert!(
        must_reject("byte k = 4;\nbyte a[k+1];\nactive proctype P(){a[0]=1}\n")
            .contains("constant expression")
    );
}

#[test]
fn a_typedef_name_is_not_a_bound() {
    // `check_name` returns UNAME, not NAME (spinlex.c:1893-1894), so the exception does
    // not apply: oracle `spin: m.pml:2, Error: syntax error saw 'a typename'`, rc 1.
    assert!(
        must_reject("typedef T { byte x };\nbyte a[T];\nactive proctype P(){a[0]=1}\n")
            .contains("constant expression")
    );
}

#[test]
fn a_chan_length_may_not_be_a_variable_name() {
    // `ch_init : '[' const_expr ']' OF …` (spin.y:495) has no NAME exception — only
    // `vardcl` does. The oracle rejects this with a syntax error and no artifacts.
    assert!(
        must_reject("byte k = 4;\nchan c = [k] of {byte};\nactive proctype P(){c!1}\n")
            .contains("constant expression")
    );
}

// ---- nothing about the ordinary forms moved -------------------------------

#[test]
fn a_constant_bound_is_unchanged() {
    assert_eq!(global_bound("byte a[4];\nactive proctype P(){a[0]=1}\n"), 4);
    assert_eq!(
        global_bound("byte a[2+3];\nactive proctype P(){a[0]=1}\n"),
        5
    );
}

#[test]
fn every_vardcl_in_a_var_list_gets_its_own_bound() {
    // A regression guard on the `peek_at(1)` lookahead the new arm needs: it must not
    // disturb the tokens after `]`. C warns once per `vardcl`, so this model draws two
    // stderr lines, and both arrays get bound 4.
    let prog: Program =
        parse_program("byte k = 4;\nbyte a[k], b[k];\nactive proctype P(){a[0]=b[1]}\n")
            .expect("two array declarations in one var_list");
    let Unit::Decl(d) = &prog.0[1] else {
        panic!("expected the array declaration")
    };
    let bounds: Vec<i32> = d
        .vars
        .iter()
        .map(|v| spin_ast::fold_const(v.array.as_ref().expect("an array")).expect("a constant"))
        .collect();
    assert_eq!(bounds, [4, 4]);
}
