//! Third-party differential corpus (`tests/thirdparty/albl`) — real-world HSF-SPIN
//! benchmark models (GIOP, POTS, leader election, philosophers, Needham-Schroeder,
//! …) run through `spin -a` on BOTH the frozen C oracle and the Rust port, diffing
//! all seven artifacts (`pan.{c,h,t,m,b,p}` + `gen.txt`).
//!
//! This is a RATCHET: every model's classification is pinned to
//! `tests/thirdparty/albl/manifest.tsv` (MATCH / MISMATCH / RUST-BAIL /
//! ORACLE-REJECT). A model recorded MATCH that later diverges — or any other drift
//! from the recorded baseline — FAILS the test. When a real bug is fixed (a
//! MISMATCH → MATCH) or a feature is ported (a RUST-BAIL → MATCH), update the
//! baseline in a SEPARATE signed-off commit (floors only go up). The real bugs this
//! corpus surfaced are catalogued in `plans/HARNESS-FINDINGS.md`.
//!
//! Gated behind `THIRDPARTY_GEN=1` (each model shells out to the oracle + a Rust
//! dump, which is too heavy for the default `cargo test`). Skips gracefully when the
//! oracle binary is absent. Classification is delegated to the same
//! `tools/oracle/thirdparty_diff.sh` that generated the baseline, so the test and
//! the manifest can never disagree on how a model is classified.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

/// The oracle binary the runner will use (committed 6.5.2 binary, else the frozen
/// source-tree build). `None` → skip the whole test.
fn have_oracle(root: &Path) -> bool {
    root.join("tools/oracle/spin-oracle").exists() || root.join("Src/spin").exists()
}

/// One manifest row: model file name, cpp `-D` define tokens, expected class.
struct Row {
    model: String,
    defines: Vec<String>,
    class: String,
}

fn read_manifest(root: &Path) -> Vec<Row> {
    let path = root.join("tests/thirdparty/albl/manifest.tsv");
    let text = std::fs::read_to_string(&path).expect("read manifest.tsv");
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let mut cols = l.split('\t');
            let model = cols.next().unwrap_or("").to_string();
            let defines = cols
                .next()
                .unwrap_or("")
                .split_whitespace()
                .map(str::to_string)
                .collect();
            let class = cols.next().unwrap_or("").trim().to_string();
            Row {
                model,
                defines,
                class,
            }
        })
        .collect()
}

/// Run `thirdparty_diff.sh <model> [defines...]` and return its one-word class.
fn classify(root: &Path, row: &Row) -> String {
    let out = Command::new("bash")
        .current_dir(root)
        .arg("tools/oracle/thirdparty_diff.sh")
        .arg(format!("tests/thirdparty/albl/{}", row.model))
        .args(&row.defines)
        .output()
        .expect("run thirdparty_diff.sh");
    let stdout = String::from_utf8_lossy(&out.stdout);
    stdout
        .split_whitespace()
        .next()
        .unwrap_or("<no-output>")
        .to_string()
}

#[test]
fn thirdparty_corpus_matches_baseline() {
    if std::env::var("THIRDPARTY_GEN").ok().as_deref() != Some("1") {
        eprintln!("thirdparty_gen: SKIPPED (set THIRDPARTY_GEN=1 to run)");
        return;
    }
    let root = root();
    if !have_oracle(&root) {
        eprintln!("thirdparty_gen: SKIPPED (no oracle binary)");
        return;
    }

    let rows = read_manifest(&root);
    assert_eq!(rows.len(), 35, "expected 35 third-party models");

    let mut fails = Vec::new();
    let mut tally = std::collections::BTreeMap::<String, u32>::new();
    for row in &rows {
        let got = classify(&root, row);
        *tally.entry(got.clone()).or_default() += 1;
        if got != row.class {
            fails.push(format!(
                "{}: baseline {} but now {}",
                row.model, row.class, got
            ));
        }
    }
    eprintln!("thirdparty_gen classification: {tally:?}");
    assert!(
        fails.is_empty(),
        "third-party corpus drifted from manifest.tsv baseline:\n  {}\n\
         (a MISMATCH→MATCH or RUST-BAIL→MATCH is an IMPROVEMENT: update \
         manifest.tsv in a separate signed-off commit; anything→worse is a REGRESSION)",
        fails.join("\n  ")
    );
}
