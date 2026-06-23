//! Simulation corpus gate: `spin_sim::simulate` vs `spin -n1 -u200` over every
//! model, byte-for-byte. All output *formats* (printf, timeout, depth-limit,
//! assertion errors, the `#processes` block with globals/queue dumps and
//! `file:line (state N)` lines) are reproduced, and multi-process scheduling
//! interleaving matches the oracle (validated step-for-step on ex_3c). Remaining
//! failures need features still in progress (rendezvous-choice fidelity, struct
//! runtime, `for..in`). A ratchet — raise FLOOR as coverage grows.

use std::fs;
use std::path::Path;

const FLOOR: usize = 78; // raised as coverage grows; reported below regardless

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn simulation_matches_oracle_ratchet() {
    let root = root();
    let gdir = format!("{root}/tests/golden");
    if !Path::new(&gdir).exists() {
        eprintln!("skipping: no tests/golden");
        return;
    }
    let manifest =
        fs::read_to_string(format!("{root}/tests/corpus/MANIFEST.txt")).unwrap_or_default();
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
