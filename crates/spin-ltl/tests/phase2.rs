//! Phase 2 (LTL → never claim) validation via the stable `translate()` string
//! API. These complement `golden.rs` (byte-for-byte vs the oracle over the
//! corpus) with exact-output pins, structural invariants, error handling, and
//! determinism — all independent of the internal AST representation.

use spin_ltl::translate::translate;

/// Exact, oracle-captured output for `[]p` (pins header/label/transition/footer).
#[test]
fn always_exact_output() {
    let nc = translate("[]p").unwrap();
    let expected = "never  {    /* []p */\n\
                    accept_init:\n\
                    T0_init:\n\
                    \tdo\n\
                    \t:: ((p)) -> goto T0_init\n\
                    \tod;\n\
                    }\n";
    assert_eq!(nc, expected);
}

/// Exact output for `<>q` (an eventually claim, with the `accept_all` sink).
#[test]
fn eventually_exact_output() {
    let nc = translate("<>q").unwrap();
    let expected = "never  {    /* <>q */\n\
                    T0_init:\n\
                    \tdo\n\
                    \t:: atomic { ((q)) -> assert(!((q))) }\n\
                    \t:: (1) -> goto T0_init\n\
                    \tod;\n\
                    accept_all:\n\
                    \tskip\n\
                    }\n";
    assert_eq!(nc, expected);
}

/// Drop the leading `never  {    /* <formula> */` line so two claims can be
/// compared on automaton structure alone (the formula is echoed verbatim).
fn body(s: &str) -> &str {
    s.split_once('\n').map(|(_, b)| b).unwrap_or(s)
}

/// Every supported operator (and its word form) yields a well-formed claim,
/// and ASCII/word spellings agree end-to-end.
#[test]
fn all_operators_well_formed() {
    let forms = [
        "[]p",
        "<>q",
        "X p",
        "!p",
        "p U q",
        "p V q",
        "p -> q",
        "p <-> q",
        "p && q",
        "p || q",
        "true",
        "false",
        "true U p",
        "<>[]p && []<>q",
        "[](p -> <>q)",
    ];
    for f in forms {
        let nc = translate(f).unwrap();
        assert!(nc.starts_with("never  {    /* "), "bad header: {f}");
        assert!(
            nc.contains(&format!("/* {f} */")),
            "formula not echoed: {f}"
        );
        assert!(nc.ends_with("}\n"), "bad footer: {f}");
    }
}

/// Word-form and symbol-form spellings produce identical claims.
#[test]
fn word_forms_match_symbol_forms() {
    let pairs = [
        ("[]p", "always p"),
        ("<>p", "eventually p"),
        ("p U q", "p until q"),
        ("X p", "next p"),
        ("!p", "not p"),
        ("p && q", "p /\\ q"),
        ("p || q", "p \\/ q"),
    ];
    for (a, b) in pairs {
        // The formula is echoed verbatim in the header comment, so the claims
        // differ there; the automaton bodies must be identical.
        assert_eq!(
            body(&translate(a).unwrap()),
            body(&translate(b).unwrap()),
            "{a} vs {b}"
        );
    }
}

/// Translation is deterministic (no run-to-run variation).
#[test]
fn deterministic() {
    for f in [
        "[]<>p -> <>[]q",
        "(p U q) U r",
        "<>(p && []q)",
        "[]((p && !q) -> (p U (q || r)))",
    ] {
        assert_eq!(
            translate(f).unwrap(),
            translate(f).unwrap(),
            "nondeterministic: {f}"
        );
    }
}

/// Malformed formulas are rejected (not panicked on), including unbalanced
/// parentheses — rejected via the ported `tl_balanced` (`tl_main.c`), matching
/// the oracle's accept/reject decision. (The exact error *message* text, e.g.
/// the oracle's `tl_spin: parentheses not balanced` banner, is a CLI/Phase 9
/// concern; the string API only contracts `Err`.)
#[test]
fn rejects_malformed() {
    for bad in [
        "", "   ", "p U", "p)", "&& p", "p ->", // pre-existing
        "(p", "((p)", "(p && q", "[]p)", // unbalanced parens (tl_balanced)
    ] {
        assert!(translate(bad).is_err(), "should reject: {bad:?}");
    }
}

/// `p q` is ACCEPTED by the oracle, not rejected: C's `tl_parse` (`tl_parse.c:404`)
/// ends on `if (tl_Getchar() != -1)`, a *character* check — so the formula plus one
/// consumed-but-unused lookahead token is fine as long as no raw character follows
/// it. The claim uses only the first proposition (`p`). Two trailing tokens (`p q r`)
/// or a trailing char (`p q `) do leave a character behind and ARE rejected.
#[test]
fn trailing_lookahead_token_accepted() {
    assert!(
        translate("p q").is_ok(),
        "oracle accepts one trailing token"
    );
    assert!(translate("p qq").is_ok());
    assert!(translate("p q r").is_err(), "two trailing tokens rejected");
    assert!(translate("p q ").is_err(), "trailing char rejected");
}

// Note: `translate` also returns `Err("too many Untils")` to mirror C's
// `Fatal` (`tl_trans.c:197`) when one tableau state accumulates 63 red labels.
// That path has no test here because it is not corpus- or fuzzer-reachable: the
// GPVW tableau spreads Until obligations across many states, and pathological
// formulas blow the oracle up combinatorially before 63 reds land on one state.
// It is a defensive parity guard, not a behavior the gates can exercise.

/// Parenthesised boolean-only expressions are atomic predicates: `(p && q)` is a
/// single proposition, distinct from the conjunction `p && q`.
#[test]
fn paren_atom_vs_conjunction() {
    let atom = translate("(p && q)").unwrap();
    assert!(
        atom.contains("((p && q))"),
        "expected atom predicate: {atom}"
    );
    let conj = translate("p && q").unwrap();
    assert!(
        conj.contains("((p) && (q))"),
        "expected conjunction: {conj}"
    );
    assert_ne!(atom, conj);
}

/// `<>(false)` uses the predicate named "false" (parens trigger is_predicate),
/// NOT the boolean constant — so it is a genuine eventually, not simplified away.
#[test]
fn paren_false_is_predicate_not_constant() {
    let pred_false = translate("<>(false)").unwrap();
    let bool_false = translate("<>false").unwrap();
    assert_ne!(
        pred_false, bool_false,
        "(false) must be a predicate, not the constant"
    );
    assert!(pred_false.contains("(false)"));
}

/// Tautologies/idempotencies collapse via the simplification identities. The
/// formula is echoed in the header comment, so compare automaton bodies only.
#[test]
fn simplification_identities() {
    // p -> p == true ; p <-> p == true ; <><>p == <>p ; [][]p == []p
    assert_eq!(
        body(&translate("p -> p").unwrap()),
        body(&translate("true").unwrap())
    );
    assert_eq!(
        body(&translate("p <-> p").unwrap()),
        body(&translate("true").unwrap())
    );
    assert_eq!(
        body(&translate("<><>p").unwrap()),
        body(&translate("<>p").unwrap())
    );
    assert_eq!(
        body(&translate("[][]p").unwrap()),
        body(&translate("[]p").unwrap())
    );
}

/// `U`/`V` bind tighter than `&&`/`||`/`->`/`<->` (the two tl_parse.c precedence
/// levels), so `p && q U r` groups as `p && (q U r)`, not `(p && q) U r`.
#[test]
fn until_binds_tighter_than_and() {
    assert_eq!(
        body(&translate("p && q U r").unwrap()),
        body(&translate("p && (q U r)").unwrap()),
        "U binds tighter than &&"
    );
    // `(p && q)` is a single atomic predicate, so this groups differently.
    assert_ne!(
        body(&translate("p && q U r").unwrap()),
        body(&translate("(p && q) U r").unwrap()),
    );
}

/// `c_expr { ... }` predicates survive into the emitted guards verbatim.
#[test]
fn cexpr_predicate_emitted() {
    let nc = translate("[] c_expr { p }").unwrap();
    assert!(nc.contains("c_expr"), "c_expr guard not emitted: {nc}");
}

// ===========================================================================
// Exact oracle-captured claim pins for X, !, U, and the [](p -> <>q) response
// pattern (formerly exact_claims.rs).
// ===========================================================================
#[test]
fn next_claim_exact() {
    let nc = translate("X p").unwrap();
    assert_eq!(
        nc,
        "never  {    /* X p */\naccept_init:\nT0_init:\n\tdo\n\t:: (1) -> goto accept_S0\n\tod;\naccept_S0:\nT0_S0:\n\tdo\n\t:: atomic { ((p)) -> assert(!((p))) }\n\tod;\naccept_all:\n\tskip\n}\n"
    );
}

#[test]
fn negation_claim_exact() {
    let nc = translate("!p").unwrap();
    assert_eq!(
        nc,
        "never  {    /* !p */\naccept_init:\nT0_init:\n\tdo\n\t:: atomic { (! ((p))) -> assert(!(! ((p)))) }\n\tod;\naccept_all:\n\tskip\n}\n"
    );
}

#[test]
fn until_claim_exact() {
    let nc = translate("p U q").unwrap();
    assert_eq!(
        nc,
        "never  {    /* p U q */\nT0_init:\n\tdo\n\t:: atomic { ((q)) -> assert(!((q))) }\n\t:: ((p)) -> goto T0_init\n\tod;\naccept_all:\n\tskip\n}\n"
    );
}

#[test]
fn response_pattern_claim_exact() {
    // The classic "always (p implies eventually q)" response property — a
    // multi-state tableau whose exact label/transition layout the port reproduces.
    let nc = translate("[](p -> <>q)").unwrap();
    assert_eq!(
        nc,
        "never  {    /* [](p -> <>q) */\nT0_init:\n\tdo\n\t:: (((! ((p))) || ((q)))) -> goto accept_S20\n\t:: (1) -> goto T0_S27\n\tod;\naccept_S20:\n\tdo\n\t:: (((! ((p))) || ((q)))) -> goto T0_init\n\t:: (1) -> goto T0_S27\n\tod;\naccept_S27:\n\tdo\n\t:: ((q)) -> goto T0_init\n\t:: (1) -> goto T0_S27\n\tod;\nT0_S27:\n\tdo\n\t:: ((q)) -> goto accept_S20\n\t:: (1) -> goto T0_S27\n\t:: ((q)) -> goto accept_S27\n\tod;\n}\n"
    );
}

// ===========================================================================
// C-edge exact claim pins (formerly ltl_c_edge_extra2.rs): p V q, X (p U q).
// ===========================================================================
#[test]
fn release_claim_exact() {
    let nc = translate("p V q").unwrap();
    assert_eq!(
        nc,
        "never  {    /* p V q */\n\
         accept_init:\n\
         T0_init:\n\
         \tdo\n\
         \t:: ((q)) -> goto T0_init\n\
         \t:: atomic { ((p) && (q)) -> assert(!((p) && (q))) }\n\
         \tod;\n\
         accept_all:\n\
         \tskip\n\
         }\n"
    );
}

#[test]
fn next_until_claim_exact() {
    let nc = translate("X (p U q)").unwrap();
    assert_eq!(
        nc,
        "never  {    /* X (p U q) */\n\
         T0_init:\n\
         \tdo\n\
         \t:: (1) -> goto accept_S2\n\
         \tod;\n\
         accept_S2:\n\
         \tdo\n\
         \t:: atomic { ((q)) -> assert(!((q))) }\n\
         \t:: ((p)) -> goto T0_S2\n\
         \tod;\n\
         T0_S2:\n\
         \tdo\n\
         \t:: atomic { ((q)) -> assert(!((q))) }\n\
         \t:: ((p)) -> goto T0_S2\n\
         \tod;\n\
         accept_all:\n\
         \tskip\n\
         }\n"
    );
}
