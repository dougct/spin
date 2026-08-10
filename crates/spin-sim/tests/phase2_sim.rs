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

use spin_sim::{simulate, simulate_with_opts, SimOpts};

/// Default `spin -n1 -u<cutoff>`.
fn run(fname: &str, cutoff: i32, src: &str) -> String {
    let prog = spin_parser::parse_program(src).expect("parse");
    simulate(&prog, 1, cutoff, fname)
}

/// `spin -n1 -u<cutoff>` plus a `verbose` bitset (`4`=-p, `8`=-r, `16`=-s, `1`=-g).
fn run_v(fname: &str, cutoff: i32, verbose: u32, src: &str) -> String {
    let prog = spin_parser::parse_program(src).expect("parse");
    let opts = SimOpts {
        verbose,
        ..SimOpts::default()
    };
    String::from_utf8(simulate_with_opts(&prog, 1, cutoff, fname, &opts)).expect("utf8")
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

// ===========================================================================
// 2.7 — N8: a poll never printed `[Recv]` (mesg.c:435-438 / :453-459).
// ===========================================================================

/// `a_rcv` runs its display on a MATCH whatever `full` is; `full` only picks the LABEL
/// (`(full && n->val < 2) ? "Recv " : "[Recv] "`). A bracketed poll is `qrecv(n, 0)`,
/// so it takes `[Recv] ` — and the port emitted nothing at all.
///
/// Oracle: `spin -n1 -p -r -s -u20 m.pml`.
#[test]
fn poll_prints_the_recv_event() {
    let out = run_v(
        "m.pml",
        20,
        4 | 8 | 16,
        "chan q = [2] of { byte, byte };\nbyte b;\nactive proctype P(){ q!1,2; q?[1,b] -> skip }\n",
    );
    assert_eq!(
        out,
        "\x20 0:\tproc  - (:root:) creates proc  0 (P)\n\
         \x20 1:\tproc  0 (P:1) m.pml:3 Send 1,2\t-> queue 1 (q)\n\
         \x20 1:\tproc  0 (P:1) m.pml:3 (state 1)\t[q!1,2]\n\
         \x20 2:\tproc  0 (P:1) m.pml:3 [Recv] 1,2\t<- queue 1 (q)\n\
         \x20 2:\tproc  0 (P:1) m.pml:3 (state 2)\t[(q?[1,b])]\n\
         \x20 3:\tproc  0 (P:1) m.pml:3 (state 3)\t[(1)]\n\
         \x20 3:\tproc  0 (P:1)       terminates\n\
         1 process created\n"
    );
}

/// The random poll `q??[...]` takes the same path and the same label.
#[test]
fn random_poll_prints_the_recv_event() {
    let out = run_v(
        "m.pml",
        20,
        4 | 8 | 16,
        "chan q = [2] of { byte, byte };\nbyte b;\nactive proctype P(){ q!1,2; q??[1,b] -> skip }\n",
    );
    assert!(
        out.contains("m.pml:3 [Recv] 1,2\t<- queue 1 (q)\n"),
        "{out}"
    );
    assert!(out.contains("[(q??[1,b])]"), "{out}");
}

/// A poll naming fewer fields than the channel has draws C's missing-params warning
/// (ungated by `jumpsteps`) and 0-pads the display — measured on the oracle.
#[test]
fn poll_missing_params_warns_and_pads() {
    let out = run_v(
        "m.pml",
        20,
        4 | 8 | 16,
        "chan q = [2] of { byte, byte };\nbyte b;\nactive proctype P(){ q!1,2; q?[1] -> skip }\n",
    );
    assert!(
        out.contains("  2: warning: missing params in next recv\n"),
        "{out}"
    );
    assert!(
        out.contains("m.pml:3 [Recv] 1,0\t<- queue 1 (q)\n"),
        "{out}"
    );
}

/// A real (non-poll) receive keeps the `Recv ` label — the negative control that stops
/// the fix from relabelling every receive.
#[test]
fn a_real_receive_keeps_the_plain_recv_label() {
    let out = run_v(
        "m.pml",
        20,
        4 | 8 | 16,
        "chan q = [2] of { byte };\nbyte b;\nactive proctype P(){ q!1; q?b }\n",
    );
    assert!(out.contains(" Recv 1\t<- queue 1 (q)\n"), "{out}");
    assert!(!out.contains("[Recv]"), "{out}");
}

/// Without `-r` (`verbose & 8`) there is no receive display at all — the gate is C's,
/// not the port's.
#[test]
fn poll_prints_nothing_without_r() {
    let out = run_v(
        "m.pml",
        20,
        4,
        "chan q = [2] of { byte, byte };\nbyte b;\nactive proctype P(){ q!1,2; q?[1,b] -> skip }\n",
    );
    assert!(!out.contains("[Recv]"), "{out}");
}

// ===========================================================================
// 2.8 — PD-J: `Starting P with pid N` lost ` priority N` (sched.c:52-56).
// ===========================================================================

/// `has_priority` is a PARSE-TIME counter bumped by the `Opt_priority` CLAUSE, so a
/// PASSIVE `proctype P() priority 3` counts even though `runnable` never sees the 3 —
/// the run's own weight (1) is what gets printed.
///
/// Oracle: `spin -n1 -p -u20 m.pml` on the `u03_proctype_priority` probe prints
/// `Starting P with pid 1 priority 1`.
#[test]
fn starting_line_carries_priority_for_a_passive_header_clause() {
    let out = run_v(
        "m.pml",
        20,
        4,
        "proctype P() priority 3 { skip }\ninit { run P() }\n",
    );
    assert!(out.contains("Starting P with pid 1 priority 1\n"), "{out}");
}

/// `run X() priority 0` counts too (2.3's `Option`), so the same suffix appears.
#[test]
fn starting_line_carries_priority_for_run_priority_zero() {
    let out = run_v(
        "m.pml",
        20,
        4,
        "proctype Q(){skip}\ninit { run Q() priority 0 }\n",
    );
    assert!(out.contains("Starting Q with pid 1 priority 1\n"), "{out}");
}

/// The negative control: with no priority feature anywhere, C prints the bare line.
#[test]
fn starting_line_has_no_priority_without_the_feature() {
    let out = run_v("m.pml", 20, 4, "proctype Q(){skip}\ninit { run Q() }\n");
    assert!(out.contains("Starting Q with pid 1\n"), "{out}");
    assert!(!out.contains("Starting Q with pid 1 priority"), "{out}");
}

/// The clause counts even when the inline body throws the actual away — C bumps
/// `has_priority` while PARSING the actual (spin.y:875-876). The simulator's detector
/// ignored `Program.3` entirely, so the suffix vanished (review BLOCKING 1).
/// Ground truth: `spin -n1 -p -u20` prints `Starting Q with pid 1 priority 1`.
#[test]
fn starting_line_counts_a_discarded_inline_actual() {
    let out = run_v(
        "m.pml",
        20,
        4,
        "proctype Q() { skip }\ninline ignore(x) { skip }\n\
         init { ignore(run Q() priority 0); run Q() }\n",
    );
    assert!(out.contains("Starting Q with pid 1 priority 1\n"), "{out}");
    // Negative control: the same model with no clause anywhere keeps the bare line.
    let plain = run_v(
        "m.pml",
        20,
        4,
        "proctype Q() { skip }\ninline ignore(x) { skip }\ninit { ignore(run Q()); run Q() }\n",
    );
    assert!(plain.contains("Starting Q with pid 1\n"), "{plain}");
    assert!(!plain.contains("priority"), "{plain}");
}

/// 2.2 (B5) reaches the SIMULATOR, not just `spin -a`. `runnable`'s range check is a
/// grammar-time fatal (sched.c:69-71 via spin.y:149/195), so C rejects the model in
/// every mode; the port raises it from `spin_flow::build`, which every mode runs, and
/// `FatalStage::Parse` + `fatal_announced` place it where C places it — before the
/// offending process's `creates proc` line. Ground truth: `spin -n1 -u10` prints only
/// the fatal and exits 1 (no `1 process created`).
#[test]
fn bad_start_priority_stops_the_simulation() {
    assert_eq!(
        run("m.pml", 10, "active proctype Q() priority 0 { skip }\n"),
        "spin: m.pml:1, Error: bad process priority, valid range: 1..255\n"
    );
    assert_eq!(
        run("m.pml", 10, "init priority 300 { skip }\n"),
        "spin: m.pml:1, Error: bad process priority, valid range: 1..255\n"
    );
    // The exemptions still run: `runnable` is only reached for a process C starts.
    let passive = run(
        "m.pml",
        20,
        "proctype Q() priority 0 { skip }\ninit { run Q() }\n",
    );
    assert!(passive.contains("2 processes created"), "{passive}");
}

/// `announce`'s `creates proc` line has a DIFFERENT gate — `run_lst->priority > 1`
/// (sched.c:220), not `has_priority` — so `priority 1` adds nothing there while
/// `priority 3` does. Both measured; this pins that 2.8 did not conflate the two.
#[test]
fn creates_proc_line_keeps_its_own_gate() {
    let one = run_v("m.pml", 20, 4, "active proctype P() priority 1 { skip }\n");
    assert!(one.contains("creates proc  0 (P)\n"), "{one}");
    let three = run_v("m.pml", 20, 4, "active proctype P() priority 3 { skip }\n");
    assert!(
        three.contains("creates proc  0 (P) priority 3\n"),
        "{three}"
    );
}
