//! Transitive lexer gate. The oracle has no token dump, so the lexer is
//! validated by: preprocess every corpus model exactly as Spin does (`gcc -E`),
//! then lex it — all must tokenize without error. (End-to-end byte-identity is
//! asserted later by the Phase-6 pretty-print differential.)
//!
//! These tests need `gcc` on PATH and FAIL without it — see `require_gcc`.

use std::path::{Path, PathBuf};

use spin_lexer::{lex, preprocess};

/// Floor on the number of models this lane must find under `Examples/`. Adding
/// a model is legitimate (hence `>=`); losing one is a shrunk corpus, which
/// before ROADMAP 0e would have gone unnoticed — the only count assertion was
/// `!files.is_empty()`.
const CORPUS_FLOOR: usize = 78;

fn examples_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Examples")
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
    require_gcc();
    let mut files = Vec::new();
    collect_pml(&examples_dir(), &mut files);
    files.sort();
    assert!(
        files.len() >= CORPUS_FLOOR,
        "corpus shrank: {} models under Examples/, floor {CORPUS_FLOOR}",
        files.len()
    );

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

/// A temp path unique to THIS process and call.
///
/// These two were the only fixed, unqualified `temp_dir()` paths in the tree — every
/// other of the 27 sites already carries a pid. That made them the counter-example to
/// `746160e`'s claim that `SPINRS_LOG` is the one knob a concurrent gate run must set:
/// a second run's `remove_file` is an `rm -f` on the first run's fixture, and on a shared
/// box another user owning the name makes the `write` fail `EACCES` outright.
fn unique_tmp(tag: &str) -> std::path::PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static N: AtomicUsize = AtomicUsize::new(0);
    std::env::temp_dir().join(format!(
        "spin_lexer_{tag}_{}_{}.pml",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ))
}

#[test]
fn preprocess_expands_defines() {
    require_gcc();
    let tmp = unique_tmp("pp_test");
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
    require_gcc();
    let tmp = unique_tmp("pp_def");
    std::fs::write(&tmp, "byte x = N;\n").unwrap();
    let out = preprocess(&tmp, &["-DN=7".to_string()]).expect("preprocess");
    let _ = std::fs::remove_file(&tmp);
    assert!(out.contains("byte x = 7"), "-D not applied:\n{out}");
}
