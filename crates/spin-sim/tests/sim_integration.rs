//! End-to-end simulator integration tests (Phase 7), consolidated.
//!
//! Each case runs a small model through `spin_sim::simulate` (seed 1, `-u200`)
//! and asserts the **exact** stdout, byte-for-byte. Every expected string is
//! ground truth captured from the C oracle (`spin -n1 -u200 <model>`), so these
//! pin the port to real Spin behavior independent of the implementation. All
//! cases go through the public `simulate` API only, so they stay valid across
//! lexer/parser/flow/sim refactors.
//!
//! Sections below were formerly separate files (sim_integration / sim_features /
//! sim_extra / sim_more / sim_review_bugs); merged so they share one helper.

/// Parse `src` and simulate it as `fname` (seed 1, cutoff 200).
fn run(fname: &str, src: &str) -> String {
    let prog = spin_parser::parse_program(src).expect("parse");
    spin_sim::simulate(&prog, 1, 200, fname)
}

// ===========================================================================
// Core end-to-end (formerly sim_integration.rs).
// ===========================================================================

#[test]
fn printf_format_specifiers() {
    let out = run(
        "t.pml",
        "init {\n  printf(\"d=%d c=%c x=%x o=%o u=%u e=%d pct=%% tab\\there\\n\", 65, 65, 255, 8, 7, 3)\n}\n",
    );
    assert_eq!(
        out,
        "      d=65 c=A x=ff o=10 u=7 e=3 pct=% tab\there\n1 process created\n"
    );
}

/// M7.5c — an undefined-label `goto` aborts the simulator during setup (`get_lab(n,
/// 1)`, run.c:74 / sched.c:395), exactly as `spin -n` does: it prints the fatal and
/// stops before any process is scheduled (no "1 process created"). Ground truth:
/// `spin -n1 -u200` emits `spin: <file>:<line>, Error: undefined label nowhere`.
#[test]
fn undefined_label_goto_fatal() {
    let out = run("t.pml", "active proctype P() {\n  goto nowhere\n}\n");
    assert_eq!(out, "spin: t.pml:2, Error: undefined label nowhere\n");
}

/// W1 (plans/PENDING-WORK.md) — a `break` with no enclosing `do`/`for` is C's
/// `break_dest` fatal (flow.c:830), raised at flow-build time so it stops BOTH
/// `spin -a` and `spin -n` before any process is scheduled. The ` near 'break'`
/// suffix is `non_fatal`'s `yytext` (main.c:1253), deterministic here. Ground truth:
/// `spin -n1 -u200` prints just the fatal line (no "processes created").
/// Review M4-M8 follow-up — `np_` used OUTSIDE a never claim is C's `nn()` parse-time
/// fatal (`main.c:1413`), the sibling of the enabled/pc_value warning. It aborts before
/// any process is scheduled, in BOTH `spin -a` (no artifacts) and `spin -n`. The message
/// is C's literal fatal arg (itself starting `spin: Error, ` and ending `\n`) + `non_fatal`'s
/// ` near 'np_'` suffix. Ground truth: `spin -n1 -u200`.
#[test]
fn np_outside_never_claim_fatal() {
    let out = run(
        "t.pml",
        "active proctype P() { do :: np_ -> break :: else od }\n",
    );
    assert_eq!(
        out,
        "spin: t.pml:1, Error: spin: Error, using np_ outside never claim\n near 'np_'\n"
    );
}

#[test]
fn break_outside_loop_fatal() {
    let out = run("t.pml", "init { break }\n");
    assert_eq!(
        out,
        "spin: t.pml:1, Error: misplaced break statement near 'break'\n"
    );
}

/// M7.5d — parse-time diagnostics print during BOTH `spin -a` and `spin -n`, before
/// any simulation output. An `else` combined with channel i/o is a `non_fatal`
/// (if_seq, flow.c:433); C's yychar/lineno here are the lookahead past `fi` (the
/// closing `}` on line 2). Ground truth: `spin -n1 -u200` prints the warning, then
/// runs (the else branch is taken, so the process ends immediately).
#[test]
fn else_io_warning_in_sim() {
    let out = run(
        "t.pml",
        "chan c=[1] of {int};\nactive proctype P(){ int x; if :: c?x :: else -> skip fi }\n",
    );
    assert_eq!(
        out,
        "spin: t.pml:2, Error: dubious use of 'else' combined with i/o,\tsaw ''}' = 125'\n1 process created\n"
    );
}

/// M7.5d — an UNUSED empty inline definition warns (spinlex.c:1267) at both `spin -a`
/// and `spin -n`; the `%3d` line field is right-justified. Ground truth: `spin -n1`.
#[test]
fn empty_inline_warning_in_sim() {
    let out = run("t.pml", "inline foo() { }\nactive proctype P() { skip }\n");
    assert_eq!(
        out,
        "  1: t.pml, warning: empty inline definition (foo)\n1 process created\n"
    );
}

/// M7.5e — a remote label as a `for` loop BOUND (`for (i : 1 .. (Q[0]@L))`). The
/// shared `spin-flow` build (bound `fix_dest` firing) must run identically under the
/// simulator. Q blocks at L (`L: (false)`) so `Q[0]@L` stays 1: the loop runs exactly
/// once (i=1), then P ends and Q is stuck → timeout. Ground truth: `spin -n1 -u200`.
#[test]
fn for_remote_bound_in_sim() {
    let out = run(
        "t.pml",
        "active proctype Q() { L: (false) }\nactive proctype P() { int i; for (i : 1 .. (Q[0]@L)) { printf(\"i=%d\\n\", i) } }\n",
    );
    assert_eq!(
        out,
        "          i=1\n      timeout\n#processes: 1\n  8:\tproc  0 (Q:1) t.pml:1 (state 1)\n2 processes created\n"
    );
}

#[test]
fn buffered_channel_fifo() {
    let out = run(
        "t.pml",
        "chan c = [3] of { byte };\ninit {\n  c!10; c!20; c!30;\n  byte v;\n  do\n  :: c?v -> printf(\"got %d\\n\", v)\n  :: empty(c) -> break\n  od\n}\n",
    );
    assert_eq!(
        out,
        "      got 10\n      got 20\n      got 30\n1 process created\n"
    );
}

// §3.6: a `chan` field inside a `typedef` is a real per-instance queue. Its queue is
// created lazily on first access (`ensure_chan` reads the field cell's `chan_init`);
// `foo.c!x` / `foo.c?foo.x` send/recv through it and the received value round-trips
// into the sibling scalar field. (Regression guard for the field-arg width fix:
// `foo.x` must bind as ONE field, not be mis-expanded into the whole struct's leaves.)
#[test]
fn struct_field_channel_send_recv() {
    let out = run(
        "t.pml",
        "typedef T { chan c = [3] of { byte }; byte x };\nT foo;\ninit {\n  foo.c!10; foo.c!20;\n  foo.c?foo.x; printf(\"got %d\\n\", foo.x);\n  foo.c?foo.x; printf(\"got %d\\n\", foo.x)\n}\n",
    );
    assert_eq!(out, "      got 10\n      got 20\n1 process created\n");
}

/// A5 (SPIN-RS-REMAINING-GAPS.md §2.A) — a NEVER-TOUCHED global whose typedef field is a
/// struct ARRAY carrying a `chan` field (`typedef T { chan c }; typedef U { T arr[2] }; U
/// u;`). At end-of-run (`timeout`), C's `dumpglobals` → `dump_struct` → `ini_struct`
/// materializes each element's queue and `doq` dumps it in declaration order (structs.c:
/// 489/507). The port must materialize u.arr[0].c / u.arr[1].c at dump time even though no
/// statement ever referenced `u`, displaying each by its leaf name `c`. Ground truth:
/// `spin -n1 -u200`.
#[test]
fn a5_nested_struct_array_chan_never_touched_dump() {
    let out = run(
        "t.pml",
        "typedef T { chan c = [1] of { int } };\ntypedef U { T arr[2] };\nU u;\nactive proctype P() { (false) }\n",
    );
    assert_eq!(
        out,
        "      timeout\n#processes: 1\n\t\tqueue 1 (c): \n\t\tqueue 2 (c): \n  0:\tproc  0 (P:1) t.pml:4 (state 1)\n1 process created\n"
    );
}

/// A5 — same shape, one element's queue holds a value (`u.arr[1].c!7`): the untouched
/// sibling `u.arr[0].c` still materializes empty, and the touched element dumps `[7]`.
#[test]
fn a5_nested_struct_array_chan_partial_dump() {
    let out = run(
        "t.pml",
        "typedef T { chan c = [1] of { int } };\ntypedef U { T arr[2] };\nU u;\nactive proctype P() { u.arr[1].c!7; (false) }\n",
    );
    assert_eq!(
        out,
        "      timeout\n#processes: 1\n\t\tqueue 1 (c): \n\t\tqueue 2 (c): [7]\n  1:\tproc  0 (P:1) t.pml:4 (state 2)\n1 process created\n"
    );
}

/// A3 (SPIN-RS-REMAINING-GAPS.md §2.A) — `return e` inside an inline called as `x = f(...)`
/// rewrites to `x = e` (C's `return_statement`, spinlex.c:298). At runtime the l-value gets
/// the returned value: `x = f(10)` with `return a+1` yields `x == 11`. Ground truth:
/// `spin -n1 -u200`.
#[test]
fn a3_inline_return_rval_in_sim() {
    let out = run(
        "t.pml",
        "inline f(a) { return a + 1 }\nactive proctype P() { int x; x = f(10); printf(\"x=%d\\n\", x) }\n",
    );
    assert_eq!(out, "      x=11\n1 process created\n");
}

/// A3 — `return` is NOT control flow: code after it in the inline body still runs. Here
/// `return a` assigns `x = 3`, then `printf("after")` runs, then the caller prints `x=3`.
#[test]
fn a3_inline_return_not_control_flow_in_sim() {
    let out = run(
        "t.pml",
        "inline f(a) { return a; printf(\"after\\n\") }\nactive proctype P() { int x; x = f(3); printf(\"x=%d\\n\", x) }\n",
    );
    assert_eq!(out, "      after\n      x=3\n1 process created\n");
}

#[test]
fn mtype_value_printing() {
    let out = run(
        "t.pml",
        "mtype = { red, green, blue };\ninit { mtype m = green; printf(\"m=%e n=%d\\n\", m, m) }\n",
    );
    assert_eq!(out, "      m=green n=2\n1 process created\n");
}

#[test]
fn array_indexing() {
    let out = run(
        "t.pml",
        "byte a[3];\ninit { a[0]=1; a[1]=2; a[2]=3; printf(\"%d %d %d\\n\", a[0], a[1], a[2]) }\n",
    );
    assert_eq!(out, "      1 2 3\n1 process created\n");
}

#[test]
fn run_creates_processes_with_per_pid_indent() {
    // worker(1) is pid 1 (10-space indent), worker(2) is pid 2 (14-space); the
    // summary counts init + 2 workers = 3.
    let out = run(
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
    let out = run(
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
    let out = run(
        "t.pml",
        "byte x;\ninit { atomic { x = 1; x = 2 }; printf(\"x=%d\\n\", x) }\n",
    );
    assert_eq!(out, "      x=2\n1 process created\n");
}

#[test]
fn timeout_when_all_blocked() {
    // A single process blocked on a false guard: `timeout`, then the
    // `#processes` block (globals dump + state line) and the summary.
    let out = run(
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
    let out = run(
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
    let out = run("assert_fail.pml", "init { byte x = 2; assert(x == 1) }\n");
    assert_eq!(
        out,
        "spin: assert_fail.pml:1, Error: assertion violated\nspin: text of failed assertion: assert((x==1))\n#processes: 1\n  1:\tproc  0 (:init::1) assert_fail.pml:1 (state 1)\n1 process created\n"
    );
}

#[test]
fn ltl_property_echo() {
    let out = run(
        "t.pml",
        "byte p;\nltl c1 { [] (p < 3) }\ninit { printf(\"done\\n\") }\n",
    );
    assert_eq!(out, "ltl c1: [] ((p<3))\n      done\n1 process created\n");
}

#[test]
fn increment_and_decrement() {
    let out = run(
        "t.pml",
        "init { byte x = 5; x++; x++; x--; printf(\"x=%d\\n\", x) }\n",
    );
    assert_eq!(out, "      x=6\n1 process created\n");
}

#[test]
fn conditional_expression() {
    let out = run(
        "t.pml",
        "init { int a = 7; int b = (a > 5 -> 100 : 200); printf(\"b=%d\\n\", b) }\n",
    );
    assert_eq!(out, "      b=100\n1 process created\n");
}

#[test]
fn do_loop_with_else_break() {
    let out = run(
        "t.pml",
        "byte x;\ninit {\n  do\n  :: x < 3 -> x++; printf(\"x=%d\\n\", x)\n  :: else -> break\n  od\n}\n",
    );
    assert_eq!(out, "      x=1\n      x=2\n      x=3\n1 process created\n");
}

#[test]
fn pid_builtin_per_process() {
    // Two active P instances; each prints its own `_pid` at its own indent.
    let out = run(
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

// ===========================================================================
// Feature coverage (formerly sim_features.rs).
// ===========================================================================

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

// W19 (M4): an inline whose BODY declares a local is scope-mangled per call site
// (`_1_1_t`, `_1_2_t` — separate state-vector members, verified in pan.h). Each call
// gets an independent local, so the two `t`s never alias: `3 + 4 = 7`. The parse-time
// in-scope expansion drives the live block-scope counter to produce this. Ground truth:
// `spin -n1 -u200`.
#[test]
fn inline_body_local_is_per_call_scoped() {
    let out = run(
        "inlloc.pml",
        "byte total;\ninline addv(v) { int t; t = v; total = total + t }\ninit { addv(3); addv(4); printf(\"total=%d\\n\", total) }\n",
    );
    assert_eq!(out, "      total=7\n1 process created\n");
}

/// W23 (plans/PENDING-WORK.md Tier 4) — a duplicate label is C's `label X redeclared`
/// non_fatal (`set_lab`, flow.c:619), a parse-time diagnostic printed by BOTH `spin -a`
/// and `spin -n` before the run. The trailing `;` before `}` is the block's OS, so the
/// `yychar` suffix is `saw ''}' = 125'`. The second `L: skip` still runs (non_fatal), so
/// the simulator continues: `1 process created`. Ground truth: `spin -n1 -u200`.
#[test]
fn duplicate_label_redeclared_warns_then_runs() {
    let out = run("t.pml", "active proctype P() {\nL: skip;\nL: skip\n}\n");
    assert_eq!(
        out,
        "spin: t.pml:4, Error: label L redeclared\tsaw ''}' = 125'\n1 process created\n"
    );
}

/// W18 (plans/PENDING-WORK.md Tier 4) — a label on the FIRST element of a nested
/// `atomic`/`d_step`/`{…}` block or an `unless` operand is C's `close_seq` "placed
/// incorrectly" fatal (flow.c:162-207): a bespoke multi-line stdout block (its own
/// `(file:line)`, NO `spin: … Error:` prefix), then `alldone(1)` — no process runs. The
/// `nottop` context selects the hint pair: atomic=3, d_step=4, `{…}`=5, a bare `unless`
/// normal=2, an `unless` escape guard=1. `spin -n` prints the same block. Ground truth:
/// `spin -n1 -u200`.
#[test]
fn label_placed_incorrectly_text_matches_oracle() {
    let cases = [
        (
            "active proctype P() { atomic { L: skip; skip } }\n",
            "error: (t.pml:1) label L placed incorrectly\n=====> instead of  \"atomic { Label: statement ... }\"\n=====> always use  \"Label: atomic { statement ... }\"\n",
        ),
        (
            "active proctype P() { d_step { L: skip; skip } }\n",
            "error: (t.pml:1) label L placed incorrectly\n=====> instead of  \"d_step { Label: statement ... }\"\n=====> always use  \"Label: d_step { statement ... }\"\n",
        ),
        (
            "active proctype P() { { L: skip; skip } }\n",
            "error: (t.pml:1) label L placed incorrectly\n=====> instead of  \"{ Label: statement ... }\"\n=====> always use  \"Label: { statement ... }\"\n",
        ),
        (
            "active proctype P() { L: skip unless { skip } }\n",
            "error: (t.pml:1) label L placed incorrectly\n=====> instead of  \"Label: stmnt unless stmnt\"\n=====> always use  \"Label: { stmnt unless stmnt }\"\n",
        ),
        (
            "active proctype P() { skip unless L: skip }\n",
            "error: (t.pml:1) label L placed incorrectly\n=====> stmnt unless Label: stmnt\nsorry, cannot jump to the guard of an\nescape (it is not a unique state)\n",
        ),
        (
            "active proctype P() { { L: skip } unless { skip } }\n",
            "error: (t.pml:1) label L placed incorrectly\n=====> instead of  \"{ Label: statement ... }\"\n=====> always use  \"Label: { statement ... }\"\n",
        ),
        (
            "active proctype P() { { skip } unless { L: skip } }\n",
            "error: (t.pml:1) label L placed incorrectly\n=====> instead of  \"{ Label: statement ... }\"\n=====> always use  \"Label: { statement ... }\"\n",
        ),
    ];
    for (src, expect) in cases {
        assert_eq!(run("t.pml", src), expect, "model: {src}");
    }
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

// ===========================================================================
// Additional feature combinations (formerly sim_extra.rs).
// ===========================================================================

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

// ===========================================================================
// Scheduling / misc (formerly sim_more.rs).
// ===========================================================================

#[test]
fn active_array_instances_have_distinct_pids() {
    // The scheduler interleaves the three P instances; this is the exact order
    // (and per-pid indent) the oracle produces for seed 1.
    let out = run(
        "t.pml",
        "active [3] proctype P() { printf(\"P%d\\n\", _pid) }\n",
    );
    assert_eq!(
        out,
        "          P1\n      P0\n              P2\n3 processes created\n"
    );
}

#[test]
fn nested_atomic_in_spawned_proc_then_join() {
    let out = run(
        "t.pml",
        "byte total;\nproctype Adder(byte n) { atomic { total = total + n } }\ninit {\n  atomic { run Adder(5) };\n  (total == 5) -> printf(\"total=%d\\n\", total)\n}\n",
    );
    assert_eq!(out, "      total=5\n2 processes created\n");
}

#[test]
fn signed_and_unsigned_byte_short_printing() {
    let out = run(
        "t.pml",
        "init {\n  byte b = 255;\n  short s = -200;\n  printf(\"%d %d\\n\", b, s)\n}\n",
    );
    assert_eq!(out, "      255 -200\n1 process created\n");
}

#[test]
fn poll_is_nondestructive_then_receive_consumes() {
    let out = run(
        "t.pml",
        "chan c = [2] of { byte };\ninit {\n  c!11; c!22;\n  byte v;\n  c?<v>; printf(\"polled %d len %d\\n\", v, len(c));\n  c?v; printf(\"received %d len %d\\n\", v, len(c))\n}\n",
    );
    assert_eq!(
        out,
        "      polled 11 len 2\n      received 11 len 1\n1 process created\n"
    );
}

#[test]
fn goto_loop_with_counter() {
    let out = run(
        "t.pml",
        "init {\n  byte i = 0;\nloop:\n  if\n  :: i < 3 -> printf(\"i=%d\\n\", i); i++; goto loop\n  :: else -> skip\n  fi\n}\n",
    );
    assert_eq!(out, "      i=0\n      i=1\n      i=2\n1 process created\n");
}

#[test]
fn printm_renders_mtype_name_with_trailing_padding() {
    // `printm` prints the mtype name; the oracle pads to a fixed field width.
    let out = run(
        "t.pml",
        "mtype = { ack, nak };\ninit { printm(ack); printf(\"\\n\"); printm(nak); printf(\"\\n\") }\n",
    );
    assert_eq!(out, "      ack      \n      nak      \n1 process created\n");
}

#[test]
fn assert_over_division_and_modulo_passes_silently() {
    let out = run(
        "t.pml",
        "init {\n  int a = 10; int b = 3;\n  assert(a / b == 3);\n  assert(a % b == 1);\n  printf(\"checks ok\\n\")\n}\n",
    );
    assert_eq!(out, "      checks ok\n1 process created\n");
}

// ===========================================================================
// Review-surfaced regressions (formerly sim_review_bugs.rs).
// ===========================================================================

// R5: an inline argument that is itself a compound ref (`a.b`) used in the body
// with a further field (`x.y`) must expand to `a.b.y` — C textual substitution
// appends the suffix; the port previously dropped it.
#[test]
fn inline_arg_with_field_appends_subfield() {
    let out = run(
        "r5.pml",
        "typedef Inner { byte y };\ntypedef Outer { Inner b };\n\
         inline setit(x) { x.y = 5 }\n\
         init { Outer a; setit(a.b); printf(\"y=%d\\n\", a.b.y) }\n",
    );
    assert_eq!(out, "      y=5\n1 process created\n");
}

// Bug 3 (claimed): the review said C fatals on a rendezvous send inside `d_step`.
// In SIMULATION it does not — the handshake completes normally (the `d_step`
// `illegal()` restrictions are verifier-time and don't include rendezvous, and
// `complete_rendez` has no `D_ATOM` fatal). This pins the real behavior (oracle:
// "got 5"), so the finding does not apply to our simulator.
#[test]
fn rendezvous_inside_d_step_completes() {
    let out = run(
        "rvds.pml",
        "chan c = [0] of { byte };\n\
         active proctype rcv() { byte v; c?v -> printf(\"got %d\\n\", v) }\n\
         init { d_step { c!5 } }\n",
    );
    assert_eq!(out, "      got 5\n2 processes created\n");
}

// Bug 4: receiving a struct message into a GLOBAL struct must update the global
// fields (the receive must resolve the struct type even when it is not a local).
#[test]
fn receive_into_global_struct() {
    let out = run(
        "gstruct.pml",
        "typedef T { byte a; byte b };\nchan c = [1] of { T };\nT g;\n\
         active proctype snd() { T m; m.a = 3; m.b = 4; c!m }\n\
         init { c?g; printf(\"g.a=%d g.b=%d\\n\", g.a, g.b) }\n",
    );
    assert_eq!(out, "          g.a=3 g.b=4\n2 processes created\n");
}

// Bug 6: a struct containing an array field sent/received over a channel must
// round-trip every leaf (the array elements too), not desync the layout.
#[test]
fn struct_with_array_field_over_channel() {
    let out = run(
        "sarr.pml",
        "typedef T { byte arr[2]; byte x };\nchan c = [1] of { T };\n\
         active proctype snd() { T m; m.arr[0]=1; m.arr[1]=2; m.x=3; c!m }\n\
         init { T g; c?g; printf(\"%d %d %d\\n\", g.arr[0], g.arr[1], g.x) }\n",
    );
    assert_eq!(out, "          1 2 3\n2 processes created\n");
}

// Bug 5: a struct message with an `mtype` field must render that field by name
// in the queue dump (`[green,7]`, not `[2,7]`).
#[test]
fn struct_mtype_field_renders_in_queue_dump() {
    let out = run(
        "smt.pml",
        "mtype = { red, green };\ntypedef T { mtype col; byte n };\nchan c = [1] of { T };\n\
         active proctype P() { T m; m.col = green; m.n = 7; c!m; (false) }\n\
         init { (false) }\n",
    );
    assert_eq!(
        out,
        "      timeout\n#processes: 2\n\t\tqueue 1 (c): [green,7]\n  3:\tproc  1 \
         (:init::1) smt.pml:5 (state 1)\n  3:\tproc  0 (P:1) smt.pml:4 (state 4)\n\
         2 processes created\n"
    );
}

// W12 (plans/PENDING-WORK.md) — a send with MORE args than the channel has fields
// (`m2!3,4` on a 1-field chan) silently DROPS the extras: C's `a_snd` store loop is
// bounded by `j < q->nflds` (mesg.c:326), so only `[3]` is queued, not `[3,4]`. The
// port previously kept `[3,4]` (visible in the timeout queue dump). The "too many params
// in send" warning is `verbose&16`-only (mesg.c:350) and never printed by `-n -u`.
// Ground truth: `spin -n1 -u200`.
#[test]
fn send_too_many_args_truncates_to_field_count() {
    let out = run(
        "t.pml",
        "chan m2 = [2] of { int };\nactive proctype P() {\n\tm2!3,4;\n\tfalse\n}\n",
    );
    assert_eq!(
        out,
        "      timeout\n#processes: 1\n\t\tqueue 1 (m2): [3]\n  \
         1:\tproc  0 (P:1) t.pml:4 (state 2)\n1 process created\n"
    );
}

// W13 (plans/PENDING-WORK.md, §3.11) — a remote label ref `proc[i]@label` whose slot
// `i` holds a DIFFERENT proctype prints C's runtime diagnostic every time it is
// evaluated: a `printf` line + a `non_fatal`. C `remotevar` (sched.c:1172-1176) walks
// the live run list in slot order, and on a proctype-name mismatch prints
// `remote reference error on 'P[1]'` + `Error: refers to wrong proctype 'Q'`, then STILL
// returns that slot's `_p` (pc) — so the guard stays false and R times out. The port
// previously did a `(pid,name)`-keyed lookup that silently returned 0 (no diagnostic).
// Here `P[1]` is Q (procs are created P=0, Q=1, R=2). Ground truth: `spin -n1 -u200`.
#[test]
fn remote_ref_wrong_proctype_diagnostic() {
    let out = run(
        "t.pml",
        "active proctype P() { L1: skip }\nactive proctype Q() { L2: skip }\n\
         active proctype R() {\n\t(P[1]@L1);\n\tskip\n}\n",
    );
    let err = "spin: remote reference error on 'P[1]'\n\
               spin: t.pml:4, Error: refers to wrong proctype 'Q'\n";
    assert_eq!(
        out,
        format!(
            "{err}{err}{err}      timeout\n{err}#processes: 3\n\
             \x20 2:\tproc  2 (R:1) t.pml:4 (state 1)\n\
             \x20 2:\tproc  1 (Q:1) t.pml:2 (state 2) <valid end state>\n\
             \x20 2:\tproc  0 (P:1) t.pml:1 (state 2) <valid end state>\n\
             3 processes created\n"
        )
    );
}

// B6p1 (integration): a `const_expr` array bound like `2*3` is accepted and folds
// to the right size end-to-end (here a[5] is valid in the 6-element array).
#[test]
fn const_expr_array_bound_folds() {
    let out = run(
        "cbound.pml",
        "byte a[2*3];\ninit { a[5] = 7; printf(\"v=%d\\n\", a[5]) }\n",
    );
    assert_eq!(out, "      v=7\n1 process created\n");
}

// S1p1 (integration): inline parameter substitution reaches the `for` loop var
// AND its range bounds (previously the loop var was never substituted).
#[test]
fn inline_for_substitutes_var_and_range() {
    let out = run(
        "inlfor.pml",
        "inline loop3(v, lo, hi) { for (v : lo .. hi) { printf(\"n=%d\\n\", v) } }\n\
         init { byte i; loop3(i, 1, 3) }\n",
    );
    assert_eq!(out, "      n=1\n      n=2\n      n=3\n1 process created\n");
}

// ===========================================================================
// Struct-global dumping (Phase 5 M1 + B3 dump path). The error-state dump
// expands each struct-global leaf as `o.field = v`, with struct-array fields
// expanded per element (B3). Expected bytes captured from the oracle.
// ===========================================================================

#[test]
fn struct_global_scalar_fields_dump() {
    let out = run(
        "m1a.pml",
        "typedef I { byte a; byte b };\nI o;\nbyte g = 7;\n\
         init { o.a = 1; o.b = 9; assert(false) }\n",
    );
    assert_eq!(
        out,
        "spin: m1a.pml:4, Error: assertion violated\n\
         spin: text of failed assertion: assert(0)\n\
         #processes: 1\n\
         \t\to.a = 1\n\t\to.b = 9\n\t\tg = 7\n\
         \x20\x203:\tproc  0 (:init::1) m1a.pml:4 (state 3)\n\
         1 process created\n"
    );
}

#[test]
fn struct_global_nested_array_dump() {
    let out = run(
        "m1b.pml",
        "typedef I { byte a; byte b };\ntypedef O { I items[2]; byte tag };\nO o;\n\
         init { o.items[0].a = 1; o.items[1].b = 9; o.tag = 5; assert(false) }\n",
    );
    assert_eq!(
        out,
        "spin: m1b.pml:4, Error: assertion violated\n\
         spin: text of failed assertion: assert(0)\n\
         #processes: 1\n\
         \t\to.items[0].a = 1\n\t\to.items[0].b = 0\n\t\to.items[1].a = 0\n\
         \t\to.items[1].b = 9\n\t\to.tag = 5\n\
         \x20\x204:\tproc  0 (:init::1) m1b.pml:4 (state 4)\n\
         1 process created\n"
    );
}

// M7.5b: a struct's CHANNEL field is dumped as its QUEUE (`doq`, mesg.c:738), in-line
// in declaration order — NOT as a scalar. A nested struct-ARRAY field expands per
// element (`foo.inr[0].c`, `foo.inr[1].c`), each its own per-instance queue, and the
// queue's display name is the leaf FIELD name (`c`), not the dotted path.
#[test]
fn nested_struct_array_chan_field_dumps_as_queues() {
    let out = run(
        "simchan.pml",
        "typedef In { chan c = [2] of {byte} };\ntypedef T { In inr[2]; byte tag };\nT foo;\n\
         init { foo.inr[0].c!5; foo.inr[1].c!9; foo.tag = 3; (false) }\n",
    );
    assert_eq!(
        out,
        "      timeout\n#processes: 1\n\
         \t\tqueue 1 (c): [5]\n\t\tqueue 2 (c): [9]\n\t\tfoo.tag = 3\n\
         \x20\x203:\tproc  0 (:init::1) simchan.pml:4 (state 4)\n\
         1 process created\n"
    );
}

// M7.5b: C's `ini_struct` (structs.c:304) materializes ALL of a struct's chan fields on
// first touch, in declaration order — so a NEVER-accessed field (`b`) still gets a queue
// (dumped empty) with a declaration-order qid, unlike a lazy top-level chan.
#[test]
fn struct_chan_field_never_accessed_dumps_empty_in_decl_order() {
    let out = run(
        "s_never.pml",
        "typedef T { chan a = [2] of {byte}; chan b = [1] of {byte}; byte x };\nT foo;\n\
         init { foo.a!7; foo.x = 4; (false) }\n",
    );
    assert_eq!(
        out,
        "      timeout\n#processes: 1\n\
         \t\tqueue 1 (a): [7]\n\t\tqueue 2 (b): \n\t\tfoo.x = 4\n\
         \x20\x202:\tproc  0 (:init::1) s_never.pml:3 (state 3)\n\
         1 process created\n"
    );
}

// M7.5b (codex review): a global struct that is NEVER touched during execution still
// dumps its chan fields as (empty) queues — C's `dump_struct` calls `ini_struct` at dump
// time (structs.c:489), materializing the queues in declaration order (interleaved with
// the scalar fields). The port materializes each global struct in `dumpglobals` too.
#[test]
fn never_touched_global_struct_dumps_chan_queues_empty() {
    let out = run(
        "never_all.pml",
        "typedef In { chan c = [1] of { byte }; byte x };\ntypedef T { In inr[2] };\nT foo;\n\
         init { false }\n",
    );
    assert_eq!(
        out,
        "      timeout\n#processes: 1\n\
         \t\tqueue 1 (c): \n\t\tfoo.inr[0].x = 0\n\t\tqueue 2 (c): \n\t\tfoo.inr[1].x = 0\n\
         \x20\x200:\tproc  0 (:init::1) never_all.pml:4 (state 1)\n\
         1 process created\n"
    );
}

// ===========================================================================
// C-edge byte-exact pins (formerly sim_c_edge_extra2.rs): random-recv eval,
// provided clause, get/set_priority, large select rewrite.
// ===========================================================================

#[test]
fn random_receive_skips_to_eval_match_and_consumes_that_slot() {
    let out = run(
        "rand_eval_recv.pml",
        "chan c = [3] of { byte };\n\
         init {\n\
           c!1; c!2; c!3;\n\
           byte v;\n\
           c??eval(2);\n\
           printf(\"len=%d\\n\", len(c));\n\
           c?v; printf(\"first=%d\\n\", v);\n\
           c?v; printf(\"second=%d\\n\", v)\n\
         }\n",
    );
    assert_eq!(
        out,
        "      len=2\n      first=1\n      second=3\n1 process created\n"
    );
}

#[test]
fn provided_clause_disables_process_until_global_condition_changes() {
    let out = run(
        "provided.pml",
        "byte gate;\n\
         active proctype P() provided (gate == 1) { printf(\"P ran gate=%d\\n\", gate) }\n\
         init { gate = 1 }\n",
    );
    assert_eq!(out, "      P ran gate=1\n2 processes created\n");
}

#[test]
fn get_and_set_priority_report_oracle_diagnostic() {
    let out = run(
        "priority.pml",
        "active proctype P() priority 3 {\n\
           printf(\"before=%d\\n\", get_priority(_pid));\n\
           set_priority(_pid, 5);\n\
           printf(\"after=%d\\n\", get_priority(_pid))\n\
         }\n",
    );
    assert_eq!(
        out,
        "      before=3\n  2: setting priority of proc 0 (P) to 5\n      after=5\n1 process created\n"
    );
}

#[test]
fn large_integer_select_uses_do_loop_rewrite() {
    let out = run(
        "select33.pml",
        "init {\n\
           byte n;\n\
           select (n : 1 .. 33);\n\
           printf(\"n=%d\\n\", n)\n\
         }\n",
    );
    assert_eq!(out, "      n=11\n1 process created\n");
}

// `if_seq` else-move (flow.c:405): an `else` declared before other options is still the
// fallback — with g==1 the (g==1) option is taken, not the earlier `else`.
#[test]
fn else_declared_first_is_still_fallback() {
    let out = run(
        "t.pml",
        "byte g = 1;\ninit { if :: else -> printf(\"else\\n\") :: (g==1) -> printf(\"g\\n\") fi }\n",
    );
    assert_eq!(out, "      g\n1 process created\n");
}

// Sim: a struct-typed channel message (`chan c = [N] of { M }`). Both the whole-struct
// form (`c!s; c?r`) and the explicit-field form (`c!s.a,s.b; c?r.a,r.b`) round-trip: the
// send/recv args are flattened by ARG type against the channel's expanded leaf slots
// (mirroring C's structexp), so a scalar field binds to one slot and a whole struct spans
// its leaves. (Regression guard: recv_layout/build_message must not size args by the
// channel FIELD type, which mis-mapped the explicit-field form.)
#[test]
fn struct_message_whole_and_fields_roundtrip() {
    let whole = run(
        "t.pml",
        "typedef M { byte a; short b };\nchan c = [2] of { M };\nM s; M r;\ninit { s.a = 7; s.b = 9; c!s; c?r; printf(\"r=%d,%d\\n\", r.a, r.b) }\n",
    );
    assert_eq!(whole, "      r=7,9\n1 process created\n");
    let fields = run(
        "t.pml",
        "typedef M { byte a; short b };\nchan c = [2] of { M };\nM s; M r;\ninit { s.a = 7; s.b = 9; c!s.a,s.b; c?r.a,r.b; printf(\"r=%d,%d\\n\", r.a, r.b) }\n",
    );
    assert_eq!(fields, "      r=7,9\n1 process created\n");
}

// Sim: a whole-struct message with a NESTED struct field round-trips through all leaves.
#[test]
fn struct_message_nested_roundtrip() {
    let out = run(
        "t.pml",
        "typedef Inner { byte p; short q };\ntypedef M { Inner i; byte z };\nchan c = [2] of { M };\nM s; M r;\ninit { s.i.p=1; s.i.q=2; s.z=3; c!s; c?r; printf(\"%d,%d,%d\\n\", r.i.p, r.i.q, r.z) }\n",
    );
    assert_eq!(out, "      1,2,3\n1 process created\n");
}

// ===========================================================================
// M6.1: `enabled(pid)` / `pc_value(pid)` outside a never claim (FOUND_DIVERGENCES2).
// C returns the LIVE value and prints a one-time parse-time warning as the node is
// built (main.c:1409). Every golden below is byte-exact from `spin -n1 -u200`.
// ===========================================================================

// `enabled(p)` of a just-created worker (`skip`) is 1: `skip` merges to the `-end-`
// terminal, and C's `Enabled0('@')` returns `pid == nproc-nstop-1` (run.c:641) — W
// is the highest live pid. The warning precedes the sim output.
#[test]
fn enabled_outside_claim_live_value() {
    let out = run(
        "m.pml",
        "proctype W() { skip }\ninit { int p; p = run W(); printf(\"en=%d\\n\", enabled(p)) }\n",
    );
    assert_eq!(
        out,
        "spin: Warning, using enabled() outside never claim\n      en=1\n2 processes created\n"
    );
}

// `pc_value(p)` is the seqno (control state) of the worker's current element (2).
#[test]
fn pc_value_outside_claim_live_value() {
    let out = run(
        "m.pml",
        "proctype W() { skip }\ninit { int p; p = run W(); printf(\"pc=%d\\n\", pc_value(p)) }\n",
    );
    assert_eq!(
        out,
        "spin: Warning, using pc_value() outside never claim\n      pc=2\n2 processes created\n"
    );
}

// Both features present: the warning fires ONCE, naming whichever the parser reduces
// first (ENABLED=268 and PC_VAL=272 share bit 0x100, so `warn_nn` suppresses the
// second — main.c:1409). `enabled(p)` left of `pc_value(p)` → the warning says
// `enabled()`.
#[test]
fn enabled_pcvalue_single_warning_enabled_first() {
    let out = run(
        "m.pml",
        "proctype W() { skip }\ninit { int p; p = run W(); printf(\"e=%d,pc=%d\\n\", enabled(p), pc_value(p)) }\n",
    );
    assert_eq!(
        out,
        "spin: Warning, using enabled() outside never claim\n      e=1,pc=2\n2 processes created\n"
    );
}

// C reduces bottom-up: in `enabled(pc_value(p))` the INNER `pc_value` reduces first,
// so the single warning names `pc_value()` (the post-order reduction-order scan).
#[test]
fn enabled_pcvalue_nested_warns_inner() {
    let out = run(
        "m.pml",
        "proctype W() { skip }\ninit { int p; p = run W(); printf(\"v=%d\\n\", enabled(pc_value(p))) }\n",
    );
    assert_eq!(
        out,
        "spin: Warning, using pc_value() outside never claim\n      v=0\n2 processes created\n"
    );
}

// `enabled()` used ONLY inside a never claim is the intended context: no warning
// (and, in random simulation, the claim is not run).
#[test]
fn enabled_inside_claim_no_warning() {
    let out = run(
        "m.pml",
        "bit x;\nproctype W() { skip }\nnever { do :: enabled(0) -> break :: else od }\ninit { run W() }\n",
    );
    assert_eq!(
        out,
        "warning: never claim not used in random simulation\n2 processes created\n"
    );
}

// A blocked worker (`g==1` never true) is not enabled: `enabled(p)=0`, and
// `pc_value(p)` is its parked guard's seqno (1). The full dump also pins the
// terminal-vs-live distinction.
#[test]
fn enabled_blocked_target_is_zero() {
    let out = run(
        "m.pml",
        "bit g;\nproctype W() { g==1; skip }\ninit { int p; p = run W(); printf(\"en=%d,pc=%d\\n\", enabled(p), pc_value(p)) }\n",
    );
    assert_eq!(
        out,
        "spin: Warning, using enabled() outside never claim\n      en=0,pc=1\n      timeout\n\
         #processes: 2\n\t\tg = 0\n  2:\tproc  1 (W:1) m.pml:2 (state 1)\n  \
         2:\tproc  0 (:init::1) m.pml:3 (state 3) <valid end state>\n2 processes created\n"
    );
}

// `enabled(_pid)` (the caller's own pid) is a C `fatal()` (run.c:681): the warning,
// then `spin: file:line, Error: used: enabled(pid=thisproc) [name]`, and nothing
// else — the enclosing `printf` never prints its line, and there is no end-of-run
// dump (C `alldone(1)`).
#[test]
fn enabled_thisproc_is_fatal() {
    let out = run(
        "m.pml",
        "active proctype W() { skip }\ninit { printf(\"x=%d\\n\", enabled(_pid)) }\n",
    );
    assert_eq!(
        out,
        "spin: Warning, using enabled() outside never claim\n\
         spin: m.pml:2, Error: used: enabled(pid=thisproc) [:init:]\n"
    );
}

// M6 review finding 1: `enabled()`/`pc_value()` inside a declaration's scalar
// initializer (`int x = pc_value(0)`) is a parse-time occurrence too — it reduces
// via `ivar : vardcl ASGN expr` (spin.y:460) before a later statement, so it wins
// the single warning. Here `pc_value` in the initializer names the warning even
// though a later `enabled(0)` (its own pid → thisproc fatal) follows.
#[test]
fn decl_scalar_initializer_wins_the_warning() {
    let out = run(
        "m.pml",
        "init { int x = pc_value(0); printf(\"e=%d\\n\", enabled(0)) }\n",
    );
    assert_eq!(
        out,
        "spin: Warning, using pc_value() outside never claim\n\
         spin: m.pml:1, Error: used: enabled(pid=thisproc) [:init:]\n"
    );
}

// M6 review finding 2: `pc_value()` in an INITIAL process's local initializer sees
// the run list AS OF that process's creation — C's `runnable` (sched.c:74) runs
// `setlocals` before linking the proc into `run_lst`, so the proc is not yet
// visible. For the sole active `P` (pid 0), `pc_value(0)` at its own init walks an
// empty run list → 0 (not P's live pc). The warning still fires.
#[test]
fn pc_value_in_initial_proc_initializer_sees_creation_time_run_list() {
    let out = run(
        "m.pml",
        "active proctype P() { int x = pc_value(0); printf(\"x=%d\\n\", x) }\n",
    );
    assert_eq!(
        out,
        "spin: Warning, using pc_value() outside never claim\n      x=0\n1 process created\n"
    );
}

// ===========================================================================
// M6.2 / §3.17: an initialized `chan` decl placed anywhere but the start of a
// proctype draws a per-decl parse-time warning (C spin.y:490, gated by
// `initialization_ok`). Goldens byte-exact from `spin -n1 -u200` (note the
// trailing space after "proctype" — C's PART2 macro). C's `disambiguate` scope-
// prefixes block-local names only after this warning fires, so it prints the
// source name (`c`), which the port recovers by stripping the parser's prefix.
// ===========================================================================

// A chan decl inside a nested `atomic` block is not at proctype start → warns.
#[test]
fn nested_initialized_chan_decl_warns() {
    let out = run(
        "m.pml",
        "init { atomic { chan c = [1] of { byte }; c!5; byte v; c?v; printf(\"v=%d\\n\", v) } }\n",
    );
    assert_eq!(
        out,
        "spin: m.pml:1, Error: place initialized chan decl of 'c' at start of proctype \n      v=5\n1 process created\n"
    );
}

// A chan decl after a statement at proctype top level is also not at the start
// (`initialization_ok` cleared by the first statement, spin.y:572) → warns.
#[test]
fn initialized_chan_decl_after_stmt_warns() {
    let out = run(
        "m.pml",
        "proctype P() { skip; chan c = [1] of { byte }; c!1 }\ninit { run P() }\n",
    );
    assert_eq!(
        out,
        "spin: m.pml:1, Error: place initialized chan decl of 'c' at start of proctype \n2 processes created\n"
    );
}

// Two nested chan decls → one warning each, in source order.
#[test]
fn two_nested_initialized_chan_decls_warn_each() {
    let out = run(
        "m.pml",
        "init { atomic { chan c = [1] of { byte }; chan d = [1] of { byte }; c!1; d!1 } }\n",
    );
    assert_eq!(
        out,
        "spin: m.pml:1, Error: place initialized chan decl of 'c' at start of proctype \n\
         spin: m.pml:1, Error: place initialized chan decl of 'd' at start of proctype \n\
         1 process created\n"
    );
}

// A chan decl AT proctype start (`initialization_ok` true) does not warn.
#[test]
fn initialized_chan_decl_at_start_no_warning() {
    let out = run(
        "m.pml",
        "proctype P() { chan c = [1] of { byte }; c!1 }\ninit { run P() }\n",
    );
    assert_eq!(out, "2 processes created\n");
}

// ===========================================================================
// M6.x / FOUND_DIVERGENCES D1 & D2: printf byte/width fidelity.
// ===========================================================================

// D2: `%x`/`%o`/`%u` of a negative int use a 32-bit `unsigned` view (C `int` is
// 32-bit), so `-14` prints `fffffff2` / `37777777762` / `4294967282` — not a
// 64-bit-wide form. Golden byte-exact from `spin -n1 -u200`.
#[test]
fn printf_hex_octal_of_negative_is_32_bit() {
    let out = run(
        "m.pml",
        "init { int v = -14; printf(\"x=%x o=%o u=%u d=%d\\n\", v, v, v, v) }\n",
    );
    assert_eq!(
        out,
        "      x=fffffff2 o=37777777762 u=4294967282 d=-14\n1 process created\n"
    );
}

// D1: `printf("%c", v)` for `v >= 128` writes the single raw byte `v` (C
// `putchar`), NOT its 2-byte UTF-8 encoding. Uses the byte-faithful
// `simulate_bytes` API; the `String` `simulate` wrapper cannot represent a lone
// 0x80..=0xFF byte. Golden bytes verified against `spin -n1 -u200`.
#[test]
fn printf_char_ge_128_is_raw_byte() {
    let prog = spin_parser::parse_program("init { printf(\"%c\\n\", 200) }\n").expect("parse");
    let out = spin_sim::simulate_bytes(&prog, 1, 200, "m.pml");
    // 6-space indent, then the single byte 0xC8 (200), newline, then the summary.
    let mut expected: Vec<u8> = b"      ".to_vec();
    expected.push(0xC8);
    expected.extend_from_slice(b"\n1 process created\n");
    assert_eq!(out, expected);
}

// D1 corner: `%c` whose low byte is 0 (e.g. 256, or 0) emits NOTHING — C's
// `sprintf(lbuf, "%c", j)` yields an empty C string (NUL terminator), so
// `strcat` appends nothing, while the REST of the format still follows
// (run.c:556/575). `"a%cb\n"` with 256 → `ab\n`, not `a\0b\n`.
#[test]
fn printf_char_zero_low_byte_is_dropped() {
    let prog = spin_parser::parse_program("init { printf(\"a%cb\\n\", 256) }\n").expect("parse");
    let out = spin_sim::simulate_bytes(&prog, 1, 200, "m.pml");
    assert_eq!(out, b"      ab\n1 process created\n");
}

// ---- T5.2: -m message loss (simulator) ------------------------------------
// A send to a FULL async channel drops the message under `-m` instead of blocking
// (`a_snd` returns `m_loss` before the enqueue loop, mesg.c:310-316). Byte-exact vs
// `spin -n1 -u200 -m` (live oracle; skips if absent). Default `simulate_bytes`
// (m_loss=false) is unchanged and covered by the corpus/multi-seed gates.
#[test]
fn message_loss_drop_in_sim() {
    use std::path::Path;
    use std::process::Command;
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);

    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("repo root")
        .to_path_buf();
    let oracle = root.join("Src/spin");
    if !oracle.exists() {
        eprintln!("message_loss_drop_in_sim: SKIPPED (no Src/spin oracle)");
        return;
    }
    let cases = [
        // Full [1] async chan: c!2/c!3 drop under -m (without -m they block/timeout).
        "chan c = [1] of { byte };\n\
         active proctype S() { c!1; c!2; c!3; printf(\"done\\n\") }\n\
         active proctype R() { byte x; c?x; printf(\"got %d\\n\", x) }\n",
        // Multi-field send dropping (the whole message is dropped, not padded).
        "chan c = [1] of { byte, int };\n\
         active proctype S() { c!1, 2; c!3, 4; printf(\"ok\\n\") }\n\
         active proctype R() { byte x; int y; c?x, y }\n",
        // A rendezvous [0] chan is unaffected by -m (only full async queues drop).
        "chan c = [0] of { byte };\n\
         active proctype S() { c!1; printf(\"s\\n\") }\n\
         active proctype R() { byte x; c?x; printf(\"r %d\\n\", x) }\n",
        // An `xs` tag under -m prints the sym.c:354 warning first (before any sim output).
        "chan c = [1] of { byte };\n\
         active proctype S() { xs c; c!1; c!2; printf(\"done\\n\") }\n\
         active proctype R() { byte x; c?x }\n",
    ];
    for (i, src) in cases.iter().enumerate() {
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("spinrs-mlsim-{}-{seq}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let model = dir.join("m.pml");
        std::fs::write(&model, src).unwrap();
        let abs = std::fs::canonicalize(&model).unwrap();

        let out = Command::new(&oracle)
            .arg("-n1")
            .arg("-u200")
            .arg("-m")
            .arg(&abs)
            .output()
            .expect("run oracle");
        let prog = spin_parser::parse_program(src).expect("parse");
        let port = spin_sim::simulate_with_opts(
            &prog,
            1,
            200,
            &abs.to_string_lossy(),
            &spin_sim::SimOpts {
                m_loss: true,
                ..Default::default()
            },
        );
        assert_eq!(
            String::from_utf8_lossy(&port),
            String::from_utf8_lossy(&out.stdout),
            "case {i}: sim -m differs from oracle\nsrc:\n{src}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

// ===========================================================================
// C3 — `d_step` boundary jumps, and where each fatal lands in the output.
// Ground truth: `spin -p -n1 <model>` for the ordering cases (the `creates proc`
// block only appears under `-p`), `spin -n1` for the rest.
// ===========================================================================

/// `Rjumpslocal` (flow.c:216, via `close_seq(4)`) is raised while the `d_step` body is
/// still being reduced, so it precedes every process announcement.
#[test]
fn dstep_nonlocal_jump_fatal() {
    let out = run(
        "t.pml",
        "active proctype P(){ d_step { goto L; skip }; L: skip }\n",
    );
    assert_eq!(
        out,
        "spin: t.pml:1, Error: non_local jump in d_step sequence\n"
    );
}

/// `cross_dsteps` for a jump in the `d_step`'s LAST element, which `Rjumpslocal`'s
/// `f != stop` walk deliberately skips. In a simulation this surfaces from the
/// post-parse `ana_src` sweep (main.c:1193).
#[test]
fn dstep_cross_jump_fatal() {
    let out = run(
        "t.pml",
        "active proctype P(){ d_step { skip; goto L }; L: skip }\n",
    );
    assert_eq!(out, "spin: t.pml:1, Error: jump into d_step sequence\n");
}

/// A `goto` that OPENS a `{…}` nested in a `d_step` is missed by both parse-time
/// mechanisms AND by `ana_src` (nothing ever hunts onto a sequence's first element), so
/// only `eval_sub`'s own `cross_dsteps` (run.c:76) catches it — when the step executes.
/// `spin -a` accepts this same model and writes a full verifier.
#[test]
fn dstep_cross_jump_opening_block_fatal() {
    let out = run(
        "t.pml",
        "active proctype P(){ d_step { { goto L; skip }; skip }; L: skip }\n",
    );
    assert_eq!(out, "spin: t.pml:1, Error: jump into d_step sequence\n");
}

/// `unrem_Seq` (flow.c:61) resets to -1 instead of restoring the enclosing `d_step`, so
/// the outer step's tail is OUTSIDE any scope and may jump out freely. Accepted by the
/// oracle: the model runs to completion.
#[test]
fn dstep_tail_after_nested_dstep_runs() {
    let out = run(
        "t.pml",
        "active proctype P(){ d_step { skip; d_step { skip }; goto L }; L: skip }\n",
    );
    assert_eq!(out, "1 process created\n");
}

// ===========================================================================
// `for_index` (flow.c:965) in the simulator. The generator lowers a STRUCT-index
// for-in pre-flow (`forsel`), but the simulator builds its flow from the un-lowered
// program, so both of C's branches run here. Ground truth: `spin -n1 -u200`.
// ===========================================================================

/// The source is a struct's array FIELD: an array range over that field's bound. The port
/// used to look only the BASE name up in a whole-program array map, miss it, and fall
/// through to the channel-rotation branch.
#[test]
fn for_in_struct_array_field_iterates() {
    let out = run(
        "t.pml",
        "typedef T{byte a[2]};\nactive proctype P(){ T s; byte i; s.a[0]=7; s.a[1]=9; for (i in s.a) { printf(\"%d\\n\", s.a[i]) } }\n",
    );
    assert_eq!(out, "      7\n      9\n1 process created\n");
}

/// A non-array source is `bad arrayname` — C resolves the leaf and REQUIRES an array,
/// with no channel fallback (so `for (i in c)` over a channel is a fatal too).
#[test]
fn for_in_non_array_source_fatal() {
    let out = run(
        "t.pml",
        "active proctype P(){ byte b; byte i; for (i in b) { skip } }\n",
    );
    assert_eq!(out, "spin: t.pml:1, Error: bad arrayname b\n");
}

/// A BARE struct source has no leaf at all (C's `leaf = leaf->lft` is null, flow.c:1032).
#[test]
fn for_in_bare_struct_source_fatal() {
    let out = run(
        "t.pml",
        "typedef T{byte a[2]};\nactive proctype P(){ T s; byte i; for (i in s) { skip } }\n",
    );
    assert_eq!(out, "spin: t.pml:2, Error: unexpected type of for-loop\n");
}
