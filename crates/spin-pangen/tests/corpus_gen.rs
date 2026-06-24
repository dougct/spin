//! Verifier-generator corpus gate: `spin_pangen::generate` vs `spin -a` over
//! every corpus model, byte-for-byte, **per output file**. Mirrors
//! `crates/spin-sim/tests/corpus_sim.rs`. Each of the seven artifacts
//! (`pan.{c,h,t,m,b,p}` + `gen.txt`) has its own ratchet `FLOOR_*` raised one
//! generation step at a time; a regression on any file fails the build.
//!
//! Current coverage: `pan.p` (the model-invariant BFS_PAR boilerplate) at 78/78.
//! The other files are emitted empty for now (floor 0) and ratcheted up as the
//! Phase-8 steps land.

use std::fs;
use std::path::Path;

// Per-file ratchet floors. Raise each as its generation step lands; never lower.
const FLOOR_PAN_C: usize = 0;
const FLOOR_PAN_H: usize = 0;
const FLOOR_PAN_T: usize = 0;
const FLOOR_PAN_M: usize = 0;
const FLOOR_PAN_B: usize = 0;
const FLOOR_PAN_P: usize = 78;
// 61/78 models have no `ltl` claim -> empty gen.txt. The 17 non-empty echoes
// need the comment() formula renderer (Stage 8.E15) and land at 8.I0.
const FLOOR_GEN_TXT: usize = 61;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn generation_matches_oracle_ratchet() {
    let root = root();
    let gdir = format!("{root}/tests/golden");
    if !Path::new(&gdir).exists() {
        eprintln!("skipping: no tests/golden");
        return;
    }
    let manifest =
        fs::read_to_string(format!("{root}/tests/corpus/MANIFEST.txt")).unwrap_or_default();

    // (golden filename, accessor, floor, running ok count)
    let mut tally: [(&str, usize, usize); 7] = [
        ("pan.c", FLOOR_PAN_C, 0),
        ("pan.h", FLOOR_PAN_H, 0),
        ("pan.t", FLOOR_PAN_T, 0),
        ("pan.m", FLOOR_PAN_M, 0),
        ("pan.b", FLOOR_PAN_B, 0),
        ("pan.p", FLOOR_PAN_P, 0),
        ("gen.txt", FLOOR_GEN_TXT, 0),
    ];
    let mut total = 0;

    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let base = Path::new(line).file_name().unwrap().to_str().unwrap();
        let model = format!("{root}/{line}");
        let Ok(pre) = spin_lexer::preprocess(Path::new(&model), &[]) else {
            continue;
        };
        let Ok(prog) = spin_parser::parse_program(&pre) else {
            continue;
        };
        // Canonical path = how the oracle was invoked (it is embedded in the
        // pan.c/.h banners and pan.m `// STATE` comments — plan D5).
        let fname = std::fs::canonicalize(&model)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or(model.clone());
        let Ok(pan) = spin_pangen::generate(&prog, &fname) else {
            continue;
        };
        total += 1;

        let got: [&[u8]; 7] = [
            &pan.pan_c,
            &pan.pan_h,
            &pan.pan_t,
            &pan.pan_m,
            &pan.pan_b,
            &pan.pan_p,
            &pan.gen_txt,
        ];
        for (slot, bytes) in tally.iter_mut().zip(got.iter()) {
            let golden_path = format!("{gdir}/{base}/{}", slot.0);
            let Ok(golden) = fs::read(&golden_path) else {
                continue;
            };
            if *bytes == golden.as_slice() {
                slot.2 += 1;
            }
        }
    }

    for (name, _floor, ok) in &tally {
        eprintln!("gen corpus {name}: {ok}/{total} match");
    }
    eprintln!("gen corpus: {total} models");
    for (name, floor, ok) in &tally {
        assert!(
            *ok >= *floor,
            "gen corpus {name} regressed: {ok} < floor {floor}"
        );
    }
}
