//! Third-party differential corpora (every `tests/thirdparty/<corpus>/` with a
//! `manifest.tsv`) — real-world benchmark models run through `spin -a` on BOTH the
//! frozen C oracle and the Rust port, diffing all seven artifacts
//! (`pan.{c,h,t,m,b,p}` + `gen.txt`). Corpora: `albl` (HSF-SPIN: GIOP, POTS, leader
//! election, philosophers, Needham-Schroeder, …) and `futexes` (futex-based
//! synchronisation: Drepper/Gustedt mutexes, condition variables). New corpora are a
//! drop-in — a subdir + a `manifest.tsv`, discovered by [`corpus_dirs`].
//!
//! This is a RATCHET: every model's classification is pinned to its corpus's
//! `manifest.tsv` (MATCH / MISMATCH / RUST-BAIL / ORACLE-REJECT). A model recorded
//! MATCH that later diverges — or any other drift from the recorded baseline — FAILS
//! the test. When a real bug is fixed (a MISMATCH → MATCH) or a feature is ported (a
//! RUST-BAIL → MATCH), update that manifest in a SEPARATE signed-off commit (floors
//! only go up). The real bugs these corpora surfaced are catalogued in
//! `plans/HARNESS-FINDINGS.md`.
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

/// Every corpus subdirectory under `tests/thirdparty/` that carries a `manifest.tsv`
/// (`albl`, `futexes`, …). Adding a new corpus is a drop-in: a dir + a manifest, no
/// code change here. Sorted for deterministic iteration/reporting.
fn corpus_dirs(root: &Path) -> Vec<String> {
    let base = root.join("tests/thirdparty");
    let mut dirs: Vec<String> = std::fs::read_dir(&base)
        .expect("read tests/thirdparty")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("manifest.tsv").is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    dirs.sort();
    dirs
}

fn read_manifest(root: &Path, corpus: &str) -> Vec<Row> {
    let path = root.join(format!("tests/thirdparty/{corpus}/manifest.tsv"));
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

/// Run `thirdparty_diff.sh <corpus>/<model> [defines...]` and return its one-word class.
fn classify(root: &Path, corpus: &str, row: &Row) -> String {
    let out = Command::new("bash")
        .current_dir(root)
        .arg("tools/oracle/thirdparty_diff.sh")
        .arg(format!("tests/thirdparty/{corpus}/{}", row.model))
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

    let corpora = corpus_dirs(&root);
    assert!(
        !corpora.is_empty(),
        "no third-party corpus (a subdir of tests/thirdparty/ with a manifest.tsv)"
    );

    let mut fails = Vec::new();
    let mut tally = std::collections::BTreeMap::<String, u32>::new();
    let mut total = 0usize;
    for corpus in &corpora {
        let rows = read_manifest(&root, corpus);
        total += rows.len();
        for row in &rows {
            let got = classify(&root, corpus, row);
            *tally.entry(got.clone()).or_default() += 1;
            if got != row.class {
                fails.push(format!(
                    "{corpus}/{}: baseline {} but now {}",
                    row.model, row.class, got
                ));
            }
        }
    }
    eprintln!("thirdparty_gen corpora {corpora:?} ({total} models) classification: {tally:?}");
    assert!(
        fails.is_empty(),
        "third-party corpus drifted from manifest.tsv baseline:\n  {}\n\
         (a MISMATCH→MATCH or RUST-BAIL→MATCH is an IMPROVEMENT: update \
         manifest.tsv in a separate signed-off commit; anything→worse is a REGRESSION)",
        fails.join("\n  ")
    );
}
