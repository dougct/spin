//! Full oracle differential suite against the built `spin` binary.
//!
//! Ignored by default: the candidate only reaches equivalence one mode at a
//! time (pp @ Phase 6, sim @ Phase 7, gen @ Phase 8). Run explicitly once the
//! relevant phase lands:
//!
//!   cargo build --release -p spin-cli
//!   cargo test -p spin-cli --test differential -- --ignored
//!
//! Each test shells out to `tools/oracle/diff_all.sh`, which compares the
//! candidate against the frozen oracle golden over the whole corpus.

use assert_cmd::Command;

/// Repo root, derived from this crate's manifest dir (`crates/spin-cli`).
fn repo_root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

fn run_diff_all(mode: &str) {
    let root = repo_root();
    Command::new("bash")
        .arg(format!("{root}/tools/oracle/diff_all.sh"))
        .arg(format!("{root}/target/release/spin"))
        .arg(mode)
        .assert()
        .success();
}

// `#[ignore]` because they need `cargo build --release -p spin-cli` first (they run
// `target/release/spin`) + `gcc` for cpp, and sweep the whole corpus. Run explicitly, or
// via `run-tests.sh`'s opt-in E1 lane. Reasons updated as each mode's CLI dispatch landed.

#[test]
#[ignore = "-pp pretty-printer lands at E5; wire when it does"]
fn differential_pp() {
    run_diff_all("pp");
}

#[test]
#[ignore = "sim CLI dispatch landed at E1: run after `cargo build --release -p spin-cli`"]
fn differential_sim() {
    run_diff_all("sim");
}

#[test]
#[ignore = "gen CLI dispatch landed at E1: run after `cargo build --release -p spin-cli`"]
fn differential_gen() {
    run_diff_all("gen");
}

/// The full `spin -a` artifact set (all six `pan.*` + `gen.txt`), not just `pan.c`.
#[test]
#[ignore = "gen-all CLI dispatch landed at E1: run after `cargo build --release -p spin-cli`"]
fn differential_gen_all() {
    run_diff_all("gen-all");
}
