//! Step 2.8 gate: spin-ltl `translate` must match the oracle's `spin -f` output
//! byte-for-byte over the LTL golden corpus (tests/golden_ltl/).

use std::fs;

use spin_ltl::translate::translate;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn never_claims_match_oracle() {
    let gdir = format!("{}/tests/golden_ltl", root());
    let index = fs::read_to_string(format!("{gdir}/index.tsv")).expect("index.tsv");

    let mut total = 0;
    let mut pass = 0;
    let mut fails: Vec<String> = Vec::new();

    for line in index.lines() {
        let (hash, formula) = line.split_once('\t').expect("hash\\tformula");
        let golden = fs::read_to_string(format!("{gdir}/{hash}.nvr")).expect("golden .nvr");
        let got = translate(formula).unwrap_or_else(|e| format!("ERROR: {e}\n"));
        total += 1;
        if got == golden {
            pass += 1;
        } else {
            fails.push(formula.to_string());
        }
    }

    eprintln!("LTL golden: {pass}/{total} match");
    for f in &fails {
        eprintln!("  DIFF: {f}");
    }
    assert_eq!(pass, total, "{} formula(s) differ from oracle", fails.len());
}
