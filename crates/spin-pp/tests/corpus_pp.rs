//! Pretty-print corpus gate: `spin_pp::pretty_print` vs `spin -pp` (token-level)
//! over every model, byte-for-byte. A coverage ratchet (bump FLOOR as fidelity
//! grows; never lower it). The non-matching models are: `select`/`for` range
//! expansion (a lexer rewrite, deferred) and degenerate models with `//`
//! comments (invalid for -pp, which runs without cpp — the oracle itself errors).

use std::fs;
use std::path::Path;

const FLOOR: usize = 63;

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
