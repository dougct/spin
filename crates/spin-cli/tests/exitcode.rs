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

/// `-d` (dumptab) returns into the SAME `alldone(nr_errs)` as the simulator and `-a`
/// (`sched.c:630` -> `main.c:1196`), so a counted parse-time `non_fatal` is its exit
/// status too. The port hard-coded `SUCCESS`, so `spin -d` printed C's diagnostic and
/// exited 0 on every model. Both directions, and the count really is a count.
/// Ground truth, all three from the 6.5.2 oracle: 0, 1, 1.
#[test]
fn dumptab_exits_with_nr_errs() {
    // no diagnostic at all
    assert_eq!(code(&run("active proctype P() { skip }\n", &["-d"])), 0);
    // one counted `non_fatal` (`c_expr` side-effects, spinlex.c:1056)
    let o = run(
        "int x;\nc_code { int cx; };\nactive proctype P() { c_expr { cx++ } -> x = 1 }\n",
        &["-d"],
    );
    assert_eq!(code(&o), 1);
    assert!(String::from_utf8_lossy(&o.stdout).contains("has side-effects"));
    // the `else` + i/o warning is the one that is decremented back (flow.c:436), so `-d`
    // prints it and still exits 0 — the negative direction that stops this becoming
    // "any diagnostic means 1".
    let o = run(
        "chan c = [1] of {byte};\nbyte x;\n\
         active proctype P() { if :: c?x :: else -> skip fi }\n",
        &["-d"],
    );
    assert_eq!(code(&o), 0);
    assert!(String::from_utf8_lossy(&o.stdout).contains("dubious use of 'else'"));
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

// ===========================================================================
// The GENERATION path shares that `alldone(nr_errs)` (`sched()` returns straight after
// `gensrc()`, sched.c:653), so `spin -a` exits with the same count — and a model can
// draw a diagnostic while still writing all six pan.*. Captured from the 6.5.2 oracle.
// ===========================================================================

/// `label X redeclared` is `set_lab`'s `non_fatal` (flow.c:619). The oracle prints it,
/// writes the verifier anyway, and exits 1.
#[test]
fn generate_label_redeclared_exits_one() {
    let o = run("active proctype P(){X: skip; X: skip}\n", &["-a"]);
    assert_eq!(code(&o), 1);
    assert!(
        String::from_utf8_lossy(&o.stdout).contains("label X redeclared"),
        "stdout: {}",
        String::from_utf8_lossy(&o.stdout)
    );
}

/// A clean model still exits 0 with `-a`.
#[test]
fn generate_clean_exits_zero() {
    assert_eq!(code(&run("active proctype P(){ skip }\n", &["-a"])), 0);
}

/// `close_seq(6)`'s label-on-option block is a plain `printf`, not a `non_fatal`, so it
/// prints without touching `nr_errs` — the oracle exits 0.
#[test]
fn generate_label_on_option_exits_zero() {
    let o = run("active proctype P(){if :: L: skip :: skip fi}\n", &["-a"]);
    assert_eq!(code(&o), 0);
    assert!(String::from_utf8_lossy(&o.stdout).contains("placed incorrectly"));
}

/// The model path is recorded VERBATIM, exactly as given on the command line — C's
/// `Fname` is whatever cpp echoed into its `#` line marker, with no normalization. It
/// reaches pan.c's `S_F_MAP`, every `// STATE` comment in pan.m, and the simulator's
/// `file:line (state N)` lines, so absolutizing it diverged on every relative invocation
/// (which no gate lane used — they all pass absolute paths).
#[test]
fn relative_model_path_is_kept_verbatim() {
    let dir = std::env::temp_dir().join(format!(
        "spin-relpath-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("m.pml"), "active proctype P(){ skip }\n").unwrap();

    let out = spin()
        .current_dir(&dir)
        .args(["-a", "m.pml"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let pan_c = std::fs::read_to_string(dir.join("pan.c")).unwrap();
    assert!(
        pan_c.contains("{ \"m.pml\", "),
        "pan.c S_F_MAP should name the path as given, got:\n{}",
        pan_c
            .lines()
            .filter(|l| l.contains(".pml"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(
        !pan_c.contains(dir.to_str().unwrap()),
        "pan.c must not absolutize the model path"
    );

    let sim = spin()
        .current_dir(&dir)
        .args(["-p", "-n1", "m.pml"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&sim.stdout);
    assert!(text.contains("m.pml:1 (state 1)"), "sim trace: {text}");
    assert!(!text.contains(dir.to_str().unwrap()), "sim trace: {text}");
}

/// Codex review #4 — the `strtol` out-of-range warning inside an `ltl {}` body must print
/// ONCE. C scans the body once from `lex()` (spinlex.c:1578); the port raw-captures it and
/// re-parses on demand at 8 downstream sites, so it used to print 8 identical copies. The
/// warning is on stderr and the model is rejected (see the stagek `ltl_reject` probes).
#[test]
fn ltl_out_of_range_warns_once() {
    let o = run(
        "byte x;\nltl p { x < 99999999999999999999 }\ninit { skip }\n",
        &["-a"],
    );
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(
        err.matches("value out of range").count(),
        1,
        "stderr: {err}"
    );
    assert_eq!(code(&o), 1);
}

// ===========================================================================
// `-run` / `-search` — `alldone`'s compile-and-run driver (main.c:344-542).
// Each of these shells out to gcc, so they cost a second or two; they skip when
// gcc is absent rather than failing.
// ===========================================================================

fn have_gcc() -> bool {
    std::process::Command::new("gcc")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

/// `-run` compiles `pan.c`, runs `./pan`, and deletes the six generated sources — leaving
/// only the `pan` binary (and a `.trail` if the search found an error). Ground truth:
/// the 6.5.2 oracle's own `-run` on the same model.
#[test]
fn run_compiles_and_executes_the_verifier() {
    if !have_gcc() {
        eprintln!("skipping: no gcc");
        return;
    }
    let o = run(
        "active proctype P(){ byte x; x=1; assert(x==1) }\n",
        &["-run"],
    );
    let out = String::from_utf8_lossy(&o.stdout);
    assert_eq!(code(&o), 0, "stdout: {out}");
    assert!(out.contains("Full statespace search for:"), "stdout: {out}");
    assert!(out.contains("errors: 0"), "stdout: {out}");
}

/// `final_fiddle` (main.c:147-156): with no search mode named and no `accept…` label, the
/// verifier is compiled `-DSAFETY`, which pan reports as a disabled cycle check.
#[test]
fn run_without_accept_compiles_safety() {
    if !have_gcc() {
        eprintln!("skipping: no gcc");
        return;
    }
    let o = run("active proctype P(){ byte x; x=1 }\n", &["-run"]);
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(
        out.contains("cycle checks       \t- (disabled by -DSAFETY)"),
        "stdout: {out}"
    );
}

/// ...and WITH an `accept…` label it adds `-a` to the runtime flags instead, so pan runs
/// an acceptance-cycle search.
#[test]
fn run_with_accept_label_adds_dash_a() {
    if !have_gcc() {
        eprintln!("skipping: no gcc");
        return;
    }
    let o = run(
        "active proctype P(){ byte x; accept_here: x=1 }\n",
        &["-run"],
    );
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("acceptance   cycles \t+"), "stdout: {out}");
}

/// `pats[]` (main.c:780-803) maps a forwarded RUNTIME flag onto a COMPILE-time define:
/// `-bfs` becomes `-DBFS`, which pan reports as a breadth-first search.
#[test]
fn run_bfs_maps_to_compile_time_define() {
    if !have_gcc() {
        eprintln!("skipping: no gcc");
        return;
    }
    let o = run("active proctype P(){ byte x; x=1 }\n", &["-run", "-bfs"]);
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("+ Breadth-First Search"), "stdout: {out}");
}

/// The iterative-search-refinement loop (main.c:494-534) is NOT ported, and a silently
/// single run would be a wrong answer rather than a missing one.
#[test]
fn run_swarm_is_refused() {
    let o = run("active proctype P(){ skip }\n", &["-run", "-swarm"]);
    assert_eq!(code(&o), 1);
    assert!(String::from_utf8_lossy(&o.stderr).contains("not supported"));
}
