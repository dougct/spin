//! Feature-coverage simulator integration tests (Phase 7), complementing
//! `sim_integration.rs`. Each case runs a small model through
//! `spin_sim::simulate` (seed 1, `-u200`) and asserts the **exact** stdout,
//! byte-for-byte. Every expected string is ground truth captured from the C
//! oracle (`spin -n1 -u200 <model>`), so these pin the port to real Spin
//! behavior independent of the implementation.
//!
//! These go through the public `simulate` API only (no internal types), so they
//! stay valid across refactors of the lexer/parser/flow/sim internals.

/// Parse `src` and simulate it as `fname` (seed 1, cutoff 200).
fn run(fname: &str, src: &str) -> String {
    let prog = spin_parser::parse_program(src).expect("parse");
    spin_sim::simulate(&prog, 1, 200, fname)
}

// ---- arithmetic / operators -----------------------------------------------

#[test]
fn arithmetic_precedence_and_shifts() {
    let out = run(
        "arith.pml",
        "init {\n  printf(\"%d %d %d %d %d %d %d\\n\", 2+3*4, (2+3)*4, 17/5, 17%5, 1<<4, 256>>2, -5+2)\n}\n",
    );
    assert_eq!(out, "      14 20 3 2 16 64 -3\n1 process created\n");
}

#[test]
fn bitwise_operators() {
    let out = run(
        "bit.pml",
        "init { printf(\"%d %d %d\\n\", 6 & 3, 6 | 1, 6 ^ 3) }\n",
    );
    assert_eq!(out, "      2 7 5\n1 process created\n");
}

#[test]
fn logical_and_comparison_operators() {
    let out = run(
        "logic.pml",
        "init { printf(\"%d %d %d %d %d\\n\", 1 && 0, 1 || 0, !0, 3 > 2, 3 == 3) }\n",
    );
    assert_eq!(out, "      0 1 1 1 1\n1 process created\n");
}

#[test]
fn boolean_expressions_print_as_0_or_1() {
    let out = run(
        "boolx.pml",
        "init { int x = 5; printf(\"%d %d %d\\n\", x > 3, x < 3, x != 5) }\n",
    );
    assert_eq!(out, "      1 0 0\n1 process created\n");
}

#[test]
fn negative_modulo_and_division_truncate_toward_zero() {
    let out = run(
        "modneg.pml",
        "init { printf(\"%d %d\\n\", -7 % 3, -7 / 3) }\n",
    );
    assert_eq!(out, "      -1 -2\n1 process created\n");
}

#[test]
fn nested_conditional_expression() {
    let out = run(
        "tern.pml",
        "init {\n  int x = 2;\n  int y = (x == 1 -> 10 : (x == 2 -> 20 : 30));\n  printf(\"y=%d\\n\", y)\n}\n",
    );
    assert_eq!(out, "      y=20\n1 process created\n");
}

// ---- data types -----------------------------------------------------------

#[test]
fn signed_short_and_int_hold_negatives() {
    let out = run(
        "signed.pml",
        "init { short s = -1; int i = -100000; printf(\"%d %d\\n\", s, i) }\n",
    );
    assert_eq!(out, "      -1 -100000\n1 process created\n");
}

#[test]
fn bit_and_bool_types() {
    let out = run(
        "bitbool.pml",
        "init { bit b = 1; bool t = true; bool f = false; printf(\"%d %d %d\\n\", b, t, f) }\n",
    );
    assert_eq!(out, "      1 1 0\n1 process created\n");
}

// ---- arrays ---------------------------------------------------------------

#[test]
fn array_index_expression() {
    let out = run(
        "arridx.pml",
        "byte a[4];\ninit { int i = 1; a[i+1] = 99; printf(\"%d %d\\n\", a[2], a[i+1]) }\n",
    );
    assert_eq!(out, "      99 99\n1 process created\n");
}

#[test]
fn array_defaults_to_zero() {
    let out = run(
        "arrzero.pml",
        "byte a[3];\ninit { printf(\"%d %d %d\\n\", a[0], a[1], a[2]) }\n",
    );
    assert_eq!(out, "      0 0 0\n1 process created\n");
}

#[test]
fn increment_array_element() {
    let out = run(
        "arrinc.pml",
        "byte a[3];\ninit { a[0] = 5; a[0]++; a[0]++; printf(\"%d\\n\", a[0]) }\n",
    );
    assert_eq!(out, "      7\n1 process created\n");
}

#[test]
fn out_of_bounds_index_reports_error() {
    // C `in_bound`: an out-of-range write is suppressed and a read yields 0,
    // each emitting the two-line indexing diagnostic (here twice: write + read).
    let out = run(
        "oob.pml",
        "byte a[3];\ninit { a[5] = 9; printf(\"got %d\\n\", a[5]); printf(\"a0=%d\\n\", a[0]) }\n",
    );
    assert_eq!(
        out,
        "spin: indexing a[5] - size is 3\nspin: oob.pml:2, Error: indexing array 'a'\n\
         spin: indexing a[5] - size is 3\nspin: oob.pml:2, Error: indexing array 'a'\n\
         \u{20}     got 0\n      a0=0\n1 process created\n"
    );
}

// ---- channels -------------------------------------------------------------

#[test]
fn sorted_send_orders_messages() {
    let out = run(
        "sorted.pml",
        "chan c = [3] of { byte };\ninit {\n  c!!3; c!!1; c!!2;\n  byte v;\n  do\n  :: c?v -> printf(\"%d\\n\", v)\n  :: empty(c) -> break\n  od\n}\n",
    );
    assert_eq!(out, "      1\n      2\n      3\n1 process created\n");
}

#[test]
fn multi_field_message() {
    let out = run(
        "mfield.pml",
        "chan c = [1] of { byte, byte };\ninit { c!10,20; byte a, b; c?a,b; printf(\"%d %d\\n\", a, b) }\n",
    );
    assert_eq!(out, "      10 20\n1 process created\n");
}

#[test]
fn multiple_messages_fifo_with_fields() {
    let out = run(
        "mfifo.pml",
        "chan c = [2] of { byte, byte };\ninit {\n  c!1,2; c!3,4;\n  byte a, b;\n  c?a,b; printf(\"%d-%d\\n\", a, b);\n  c?a,b; printf(\"%d-%d\\n\", a, b)\n}\n",
    );
    assert_eq!(out, "      1-2\n      3-4\n1 process created\n");
}

#[test]
fn poll_receive_is_nondestructive() {
    let out = run(
        "poll.pml",
        "chan c = [1] of { byte };\ninit { c!42; byte v; c?<v>; printf(\"poll=%d len=%d\\n\", v, len(c)) }\n",
    );
    assert_eq!(out, "      poll=42 len=1\n1 process created\n");
}

#[test]
fn len_builtin() {
    let out = run(
        "len.pml",
        "chan c = [3] of { byte };\ninit { c!1; c!2; printf(\"len=%d\\n\", len(c)) }\n",
    );
    assert_eq!(out, "      len=2\n1 process created\n");
}

#[test]
fn full_and_nempty_guards() {
    let out = run(
        "fullg.pml",
        "chan c = [1] of { byte };\ninit { c!9; full(c); printf(\"isfull\\n\"); nempty(c); printf(\"hasitem\\n\") }\n",
    );
    assert_eq!(out, "      isfull\n      hasitem\n1 process created\n");
}

#[test]
fn empty_and_nfull_guards() {
    let out = run(
        "emptyg.pml",
        "chan c = [1] of { byte };\ninit { empty(c); printf(\"isempty\\n\"); nfull(c); printf(\"hasroom\\n\") }\n",
    );
    assert_eq!(out, "      isempty\n      hasroom\n1 process created\n");
}

#[test]
fn mtype_channel_fifo() {
    let out = run(
        "mch.pml",
        "mtype = { red, green, blue };\nchan c = [2] of { mtype };\ninit { c!green; c!red; mtype m; c?m; printf(\"first=%e\\n\", m); c?m; printf(\"second=%e\\n\", m) }\n",
    );
    assert_eq!(
        out,
        "      first=green\n      second=red\n1 process created\n"
    );
}

// ---- control flow ---------------------------------------------------------

#[test]
fn if_with_else() {
    let out = run(
        "ifelse.pml",
        "init {\n  int x = 7;\n  if\n  :: x > 10 -> printf(\"big\\n\")\n  :: else -> printf(\"small\\n\")\n  fi\n}\n",
    );
    assert_eq!(out, "      small\n1 process created\n");
}

#[test]
fn nested_if() {
    let out = run(
        "nestif.pml",
        "init {\n  int x = 5;\n  if\n  :: x > 0 ->\n     if\n     :: x > 3 -> printf(\"gt3\\n\")\n     :: else -> printf(\"le3\\n\")\n     fi\n  :: else -> printf(\"neg\\n\")\n  fi\n}\n",
    );
    assert_eq!(out, "      gt3\n1 process created\n");
}

#[test]
fn goto_skips_statements() {
    let out = run(
        "goto.pml",
        "init {\n  goto skipit;\n  printf(\"unreachable\\n\");\nskipit:\n  printf(\"reached\\n\")\n}\n",
    );
    assert_eq!(out, "      reached\n1 process created\n");
}

#[test]
fn do_counting_loop_with_else_break() {
    let out = run(
        "docount.pml",
        "byte i;\ninit {\n  do\n  :: i < 5 -> i++\n  :: else -> break\n  od;\n  printf(\"i=%d\\n\", i)\n}\n",
    );
    assert_eq!(out, "      i=5\n1 process created\n");
}

#[test]
fn nested_do_loops_with_break() {
    let out = run(
        "nestdo.pml",
        "byte i; byte j;\ninit {\n  do\n  :: i < 2 ->\n     j = 0;\n     do\n     :: j < 2 -> j++\n     :: else -> break\n     od;\n     i++\n  :: else -> break\n  od;\n  printf(\"i=%d j=%d\\n\", i, j)\n}\n",
    );
    assert_eq!(out, "      i=2 j=2\n1 process created\n");
}

#[test]
fn mtype_equality_in_guard() {
    let out = run(
        "mtg.pml",
        "mtype = { a, b, c };\ninit {\n  mtype m = b;\n  if\n  :: m == a -> printf(\"is a\\n\")\n  :: m == b -> printf(\"is b\\n\")\n  :: else -> printf(\"other\\n\")\n  fi\n}\n",
    );
    assert_eq!(out, "      is b\n1 process created\n");
}

#[test]
fn skip_is_a_noop() {
    let out = run("skip.pml", "init { skip; skip; printf(\"done\\n\") }\n");
    assert_eq!(out, "      done\n1 process created\n");
}

#[test]
fn assert_that_passes_is_silent() {
    let out = run(
        "assertok.pml",
        "init { int x = 5; assert(x == 5); printf(\"ok\\n\") }\n",
    );
    assert_eq!(out, "      ok\n1 process created\n");
}

// ---- d_step / atomic ------------------------------------------------------

#[test]
fn d_step_runs_to_completion() {
    let out = run(
        "dstep.pml",
        "byte x;\ninit { d_step { x = 1; x = x + 4; x = x * 2 }; printf(\"x=%d\\n\", x) }\n",
    );
    assert_eq!(out, "      x=10\n1 process created\n");
}

// ---- processes ------------------------------------------------------------

#[test]
fn printf_with_no_arguments() {
    let out = run("noargs.pml", "init { printf(\"hello world\\n\") }\n");
    assert_eq!(out, "      hello world\n1 process created\n");
}

#[test]
fn run_with_multiple_args_indents_by_pid() {
    let out = run(
        "runargs.pml",
        "proctype p(byte x; byte y) { printf(\"p %d %d\\n\", x, y) }\ninit { run p(3, 7) }\n",
    );
    assert_eq!(out, "          p 3 7\n2 processes created\n");
}

#[test]
fn run_returns_the_new_pid() {
    let out = run(
        "runpid.pml",
        "proctype w() { skip }\ninit { int p; p = run w(); printf(\"pid=%d\\n\", p) }\n",
    );
    assert_eq!(out, "      pid=1\n2 processes created\n");
}

#[test]
fn nr_pr_counts_processes_and_blocked_procs_timeout() {
    // `_nr_pr` = number of running processes (init + 2 workers = 3). The workers
    // block on `(false)`, init runs to a valid end state, then the system times
    // out and dumps the per-process state lines.
    let out = run(
        "nr_pr.pml",
        "proctype w() { (false) }\ninit { run w(); run w(); printf(\"nr=%d\\n\", _nr_pr) }\n",
    );
    assert_eq!(
        out,
        "      nr=3\n      timeout\n#processes: 3\n  3:\tproc  2 (w:1) nr_pr.pml:1 (state 1)\n  3:\tproc  1 (w:1) nr_pr.pml:1 (state 1)\n  3:\tproc  0 (:init::1) nr_pr.pml:2 (state 4) <valid end state>\n3 processes created\n"
    );
}

// ---- inline expansion -----------------------------------------------------

#[test]
fn inline_expands_and_runs() {
    let out = run(
        "inl.pml",
        "inline greet(who) { printf(\"hello %d\\n\", who) }\ninit { greet(1); greet(2) }\n",
    );
    assert_eq!(out, "      hello 1\n      hello 2\n1 process created\n");
}

#[test]
fn inline_with_parameter_substitution_in_assignment() {
    let out = run(
        "inla.pml",
        "byte total;\ninline add(n) { total = total + n }\ninit { add(3); add(4); printf(\"total=%d\\n\", total) }\n",
    );
    assert_eq!(out, "      total=7\n1 process created\n");
}

// ---- assertion text rendering ---------------------------------------------

#[test]
fn assertion_renders_compound_expression_text() {
    // The "text of failed assertion" reproduces the parenthesized expression.
    let out = run(
        "assc.pml",
        "init { int x = 2; int y = 3; assert(x + y == 6) }\n",
    );
    assert_eq!(
        out,
        "spin: assc.pml:1, Error: assertion violated\nspin: text of failed assertion: assert(((x+y)==6))\n#processes: 1\n  1:\tproc  0 (:init::1) assc.pml:1 (state 1)\n1 process created\n"
    );
}

// ---- more operators / formatting ------------------------------------------

#[test]
fn unary_minus_and_not() {
    let out = run(
        "un.pml",
        "init { int x = 5; printf(\"%d %d\\n\", -x, !x) }\n",
    );
    assert_eq!(out, "      -5 0\n1 process created\n");
}

#[test]
fn relational_ge_le_operators() {
    let out = run(
        "rel.pml",
        "init { printf(\"%d %d %d %d\\n\", 3 >= 3, 3 <= 2, 5 >= 6, 2 <= 2) }\n",
    );
    assert_eq!(out, "      1 0 0 1\n1 process created\n");
}

#[test]
fn two_printfs_each_indented() {
    let out = run(
        "two.pml",
        "init { printf(\"line1\\n\"); printf(\"line2\\n\") }\n",
    );
    assert_eq!(out, "      line1\n      line2\n1 process created\n");
}

#[test]
fn uninitialized_mtype_is_zero() {
    let out = run(
        "mtu.pml",
        "mtype = { x, y, z };\ninit { mtype m; printf(\"m=%d\\n\", m) }\n",
    );
    assert_eq!(out, "      m=0\n1 process created\n");
}

#[test]
fn unsigned_format_of_positive_int() {
    let out = run(
        "lu.pml",
        "init { int x = 1000000; printf(\"%d %u\\n\", x, x) }\n",
    );
    assert_eq!(out, "      1000000 1000000\n1 process created\n");
}

#[test]
fn pid_used_in_arithmetic() {
    let out = run(
        "pida.pml",
        "proctype p() { printf(\"pid+10=%d\\n\", _pid + 10) }\ninit { run p() }\n",
    );
    assert_eq!(out, "          pid+10=11\n2 processes created\n");
}

#[test]
fn hex_and_octal_formatting() {
    let out = run("hox.pml", "init { printf(\"%x %o\\n\", 255, 64) }\n");
    assert_eq!(out, "      ff 100\n1 process created\n");
}
