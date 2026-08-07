//! Corpus smoke test: building the flow graph must not panic on any model the
//! parser accepts. Guards the AST→flow-graph lowering as it grows.

use std::fs;
use std::path::Path;

/// Every model in `tests/corpus/MANIFEST.txt` must be processed. A shrunk
/// manifest, a missing model or a skipped one would otherwise let this lane
/// pass on fewer models — or, as it did before ROADMAP 0e, on none at all
/// (`built == parsed` is satisfied by `0 == 0`).
const CORPUS_MODELS: usize = 78;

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

/// The port preprocesses every model with `gcc -E`, exactly as Spin does, so a
/// missing gcc does not mean "skip this lane" — it means the lane cannot answer
/// the question it exists to answer. Fail loudly rather than pass vacuously.
fn require_gcc() {
    let ok = std::process::Command::new("gcc")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    assert!(
        ok,
        "gcc is not on PATH; the corpus lanes preprocess with `gcc -E` and cannot run without it"
    );
}

#[test]
fn build_flow_graph_for_whole_corpus() {
    require_gcc();
    let root = root();
    let manifest_path = format!("{root}/tests/corpus/MANIFEST.txt");
    // Tracked in git: an unreadable manifest is a broken checkout, not a lane
    // to skip.
    let manifest =
        fs::read_to_string(&manifest_path).unwrap_or_else(|e| panic!("read {manifest_path}: {e}"));
    let mut parsed = 0;
    let mut built = 0;
    let mut failures = Vec::new();
    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let path = format!("{root}/{line}");
        // The corpus is known-parseable — `corpus_parse`'s ratchet pins all 78 —
        // so a failure here is a real regression, not a model to silently skip.
        let pre = spin_lexer::preprocess(Path::new(&path), &[])
            .unwrap_or_else(|e| panic!("preprocess {line}: {e:?}"));
        let prog =
            spin_parser::parse_program(&pre).unwrap_or_else(|e| panic!("parse {line}: {e:?}"));
        parsed += 1;
        match std::panic::catch_unwind(|| spin_flow::build(&prog)) {
            Ok(_) => built += 1,
            Err(_) => failures.push(line.to_string()),
        }
    }
    eprintln!("flow graph: built {built}/{parsed} parsed models");
    if !failures.is_empty() {
        eprintln!("flow build panicked on: {failures:?}");
    }
    assert_eq!(
        parsed, CORPUS_MODELS,
        "expected all {CORPUS_MODELS} corpus models, processed {parsed}"
    );
    assert_eq!(built, parsed, "flow build panicked on some parsed models");
}
