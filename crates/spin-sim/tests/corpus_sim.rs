//! Simulation corpus gate: `spin_sim::simulate` vs `spin -n1 -u200` over every
//! model, byte-for-byte. All 78 corpus models match exactly — output formats
//! (printf, timeout, depth-limit, assertion errors, the `#processes` block with
//! globals/queue dumps and `file:line (state N)` lines), multi-process
//! scheduling interleaving, channel/rendezvous behavior, and struct/`for..in`
//! runtime. `FLOOR` is a ratchet that fails the build if coverage ever regresses.

use std::fs;
use std::path::Path;

const FLOOR: usize = 78; // raised as coverage grows; reported below regardless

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
fn simulation_matches_oracle_ratchet() {
    let root = root();
    let gdir = format!("{root}/tests/golden");
    // Both are tracked in git, so their absence is a broken checkout, not a
    // lane to skip: skipping made this whole gate pass silently (ROADMAP 0e).
    assert!(
        Path::new(&gdir).exists(),
        "no tests/golden — the oracle goldens are tracked; this lane cannot run without them"
    );
    let manifest_path = format!("{root}/tests/corpus/MANIFEST.txt");
    let manifest =
        fs::read_to_string(&manifest_path).unwrap_or_else(|e| panic!("read {manifest_path}: {e}"));
    let mut total = 0;
    let mut ok = 0;
    let mut matched = Vec::new();
    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let base = Path::new(line).file_name().unwrap().to_str().unwrap();
        let golden_path = format!("{gdir}/{base}/sim.txt");
        let Ok(golden) = fs::read_to_string(&golden_path) else {
            continue;
        };
        let model = format!("{root}/{line}");
        let Ok(pre) = spin_lexer::preprocess(Path::new(&model), &[]) else {
            continue;
        };
        let Ok(prog) = spin_parser::parse_program(&pre) else {
            continue;
        };
        // Canonical path = how the oracle was invoked (matches the goldens'
        // `file:line` state lines).
        let fname = std::fs::canonicalize(&model)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or(model.clone());
        total += 1;
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            spin_sim::simulate(&prog, 1, 200, &fname)
        }))
        .unwrap_or_default();
        if got == golden {
            ok += 1;
            matched.push(base.to_string());
        }
    }
    eprintln!("sim corpus: {ok}/{total} match");
    eprintln!("matched: {matched:?}");
    assert!(ok >= FLOOR, "sim coverage regressed: {ok} < floor {FLOOR}");
}
