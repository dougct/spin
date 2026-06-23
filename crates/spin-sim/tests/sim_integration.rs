//! End-to-end simulator integration tests (Phase 7).
//!
//! Each case runs a small model through `spin_sim::simulate` (seed 1, `-u200`)
//! and asserts the **exact** stdout, byte-for-byte. Every expected string is
//! ground truth captured from the C oracle (`spin -n1 -u200 <model>`), so these
//! tests pin the port to real Spin behavior independent of the implementation.
//!
//! The models contain no `#` directives, so source lines map 1:1 and the
//! oracle was invoked with the bare filename — hence the reproducible
//! `<file>:<line>` paths below (we pass the same `fname` to `simulate`).

/// Parse `src` and simulate it as `fname` (seed 1, cutoff 200).
fn sim(fname: &str, src: &str) -> String {
    let prog = spin_parser::parse_program(src).expect("parse");
    spin_sim::simulate(&prog, 1, 200, fname)
}

#[test]
fn printf_format_specifiers() {
    let out = sim(
        "t.pml",
        "init {\n  printf(\"d=%d c=%c x=%x o=%o u=%u e=%d pct=%% tab\\there\\n\", 65, 65, 255, 8, 7, 3)\n}\n",
    );
    assert_eq!(
        out,
        "      d=65 c=A x=ff o=10 u=7 e=3 pct=% tab\there\n1 process created\n"
    );
}

#[test]
fn buffered_channel_fifo() {
    let out = sim(
        "t.pml",
        "chan c = [3] of { byte };\ninit {\n  c!10; c!20; c!30;\n  byte v;\n  do\n  :: c?v -> printf(\"got %d\\n\", v)\n  :: empty(c) -> break\n  od\n}\n",
    );
    assert_eq!(
        out,
        "      got 10\n      got 20\n      got 30\n1 process created\n"
    );
}

#[test]
fn mtype_value_printing() {
    let out = sim(
        "t.pml",
        "mtype = { red, green, blue };\ninit { mtype m = green; printf(\"m=%e n=%d\\n\", m, m) }\n",
    );
    assert_eq!(out, "      m=green n=2\n1 process created\n");
}

#[test]
fn array_indexing() {
    let out = sim(
        "t.pml",
        "byte a[3];\ninit { a[0]=1; a[1]=2; a[2]=3; printf(\"%d %d %d\\n\", a[0], a[1], a[2]) }\n",
    );
    assert_eq!(out, "      1 2 3\n1 process created\n");
}

#[test]
fn run_creates_processes_with_per_pid_indent() {
    // worker(1) is pid 1 (10-space indent), worker(2) is pid 2 (14-space); the
    // summary counts init + 2 workers = 3.
    let out = sim(
        "t.pml",
        "proctype worker(byte id) { printf(\"worker %d\\n\", id) }\ninit { run worker(1); run worker(2) }\n",
    );
    assert_eq!(
        out,
        "          worker 1\n              worker 2\n3 processes created\n"
    );
}

#[test]
fn byte_assignment_truncation_warning() {
    // 300 → 44 in a byte, with the non-fatal "value truncated" warning.
    let out = sim(
        "byte_wrap.pml",
        "init { byte b; b = 300; printf(\"b=%d\\n\", b) }\n",
    );
    assert_eq!(
        out,
        "spin: byte_wrap.pml:1, Error: value (300->44 (8)) truncated in assignment\n      b=44\n1 process created\n"
    );
}

#[test]
fn atomic_block_runs_to_completion() {
    let out = sim(
        "t.pml",
        "byte x;\ninit { atomic { x = 1; x = 2 }; printf(\"x=%d\\n\", x) }\n",
    );
    assert_eq!(out, "      x=2\n1 process created\n");
}

#[test]
fn timeout_when_all_blocked() {
    // A single process blocked on a false guard: `timeout`, then the
    // `#processes` block (globals dump + state line) and the summary.
    let out = sim(
        "timeout_blocked.pml",
        "byte x;\ninit { do :: x > 5 -> skip od }\n",
    );
    assert_eq!(
        out,
        "      timeout\n#processes: 1\n\t\tx = 0\n  0:\tproc  0 (:init::1) timeout_blocked.pml:2 (state 3)\n1 process created\n"
    );
}

#[test]
fn depth_limit_reached() {
    let out = sim(
        "depth_limit.pml",
        "byte x;\nactive proctype P() { do :: x = x + 1 od }\n",
    );
    assert_eq!(
        out,
        "-------------\ndepth-limit (-u200 steps) reached\n#processes: 1\n\t\tx = 100\n200:\tproc  0 (P:1) depth_limit.pml:2 (state 2)\n1 process created\n"
    );
}

#[test]
fn assertion_violation() {
    let out = sim("assert_fail.pml", "init { byte x = 2; assert(x == 1) }\n");
    assert_eq!(
        out,
        "spin: assert_fail.pml:1, Error: assertion violated\nspin: text of failed assertion: assert((x==1))\n#processes: 1\n  1:\tproc  0 (:init::1) assert_fail.pml:1 (state 1)\n1 process created\n"
    );
}

#[test]
fn ltl_property_echo() {
    let out = sim(
        "t.pml",
        "byte p;\nltl c1 { [] (p < 3) }\ninit { printf(\"done\\n\") }\n",
    );
    assert_eq!(out, "ltl c1: [] ((p<3))\n      done\n1 process created\n");
}

#[test]
fn increment_and_decrement() {
    let out = sim(
        "t.pml",
        "init { byte x = 5; x++; x++; x--; printf(\"x=%d\\n\", x) }\n",
    );
    assert_eq!(out, "      x=6\n1 process created\n");
}

#[test]
fn conditional_expression() {
    let out = sim(
        "t.pml",
        "init { int a = 7; int b = (a > 5 -> 100 : 200); printf(\"b=%d\\n\", b) }\n",
    );
    assert_eq!(out, "      b=100\n1 process created\n");
}

#[test]
fn do_loop_with_else_break() {
    let out = sim(
        "t.pml",
        "byte x;\ninit {\n  do\n  :: x < 3 -> x++; printf(\"x=%d\\n\", x)\n  :: else -> break\n  od\n}\n",
    );
    assert_eq!(out, "      x=1\n      x=2\n      x=3\n1 process created\n");
}

#[test]
fn pid_builtin_per_process() {
    // Two active P instances; each prints its own `_pid` at its own indent.
    let out = sim(
        "t.pml",
        "active [2] proctype P() { printf(\"pid=%d\\n\", _pid) }\n",
    );
    assert_eq!(out, "      pid=0\n          pid=1\n2 processes created\n");
}

#[test]
fn determinism_same_seed_same_output() {
    // The Park–Miller RNG makes a given seed fully reproducible.
    let src = "byte x;\nactive proctype P() {\n  do\n  :: x = 1\n  :: x = 2\n  :: x = 3\n  od\n}\n";
    let prog = spin_parser::parse_program(src).expect("parse");
    let a = spin_sim::simulate(&prog, 1, 50, "t.pml");
    let b = spin_sim::simulate(&prog, 1, 50, "t.pml");
    assert_eq!(a, b);
}
