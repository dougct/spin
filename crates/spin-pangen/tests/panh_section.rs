//! Section gate for pan.h **H1-H4** (the `gensrc` prologue up to and including the
//! `S_F_MAP` typedef). Our emitted pan.h currently ends at `S_F_MAP`, so for a
//! correctly-handled model it must be an exact **prefix** of the golden pan.h.
//! This is the Stage-C analogue of `pp_exact.rs`; it ratchets as feature flags
//! land. The whole-file pan.h gate (in `corpus_gen.rs`) only turns green at
//! Stage H. Models with not-yet-computed flags (ltl/claims/timeouts/remote/…)
//! diverge in the prefix and are counted below the floor until their step lands.

use std::fs;
use std::path::Path;

// Models whose H1-H4 prefix matches today. The 10 that still diverge need a flag
// that depends on deferred work:
//   * 8 (ex_3a, bakery, mobile1/2, petersonN, train, zune): REM_REFS counting the
//     `proc@label` refs inside their `ltl` formulas, which the AST keeps as raw
//     text -> completed with the ltl renderer (8.I0).
//   * 2 (priorities, rtos1): HAS_PRIORITY (multi-source count) -> a focused step.
//   * 1 (leader_trace): EVENT_TRACE -> trace/notrace support (8.E17).
const FLOOR: usize = 68;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn panh_preamble_is_golden_prefix_ratchet() {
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
    let mut misses: Vec<String> = Vec::new();
    let mut first_miss: Option<String> = None;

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
        let fname = std::fs::canonicalize(&model)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or(model.clone());
        let Ok(pan) = spin_pangen::generate(&prog, &fname) else {
            continue;
        };
        let Ok(golden) = fs::read(format!("{gdir}/{base}/pan.h")) else {
            continue;
        };
        total += 1;

        // Sanity: we always emit through the S_F_MAP typedef.
        assert!(
            pan.pan_h.ends_with(b"} S_F_MAP;\n"),
            "{base}: emitted pan.h does not end at S_F_MAP"
        );

        if golden.starts_with(&pan.pan_h) {
            ok += 1;
        } else {
            misses.push(base.to_string());
        }
        if !golden.starts_with(&pan.pan_h) && first_miss.is_none() {
            // Locate the first differing byte for a useful hint.
            let n = pan
                .pan_h
                .iter()
                .zip(golden.iter())
                .position(|(a, b)| a != b)
                .unwrap_or(pan.pan_h.len().min(golden.len()));
            let around = |buf: &[u8]| {
                let s = n.saturating_sub(20);
                let e = (n + 20).min(buf.len());
                String::from_utf8_lossy(&buf[s..e]).into_owned()
            };
            first_miss = Some(format!(
                "{base}: first diff at byte {n}\n  got:  {:?}\n  want: {:?}",
                around(&pan.pan_h),
                around(&golden)
            ));
        }
    }

    eprintln!("pan.h H1-H4 prefix: {ok}/{total} match");
    if !misses.is_empty() {
        eprintln!("misses: {misses:?}");
    }
    if let Some(m) = &first_miss {
        eprintln!("{m}");
    }
    assert!(
        ok >= FLOOR,
        "pan.h H1-H4 prefix coverage regressed: {ok} < floor {FLOOR}"
    );
}
