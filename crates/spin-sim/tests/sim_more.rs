//! Further oracle-anchored simulator integration tests (a second batch beyond
//! `sim_extra.rs`). Each case runs through `spin_sim::simulate` (seed 1, `-u200`)
//! and asserts exact stdout captured from the C oracle (`spin -n1 -u200`). These
//! cover process scheduling order under `active [n]`, `_pid` per instance,
//! nested `atomic` in a spawned proctype joined on a flag, `printm`, non-
//! destructive poll then receive (length bookkeeping), a `goto` loop with a
//! counter, and `assert` over division/modulo.

fn run(fname: &str, src: &str) -> String {
    let prog = spin_parser::parse_program(src).expect("parse");
    spin_sim::simulate(&prog, 1, 200, fname)
}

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
