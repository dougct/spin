//! Claim-mode (`-c`) gate: `spin_ltl::translate_claim(name, "!(fm)")` must match the
//! never claim `spin -a` writes to `_spin_nvr.tmp` for an inline `ltl name { fm }`
//! (`Src/main.c:1217-1224` builds `tl_main -c name -f "!(fm)"`). The body is the same
//! Büchi automaton as `spin -f` (already gated in `golden.rs`); the only difference is
//! the named opener `never <name> {`. The expected strings below are byte-for-byte the
//! oracle's `_spin_nvr.tmp` (the `fm` is the parser-rendered, de-spaced, `->`-expanded
//! form — exactly the inner text of the never-claim comment).

use spin_ltl::tl::translate_claim;

#[test]
fn claim_mode_matches_oracle_spin_nvr_tmp() {
    // ltl_example.pml: `ltl c6 { [] ( (len(q) < 2) -> (len(q) > 0) ) }` — a safety
    // (`[]`) property, so the negation is the `atomic { g -> assert(!g) }` shape.
    let c6_uform = "!([] ((! ((len(q)<2))) || ((len(q)>0))))";
    let c6_expected = "\
never c6 {    /* !([] ((! ((len(q)<2))) || ((len(q)>0)))) */
T0_init:
\tdo
\t:: atomic { (! (((! ((len(q)<2))) || ((len(q)>0))))) -> assert(!(! (((! ((len(q)<2))) || ((len(q)>0)))))) }
\t:: (1) -> goto T0_init
\tod;
accept_all:
\tskip
}
";
    assert_eq!(translate_claim("c6", c6_uform).unwrap(), c6_expected);

    // diskhead.pml: `ltl p { [] (client_busy[1] -> <> !client_busy[1]) }` — a liveness
    // property, so the claim has an `accept_S4` cycle (no assert form).
    let p_uform = "!([] ((! (client_busy[1])) || (<> (! (client_busy[1])))))";
    let p_expected = "\
never p {    /* !([] ((! (client_busy[1])) || (<> (! (client_busy[1]))))) */
T0_init:
\tdo
\t:: (! ((! (client_busy[1])))) -> goto accept_S4
\t:: (1) -> goto T0_init
\tod;
accept_S4:
\tdo
\t:: (! ((! (client_busy[1])))) -> goto accept_S4
\tod;
}
";
    assert_eq!(translate_claim("p", p_uform).unwrap(), p_expected);
}

#[test]
fn empty_claim_name_preserves_spin_f_two_space_form() {
    // `translate` (the `-f` entry) must still emit the unnamed two-space `never  {`,
    // so the existing `golden.rs` (-f) corpus is unaffected.
    let out = spin_ltl::translate::translate("[]p").unwrap();
    assert!(out.starts_with("never  {"), "got: {out:?}");
}
