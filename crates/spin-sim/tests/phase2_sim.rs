//! ROADMAP Stage P, Phase 2 — the simulator-side steps (2.6, 2.7, 2.8, 2.9).
//!
//! Every expected string is GROUND TRUTH captured from the frozen C oracle
//! (`tools/oracle/spin-oracle`), each invocation in its OWN empty scratch directory
//! under `/tmp` — `spin` writes `pan.pre`/`_spin_nvr.tmp` into the CWD and reads them
//! back, so two runs sharing a directory silently produce wrong output. The oracle
//! command line is quoted above each case.
//!
//! Port-side assertions, not a live differential: the differential is how the bytes
//! were obtained, but a test that skips when the oracle is missing is a test that can
//! stop checking without saying so. Nothing here can be skipped.
//!
//! Every case was also checked for corpus surface: running the whole 78-model corpus
//! under `-n1 -u200`, `-p -n1 -u200` and `-p -g -r -s -n1 -u200` moves not one byte.
//! (For 2.9 that is structural, not luck — no corpus model contains an `unless`.)

use spin_sim::simulate;

/// Default `spin -n1 -u<cutoff>`.
fn run(fname: &str, cutoff: i32, src: &str) -> String {
    let prog = spin_parser::parse_program(src).expect("parse");
    simulate(&prog, 1, cutoff, fname)
}

// ===========================================================================
// 2.6 — N7: the uninitialized-channel messages (mesg.c:141 / :222).
// ===========================================================================

/// C PRINTS AND CONTINUES (`return 0` = not executable), so the line repeats on every
/// attempt and the surrounding trace is untouched: one before the timeout, one after.
///
/// Oracle: `spin -n1 -u20 m.pml` on `chan c; active proctype P(){ c!1 }`.
#[test]
fn send_to_uninitialized_chan() {
    let want = [
        "Error: sending to an uninitialized chan",
        "      timeout",
        "Error: sending to an uninitialized chan",
        "#processes: 1",
        "  0:\tproc  0 (P:1) m.pml:2 (state 1)",
        "1 process created",
        "",
    ]
    .join("\n");
    assert_eq!(
        run("m.pml", 20, "chan c;\nactive proctype P(){ c!1 }\n"),
        want
    );
}

/// The receive twin NAMES the channel (`n->sym->name`), unlike the send.
///
/// Oracle: `spin -n1 -u20 m.pml` on `chan c; byte v; active proctype P(){ c?v }`.
#[test]
fn recv_from_uninitialized_chan() {
    let want = [
        "Error: receiving from an uninitialized chan c",
        "      timeout",
        "Error: receiving from an uninitialized chan c",
        "#processes: 1",
        "\t\tv = 0",
        "  0:\tproc  0 (P:1) m.pml:3 (state 1)",
        "1 process created",
        "",
    ]
    .join("\n");
    assert_eq!(
        run(
            "m.pml",
            20,
            "chan c;\nbyte v;\nactive proctype P(){ c?v }\n"
        ),
        want
    );
}

/// The name is the BASE symbol, so an array element still reports plain `c` — measured
/// on `chan c[2]; ... c[1]?v`, which the oracle also reports as `c`.
#[test]
fn recv_from_uninitialized_chan_array_reports_the_base_name() {
    let out = run(
        "m.pml",
        20,
        "chan c[2];\nbyte v;\nactive proctype P(){ c[1]?v }\n",
    );
    assert!(
        out.starts_with("Error: receiving from an uninitialized chan c\n"),
        "{out}"
    );
    assert!(!out.contains("chan c[1]"), "{out}");
}

/// The POLL form reaches the same `qrecv` (C's `'R'` case), so it produces the same
/// message — this is the path that goes through `recv_ready` rather than `do_recv`.
#[test]
fn poll_on_uninitialized_chan() {
    let out = run(
        "m.pml",
        20,
        "chan c;\nbyte v;\nactive proctype P(){ c?[v] -> skip }\n",
    );
    assert_eq!(
        out.matches("Error: receiving from an uninitialized chan c\n")
            .count(),
        2,
        "{out}"
    );
}

/// A guard that is evaluated ONCE (the `else` is taken immediately) prints once, so the
/// count tracks C's call count rather than being unconditional.
#[test]
fn uninitialized_chan_message_count_follows_the_attempts() {
    let out = run(
        "m.pml",
        20,
        "chan c;\nbyte v;\nactive proctype P(){ if :: c?v -> skip :: else -> skip fi }\n",
    );
    assert_eq!(
        out.matches("Error: receiving from an uninitialized chan c\n")
            .count(),
        1,
        "{out}"
    );
}

/// The negative control: `qrecv` tests STDIN BEFORE the message (mesg.c:191) and
/// returns without printing, so a `STDIN?v` must stay silent.
#[test]
fn stdin_recv_draws_no_uninitialized_message() {
    let out = run("m.pml", 10, "byte v;\nactive proctype P(){ STDIN?v }\n");
    assert!(!out.contains("uninitialized chan"), "{out}");
}

/// The other negative control: an INITIALIZED channel never draws the message.
#[test]
fn initialized_chan_draws_no_message() {
    let out = run(
        "m.pml",
        20,
        "chan c = [1] of { byte };\nactive proctype P(){ c!1; c?_ }\n",
    );
    assert!(!out.contains("uninitialized chan"), "{out}");
}
