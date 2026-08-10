//! ROADMAP Phase 6 — the CLI argument parser (`crates/spin-cli/src/main.rs`).
//!
//! Regression locks for 6.1 (`atoi` semantics) and 6.2 (`verbose +=`). Each one FAILED
//! before its step landed; the doc comment on every test names the `Src/*.c` line the
//! behaviour comes from and the measured oracle output it was written against.
//!
//! These are self-contained (no oracle binary, no corpus): the oracle numbers are baked
//! in as literals, captured from `tools/oracle/spin-oracle` (Spin 6.5.2) in a fresh
//! scratch directory. The live differential is `tools/fuzz`'s `surface` lane plus the
//! corpus sweep in `run-tests.sh`.

use assert_cmd::Command;
use predicates::prelude::*;

fn spin() -> Command {
    Command::cargo_bin("spin").unwrap()
}

static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn tempdir() -> std::path::PathBuf {
    let base = std::env::temp_dir().join(format!(
        "spin-p6cli-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    base
}

/// A model whose only process makes five global assignments — five simulation steps, so
/// a depth cutoff below five is directly visible in the trace.
const FIVE_STEPS: &str =
    "byte g;\nactive proctype P()\n{\n\tg = 1;\n\tg = 2;\n\tg = 3;\n\tg = 4;\n\tg = 5\n}\n";

/// Two processes trading two messages over a buffered channel — the shape that makes the
/// `-r` (recv, bit 8) and `-s` (send, bit 16) display bits distinguishable.
const CHAN: &str = "chan q = [2] of { byte };\n\
active proctype S()\n{\n\tq!1;\n\tq!2\n}\n\
active proctype R()\n{\n\tbyte v;\n\tq?v;\n\tq?v\n}\n";

fn model(dir: &std::path::Path, text: &str) -> std::path::PathBuf {
    let p = dir.join("m.pml");
    std::fs::write(&p, text).unwrap();
    p
}

// ---------------------------------------------------------------------------
// 6.1 (B53) — `atoi`'s leading-integer-prefix semantics
// ---------------------------------------------------------------------------

/// `-u3x`: C's `cutoff = atoi(&argv[1][2])` (main.c:1020) is
/// `(int) strtol(nptr, NULL, 10)`, which takes the leading digit run and IGNORES the
/// rest — so the cutoff is 3, not "absent". `tail.parse().unwrap_or(0)` used to reject
/// the whole string and silently discard the limit (B53).
///
/// Oracle (`spin -n1 -u3x m.pml`) prints `depth-limit (-u3 steps) reached`, exactly as
/// for `-u3`; the port used to run to completion and print only `1 process created`.
#[test]
fn atoi_prefix_u_cutoff() {
    let dir = tempdir();
    let m = model(&dir, FIVE_STEPS);
    let expect = "depth-limit (-u3 steps) reached";
    for arg in ["-u3", "-u3x", "-u3xyz", "-u003"] {
        spin()
            .current_dir(&dir)
            .args(["-n1", arg])
            .arg(&m)
            .assert()
            .success()
            .stdout(predicate::str::contains(expect));
    }
    // No digits at all really is 0 (= no cutoff), which is `atoi`'s answer too.
    spin()
        .current_dir(&dir)
        .args(["-n1", "-uxyz"])
        .arg(&m)
        .assert()
        .success()
        .stdout(predicate::str::contains(expect).not());
}

/// The overflow boundary, where clamping the MAGNITUDE instead of the signed value is
/// wrong at exactly one input. `-9223372036854775807` is representable as a `long`, so
/// `strtol` returns it and `atoi`'s `(int)` cast keeps the low 32 bits — which is 1, so
/// the run stops after one step. One more (`-9223372036854775808`) IS an overflow:
/// `strtol` clamps to `LONG_MIN`, whose low 32 bits are 0, i.e. no cutoff.
///
/// Measured on the oracle: `-u-9223372036854775807` → `depth-limit (-u1 steps) reached`;
/// `-u-9223372036854775808` → just `1 process created`.
#[test]
fn atoi_overflow_boundary() {
    let dir = tempdir();
    let m = model(&dir, FIVE_STEPS);
    spin()
        .current_dir(&dir)
        .args(["-n1", "-u-9223372036854775807"])
        .arg(&m)
        .assert()
        .success()
        .stdout(predicate::str::contains("depth-limit (-u1 steps) reached"));
    spin()
        .current_dir(&dir)
        .args(["-n1", "-u-9223372036854775808"])
        .arg(&m)
        .assert()
        .success()
        .stdout(predicate::str::contains("depth-limit").not());
    // `LONG_MAX` itself truncates to -1, and `LONG_MAX + 1` clamps to `LONG_MAX` too.
    for arg in ["-u9223372036854775807", "-u9223372036854775808"] {
        spin()
            .current_dir(&dir)
            .args(["-n1", arg])
            .arg(&m)
            .assert()
            .success()
            .stdout(predicate::str::contains("depth-limit").not());
    }
}

/// `-j2x`: `jumpsteps = atoi(&argv[1][2])` (main.c:923) — the first two steps of the
/// `-p` trace are suppressed, exactly as for `-j2`.
#[test]
fn atoi_prefix_j_jumpsteps() {
    let dir = tempdir();
    let m = model(&dir, CHAN);
    let mut runs = Vec::new();
    for arg in ["-j2", "-j2x"] {
        let out = spin()
            .current_dir(&dir)
            .args(["-n1", "-p", arg])
            .arg(&m)
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        runs.push(String::from_utf8(out).unwrap());
    }
    assert_eq!(runs[0], runs[1], "-j2x must be -j2, not -j0");
    // and it really did suppress something: step 1 is gone, step 3 is not.
    assert!(
        !runs[0].contains("  1:\t"),
        "-j2 did not skip step 1:\n{}",
        runs[0]
    );
    assert!(
        runs[0].contains("  3:\t"),
        "-j2 skipped too much:\n{}",
        runs[0]
    );
}

/// `-n1x`: `T = atoi(&argv[1][2])` (main.c:933) — the seed is 1, so the trace is the
/// `-n1` trace, NOT the `-n0` one that `parse().unwrap_or(0)` produced.
///
/// Three interleaving processes, so the seed genuinely selects the trace: measured on the
/// oracle, seeds 0/1/2 pick three different first steps (`[goto :b0]` / `[g = 2]` /
/// `[g = 3]`). Without that, `-n0` and `-n1` agree and the assertion cannot fail.
#[test]
fn atoi_prefix_n_seed() {
    let dir = tempdir();
    let m = model(
        &dir,
        "byte g;\nactive [3] proctype P()\n{\n\tdo\n\t:: g = 1\n\t:: g = 2\n\t:: g = 3\n\t:: break\n\tod\n}\n",
    );
    let run = |arg: &str| {
        String::from_utf8(
            spin()
                .current_dir(&dir)
                .args([arg, "-u12", "-p"])
                .arg(&m)
                .assert()
                .success()
                .get_output()
                .stdout
                .clone(),
        )
        .unwrap()
    };
    let n1 = run("-n1");
    assert_ne!(
        n1,
        run("-n0"),
        "the model must be seed-sensitive, or this proves nothing"
    );
    assert_eq!(run("-n1x"), n1, "-n1x must seed 1, not 0");
}

/// `-t3x`: C guards with `isdigit(argv[1][2])` and then calls `atoi` (main.c:1013-1016),
/// so `ntrail` is 3 — while a bare `-t` (and `-tx`, whose tail is not a digit) leaves it
/// at 0. `match_trail` builds the filename as `sprintf(snap, "%s%d.trail", oFname->name,
/// ntrail)` when `ntrail` is set and `"%s.trail"` when it is not (guided.c:155-158), so
/// planting only `m.pml3.trail` separates the two exactly.
///
/// Measured on the oracle with that file present:
///   `-t3`, `-t3x` → `spin: warning, "m.pml" is newer than m.pml3.trail`
///   `-t`,  `-tx`  → `spin: cannot find trail file`
#[test]
fn atoi_prefix_t_ntrail() {
    let dir = tempdir();
    let m = model(&dir, FIVE_STEPS);
    std::fs::write(dir.join("m.pml3.trail"), "0:0:0\n-1:-1:-1\n").unwrap();
    for arg in ["-t3", "-t3x"] {
        spin()
            .current_dir(&dir)
            .arg(arg)
            .arg(&m)
            .assert()
            .stdout(predicate::str::contains("m.pml3.trail"))
            .stdout(predicate::str::contains("cannot find trail file").not());
    }
    for arg in ["-t", "-tx"] {
        spin()
            .current_dir(&dir)
            .arg(arg)
            .arg(&m)
            .assert()
            .stdout(predicate::str::contains("cannot find trail file"));
    }
}

// ---------------------------------------------------------------------------
// 6.2 (B52) — `verbose +=`, not `|=`
// ---------------------------------------------------------------------------

/// C accumulates the display bits with `+=` at every `case` (main.c:918 `'g'`, :927
/// `'l'`, :942 `'p'`, :997 `'r'`, :1009 `'s'`, :1020 `'v'`, :1023 `'w'`), so a repeated
/// flag CARRIES into the adjacent bit. Measured against the oracle on the two-process
/// channel model:
///
/// * `-r -r`  = 8+8  = 16 = `-s` → the two `Send` lines, no `Recv` lines
/// * `-p -p`  = 4+4  = 8  = `-r` → the two `Recv` lines, no statement trace
/// * `-r -r -r` = 24 = `-s`+`-r` → both
///
/// The port's `|=` made all three idempotent (`-r -r` stayed `-r`).
#[test]
fn verbose_bits_accumulate() {
    let dir = tempdir();
    let m = model(&dir, CHAN);
    let run = |args: &[&str]| {
        String::from_utf8(
            spin()
                .current_dir(&dir)
                .args(args)
                .arg(&m)
                .assert()
                .success()
                .get_output()
                .stdout
                .clone(),
        )
        .unwrap()
    };
    let sends = |s: &str| s.matches("Send ").count();
    let recvs = |s: &str| s.matches("Recv ").count();
    let steps = |s: &str| s.matches("(state ").count();

    let rr = run(&["-n1", "-r", "-r"]);
    assert_eq!(
        (sends(&rr), recvs(&rr)),
        (2, 0),
        "-r -r must behave as -s:\n{rr}"
    );
    assert_eq!(rr, run(&["-n1", "-s"]), "-r -r must equal -s");

    let pp = run(&["-n1", "-p", "-p"]);
    assert_eq!(
        (sends(&pp), recvs(&pp), steps(&pp)),
        (0, 2, 0),
        "-p -p must behave as -r:\n{pp}"
    );
    assert_eq!(pp, run(&["-n1", "-r"]), "-p -p must equal -r");

    let rrr = run(&["-n1", "-r", "-r", "-r"]);
    assert_eq!(
        (sends(&rrr), recvs(&rrr)),
        (2, 2),
        "-r -r -r must be -s plus -r:\n{rrr}"
    );
}

/// The other direction of the same mechanism: `-g -g` is 1+1 = 2 = `-l`, a display bit
/// this build does NOT implement. For a SIMULATION it must be REFUSED, not silently
/// downgraded to `-g`.
#[test]
fn verbose_carry_into_an_unimplemented_bit_is_refused() {
    let dir = tempdir();
    let m = model(&dir, CHAN);
    spin()
        .current_dir(&dir)
        .args(["-n1", "-g", "-g"])
        .arg(&m)
        .assert()
        .failure()
        .stderr(predicate::str::contains("-l / -w"));
}

/// …but ONLY for a simulation. `sched()` returns through `dumptab`/`gensrc` before the
/// display check at `sched.c:717` (`:630-653`), and `-C`/`-I` return from `main()`
/// earlier still, so C reads neither bit 2 nor bit 64 on those four dispatches:
/// measured, `spin -a -g -g`, `-a -l`, `-a -w` and the `-C`/`-d`/`-I` equivalents are all
/// byte-identical to the same run without the flag. Refusing there was over-refusal.
#[test]
fn the_unread_verbose_bits_do_not_block_the_other_dispatches() {
    let dir = tempdir();
    let m = model(&dir, FIVE_STEPS);
    for mode in ["-a", "-C", "-d", "-I"] {
        for extra in [vec!["-l"], vec!["-w"], vec!["-g", "-g"]] {
            spin()
                .current_dir(&dir)
                .arg(mode)
                .args(&extra)
                .arg(&m)
                .assert()
                .success();
        }
    }
    assert!(dir.join("pan.c").exists(), "-a really generated");
}

/// `-v` is the exception, and refusing it outside the simulator is right for a reason,
/// not by symmetry: `chanaccess()` gates its `'<type> <name>' variable is never used`
/// warning on `verbose&32` (`sym.c:682`) and `main()` calls `chanaccess()` at
/// `main.c:1187`. Measured: `spin -a -v`, `spin -C -v` and `spin -d -v` each print that
/// line and the port does not — so refuse. `-I` returns at `main.c:1183-1186`, before
/// that call, and really is unaffected.
#[test]
fn dash_v_is_refused_wherever_chanaccess_reads_it() {
    let dir = tempdir();
    let m = model(&dir, FIVE_STEPS);
    for mode in ["-a", "-C", "-d"] {
        spin()
            .current_dir(&dir)
            .args([mode, "-v"])
            .arg(&m)
            .assert()
            .failure()
            .stderr(predicate::str::contains("-v (verbose:"));
    }
    spin()
        .current_dir(&dir)
        .args(["-I", "-v"])
        .arg(&m)
        .assert()
        .success()
        .stdout(predicate::str::contains("proctype P()"));
}
