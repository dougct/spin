//! Fast, self-contained tests for the E1 CLI driver's trivial dispatches — the ones
//! that need no model file, corpus, or oracle. The full byte-for-byte corpus
//! equivalence (`spin -a` / `spin -n1 -u200`) is in `differential.rs` (against the
//! checked-in goldens) and `run-tests.sh`'s opt-in E1 lane.

use assert_cmd::Command;
use predicates::prelude::*;

const SPIN_VERSION: &str = "Spin Version 6.5.2 -- 18 September 2025";

fn spin() -> Command {
    Command::cargo_bin("spin").unwrap()
}

/// `spin -V` → the version line to stdout, exit 0 (main.c:1022).
#[test]
fn version() {
    spin()
        .arg("-V")
        .assert()
        .success()
        .stdout(format!("{SPIN_VERSION}\n"));
}

/// `spin` with no file → version to stdout, error to stderr, exit 1 (main.c:1133-1136).
#[test]
fn no_filename() {
    spin()
        .assert()
        .failure()
        .stdout(format!("{SPIN_VERSION}\n"))
        .stderr("spin: error, no filename specified\n");
}

/// An unrecognized flag → the 86-line `usage()` banner to stdout, exit 1 (main.c:1044,
/// `usage()` ends in `alldone(1)`).
#[test]
fn unknown_flag_usage() {
    spin()
        .arg("-Q")
        .assert()
        .failure()
        .stdout(predicate::str::starts_with(
            "use: spin [-option] ... [-option] file\n",
        ))
        .stdout(predicate::str::contains(
            "-V print version number and exit\n",
        ));
}

/// A recognized-but-not-yet-wired feature flag (E2/E3/E5) is rejected up front with a
/// clear message — never a silently-wrong run. `-l` (E3 verbose local-var dump — needs C's
/// access-order `r->symtab`) stands in for the family. (`-p`/`-g` are wired as of E3 part
/// 2a/2b, and the `-s`/`-r` io events as of part 2c.)
#[test]
fn unsupported_feature_flag_rejected() {
    // A real (parseable) model so we reach the `unsupported()` gate, not a parse error.
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(&model, "active proctype P() { skip }\n").unwrap();
    spin()
        .arg("-l")
        .arg(&model)
        .assert()
        .failure()
        .stderr(predicate::str::contains("not yet supported"));
}

/// `spin -f '<formula>'` (no model file) translates the LTL to a never claim on
/// stdout and exits 0 — the standalone `tl_main` path (main.c:1129). The full
/// byte-for-byte sweep vs the oracle over many formulas is in run-tests.sh's `-f` lane.
#[test]
fn f_standalone_success() {
    spin()
        .args(["-f", "[]p"])
        .assert()
        .success()
        .stdout("never  {    /* []p */\naccept_init:\nT0_init:\n\tdo\n\t:: ((p)) -> goto T0_init\n\tod;\n}\n");
}

/// A malformed formula prints the `tl_non_fatal` banner to stdout and exits 1.
#[test]
fn f_standalone_error_banner() {
    spin()
        .args(["-f", "&&&"])
        .assert()
        .failure()
        .stdout("tl_spin: expected predicate, saw '&&'\ntl_spin: &&&\n-----------^\n");
}

/// `spin -f` with no formula argument → "missing argument to -f", exit 1 (main.c:1130).
#[test]
fn f_missing_argument() {
    spin()
        .arg("-f")
        .assert()
        .failure()
        .stdout("spin: missing argument to -f\n");
}

/// `-f` WITH a model file is claim injection into pan.* (E5-b), still gated — never a
/// silently-wrong run.
#[test]
fn f_with_model_file_gated() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(&model, "active proctype P() { skip }\n").unwrap();
    spin()
        .args(["-f", "[]p"])
        .arg(&model)
        .assert()
        .failure()
        .stderr(predicate::str::contains("claim injection"));
}

/// A CRLF-authored `-F` file: the `\r` survives (getline keeps it, `tl_main` folds
/// only `\n`), so it's a token and the formula is REJECTED — not silently accepted.
/// Regression for the E5-a review's blocking finding (`\r`/`\f` are not whitespace).
#[test]
fn f_file_crlf_rejected() {
    let dir = tempdir();
    let f = dir.join("crlf.ltl");
    std::fs::write(&f, "[]p\r\n").unwrap();
    spin()
        .arg("-F")
        .arg(&f)
        .assert()
        .failure()
        .stdout(predicate::str::contains("syntax error"));
}

/// `-V` short-circuits BEFORE any file handling, so it wins even with a bogus file arg.
#[test]
fn version_precedes_file() {
    spin()
        .args(["-V", "/no/such/file.pml"])
        .assert()
        .success()
        .stdout(format!("{SPIN_VERSION}\n"));
}

/// A unique temp dir for a test that needs a real model file on disk.
fn tempdir() -> std::path::PathBuf {
    let base = std::env::temp_dir().join(format!(
        "spin-cli-test-{}-{}",
        std::process::id(),
        // a per-call counter so parallel tests don't collide
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&base).unwrap();
    base
}
static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
