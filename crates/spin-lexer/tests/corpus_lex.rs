//! Transitive lexer gate. The oracle has no token dump, so the lexer is
//! validated by: preprocess every corpus model exactly as Spin does (`gcc -E`),
//! then lex it — all must tokenize without error. (End-to-end byte-identity is
//! asserted later by the Phase-6 pretty-print differential.)
//!
//! These tests need `gcc` on PATH; they skip (pass) gracefully if it is absent.

use std::path::{Path, PathBuf};

use spin_lexer::{lex, preprocess};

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

/// Recursively collect `*.pml` files under `dir`.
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
fn corpus_lexes_after_preprocessing() {
    if !gcc_available() {
        eprintln!("skipping corpus_lexes_after_preprocessing: gcc not on PATH");
        return;
    }
    let mut files = Vec::new();
    collect_pml(&examples_dir(), &mut files);
    files.sort();
    assert!(!files.is_empty(), "no corpus models found under Examples/");

    let mut ok = 0usize;
    let mut fails: Vec<String> = Vec::new();
    for f in &files {
        match preprocess(f, &[]).and_then(|src| lex(&src).map(|_| ())) {
            Ok(()) => ok += 1,
            Err(e) => fails.push(format!("{}: {e}", f.display())),
        }
    }
    eprintln!("corpus lex (after cpp): {ok}/{} ok", files.len());
    assert!(
        fails.is_empty(),
        "models failed to lex:\n{}",
        fails.join("\n")
    );
}

#[test]
fn preprocess_expands_defines() {
    if !gcc_available() {
        eprintln!("skipping preprocess_expands_defines: gcc not on PATH");
        return;
    }
    let tmp = std::env::temp_dir().join("spin_lexer_pp_test.pml");
    std::fs::write(&tmp, "#define N 3\nbyte x = N;\n").unwrap();
    let out = preprocess(&tmp, &[]).expect("preprocess");
    let _ = std::fs::remove_file(&tmp);
    // the macro is expanded, and cpp emits a `# <n> "file"` line marker
    assert!(out.contains("byte x = 3"), "macro not expanded:\n{out}");
    assert!(out.contains("# 1 "), "no cpp line marker:\n{out}");
}

/// `-D` overrides flow through to cpp (Spin's `PreArg`).
#[test]
fn preprocess_accepts_extra_defines() {
    if !gcc_available() {
        eprintln!("skipping preprocess_accepts_extra_defines: gcc not on PATH");
        return;
    }
    let tmp = std::env::temp_dir().join("spin_lexer_pp_def.pml");
    std::fs::write(&tmp, "byte x = N;\n").unwrap();
    let out = preprocess(&tmp, &["-DN=7".to_string()]).expect("preprocess");
    let _ = std::fs::remove_file(&tmp);
    assert!(out.contains("byte x = 7"), "-D not applied:\n{out}");
}
