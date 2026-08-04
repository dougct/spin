//! §6.D adversarial synthetic corpus gate (plans/FINISH-PORT-PLAN.md M7.2).
//!
//! The strongest no-corpus probes from M1/M2/M5 (d_step-in-atomic-if merge,
//! d_step `{block} stmt` goto-to-tail, array `= expr` broadcast, struct-bare
//! inline element, struct-ARRAY chan field, labeled-block `unless`, struct-field
//! default init, inline-actual read) — closed features the 78-model corpus never
//! exercises — promoted to a CHECKED-IN golden gate. Unlike `stagek_oracle`
//! (which needs the live oracle and skips without it), this runs in the default
//! `cargo test --workspace` with no oracle, so no closed feature can silently
//! regress on a source-only checkout.
//!
//! Diffs the six compilable artifacts (`pan.{c,h,t,m,b,p}`) of
//! `spin_pangen::generate` against `tests/synthetic/golden/<name>/` byte-for-byte.
//! Every probe is a KNOWN-faithful shape, so the gate is exact (`ok == total`), a
//! stronger invariant than the ratchet floors of `corpus_gen` (which tracks a
//! feature port landing incrementally). Goldens are captured by
//! `tools/oracle/capture_synthetic.sh`; the same shapes are re-verified against
//! the LIVE oracle by `stagek_oracle.rs`.
//!
//! Like `corpus_gen`, the goldens embed the ABSOLUTE model path
//! (`/home/dougct/Spin/tests/synthetic/models/<name>.pml`) in the pan.c/.h
//! banners and pan.m `// STATE` comments, so the whole checked-in golden set is
//! pinned to this checkout — the same property `tests/golden/` already has.

use std::fs;
use std::path::Path;

const ARTIFACTS: [&str; 6] = ["pan.c", "pan.h", "pan.t", "pan.m", "pan.b", "pan.p"];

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
fn synthetic_corpus_matches_golden() {
    let root = root();
    let syn = format!("{root}/tests/synthetic");
    // Skip ONLY if the checked-in golden TREE is absent (parity with corpus_gen,
    // which skips without tests/golden — a source-only checkout may omit the large
    // golden data). A PRESENT tree with a missing/empty manifest is NOT skipped: it
    // falls through to the `total > 0` assertion, so this default regression gate
    // can never silently pass with zero coverage (codex M7 review finding 1: the
    // manifest is checked-in test data, not an optional external dependency).
    if !Path::new(&format!("{syn}/golden")).exists() {
        eprintln!("skipping: no tests/synthetic/golden");
        return;
    }
    let manifest = fs::read_to_string(format!("{syn}/MANIFEST.txt")).unwrap_or_default();

    let mut total = 0usize;
    let mut ok = 0usize;
    let mut fails: Vec<String> = Vec::new();

    for line in manifest.lines() {
        let name = line.trim();
        if name.is_empty() || name.starts_with('#') {
            continue;
        }
        total += 1;

        let model = format!("{syn}/models/{name}.pml");
        // The synthetic corpus is authored to parse and `generate` cleanly, so a
        // failure here is a real regression, not a model to silently skip.
        let pre = spin_lexer::preprocess(Path::new(&model), &[])
            .unwrap_or_else(|e| panic!("preprocess {name}: {e:?}"));
        let prog =
            spin_parser::parse_program(&pre).unwrap_or_else(|e| panic!("parse {name}: {e:?}"));
        // Canonical absolute path = how the oracle was invoked at capture time
        // (embedded in the pan.c/.h banners + pan.m comments), exactly as
        // corpus_gen does.
        let fname = std::fs::canonicalize(&model)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| model.clone());
        let pan =
            spin_pangen::generate(&prog, &fname).unwrap_or_else(|e| panic!("generate {name}: {e}"));

        let got: [&[u8]; 6] = [
            &pan.pan_c, &pan.pan_h, &pan.pan_t, &pan.pan_m, &pan.pan_b, &pan.pan_p,
        ];
        let mut diffs: Vec<&str> = Vec::new();
        for (art, bytes) in ARTIFACTS.iter().zip(got.iter()) {
            let golden_path = format!("{syn}/golden/{name}/{art}");
            let golden =
                fs::read(&golden_path).unwrap_or_else(|e| panic!("read {golden_path}: {e}"));
            if *bytes != golden.as_slice() {
                diffs.push(art);
            }
        }
        if diffs.is_empty() {
            ok += 1;
        } else {
            fails.push(format!("{name}: {diffs:?}"));
        }
    }

    eprintln!("synthetic corpus: {ok}/{total} match");
    assert!(
        total > 0,
        "empty synthetic corpus: missing/empty tests/synthetic/MANIFEST.txt while the golden tree is present"
    );
    assert_eq!(ok, total, "synthetic corpus regressed on: {fails:?}");
}
