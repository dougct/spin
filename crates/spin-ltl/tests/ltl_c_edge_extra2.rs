//! Additional exact LTL translation pins. Expected claims were captured from:
//!
//! `tools/oracle/spin-oracle -f '<formula>'`
//!
//! and checked with `cat -A` before embedding.

use spin_ltl::translate::translate;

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
