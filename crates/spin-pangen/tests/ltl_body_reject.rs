//! `ltl_body : error { $$ = NULL; }` (`Src/spin.y:208`) end to end through `spin -a`.
//!
//! C's `ltl` production is
//!
//! ```text
//! ltl     : LTL optname2 { ltl_mode = 1; ... }
//!           ltl_body     { if ($4) ltl_list($2->sym->name, $4->sym->name);
//!                          ltl_mode = 0; has_ltl = 1; }
//! ltl_body: '{' full_expr OS '}' { $$ = ltl_to_string($2); }
//!         | error                { $$ = NULL; }
//! ```
//!
//! so a formula the grammar rejects takes FOUR observable steps at once, and this file
//! pins all four against the oracle's measured behaviour on `ltl c { [] }`
//! (`spin: m.pml:4, Error: syntax error\tsaw ''}' = 125'`, exit 1, all six `pan.*`, no
//! `_spin_nvr.tmp`):
//!
//!  1. `yyerror` → `non_fatal` puts the diagnostic on stdout **in place of** the
//!     `ltl <name>: …` echo `ltl_to_string` would have printed (`spin.y:1114`);
//!  2. it bumps `nr_errs`, which `alldone(nr_errs)` (`main.c:1196`) makes the exit status;
//!  3. `if ($4)` is false, so `ltl_list` never runs: no `_spin_nvr.tmp`, no never claim,
//!     no `NCLAIMS`;
//!  4. `has_ltl = 1` runs anyway, so `pan.h` still carries `#define HAS_LTL 1`.
//!
//! The port used to do NONE of them: it echoed `ltl c: ` with an empty formula, exited 0,
//! and generated a claim (`codex review #4`, "a translate failure is silently dropped").

/// A model whose only fault is an unparsable `ltl` body. Three source lines, so the
/// DEFERRED formula (`put_deferred`, spinlex.c:1399, replayed at end of input) is lexed
/// at line 4 — which is the line the oracle reports.
const BAD: &str = "byte x;\nactive proctype P(){skip}\nltl c { [] }\n";
/// The same model with a well-formed formula, for the other direction.
const GOOD: &str = "byte x;\nactive proctype P(){skip}\nltl c { [] (x < 2) }\n";

fn gen(src: &str) -> spin_pangen::GeneratedPan {
    let prog = spin_parser::parse_program(src).expect("parse");
    spin_pangen::generate(&prog, "m.pml").expect("generate")
}

#[test]
fn rejected_ltl_body_replaces_the_echo_and_carries_the_exit_status() {
    let bad = gen(BAD);
    assert_eq!(
        String::from_utf8(bad.gen_txt.clone()).unwrap(),
        "spin: m.pml:4, Error: syntax error\tsaw ''}' = 125'\n"
    );
    assert_eq!(bad.nr_errs, 1);

    let good = gen(GOOD);
    assert_eq!(
        String::from_utf8(good.gen_txt.clone()).unwrap(),
        "ltl c: [] ((x<2))\n"
    );
    assert_eq!(good.nr_errs, 0);
}

#[test]
fn rejected_ltl_body_writes_no_claim_file_but_keeps_has_ltl() {
    let bad = gen(BAD);
    // `if ($4)` false -> `ltl_list` never `fopen`s the claim file (main.c:1208-1213).
    assert_eq!(bad.nvr_text, None_text());
    // ...and `has_ltl = 1` still ran.
    assert!(String::from_utf8_lossy(&bad.pan_h).contains("#define HAS_LTL\t1\n"));
    // No claim was `mk_rdy`'d for it: `nrRdy` is 1 (just `P`), so `gensrc` emits no
    // `#ifndef NOCLAIM` claim block in pan.h, no `locinit1` in pan.c, and sizes pan.t's
    // `trans` for one proctype plus the `[0]` slot. (`pan.h`'s LATER `#ifndef NCLAIMS /
    // #define NCLAIMS 1` at :206 is an unconditional template default and says nothing
    // about this model — asserting on it is the check that cannot fail.)
    assert!(!String::from_utf8_lossy(&bad.pan_h).contains("\t#define NCLAIMS\t1\n"));
    assert!(!String::from_utf8_lossy(&bad.pan_c).contains("locinit1(int h)"));
    assert!(String::from_utf8_lossy(&bad.pan_t)
        .contains("trans = (Trans ***) emalloc(2*sizeof(Trans **));"));

    // The other direction, so none of the assertions above can pass by rejecting every
    // formula: the well-formed twin DOES produce a claim file, the pan.h claim block, a
    // `locinit1`, and a third `trans` slot.
    let good = gen(GOOD);
    assert!(good.nvr_text.is_some());
    assert!(String::from_utf8_lossy(&good.pan_h).contains("#define HAS_LTL\t1\n"));
    assert!(String::from_utf8_lossy(&good.pan_h).contains("\t#define NCLAIMS\t1\n"));
    assert!(String::from_utf8_lossy(&good.pan_c).contains("locinit1(int h)"));
    assert!(String::from_utf8_lossy(&good.pan_t)
        .contains("trans = (Trans ***) emalloc(3*sizeof(Trans **));"));
}

/// Spelled out so the `None` above is unmistakably the `Option<String>` one:
/// `nvr_text` distinguishes "never created the file" (`None`) from "created it empty" (`Some("")`).
#[allow(non_snake_case)]
fn None_text() -> Option<String> {
    None
}
