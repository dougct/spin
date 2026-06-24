//! Additional feature-coverage simulator integration tests, complementing
//! `sim_integration.rs`, `sim_features.rs`, and `sim_review_bugs.rs`. Each case
//! runs a small model through `spin_sim::simulate` (seed 1, `-u200`) and asserts
//! the **exact** stdout, byte-for-byte. Every expected string is ground truth
//! captured mechanically from the C oracle (`spin -n1 -u200 <model>`), so these
//! pin the port to real Spin behavior independent of the implementation.
//!
//! These exercise feature *combinations* not covered by the existing files:
//! multi-field channels mixing `mtype`/`byte`, `mtype` shared across processes,
//! `d_step` containing an `if`, rendezvous handshakes, char-literal arithmetic,
//! channel builtins inside expressions, `~`/`^` bitwise edges, nested-shift
//! arithmetic, conditional expressions inside `printf`, and byte overflow in
//! arithmetic (not just assignment). They go through the public `simulate` API
//! only, so they stay valid across lexer/parser/flow/sim refactors.

/// Parse `src` and simulate it as `fname` (seed 1, cutoff 200).
fn run(fname: &str, src: &str) -> String {
    let prog = spin_parser::parse_program(src).expect("parse");
    spin_sim::simulate(&prog, 1, 200, fname)
}

// ---- arithmetic / operator edges ------------------------------------------

#[test]
fn chained_modulo_and_division() {
    let out = run(
        "t.pml",
        "init { printf(\"%d %d %d\\n\", 100 % 7, (2*3+4)%5, 1000/13) }\n",
    );
    assert_eq!(out, "      2 0 76\n1 process created\n");
}

#[test]
fn bitwise_complement_and_xor_and_mask() {
    // ~12 = -13 (32-bit two's complement), 12^10 = 6, 12 & ~3 = 12.
    let out = run(
        "t.pml",
        "init { int x = 12; printf(\"%d %d %d\\n\", ~x, x ^ 10, x & ~3) }\n",
    );
    assert_eq!(out, "      -13 6 12\n1 process created\n");
}

#[test]
fn nested_shift_combinations() {
    let out = run(
        "t.pml",
        "init { printf(\"%d %d %d\\n\", 1 << 10, 1024 >> 3, (3 << 4) | 1) }\n",
    );
    assert_eq!(out, "      1024 128 49\n1 process created\n");
}

#[test]
fn comparison_chain_via_temporaries() {
    let out = run(
        "t.pml",
        "init {\n  int a = 3; int b = 7; int c = 5;\n  printf(\"%d %d %d\\n\", a < b, b > c, a == c)\n}\n",
    );
    assert_eq!(out, "      1 1 0\n1 process created\n");
}

// ---- char literals --------------------------------------------------------

#[test]
fn char_literal_arithmetic() {
    // 'A' is the code 65; 'A'+1 is 66 = 'B' under %c.
    let out = run("t.pml", "init { printf(\"%d %c\\n\", 'A', 'A' + 1) }\n");
    assert_eq!(out, "      65 B\n1 process created\n");
}

// ---- printf format combinations -------------------------------------------

#[test]
fn all_numeric_format_specs_together() {
    let out = run(
        "t.pml",
        "init { printf(\"%d|%x|%o|%u|%c\\n\", 250, 250, 250, 250, 66) }\n",
    );
    assert_eq!(out, "      250|fa|372|250|B\n1 process created\n");
}

#[test]
fn conditional_expression_inside_printf() {
    let out = run(
        "t.pml",
        "init {\n  int x = 8;\n  printf(\"%d\\n\", (x > 5 -> x * 2 : x / 2))\n}\n",
    );
    assert_eq!(out, "      16\n1 process created\n");
}

// ---- byte overflow in arithmetic ------------------------------------------

#[test]
fn byte_overflow_in_arithmetic_assignment() {
    // 200+100 = 300 -> 44 in a byte, with the non-fatal truncation warning.
    let out = run(
        "t.pml",
        "init { byte b = 200; b = b + 100; printf(\"b=%d\\n\", b) }\n",
    );
    assert_eq!(
        out,
        "spin: t.pml:1, Error: value (300->44 (8)) truncated in assignment\n      b=44\n1 process created\n"
    );
}

// ---- channels: mixed field types & builtins -------------------------------

#[test]
fn channel_with_mixed_field_types() {
    let out = run(
        "t.pml",
        "mtype = { go, stop };\nchan c = [2] of { mtype, byte, byte };\ninit {\n  c!go, 5, 10;\n  c!stop, 1, 2;\n  mtype m; byte a; byte b;\n  c?m, a, b; printf(\"%e %d %d\\n\", m, a, b);\n  c?m, a, b; printf(\"%e %d %d\\n\", m, a, b)\n}\n",
    );
    assert_eq!(out, "      go 5 10\n      stop 1 2\n1 process created\n");
}

#[test]
fn len_builtin_used_in_boolean_expression() {
    let out = run(
        "t.pml",
        "chan c = [4] of { byte };\ninit { c!1; c!2; c!3; printf(\"half=%d full=%d\\n\", len(c) >= 2, len(c) == 4) }\n",
    );
    assert_eq!(out, "      half=1 full=0\n1 process created\n");
}

#[test]
fn do_loop_drains_channel_accumulating_sum() {
    let out = run(
        "t.pml",
        "chan c = [3] of { byte };\ninit {\n  c!7; c!8; c!9;\n  byte v; byte sum;\n  do\n  :: c?v -> sum = sum + v\n  :: empty(c) -> break\n  od;\n  printf(\"sum=%d\\n\", sum)\n}\n",
    );
    assert_eq!(out, "      sum=24\n1 process created\n");
}

// ---- rendezvous -----------------------------------------------------------

#[test]
fn rendezvous_handshake_between_two_procs() {
    let out = run(
        "t.pml",
        "chan sync = [0] of { byte };\nactive proctype producer() { sync!42 }\nactive proctype consumer() { byte v; sync?v; printf(\"consumed %d\\n\", v) }\n",
    );
    assert_eq!(out, "          consumed 42\n2 processes created\n");
}

// ---- mtype across processes -----------------------------------------------

#[test]
fn mtype_shared_global_observed_across_procs() {
    let out = run(
        "t.pml",
        "mtype = { alpha, beta, gamma };\nmtype shared;\nactive proctype setter() { shared = beta }\nactive proctype reader() { (shared != 0) -> printf(\"got %e\\n\", shared) }\n",
    );
    assert_eq!(out, "          got beta\n2 processes created\n");
}

// ---- d_step / atomic with control flow ------------------------------------

#[test]
fn d_step_containing_an_if() {
    let out = run(
        "t.pml",
        "byte r;\ninit {\n  d_step {\n    byte t = 3;\n    if\n    :: t > 2 -> r = 100\n    :: else -> r = 200\n    fi\n  };\n  printf(\"r=%d\\n\", r)\n}\n",
    );
    assert_eq!(out, "      r=100\n1 process created\n");
}

#[test]
fn atomic_run_then_join_on_flag() {
    let out = run(
        "t.pml",
        "byte done;\nproctype W() { done = 1 }\ninit {\n  atomic { run W() };\n  (done == 1) -> printf(\"worker finished\\n\")\n}\n",
    );
    assert_eq!(out, "      worker finished\n2 processes created\n");
}

// ---- two separate arrays ---------------------------------------------------

#[test]
fn two_arrays_elementwise() {
    let out = run(
        "t.pml",
        "byte a[2]; byte b[2];\ninit { a[0]=1; a[1]=2; b[0]=10; b[1]=20; printf(\"%d %d\\n\", a[0]+b[0], a[1]+b[1]) }\n",
    );
    assert_eq!(out, "      11 22\n1 process created\n");
}
