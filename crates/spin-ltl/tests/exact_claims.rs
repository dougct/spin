//! Exact, oracle-captured never-claim pins for a wider set of LTL formulas than
//! `phase2.rs` covers (which only pins `[]p` and `<>q` byte-for-byte). Each
//! expected string here is ground truth from the C oracle (`spin -f '<formula>'`)
//! and verified to match `spin_ltl::translate` before being committed. Together
//! with the corpus `golden` gate and `phase2`'s structural checks, these lock the
//! exact tableau output (state labels, transition order, atomic acceptance
//! guards) for `X`, `!`, `U`, and the canonical `[](p -> <>q)` response pattern.

use spin_ltl::translate::translate;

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
