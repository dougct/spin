//! Pretty-print corpus gate: `spin_pp::pretty_print` vs `spin -pp` (token-level)
//! over every model, byte-for-byte. All 78 corpus models match — including
//! `select` range expansion, DEFER_LTL reordering, and the degenerate
//! `//`-comment / stray-`$` models where the oracle itself errors (we reproduce
//! its exact `spin: nofilename:<line>, Error: ...` output). A regression ratchet.

use std::fs;
use std::path::Path;

const FLOOR: usize = 78;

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
fn pretty_print_matches_oracle_ratchet() {
    let gdir = format!("{}/tests/golden_pp", root());
    // Tracked in git: an unreadable index is a broken checkout, not a lane to
    // skip — skipping made this gate pass while comparing nothing (ROADMAP 0e).
    let index_path = format!("{gdir}/index.tsv");
    let index =
        fs::read_to_string(&index_path).unwrap_or_else(|e| panic!("read {index_path}: {e}"));
    let mut total = 0;
    let mut ok = 0;
    for line in index.lines() {
        let Some((hash, rel)) = line.split_once('\t') else {
            continue;
        };
        total += 1;
        let model = format!("{}/{rel}", root());
        let golden = fs::read_to_string(format!("{gdir}/{hash}.pp"))
            .unwrap_or_else(|e| panic!("read golden {hash}.pp: {e}"));
        let src = fs::read_to_string(Path::new(&model))
            .unwrap_or_else(|e| panic!("read model {model}: {e}"));
        let got = spin_pp::pretty_print(&src);
        if got == golden {
            ok += 1;
        } else if let Some((n, (g, e))) = got
            .lines()
            .zip(golden.lines())
            .enumerate()
            .find(|(_, (g, e))| g != e)
        {
            eprintln!("MISMATCH {rel} line {}: got {g:?} want {e:?}", n + 1);
        } else {
            eprintln!(
                "MISMATCH {rel}: line count {} vs golden {}",
                got.lines().count(),
                golden.lines().count()
            );
        }
    }
    eprintln!("pp corpus: {ok}/{total} match");
    // Exact gate: every indexed model must match, and the corpus must not shrink.
    assert!(total >= FLOOR, "pp corpus shrank: {total} < {FLOOR}");
    assert_eq!(ok, total, "pp corpus not exact: {ok}/{total} match");
}
