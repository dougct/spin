//! ROADMAP Phase 6.5 / 6.6 — the CWD file set `spin` leaves behind, and the exit status
//! that goes with it.
//!
//! Both findings are about files, not bytes on a stream, so every assertion here is on
//! `std::fs::read_dir` of a FRESH scratch directory. This is the class of defect the
//! corpus differential structurally cannot see: it compares six fixed filenames, so a
//! stray or missing `pan.pre` / `_spin_nvr.tmp` is invisible to it (gap G10 / G34).
//!
//! **The exit status is asserted, not computed and dropped.** [`expect`] takes the
//! oracle's status as a literal, because an outcome the harness derives and then discards
//! is this tree's signature defect — and the first version of this file had exactly that:
//! a `(Vec<String>, bool)` whose `bool` every caller destructured into `_`, which let a
//! case pass while the port exited 1 against the oracle's 0.
//!
//! The three mechanisms, all from `Src/main.c`:
//!
//! * **6.5 (N2/PD-1)** `ltl_list` (`main.c:1203-1228`) opens `_spin_nvr.tmp` lazily on the
//!   first inline `ltl {}` **whose formula parses** (`spin.y:202` calls it only `if ($4)`)
//!   and only when `s_trail || analyze || dumptab`. Nothing removes it on a clean run —
//!   `alldone` unlinks `out1` and the two `TMP_FILE`s and no more (`main.c:270-275`) — so
//!   `-a`/`-d`/`-t` LEAVE it in the CWD. `fatal()` does remove it (`main.c:1269-1271`),
//!   and so does the `-run` driver, but only when `has_ltl` (`main.c:470-472`).
//! * **6.6 (PD-2)** cpp's output always goes to `out1 == "pan.pre"` (`main.c:1076`,
//!   `:606`). `-I` (`main.c:1183-1186`) and `-C` (`main.c:1188-1199`) `return 0` from
//!   `main()` WITHOUT calling `alldone`, so those two — and `-Z`, which calls it but is
//!   excluded by the `preprocessonly` guard — leave `pan.pre` behind.
//! * The LTL translator's `Fatal` is a bare `exit(1)` (`Src/tl_main.c:287-291`) that
//!   reaches neither `fatal()` nor `alldone`, so it leaves BOTH files.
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
const WITH_LTL: &str =
    "byte g;\nactive proctype P()\n{\n\tg = 1;\n\tg = 2\n}\nltl q { [] (g < 3) }\n";
/// An inline `ltl` plus a flow fatal (`goto` to an undefined label), so `fatal()`'s
/// cleanup path is exercised with the scratch file already on disk.
const LTL_FATAL: &str =
    "byte g;\nltl q { [] (g<3) }\nactive proctype P()\n{\n\tg = 1;\n\tgoto nowhere\n}\n";

// ---------------------------------------------------------------------------
// 6.5 — `_spin_nvr.tmp`
// ---------------------------------------------------------------------------

/// `ltl_list`'s guard is `s_trail || analyze || dumptab` (main.c:1205-1207): exactly
/// `-a`, `-d` and `-t` materialise the claim file.
#[test]
fn nvr_tmp_is_left_behind_by_a_d_and_t() {
    let mut six_plus_nvr: Vec<&str> = PAN_SIX.to_vec();
    six_plus_nvr.push("_spin_nvr.tmp");
    expect(WITH_LTL, &["-a"], 0, &six_plus_nvr);
    expect(WITH_LTL, &["-d"], 0, &["_spin_nvr.tmp"]);
    // `-t` fails to find a trail (oracle exit 1), but `ltl_list` already ran.
    expect(WITH_LTL, &["-t"], 1, &["_spin_nvr.tmp"]);
}

/// The other modes never translate the claim, so C never reaches `fopen` — a plain
/// simulation, `-C` and `-I` echo the formula and run on.
#[test]
fn nvr_tmp_is_not_written_by_the_other_modes() {
    expect(WITH_LTL, &["-n1"], 0, &[]);
    expect(WITH_LTL, &["-C"], 0, &["pan.pre"]);
    expect(WITH_LTL, &["-I"], 0, &["pan.pre"]);
    expect(WITH_LTL, &["-Z"], 0, &["pan.pre"]);
}

/// C opens the file LAZILY, on the first `ltl_list` call (main.c:1208-1213), so a model
/// with no inline `ltl {}` never creates it — not even an empty one.
#[test]
fn nvr_tmp_needs_an_inline_ltl() {
    expect(PLAIN, &["-a"], 0, PAN_SIX);
    expect(PLAIN, &["-d"], 0, &[]);
    expect(PLAIN, &["-t"], 1, &[]);
}

/// …and `ltl_list` is only reached `if ($4)` (spin.y:202) — i.e. if the formula parsed.
/// An `ltl` whose body yields nothing never opens the file, so there must be NO file,
/// not a 0-byte one. This is the case a plain `Option<String>` keyed on "is the text
/// empty" gets wrong (Opus F2(b)).
///
/// The port still diverges on stdout and status here — it accepts `ltl q { () }` where
/// the oracle reports `syntax error saw '')' = 41'` and exits 1 — which is the
/// parse-error surface of ROADMAP 1.3/8.4, not this. So assert only what 6.5 owns.
#[test]
fn nvr_tmp_is_not_created_when_no_formula_renders() {
    for body in ["()", "[]", "[] \"abc\""] {
        let src = format!("byte g;\nactive proctype P() {{ g = 1 }}\nltl q {{ {body} }}\n");
        for args in [vec!["-a"], vec!["-d"], vec!["-t"]] {
            let (dir, files, _status) = run_in(&src, &args);
            assert!(
                !dir.join("_spin_nvr.tmp").exists(),
                "`ltl q {{ {body} }}` under `spin {}`: C never reached fopen, so there \
                 must be no claim file at all — got {files:?}",
                args.join(" ")
            );
        }
    }
}

/// `fatal()` unlinks it (main.c:1269-1271) — so a model that has a claim AND a flow
/// fatal leaves an EMPTY directory, on `-a` and on `-d` alike.
#[test]
fn nvr_tmp_is_removed_by_a_fatal() {
    expect(LTL_FATAL, &["-a"], 1, &[]);
    expect(LTL_FATAL, &["-d"], 1, &[]);
}

/// The translator's `Fatal` is `exit(1)` straight out of `tl_main` (tl_main.c:287-291),
/// reaching neither `fatal()` nor `alldone` — so a claim it refuses leaves BOTH the
/// partial `_spin_nvr.tmp` and `pan.pre` behind, with the earlier claims already in the
/// file. Measured against the oracle on a three-claim model whose SECOND claim is bad.
///
/// (The oracle additionally leaves `._n_i_p_s_`, the deferred-`ltl` scratch file from
/// `spinlex.c:1398-1420`, which `alldone` would have removed; the port has no
/// deferred-ltl mechanism at all. Pre-existing and out of Phase 6 — so this checks the
/// two files the mechanism under test owns, by name, rather than the whole set.)
#[test]
fn a_rejected_claim_leaves_the_partial_file_and_pan_pre() {
    const REJECT_2ND: &str =
        "byte x;\nltl a { [] x }\nltl p { x < -1 }\nltl b { <> x }\ninit { skip }\n";
    let (dir, _files, status) = run_in(REJECT_2ND, &["-a"]);
    assert_eq!(status, 1, "tl Fatal is exit(1)");
    assert!(dir.join("pan.pre").exists(), "no alldone => pan.pre stays");
    // The complete FIRST claim, byte for byte against the oracle's own file.
    assert_eq!(
        std::fs::read_to_string(dir.join("_spin_nvr.tmp")).unwrap(),
        "never a {    /* !([] (x)) */\n\
         T0_init:\n\
         \tdo\n\
         \t:: atomic { (! ((x))) -> assert(!(! ((x)))) }\n\
         \t:: (1) -> goto T0_init\n\
         \tod;\n\
         accept_all:\n\
         \tskip\n\
         }\n"
    );
    assert!(!dir.join("pan.c").exists(), "no verifier is generated");

    // FIRST claim rejected: C had `fopen`ed and written nothing, so the file exists and
    // is EMPTY — the state `None` must not be confused with (Opus F2(b)).
    const REJECT_1ST: &str = "byte x;\nltl p { x < -1 }\nltl b { <> x }\ninit { skip }\n";
    let (dir, _files, status) = run_in(REJECT_1ST, &["-a"]);
    assert_eq!(status, 1);
    assert_eq!(
        std::fs::read(dir.join("_spin_nvr.tmp")).unwrap().len(),
        0,
        "an opened-but-unwritten claim file is 0 bytes, not absent"
    );
}

/// The bytes matter as much as the name: C re-reads this file, and the generated pan.m
/// carries `// STATE … _spin_nvr.tmp:N` comments that index into it. Byte-for-byte
/// against the oracle's own `_spin_nvr.tmp` for `ltl q { [] (g < 3) }`.
#[test]
fn nvr_tmp_content_matches_the_oracle() {
    let (dir, _files, status) = run_in(WITH_LTL, &["-a"]);
    assert_eq!(status, 0);
    assert_eq!(
        std::fs::read_to_string(dir.join("_spin_nvr.tmp")).unwrap(),
        "never q {    /* !([] ((g<3))) */\n\
         T0_init:\n\
         \tdo\n\
         \t:: atomic { (! (((g<3)))) -> assert(!(! (((g<3))))) }\n\
         \t:: (1) -> goto T0_init\n\
         \tod;\n\
         accept_all:\n\
         \tskip\n\
         }\n"
    );
}

/// C appends EVERY claim to the one file, in declaration order, naming an unnamed
/// `ltl { }` `ltl_N` (spin.y `optname2`) — which is what makes the multi-claim
/// `_spin_nvr.tmp:N` line numbers cumulative. Four claims, two of them unnamed, compared
/// as BYTES against the oracle's file: checking only the `never <name>` openers would
/// miss a body or a line-count change, and those pan.m comments index exactly that.
#[test]
fn nvr_tmp_concatenates_every_claim_in_order() {
    const FOUR: &str = "byte g;\nchan q = [2] of { byte };\n\
active proctype P()\n{\n\tg = 1;\n\tg = 2\n}\n\
ltl a { [] (g < 3) }\nltl { <> (g == 2) }\n\
ltl b { [] (len(q) <= 2) }\nltl { [] (g >= 0) }\n";
    let (dir, _files, status) = run_in(FOUR, &["-a"]);
    assert_eq!(status, 0);
    assert_eq!(
        std::fs::read_to_string(dir.join("_spin_nvr.tmp")).unwrap(),
        "never a {    /* !([] ((g<3))) */\n\
         T0_init:\n\
         \tdo\n\
         \t:: atomic { (! (((g<3)))) -> assert(!(! (((g<3))))) }\n\
         \t:: (1) -> goto T0_init\n\
         \tod;\n\
         accept_all:\n\
         \tskip\n\
         }\n\
         never ltl_0 {    /* !(<> ((g==2))) */\n\
         accept_init:\n\
         T0_init:\n\
         \tdo\n\
         \t:: (! (((g==2)))) -> goto T0_init\n\
         \tod;\n\
         }\n\
         never b {    /* !([] ((len(q)<=2))) */\n\
         T0_init:\n\
         \tdo\n\
         \t:: atomic { (! (((len(q)<=2)))) -> assert(!(! (((len(q)<=2))))) }\n\
         \t:: (1) -> goto T0_init\n\
         \tod;\n\
         accept_all:\n\
         \tskip\n\
         }\n\
         never ltl_1 {    /* !([] ((g>=0))) */\n\
         T0_init:\n\
         \tdo\n\
         \t:: atomic { (! (((g>=0)))) -> assert(!(! (((g>=0))))) }\n\
         \t:: (1) -> goto T0_init\n\
         \tod;\n\
         accept_all:\n\
         \tskip\n\
         }\n"
    );
}

/// `-run` removes the claim file (main.c:470-472) — but the guard is `has_ltl`, C's
/// grammar-set global (`spin.y:203`), which means "THIS model declared an `ltl`". A
/// stale `_spin_nvr.tmp` from an earlier run, on a model with no `ltl`, is C's to keep.
#[test]
fn run_removes_the_claim_file_only_when_the_model_has_an_ltl() {
    if !have_gcc() {
        return;
    }
    // No `ltl` in the model: the stale file survives.
    let dir = tempdir();
    std::fs::write(dir.join("m.pml"), PLAIN).unwrap();
    std::fs::write(dir.join("_spin_nvr.tmp"), "STALE\n").unwrap();
    spin()
        .current_dir(&dir)
        .args(["-run", "m.pml"])
        .assert()
        .success();
    assert_eq!(
        std::fs::read_to_string(dir.join("_spin_nvr.tmp")).unwrap(),
        "STALE\n",
        "`has_ltl` is false, so C never unlinks it"
    );

    // With an `ltl`, the file this run wrote goes.
    let dir = tempdir();
    std::fs::write(dir.join("m.pml"), WITH_LTL).unwrap();
    spin()
        .current_dir(&dir)
        .args(["-run", "m.pml"])
        .assert()
        .success();
    assert!(!dir.join("_spin_nvr.tmp").exists(), "has_ltl => unlinked");
}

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
