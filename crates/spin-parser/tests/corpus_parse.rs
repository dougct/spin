//! Parser corpus gate. Preprocess every corpus model exactly as Spin does
//! (`gcc -E`) and parse the whole program. There is no oracle AST dump, so this
//! is a *coverage ratchet*: the number of models that parse must not regress
//! (and rises as deferred features — mtype/ltl/inline/embedded-C and identifier
//! classification — are implemented). Byte-identity is asserted later by the
//! Phase-6 pretty-print differential.
//!
//! Needs `gcc` on PATH; skips (passes) gracefully if it is absent.

use std::path::{Path, PathBuf};

/// Current floor of corpus models that parse end-to-end. Bump this up as parser
/// coverage grows; never lower it (a drop signals a regression).
const FLOOR: usize = 34;

fn examples_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Examples")
}

fn gcc_available() -> bool {
    std::process::Command::new("gcc")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn collect_pml(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect_pml(&p, out);
        } else if p.extension().is_some_and(|x| x == "pml") {
            out.push(p);
        }
    }
}

#[test]
fn corpus_parse_coverage_ratchet() {
    if !gcc_available() {
        eprintln!("skipping corpus_parse_coverage_ratchet: gcc not on PATH");
        return;
    }
    let mut files = Vec::new();
    collect_pml(&examples_dir(), &mut files);
    files.sort();
    assert!(!files.is_empty(), "no corpus models found under Examples/");

    let mut ok = 0usize;
    for f in &files {
        let Ok(src) = spin_lexer::preprocess(f, &[]) else {
            continue;
        };
        if spin_parser::parse_program(&src).is_ok() {
            ok += 1;
        }
    }
    eprintln!("parser corpus (after cpp): {ok}/{} parse", files.len());
    assert!(
        ok >= FLOOR,
        "parser coverage regressed: {ok} < floor {FLOOR}"
    );
}
