//! ROADMAP Phase 6.6 — the CWD file set `spin` leaves behind, and the exit status
//! that goes with it.
//!
//! The finding is about files, not bytes on a stream, so every assertion here is on
//! `std::fs::read_dir` of a FRESH scratch directory. This is the class of defect the
//! corpus differential structurally cannot see: it compares six fixed filenames, so a
//! stray or missing `pan.pre` is invisible to it (gap G10 / G34).
//!
//! **The exit status is asserted, not computed and dropped.** [`expect`] takes the
//! oracle's status as a literal, because an outcome the harness derives and then discards
//! is this tree's signature defect — and the first version of this file had exactly that:
//! a `(Vec<String>, bool)` whose `bool` every caller destructured into `_`, which let a
//! case pass while the port exited 1 against the oracle's 0.
//!
//! The mechanism, from `Src/main.c`: cpp's output always goes to `out1 == "pan.pre"`
//! (`main.c:1076`, `:606`). `-I` (`main.c:1183-1186`) and `-C` (`main.c:1188-1199`)
//! `return 0` from `main()` WITHOUT calling `alldone`, so those two — and `-Z`, which
//! calls it but is excluded by the `preprocessonly` guard — leave `pan.pre` behind.
//!
//! Every expected set and status below is the oracle's, captured from
//! `tools/oracle/spin-oracle` (Spin 6.5.2) with one fresh empty scratch dir per
//! invocation.

use assert_cmd::Command;

fn spin() -> Command {
    Command::cargo_bin("spin").unwrap()
}

static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A fresh, EMPTY directory per invocation. Reusing one would show artifacts from the
/// previous case and make every assertion here quietly meaningless.
fn tempdir() -> std::path::PathBuf {
    let base = std::env::temp_dir().join(format!(
        "spin-p6art-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    base
}

const PAN_SIX: &[&str] = &["pan.b", "pan.c", "pan.h", "pan.m", "pan.p", "pan.t"];

/// Run `spin <args> m.pml` in a fresh dir; return the dir, the sorted names it left
/// (minus the model), and the exit status.
fn run_in(text: &str, args: &[&str]) -> (std::path::PathBuf, Vec<String>, i32) {
    let dir = tempdir();
    std::fs::write(dir.join("m.pml"), text).unwrap();
    let out = spin()
        .current_dir(&dir)
        .args(args)
        .arg("m.pml")
        .assert()
        .get_output()
        .clone();
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n != "m.pml")
        .collect();
    names.sort();
    (dir, names, out.status.code().unwrap_or(-1))
}

/// Assert the oracle's `(exit status, CWD file set)` for one invocation. Both are
/// literals: `want_status` is what `spin-oracle` returned, not something derived here.
fn expect(text: &str, args: &[&str], want_status: i32, want_files: &[&str]) {
    let (_dir, got, status) = run_in(text, args);
    let mut want: Vec<String> = want_files.iter().map(|s| (*s).to_string()).collect();
    want.sort();
    assert_eq!(
        (status, got),
        (want_status, want),
        "wrong (exit status, CWD file set) after `spin {} m.pml`",
        args.join(" ")
    );
}

/// `-run` shells out to gcc; skip those assertions where it is absent.
fn have_gcc() -> bool {
    std::process::Command::new("gcc")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

const PLAIN: &str = "byte g;\nactive proctype P()\n{\n\tg = 1;\n\tg = 2\n}\n";

// ---------------------------------------------------------------------------
// 6.6 — `pan.pre`
// ---------------------------------------------------------------------------

/// `-C` and `-I` are the two modes whose `main()` returns without `alldone`, so they —
/// and `-Z`, excluded by the `preprocessonly` guard — are the three that keep `pan.pre`.
#[test]
fn pan_pre_survives_c_i_and_z() {
    expect(PLAIN, &["-C"], 0, &["pan.pre"]);
    expect(PLAIN, &["-C", "-g"], 0, &["pan.pre"]);
    expect(PLAIN, &["-I"], 0, &["pan.pre"]);
    expect(PLAIN, &["-Z"], 0, &["pan.pre"]);
}

/// Every other mode ends at `alldone(nr_errs)` (main.c:1196), whose first act is
/// `unlink(out1)`.
#[test]
fn pan_pre_is_removed_by_every_mode_that_reaches_alldone() {
    expect(PLAIN, &["-a"], 0, PAN_SIX);
    expect(PLAIN, &["-d"], 0, &[]);
    expect(PLAIN, &["-n1"], 0, &[]);
}

/// `pan.pre` is cpp's output, so `-C`/`-I` must leave the SAME bytes `-Z` does.
#[test]
fn pan_pre_content_is_the_preprocessed_source() {
    let read = |args: &[&str]| {
        let (dir, _files, status) = run_in(PLAIN, args);
        assert_eq!(status, 0, "`spin {}` should exit 0", args.join(" "));
        std::fs::read_to_string(dir.join("pan.pre")).unwrap()
    };
    let z = read(&["-Z"]);
    assert!(z.contains("active proctype P()"), "not the model:\n{z}");
    assert_eq!(read(&["-C"]), z);
    assert_eq!(read(&["-I"]), z);
}

/// A parse error is a `non_fatal` in C, not a `fatal`: the MODE still decides where
/// `main()` ends, so `-C` keeps `pan.pre` even on a model it could not parse, while
/// `-a` and a simulation still clear it.
///
/// The oracle exits 0 for `-C` here (it recovers and prints the report) where the port
/// exits 1 — ROADMAP 1.3/8.4 plus the unported yacc `error` production, explicitly
/// deferred in 8.4. So this asserts the FILE SET only, and says so, rather than pinning
/// a status the port is known to get wrong.
#[test]
fn pan_pre_after_a_parse_error_follows_the_mode() {
    const BAD: &str = "byte g;\nactive proctype P()\n{\n\tg = ;\n}\n";
    let files = |args: &[&str]| run_in(BAD, args).1;
    assert_eq!(files(&["-C"]), vec!["pan.pre".to_string()]);
    assert!(files(&["-a"]).is_empty());
    assert!(files(&["-n1"]).is_empty());
}

/// `-run` compiles and executes the verifier from INSIDE `alldone` (main.c:344), i.e.
/// after `alldone`'s opening `unlink(out1)` (main.c:270-272) — so the generated `pan`
/// must not be able to see a `pan.pre`. Reproduced with a `c_code` probe, because that
/// is the only thing that can observe the ordering.
#[test]
fn run_drives_the_verifier_after_pan_pre_is_gone() {
    if !have_gcc() {
        return;
    }
    const PROBE: &str = "active proctype P()\n{\n\tc_code { printf(\"PANPRE=%d\\n\", \
                         access(\"pan.pre\", F_OK) == 0); }\n}\n";
    let dir = tempdir();
    std::fs::write(dir.join("m.pml"), PROBE).unwrap();
    let out = spin()
        .current_dir(&dir)
        .args(["-run", "m.pml"])
        .assert()
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8_lossy(&out);
    assert!(
        out.contains("PANPRE=0"),
        "the verifier ran while pan.pre still existed:\n{out}"
    );
}
