//! Fast, self-contained tests for the E1 CLI driver's trivial dispatches — the ones
//! that need no model file, corpus, or oracle. The full byte-for-byte corpus
//! equivalence (`spin -a` / `spin -n1 -u200`) is in `differential.rs` (against the
//! checked-in goldens) and `run-tests.sh`'s opt-in E1 lane.

use assert_cmd::Command;
use predicates::prelude::*;

const SPIN_VERSION: &str = "Spin Version 6.5.2 -- 18 September 2025";

fn spin() -> Command {
    Command::cargo_bin("spin").unwrap()
}

/// `spin -V` → the version line to stdout, exit 0 (main.c:1022).
#[test]
fn version() {
    spin()
        .arg("-V")
        .assert()
        .success()
        .stdout(format!("{SPIN_VERSION}\n"));
}

/// `spin` with no file → version to stdout, error to stderr, exit 1 (main.c:1133-1136).
#[test]
fn no_filename() {
    spin()
        .assert()
        .failure()
        .stdout(format!("{SPIN_VERSION}\n"))
        .stderr("spin: error, no filename specified\n");
}

/// An unrecognized flag → the 86-line `usage()` banner to stdout, exit 1 (main.c:1044,
/// `usage()` ends in `alldone(1)`).
#[test]
fn unknown_flag_usage() {
    spin()
        .arg("-Q")
        .assert()
        .failure()
        .stdout(predicate::str::starts_with(
            "use: spin [-option] ... [-option] file\n",
        ))
        .stdout(predicate::str::contains(
            "-V print version number and exit\n",
        ));
}

/// A recognized-but-not-yet-wired feature flag (E2/E3/E5) is rejected up front with a
/// clear message — never a silently-wrong run. `-l` (E3 verbose local-var dump — needs C's
/// access-order `r->symtab`) stands in for the family. (`-p`/`-g` are wired as of E3 part
/// 2a/2b, and the `-s`/`-r` io events as of part 2c.)
#[test]
fn unsupported_feature_flag_rejected() {
    // A real (parseable) model so we reach the `unsupported()` gate, not a parse error.
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(&model, "active proctype P() { skip }\n").unwrap();
    spin()
        .arg("-l")
        .arg(&model)
        .assert()
        .failure()
        .stderr(predicate::str::contains("not yet supported"));
}

/// `spin -f '<formula>'` (no model file) translates the LTL to a never claim on
/// stdout and exits 0 — the standalone `tl_main` path (main.c:1129). The full
/// byte-for-byte sweep vs the oracle over many formulas is in run-tests.sh's `-f` lane.
#[test]
fn f_standalone_success() {
    spin()
        .args(["-f", "[]p"])
        .assert()
        .success()
        .stdout("never  {    /* []p */\naccept_init:\nT0_init:\n\tdo\n\t:: ((p)) -> goto T0_init\n\tod;\n}\n");
}

/// A malformed formula prints the `tl_non_fatal` banner to stdout and exits 1.
#[test]
fn f_standalone_error_banner() {
    spin()
        .args(["-f", "&&&"])
        .assert()
        .failure()
        .stdout("tl_spin: expected predicate, saw '&&'\ntl_spin: &&&\n-----------^\n");
}

/// `spin -f` with no formula argument → "missing argument to -f", exit 1 (main.c:1130).
#[test]
fn f_missing_argument() {
    spin()
        .arg("-f")
        .assert()
        .failure()
        .stdout("spin: missing argument to -f\n");
}

/// A CRLF-authored `-F` file: the `\r` survives (getline keeps it, `tl_main` folds
/// only `\n`), so it's a token and the formula is REJECTED — not silently accepted.
/// Regression for the E5-a review's blocking finding (`\r`/`\f` are not whitespace).
#[test]
fn f_file_crlf_rejected() {
    let dir = tempdir();
    let f = dir.join("crlf.ltl");
    std::fs::write(&f, "[]p\r\n").unwrap();
    spin()
        .arg("-F")
        .arg(&f)
        .assert()
        .failure()
        .stdout(predicate::str::contains("syntax error"));
}

/// `spin -a -f '<formula>' <model>` (E5-b): the claim is injected via a `<model>.nvr`
/// `#include`, so the generated `pan.c` carries the never claim and no gen.txt echoes
/// (byte-for-byte parity vs the oracle over the corpus is the run-tests.sh `-a -f` lane).
#[test]
fn f_inject_generate() {
    let dir = tempdir();
    std::fs::write(
        dir.join("m.pml"),
        "byte x;\nactive proctype P() { x=1; x=2 }\n",
    )
    .unwrap();
    spin()
        .current_dir(&dir)
        .args(["-a", "-f", "[]<>(x>0)", "m.pml"])
        .assert()
        .success()
        .stdout(""); // no gen.txt echo for a CLI-injected claim
    let pan_c = std::fs::read_to_string(dir.join("pan.c")).unwrap();
    assert!(pan_c.contains("never"), "injected claim missing from pan.c");
    // The temp `.nvr` must be cleaned up (not left beside the model).
    assert!(!dir.join("m.pml.nvr").exists(), ".nvr temp not removed");
}

/// A bad formula WITH a model file still prints the tl banner to stdout and exits 1
/// (C routes the tl FATAL via printf even with `tl_out = fd`), generating nothing.
/// Matching C's step order, the `.nvr` (created with the `#include` line BEFORE the
/// formula is translated) is left behind — tl `Fatal` exits before the temp unlink.
#[test]
fn f_inject_bad_formula() {
    let dir = tempdir();
    std::fs::write(dir.join("m.pml"), "active proctype P() { skip }\n").unwrap();
    spin()
        .current_dir(&dir)
        .args(["-a", "-f", "&&&", "m.pml"])
        .assert()
        .failure()
        .stdout(predicate::str::contains("expected predicate, saw '&&'"));
    assert!(!dir.join("pan.c").exists(), "pan.c must not be generated");
    // C leaves `<model>.nvr` (just the include line) on the tl-error path.
    assert_eq!(
        std::fs::read_to_string(dir.join("m.pml.nvr")).unwrap(),
        "#include \"m.pml\"\n"
    );
}

/// `spin -n1 -f '<formula>' <model>` injects the claim but random simulation does not
/// step it — C (and the port's sim) warn "never claim not used in random simulation".
#[test]
fn f_inject_simulation_warns() {
    let dir = tempdir();
    std::fs::write(dir.join("m.pml"), "byte x;\nactive proctype P() { x=1 }\n").unwrap();
    spin()
        .current_dir(&dir)
        .args(["-n1", "-u50", "-f", "(x>0)", "m.pml"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "never claim not used in random simulation",
        ));
}

/// `spin -pp` (E5): pretty-print the model read from STDIN to stdout, exit 0. The
/// full byte-for-byte sweep vs the oracle over the corpus is run-tests.sh's `pp` lane
/// (CLI_DIFF); this pins the stdin plumbing + a representative reformat.
#[test]
fn pp_reads_stdin_and_reformats() {
    spin()
        .arg("-pp")
        .write_stdin("active proctype P() { byte x; x = 1 }\n")
        .assert()
        .success()
        .stdout("active proctype P()\n{\n   byte x;\n   x = 1 \n}\n");
}

/// A lex error under `-pp` streams the pretty-printed prefix, then C's
/// `fatal()`→`non_fatal()` line (to stdout, via `printf`), and exits 1
/// (`alldone(1)`). Here the bad char quote is on line 1, so there is no prefix.
#[test]
fn pp_lex_error_streams_and_exits_1() {
    spin()
        .arg("-pp")
        .write_stdin("byte c = 'a\n")
        .assert()
        .failure()
        .stdout("spin: nofilename:1, Error: character quote missing: '\n");
}

/// `-pp` fires INLINE in C's option loop (main.c:939) and reads STDIN — a trailing
/// file argument is never opened. A bogus file path must therefore be ignored.
#[test]
fn pp_ignores_file_arg_reads_stdin() {
    spin()
        .args(["-pp", "/no/such/file.pml"])
        .write_stdin("init { skip }\n")
        .assert()
        .success()
        .stdout("init\n{\n   1 \n}\n");
}

/// `spin -d` (E5-d): the symbol-table dump — `ltl` echoes, then `symdump` (every
/// `all_names` entry via C's `symvar`), then `dumplabels`. This model exercises mtype
/// constants, a channel with message fields, a proctype with a scalar + channel parameter
/// (`<parameter N>`), a body local + label, and an `ltl` claim (its echo + generated claim
/// labels). Byte-for-byte vs the oracle; the full corpus sweep is run-tests.sh's `-d` lane.
#[test]
fn d_dumptab_symbol_and_label_dump() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "mtype = { A, B };\nchan c = [2] of { mtype, byte };\nbyte g = 5;\n\
         proctype P(byte a; chan q) {\n  byte loc;\n  L1: loc = a; goto L1\n}\n\
         init { run P(1, c) }\nltl prop { [] (g > 0) }\n",
    )
    .unwrap();
    spin().arg("-d").arg(&model).assert().success().stdout(
        "ltl prop: [] ((g>0))\n\
         mtype \tA\t2\t<:global:>\t<constant>\t{scope _}\n\
         mtype \tB\t1\t<:global:>\t<constant>\t{scope _}\n\
         chan  \tc\t2\t<:global:>\t<variable>\t2\tmtype \tbyte  \t{scope _}\n\
         byte  \tg\t5\t<:global:>\t<variable>\t{scope _}\n\
         proctype\tP\t0\t<:global:>\t<variable>\t{scope _}\n\
         byte  \ta\t0\t<P>\t<parameter 1>\t{scope _}\n\
         chan  \tq\t0\t<P>\t<parameter 2>\t0\t\t{scope _}\n\
         byte  \tloc\t0\t<P>\t<variable>\t{scope _3_}\n\
         label\taccept_all\t9\t<prop>\t{scope _6_}\n\
         label\tT0_init\t6\t<prop>\t{scope _6_}\n\
         label\tL1\t1\t<P>\t{scope _3_}\n",
    );
}

/// `-d` regression probes for the E5-d adversarial-review findings (byte-exact vs oracle):
/// F1 a `trace`/`notrace` body sets C's `context` before its brace (no `optname`), so its
/// local + label get `_<seq>_` (not `_`); F2 an accept/end/progress label on a `break`
/// inserts C's `(1)` skip so the label marks its own state (seqno unshifted); F3 sibling
/// for-in-channel loops share one counter sized by the LAST loop's buffer (>255 -> SHORT).
#[test]
fn d_dumptab_review_regressions() {
    let dir = tempdir();
    // F1: trace body scope.
    let m1 = dir.join("f1.pml");
    std::fs::write(&m1, "chan c = [1] of { byte };\ntrace { byte t; L: c?1 }\n").unwrap();
    spin().arg("-d").arg(&m1).assert().success().stdout(
        "chan  \tc\t1\t<:global:>\t<variable>\t1\tbyte  \t{scope _}\n\
         byte  \tt\t0\t<:trace:>\t<variable>\t{scope _2_}\n\
         label\tL\t1\t<:trace:>\t{scope _2_}\n",
    );
    // F2: accept label on `break` — seqno 4 (with the inserted skip), not 3.
    let m2 = dir.join("f2.pml");
    std::fs::write(
        &m2,
        "active proctype P() {\n  do\n  :: skip\n  :: else -> accept_c: break\n  od;\n  skip\n}\n",
    )
    .unwrap();
    spin()
        .arg("-d")
        .arg(&m2)
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "label\taccept_c\t4\t<P>\t{scope _1_}\n",
        ));
    // F3: sibling for-in-channel temp sized SHORT by the last (buffer-300) loop.
    let m3 = dir.join("f3.pml");
    std::fs::write(
        &m3,
        "typedef T { byte v };\nchan sm = [4] of { T };\nchan bg = [300] of { T };\n\
         init {\n  T x;\n  for (x in sm) { skip }\n  for (x in bg) { skip }\n}\n",
    )
    .unwrap();
    spin()
        .arg("-d")
        .arg(&m3)
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "short \t_f0r_t3mp_4_\t0\t<:init:>\t<variable>\t{scope _4_}\n",
        ));
}

/// A model with no symbols and no labels produces empty `-d` output, exit 0 (like the
/// corpus's `hello.pml` / `p95.1.pml`).
#[test]
fn d_dumptab_empty_model() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(&model, "init { printf(\"hi\\n\") }\n").unwrap();
    spin().arg("-d").arg(&model).assert().success().stdout("");
}

/// `-V` short-circuits BEFORE any file handling, so it wins even with a bogus file arg.
#[test]
fn version_precedes_file() {
    spin()
        .args(["-V", "/no/such/file.pml"])
        .assert()
        .success()
        .stdout(format!("{SPIN_VERSION}\n"));
}

/// A unique temp dir for a test that needs a real model file on disk.
fn tempdir() -> std::path::PathBuf {
    let base = std::env::temp_dir().join(format!(
        "spin-cli-test-{}-{}",
        std::process::id(),
        // a per-call counter so parallel tests don't collide
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&base).unwrap();
    base
}
static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
