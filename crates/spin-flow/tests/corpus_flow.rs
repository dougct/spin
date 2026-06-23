//! Corpus smoke test: building the flow graph must not panic on any model the
//! parser accepts. Guards the AST→flow-graph lowering as it grows.

use std::fs;
use std::path::Path;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn build_flow_graph_for_whole_corpus() {
    let root = root();
    let Ok(manifest) = fs::read_to_string(format!("{root}/tests/corpus/MANIFEST.txt")) else {
        eprintln!("skipping: no corpus/MANIFEST.txt");
        return;
    };
    let mut parsed = 0;
    let mut built = 0;
    let mut failures = Vec::new();
    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let path = format!("{root}/{line}");
        if !Path::new(&path).exists() {
            continue;
        }
        let Ok(pre) = spin_lexer::preprocess(Path::new(&path), &[]) else {
            continue;
        };
        if let Ok(prog) = spin_parser::parse_program(&pre) {
            parsed += 1;
            match std::panic::catch_unwind(|| spin_flow::build(&prog)) {
                Ok(_) => built += 1,
                Err(_) => failures.push(line.to_string()),
            }
        }
    }
    eprintln!("flow graph: built {built}/{parsed} parsed models");
    if !failures.is_empty() {
        eprintln!("flow build panicked on: {failures:?}");
    }
    assert_eq!(built, parsed, "flow build panicked on some parsed models");
}
