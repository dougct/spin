//! Step 2.8 gate: spin-ltl `translate` must match the oracle's `spin -f` output
//! byte-for-byte over the LTL golden corpus (tests/golden_ltl/).

use std::fs;

use spin_ltl::translate::translate;

fn root() -> String {
    {
        // Normalized, so the path handed to `preprocess` is the SAME one the oracle was
        // invoked with. cpp echoes it verbatim into its `#` line markers and the port now
        // keeps it verbatim (as C's `Fname` does), so a `..`-carrying root would put
        // `crates/spin-pangen/../../Examples/x.pml` into pan.c's `S_F_MAP` and every
        // `file:line` the goldens pin.
        let raw = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
        std::fs::canonicalize(&raw)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or(raw)
    }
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
