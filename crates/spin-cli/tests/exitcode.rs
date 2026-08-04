//! `spin`'s SIMULATION exit status. C ends the simulation path with `alldone(nr_errs)`
//! (`Src/main.c:1196`), and `nr_errs` counts `non_fatal` calls (`main.c:1256`) — so the
//! status is a COUNT, not a boolean. Two paths never reach that line and pin it at 1
//! instead: a violated assertion leaves through `wrapup(1)` -> `alldone(1)`
//! (`run.c:469`, `sched.c:368`), and a `fatal()` through `alldone(1)` (`main.c:1273`).
//!
//! The port used to return `ExitCode::SUCCESS` unconditionally, so EVERY simulation —
//! including one reporting a violated assertion — exited 0 with byte-identical stdout.
//! Each expectation below was captured from the 6.5.2 oracle.

use assert_cmd::Command;

fn spin() -> Command {
    Command::cargo_bin("spin").unwrap()
}

/// Write `src` to a fresh temp dir and run `spin <args> <model>` there.
fn run(src: &str, args: &[&str]) -> std::process::Output {
    let dir = std::env::temp_dir().join(format!(
        "spin-exitcode-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let model = dir.join("m.pml");
    std::fs::write(&model, src).unwrap();
    let mut c = spin();
    c.current_dir(&dir);
    for a in args {
        c.arg(a);
    }
    c.arg(&model).output().unwrap()
}
static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn code(o: &std::process::Output) -> i32 {
    o.status.code().unwrap()
}

/// A clean run exits 0; `nr_errs` is 0.
#[test]
fn clean_run_exits_zero() {
    assert_eq!(
        code(&run(
            "active proctype P() { byte x; x = 1 }\n",
            &["-n1", "-u20"]
        )),
        0
    );
    // The depth limit is not an error either.
    assert_eq!(
        code(&run(
            "active proctype P() { byte x; do :: x = 1 od }\n",
            &["-n1", "-u5"]
        )),
        0
    );
}

/// `nr_errs` really is a COUNT: N out-of-range assignments (`vars.c:192`, a `non_fatal`)
/// and no assertion exit N. This is the property a boolean "did anything go wrong" model
/// gets wrong.
#[test]
fn non_fatal_count_is_the_exit_status() {
    let one = "byte b;\nactive proctype P() { b = 300 }\n";
    let two = "byte b;\nactive proctype P() { b = 300; b = 400 }\n";
    let three = "byte b;\nactive proctype P() { b = 300; b = 400; b = 500 }\n";
    assert_eq!(code(&run(one, &["-n1", "-u50"])), 1);
    assert_eq!(code(&run(two, &["-n1", "-u50"])), 2);
    assert_eq!(code(&run(three, &["-n1", "-u50"])), 3);
}

/// A violated assertion goes through `wrapup(1)`, which pins the status at 1 no matter
/// how many `non_fatal`s preceded it — and the run stops, so a second assertion never
/// fires.
#[test]
fn assertion_pins_the_status_at_one() {
    assert_eq!(
        code(&run(
            "byte b;\nactive proctype P() { assert(b == 99) }\n",
            &["-n1", "-u50"]
        )),
        1
    );
    assert_eq!(
        code(&run(
            "byte b;\nactive proctype P() { assert(b == 99); assert(b == 98) }\n",
            &["-n1", "-u50"]
        )),
        1
    );
    // Three truncations THEN an assertion: 3 `non_fatal`s, but `wrapup(1)` wins.
    assert_eq!(
        code(&run(
            "byte b;\nactive proctype P() { b = 300; b = 400; b = 500; assert(b == 99) }\n",
            &["-n1", "-u50"]
        )),
        1
    );
}

/// A parse-time `non_fatal` counts too — except the `else` + i/o warning, where
/// `flow.c:436` does `nr_errs--` immediately after, so it prints but does not affect the
/// status. That asymmetry is the reason the port tracks a per-diagnostic `counts` flag
/// rather than counting rendered lines.
#[test]
fn parse_diagnostics_count_except_the_else_io_one() {
    let else_io = "chan c = [1] of {byte};\nbyte x;\n\
                   active proctype P() { if :: c?x :: else -> skip fi }\n";
    let o = run(else_io, &["-n1", "-u20"]);
    assert_eq!(code(&o), 0, "flow.c:436 decrements this one back to zero");
    assert!(String::from_utf8_lossy(&o.stdout).contains("dubious use of 'else'"));

    let side_effects = "int x;\nc_code { int cx; };\n\
                        active proctype P() { c_expr { cx++ } -> x = 1 }\n";
    let o = run(side_effects, &["-n1", "-u20"]);
    assert_eq!(code(&o), 1);
    assert!(String::from_utf8_lossy(&o.stdout).contains("has side-effects"));
}

/// A `fatal()` inside `eval` (`run.c:381`) prints the `spin: <file>:<line>, Error: <msg>`
/// line and exits 1 with NO end-of-run wrapup dump.
#[test]
fn eval_fatal_exits_one_without_wrapup() {
    let o = run(
        "byte b, z;\nactive proctype P() { b = 5 / z }\n",
        &["-n1", "-u20"],
    );
    assert_eq!(code(&o), 1);
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains(", Error: division by zero"), "got {out:?}");
    assert!(
        !out.contains("processes created"),
        "wrapup must be suppressed"
    );
}

/// A flow-build fatal (undefined-label `goto`) also exits 1.
#[test]
fn flow_fatal_exits_one() {
    assert_eq!(
        code(&run(
            "active proctype P() { goto nowhere }\n",
            &["-n1", "-u20"]
        )),
        1
    );
}

/// A `-t` replay with no trail file: C prints the line and calls `alldone(1)`
/// (`guided.c:181`) — a plain `printf`, so `nr_errs` is untouched and the 1 comes from
/// `alldone`'s argument. (Codex adversarial review #8.)
#[test]
fn missing_trail_file_exits_one() {
    let o = run("init { skip }\n", &["-t"]);
    assert_eq!(code(&o), 1);
    assert_eq!(
        String::from_utf8_lossy(&o.stdout),
        "spin: cannot find trail file\n"
    );
}

/// The initialized-chan-placement error is a `non_fatal` (`spin.y:487`), so it counts
/// toward `nr_errs` — unlike the `enabled()`/`pc_value()`-outside-a-claim notices beside
/// it, which are plain `printf`s (`main.c:1409-1411`). (Codex adversarial review #9.)
#[test]
fn misplaced_chan_init_counts_toward_the_status() {
    let o = run(
        "active proctype P(){ skip; chan c=[1] of {byte}; c!1 }\n",
        &["-n1", "-u20"],
    );
    assert_eq!(code(&o), 1);
    assert!(String::from_utf8_lossy(&o.stdout).contains("place initialized chan decl"));
}

/// `-a` generation is unaffected: a clean model still exits 0.
#[test]
fn generation_exit_code_unchanged() {
    assert_eq!(
        code(&run("active proctype P() { byte x; x = 1 }\n", &["-a"])),
        0
    );
}
