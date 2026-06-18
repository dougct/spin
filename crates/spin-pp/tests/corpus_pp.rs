//! Pretty-print corpus gate: `spin_pp::pretty_print` vs `spin -pp` (token-level)
//! over every model, byte-for-byte. All 78 corpus models match — including
//! `select` range expansion, DEFER_LTL reordering, and the degenerate
//! `//`-comment / stray-`$` models where the oracle itself errors (we reproduce
//! its exact `spin: nofilename:<line>, Error: ...` output). A regression ratchet.

use std::fs;
use std::path::Path;

const FLOOR: usize = 78;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn pretty_print_matches_oracle_ratchet() {
    let gdir = format!("{}/tests/golden_pp", root());
    let Ok(index) = fs::read_to_string(format!("{gdir}/index.tsv")) else {
        eprintln!("skipping: no golden_pp/index.tsv");
        return;
    };
    let mut total = 0;
    let mut ok = 0;
    for line in index.lines() {
        let Some((hash, rel)) = line.split_once('\t') else {
            continue;
        };
        total += 1;
        let model = format!("{}/{rel}", root());
        let golden = fs::read_to_string(format!("{gdir}/{hash}.pp")).unwrap_or_default();
        let src = fs::read_to_string(Path::new(&model)).unwrap_or_default();
        if spin_pp::pretty_print(&src).unwrap_or_default() == golden {
            ok += 1;
        }
    }
    eprintln!("pp corpus: {ok}/{total} match");
    assert!(ok >= FLOOR, "pp coverage regressed: {ok} < floor {FLOOR}");
}
