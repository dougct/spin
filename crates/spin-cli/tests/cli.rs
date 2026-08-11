//! Fast, self-contained tests for the E1 CLI driver's trivial dispatches — the ones
//! that need no model file, corpus, or oracle. The full byte-for-byte corpus
//! equivalence (`spin -a` / `spin -n1 -u200`) is in `differential.rs` (against the
//! checked-in goldens) and `run-tests.sh`'s opt-in E1 lane.

use assert_cmd::Command;
use predicates::prelude::*;

const SPIN_VERSION: &str = "Spin Version 6.5.2 -- 18 September 2025";

/// `-run` shells out to gcc; skip those assertions where it is absent.
fn have_gcc() -> bool {
    std::process::Command::new("gcc")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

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
    spin()
        .current_dir(&dir)
        .arg("-d")
        .arg(&model)
        .assert()
        .success()
        .stdout(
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
    spin()
        .current_dir(&dir)
        .arg("-d")
        .arg(&m1)
        .assert()
        .success()
        .stdout(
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
        .current_dir(&dir)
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
        .current_dir(&dir)
        .arg("-d")
        .arg(&m3)
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "short \t_f0r_t3mp_4_\t0\t<:init:>\t<variable>\t{scope _4_}\n",
        ));
}

/// `spin -C` (chanaccess): one `chan_check` report per non-struct-field channel, in
/// `all_names` order, preceded by the same `ltl` echo prefix as `-a`/`-d`. This exercises
/// every access kind that renders under a plain `-C`: `'S'` (send parameter) + `'s'` (sent
/// to) on one channel, `'r'` (received from), an `'A'`-only channel via a message field,
/// `'P'` (poll), `'V'` (r-value) + `'L'` (l-value) on an assignment, a balanced channel
/// (both sent+received → skipped entirely), and a never-used channel. Byte-for-byte vs the
/// oracle; the full corpus sweep is run-tests.sh's `-C` lane.
#[test]
fn c_chanaccess_full_report() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "mtype = { m };\nchan snd = [2] of { byte };\nchan rcv = [2] of { byte };\n\
         chan bal = [2] of { byte };\nchan carg = [1] of { chan };\nchan poll = [1] of { byte };\n\
         chan lval = [0] of { byte };\nchan unused = [3] of { byte };\n\
         active proctype P() {\n byte x;\n chan lv;\n snd!1;\n rcv?x;\n bal!1; bal?x;\n\
         carg!snd;\n poll?[x];\n lv = lval\n}\nltl p { [] (true) }\n",
    )
    .unwrap();
    spin()
        .current_dir(&dir)
        .arg("-C")
        .arg(&model)
        .assert()
        .success()
        .stdout(
            "ltl p: [] (1)\n\
         chan snd\t\n\tused as parameter in send stmnt by: P par 1\n\tsent to by: P\n\
         chan rcv\t\n\treceived from by: P\n\
         chan carg\t\n\tsent to by: P\n\
         chan poll\t\n\tpolled in receive stmnt by: P\n\
         chan lval\t\n\tused as r-value in asgnmnt by: P\n\
         chan unused\t\n\tnever used under this name\n\
         chan P-lv\t\n\tused as l-value in asgnmnt by: P\n",
        );
}

/// `spin -C -g` (`verbose&1`): the `-g` bit makes `chan_check` force a report for EVERY
/// channel, including balanced channels and formal parameters (`'F'`). Covers the
/// per-decl-group `'F'` `cnt` (a channel formal is "par 1" for its group, not its list
/// position) and the `'A'` (run parameter) LIFO ordering with `to <proctype> par <n>`.
#[test]
fn c_chanaccess_g_forces_formal_and_run() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "chan g1 = [1] of { byte };\nchan g2 = [1] of { byte };\n\
         proctype worker(chan a; byte n; chan c) {\n  a?n;\n  c!n\n}\n\
         init { run worker(g1, 0, g2); run worker(g2, 0, g1) }\n",
    )
    .unwrap();
    spin().current_dir(&dir).arg("-C").arg("-g").arg(&model).assert().success().stdout(
        "chan g1\t\n\texported as run parameter by: :init: to worker par 3, :init: to worker par 1\n\
         chan g2\t\n\texported as run parameter by: :init: to worker par 1, :init: to worker par 3\n\
         chan worker-a\t\n\timported as proctype parameter by: worker par 1\n\treceived from by: worker\n\
         chan worker-c\t\n\timported as proctype parameter by: worker par 1\n\tsent to by: worker\n",
    );
}

/// `-C` for-loop / struct-field corners (C's `for_index`, flow.c:986, and `nochan_manip`'s
/// struct-LHS early-return, mesg.c:788): a `for (struct in chan)` rotates the queue
/// (records BOTH `'r'` and `'s'` → the channel is balanced → skipped); a `for (i in
/// chanarray)` iterates array indices and records nothing; and `foo.c = sink` (a struct
/// field LHS) records NEITHER an `'L'` on the field NOR a `'V'` on `sink`, so `sink` shows
/// as never used.
#[test]
fn c_chanaccess_for_in_and_struct_field() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "typedef T { byte v; chan c };\nchan rot = [4] of { T };\n\
         chan arr[3] = [2] of { byte };\nchan sink = [1] of { byte };\n\
         init {\n T foo;\n byte i;\n foo.c = sink;\n for (foo in rot) { skip };\n\
         for (i in arr) { skip }\n}\n",
    )
    .unwrap();
    spin()
        .current_dir(&dir)
        .arg("-C")
        .arg(&model)
        .assert()
        .success()
        .stdout(
            "chan arr[3]\t\n\tnever used under this name\n\
         chan sink\t\n\tnever used under this name\n",
        );
}

/// `-C` regression probes for the E5-C adversarial-review findings (byte-exact vs oracle):
/// (1) an `eval(chan)` receive argument records NO `'R'` — C's `eval(x)` node has a null
/// `sym` so `trackchanuse` skips it (`e` is matched against, not received into); (2) a
/// channel used as an array INDEX on an assignment r-value is `'V'`, both directly
/// (`x = arr[e]`) and nested in arithmetic (`x = y + arr[e]`) — C's `nochan_manip` recurses
/// the r-value tree and revisits a `NAME`'s index child at depth 0.
#[test]
fn c_chanaccess_review_regressions() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "chan hc = [1] of { chan };\nchan e = [1] of { int };\nint arr[4];\nint y;\n\
         active proctype P() {\n int x;\n hc?eval(e);\n x = arr[e];\n x = y + arr[e]\n}\n",
    )
    .unwrap();
    spin()
        .current_dir(&dir)
        .arg("-C")
        .arg(&model)
        .assert()
        .success()
        .stdout(
            "chan hc\t\n\treceived from by: P\n\
         chan e\t\n\tused as r-value in asgnmnt by: P\n",
        );
}

/// A model with no symbols and no labels produces empty `-d` output, exit 0 (like the
/// corpus's `hello.pml` / `p95.1.pml`).
#[test]
fn d_dumptab_empty_model() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(&model, "init { printf(\"hi\\n\") }\n").unwrap();
    spin()
        .current_dir(&dir)
        .arg("-d")
        .arg(&model)
        .assert()
        .success()
        .stdout("");
}

/// `spin -I` (`inlineonly` → `repro_src`, main.c:1182 / reprosrc.c:132): reprint each
/// proctype from its FLOW GRAPH, i.e. after the parse-time rewrites (inline splice,
/// `structexp` message-arg expansion, `for`/`select` lowering). The baseline shape:
/// `proctype <name>()` + `{`, body at indent 1 (three spaces per level), a `;` after
/// every statement, an `atomic { … };` sub-block, and `run` rendered by `comment()`.
#[test]
fn i_repro_src_basic() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "#define msgtype 33\nchan name = [0] of { byte, byte };\n\
         proctype A() {\tname!msgtype(124);\n\tname!msgtype(121)\n}\n\
         proctype B() {\tbyte state;\n\tname?msgtype(state)\n}\n\
         init {\tatomic { run A(); run B() }\n}\n",
    )
    .unwrap();
    spin()
        .current_dir(&dir)
        .arg("-I")
        .arg(&model)
        .assert()
        .success()
        .stdout(concat!(
            "proctype A()\n",
            "{\n",
            "   name!33,124;\n",
            "   name!33,121;\n",
            "}\n",
            "proctype B()\n",
            "{\n",
            "   name?33,state;\n",
            "}\n",
            "proctype :init:()\n",
            "{\n",
            "   atomic {\n",
            "      (run A());\n",
            "      (run B());\n",
            "    };\n",
            "}\n",
        ));
}

/// `-I` labels and control flow: `has_lab(e, 0)` (flow.c:694) scans the NEWEST-first
/// `labtab`, so `L1: L2: skip` prints only `L1:` (the outer label is interned last); a
/// `do` prints `do`/`::`/`od;` with a blank line after each option body; a `break` is a
/// `goto :bN` to the generated break-target label (`pushbreak`, flow.c:819), whose `:bN:`
/// line is printed even though the BREAK element itself renders nothing.
#[test]
fn i_repro_src_labels_and_break() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "active proctype P() {\n  do\n  :: skip\n  :: break\n  :: goto L1\n  od;\n\
         L1: L2: skip;\nend: skip\n}\n",
    )
    .unwrap();
    spin()
        .current_dir(&dir)
        .arg("-I")
        .arg(&model)
        .assert()
        .success()
        .stdout(concat!(
            "proctype P()\n",
            "{\n",
            "   do\n",
            "   ::\n",
            "      (1);\n",
            "\n",
            "   ::\n",
            "      goto :b0;\n",
            "\n",
            "   ::\n",
            "      goto L1;\n",
            "\n",
            "   od;\n",
            ":b0:\n",
            "L1:\n",
            "   (1);\n",
            "end:\n",
            "   (1);\n",
            "}\n",
        ));
}

/// `-I` block forms and the proctype header: `provided` renders through `comment()`
/// (terse, no spaces), `D_proctype` prefixes a bare `D` (`p->det`, reprosrc.c:120), an
/// `unless` prints its `/* normal */ {` header at column 0 (no `doindent`, reprosrc.c:62)
/// while `atomic`/`d_step`/`{…}` go through `repro_sub` (indented open, ` };` close), and
/// a struct message argument is already expanded to its scalar leaves (`expand`,
/// spin.y:399 — a PARSE-time rewrite, so `-I` shows `g.b,g.i`).
#[test]
fn i_repro_src_blocks_provided_and_struct() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "typedef Rec { byte b; int i };\nchan c = [2] of { byte, Rec };\nRec g;\n\
         active proctype P() provided (g.b == 0) {\n  c!1,g;\n  c?1,g\n}\n\
         D_proctype Q() {\n  { skip; skip } unless { timeout };\n\
         atomic { skip; skip };\n  d_step { skip; skip }\n}\n",
    )
    .unwrap();
    spin()
        .current_dir(&dir)
        .arg("-I")
        .arg(&model)
        .assert()
        .success()
        .stdout(concat!(
            "proctype P() provided (g.b==0)\n",
            "{\n",
            "   c!1,g.b,g.i;\n",
            "   c?1,g.b,g.i;\n",
            "}\n",
            "Dproctype Q()\n",
            "{\n",
            "/* normal */ {\n",
            "   (1);\n",
            "   (1);\n",
            "   } unless {\n",
            "   (timeout);\n",
            "   }; /* end unless */\n",
            "   atomic {\n",
            "      (1);\n",
            "      (1);\n",
            "    };\n",
            "   d_step {\n",
            "      (1);\n",
            "      (1);\n",
            "    };\n",
            "}\n",
        ));
}

/// `-I` embedded C: `c_code` bypasses `comment()` for `plunk_inline(fd, name, 1, 1)`
/// (spinlex.c:1000 — `{ ` + the raw body + ` }` and NO trailing `;`), and a `c_expr`
/// guard prints `c_expr { ` + `plunk_expr`'s raw body + `} ->`. `plunk_expr` only escapes
/// `"` when `terse && nocast`, which `comment()` resets to 0 before returning — so the
/// `-I` call site prints the body verbatim.
#[test]
fn i_repro_src_c_code_and_c_expr() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "int x;\nc_code { int cx; };\nactive proctype P() {\n  c_code { cx = 1; };\n\
         c_expr { cx > 0 } -> x = 1\n}\n",
    )
    .unwrap();
    spin()
        .current_dir(&dir)
        .arg("-I")
        .arg(&model)
        .assert()
        .success()
        .stdout(concat!(
            "proctype P()\n",
            "{\n",
            "   c_code {  cx = 1;  }\n",
            "   c_expr {  cx > 0 } ->\n",
            "   x = 1;\n",
            "}\n",
        ));
}

/// `-I` shows the LOWERED source: a `for`/`select` range is the counter-init + `do`
/// it desugars to (flow.c `for_setup`), an `inline` call is the spliced `{…}` block with
/// its actuals substituted, and a `never {}` claim is a proctype named `never_<n>`.
#[test]
fn i_repro_src_for_select_inline_and_claim() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "byte a[4];\ninline foo(v) { x = v; a[v] = v }\nint x; int i; byte w;\n\
         active proctype P() {\n  for (i : 1 .. 3) { x = i }\n  foo(2);\n\
         select (x : 1 .. 2);\n  for (w in a) { x = w }\n}\n\
         init { atomic { run P() } }\nnever { do :: skip od }\n",
    )
    .unwrap();
    spin()
        .current_dir(&dir)
        .arg("-I")
        .arg(&model)
        .assert()
        .success()
        .stdout(concat!(
            "proctype P()\n",
            "{\n",
            "   i = 1;\n",
            "   do\n",
            "   ::\n",
            "      ((i<=3));\n",
            "      x = i;\n",
            "      i = (i+1);\n",
            "\n",
            "   ::\n",
            "      else;\n",
            "      goto :b0;\n",
            "\n",
            "   od;\n",
            ":b0:\n",
            "    {\n",
            "      x = 2;\n",
            "      a[2] = 2;\n",
            "    };\n",
            "   if\n",
            "   ::\n",
            "      x = 1;\n",
            "\n",
            "   ::\n",
            "      x = 2;\n",
            "\n",
            "   fi;\n",
            "   w = 0;\n",
            "   do\n",
            "   ::\n",
            "      ((w<=3));\n",
            "      x = w;\n",
            "      w = (w+1);\n",
            "\n",
            "   ::\n",
            "      else;\n",
            "      goto :b1;\n",
            "\n",
            "   od;\n",
            ":b1:\n",
            "}\n",
            "proctype :init:()\n",
            "{\n",
            "   atomic {\n",
            "      (run P());\n",
            "    };\n",
            "}\n",
            "proctype never_0()\n",
            "{\n",
            "   do\n",
            "   ::\n",
            "      (1);\n",
            "\n",
            "   od;\n",
            ":b2:\n",
            "}\n",
        ));
}

/// `-I` with an `ltl {}` claim: the parse-time `ltl <name>: <formula>` echo (spin.y:1114)
/// still precedes the dump, but NO never claim appears — `ltl_list` (main.c:1205) only
/// writes `_spin_nvr.tmp` (and re-parses it) when `s_trail || analyze || dumptab`, none of
/// which `-I` sets. A `trace {}` event assertion is a proctype named `:trace:`.
#[test]
fn i_repro_src_ltl_echo_without_claim() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "chan c = [1] of { byte };\nbyte done;\nactive proctype P() { c!1; done = 1 }\n\
         trace { c!1 }\nltl q { [] (done == 0) }\n",
    )
    .unwrap();
    spin()
        .current_dir(&dir)
        .arg("-I")
        .arg(&model)
        .assert()
        .success()
        .stdout(concat!(
            "ltl q: [] ((done==0))\n",
            "proctype P()\n",
            "{\n",
            "   c!1;\n",
            "   done = 1;\n",
            "}\n",
            "proctype :trace:()\n",
            "{\n",
            "   c!1;\n",
            "}\n",
        ));
}

/// `-I` runs at main.c:1182 — after `loose_ends()` but BEFORE `chanaccess()` and the
/// `if(!Caccess)` block that reaches `sched()` — so it wins over `-C`, `-d` and `-a`, and
/// `-a` writes no `pan.*`.
#[test]
fn i_repro_src_precedence_over_c_d_a() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "chan c = [1] of { byte };\nactive proctype P() { c!1 }\nnotrace { c?1 }\n",
    )
    .unwrap();
    let expected = concat!(
        "proctype P()\n",
        "{\n",
        "   c!1;\n",
        "}\n",
        "proctype :notrace:()\n",
        "{\n",
        "   c?1;\n",
        "}\n",
    );
    for extra in ["-C", "-d", "-a"] {
        spin()
            .current_dir(&dir)
            .arg("-I")
            .arg(extra)
            .arg(&model)
            .assert()
            .success()
            .stdout(expected);
    }
    assert!(!dir.join("pan.c").exists(), "-I -a must not write pan.c");
}

/// C's `close_seq` "label placed incorrectly" block (flow.c:162-207) is printed VERBATIM,
/// with no `spin: … Error:` prefix and no trailing blank line: its payload already ends in
/// the newline of C's final `printf`, so rendering it through `println!` must not add a
/// second one. Shared by `-I`/`-d`/`-a` (E5-I review finding 8) — the corpus has no
/// misplaced label, so only an out-of-corpus run sees this one byte.
#[test]
fn label_placed_incorrectly_has_no_trailing_blank_line() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "byte g;\nactive proctype P() {\n  atomic { L3: g = 1 }\n}\n",
    )
    .unwrap();
    let expected = format!(
        concat!(
            "error: ({}:3) label L3 placed incorrectly\n",
            "=====> instead of  \"atomic {{ Label: statement ... }}\"\n",
            "=====> always use  \"Label: atomic {{ statement ... }}\"\n",
        ),
        model.display()
    );
    for flag in ["-I", "-d", "-a"] {
        spin()
            .current_dir(&dir)
            .arg(flag)
            .arg(&model)
            .assert()
            .failure()
            .stdout(expected.clone());
    }
}

/// `prune_opts`/`check_sequence` (flow.c:109-149), which `spin.y:616`/`:623` run at every
/// `if`/`do` reduction. `-I` is the one dispatch this port accepts `-v` on, so it is where
/// both halves are observable at once: the pruning (unconditional) and the `verbose&32`
/// `redundant skip` report.
///
/// Both bytes below were read off the oracle. Option 1 shows that a `printf` EXTENDS a run
/// of skips without ever being the element removed — the THIRD element goes, leaving the
/// print between the surviving skip and `x = 1`. Option 2 shows a candidate C reports and
/// then declines to remove, because the second skip is the option's `s->last`.
#[test]
fn i_v_reports_and_prunes_redundant_skips() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "byte x;\nactive proctype P()\n{\n  if\n  :: skip; printf(\"h\\n\"); skip; x=1\n\
         \x20\x20:: skip; skip\n  fi\n}\n",
    )
    .unwrap();
    let dump = concat!(
        "proctype P()\n",
        "{\n",
        "   if\n",
        "   ::\n",
        "      (1);\n",
        "      printf('h\\\\n');\n",
        "      x = 1;\n",
        "\n",
        "   ::\n",
        "      (1);\n",
        "      (1);\n",
        "\n",
        "   fi;\n",
        "}\n",
    );
    // Without `-v` the pruning still happens — only the report is gated (flow.c:122).
    spin()
        .current_dir(&dir)
        .arg("-I")
        .arg(&model)
        .assert()
        .success()
        .stdout(dump);
    // With `-v`, both candidates are reported: the one that was removed (line 5) and the
    // one that was kept (line 6).
    spin()
        .current_dir(&dir)
        .arg("-v")
        .arg("-I")
        .arg(&model)
        .assert()
        .success()
        .stdout(format!(
            "spin: {m}:5, redundant skip\nspin: {m}:6, redundant skip\n{dump}",
            m = model.display()
        ));
}

/// `prune_opts` returns before `check_sequence` when `context->name == claimproc`
/// (flow.c:145), so a never claim is exempt from BOTH the pruning and the report — while a
/// proctype parsed after it, with `claimproc` still set, is not. One model, both
/// directions: the claim keeps its two `(1)`s and draws no line, `P` loses one and draws
/// the only line there is.
#[test]
fn i_v_never_claim_is_exempt_from_pruning() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "byte x;\nnever {\nS:\n  if\n  :: skip; skip; goto S\n  :: goto S\n  fi\n}\n\
         active proctype P()\n{\n  if\n  :: skip; skip; x=1\n  :: x=2\n  fi\n}\n",
    )
    .unwrap();
    spin()
        .current_dir(&dir)
        .arg("-v")
        .arg("-I")
        .arg(&model)
        .assert()
        .success()
        .stdout(format!(
            concat!(
                "spin: {m}:12, redundant skip\n",
                "proctype never_0()\n",
                "{{\n",
                "S:\n",
                "   if\n",
                "   ::\n",
                "      (1);\n",
                "      (1);\n",
                "      goto S;\n",
                "\n",
                "   ::\n",
                "      goto S;\n",
                "\n",
                "   fi;\n",
                "}}\n",
                "proctype P()\n",
                "{{\n",
                "   if\n",
                "   ::\n",
                "      (1);\n",
                "      x = 1;\n",
                "\n",
                "   ::\n",
                "      x = 2;\n",
                "\n",
                "   fi;\n",
                "}}\n",
            ),
            m = model.display()
        ));
}

/// A flow-graph `fatal()` fires during the parse (`get_lab`, flow.c:688), i.e. before
/// `repro_src` is reached — so `-I` prints the error and exits 1 with no dump.
#[test]
fn i_repro_src_flow_fatal() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(&model, "active proctype P() { goto nowhere }\n").unwrap();
    spin()
        .current_dir(&dir)
        .arg("-I")
        .arg(&model)
        .assert()
        .failure()
        .stdout(predicate::str::contains(
            ", Error: undefined label nowhere\n",
        ));
}

/// `spin -Z` (preprocess only, xspin's entry point) writes the cpp output to `pan.pre`
/// in the CWD and prints NOTHING. C never had a "dump the preprocessed text" mode: cpp
/// always writes to `out1` = `"pan.pre"` (main.c:1076/1099), `-Z` just returns right
/// after via `alldone(0)` (main.c:1102-1104), and `alldone` skips its
/// `unlink(out1)` exactly when `preprocessonly` (main.c:270-272). Verified against the
/// oracle: identical 198-byte payload, oracle stdout 0 bytes.
#[test]
fn z_preprocess_only_writes_pan_pre() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(
        &model,
        "#define N 2\nbyte x;\nactive proctype P() { x = N }\n",
    )
    .unwrap();
    spin()
        .current_dir(&dir)
        .arg("-Z")
        .arg(&model)
        .assert()
        .success()
        .stdout("")
        .stderr("");
    let pre = std::fs::read_to_string(dir.join("pan.pre")).expect("-Z must write pan.pre");
    // cpp's `#line`/`# N` directives plus the model with `N` expanded.
    assert!(pre.contains("x = 2"), "pan.pre not preprocessed: {pre:?}");
    assert!(
        !dir.join("pan.c").exists(),
        "-Z must not generate a verifier"
    );
}

/// `-Z` writes `pan.pre` relative to the CWD, not next to the model (C's `out1` is the
/// bare string `"pan.pre"`, main.c:1076).
#[test]
fn z_pan_pre_goes_to_cwd_not_model_dir() {
    let modeldir = tempdir();
    let cwd = tempdir();
    let model = modeldir.join("m.pml");
    std::fs::write(&model, "active proctype P() { skip }\n").unwrap();
    spin()
        .current_dir(&cwd)
        .arg("-Z")
        .arg(&model)
        .assert()
        .success()
        .stdout("");
    assert!(cwd.join("pan.pre").exists(), "pan.pre must land in the CWD");
    assert!(!modeldir.join("pan.pre").exists());
}

/// C matches `-run`/`-replay`/`-search`/`-simulate` with `strcmp(&argv[1][1], …)`
/// (main.c:948/993/1005/1008) BEFORE the single-letter `case 'r'`/`case 's'` meaning.
/// Dispatching on `argv[1][1]` alone silently turned `-run`/`-replay` into `-r` and
/// `-search`/`-simulate` into `-s` — a drop-in binary running a random simulation where
/// the user asked for a verification.
#[test]
fn run_search_replay_are_not_r_and_s() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(&model, "byte v;\nactive proctype P() { v = 1 }\n").unwrap();
    // `-run`/`-search` set C's `buzzed`: generate, compile and RUN pan. The observable
    // that separates them from `-r`/`-s` is that they produce a VERIFICATION report, never
    // a simulation trace. (`-replay` re-execs `spin -t`, which is not ported.)
    if have_gcc() {
        for flag in ["-run", "-search"] {
            let o = spin()
                .current_dir(&dir)
                .arg(flag)
                .arg(&model)
                .output()
                .unwrap();
            let out = String::from_utf8_lossy(&o.stdout);
            assert!(
                out.contains("Full statespace search for:"),
                "{flag} must verify, not simulate; stdout: {out}"
            );
            assert!(
                !out.contains("process created"),
                "{flag} must not run a simulation; stdout: {out}"
            );
            let _ = std::fs::remove_file(dir.join("pan"));
        }
    }
    spin()
        .current_dir(&dir)
        .arg("-replay")
        .arg(&model)
        .assert()
        .failure()
        .stderr(predicate::str::contains("-replay"));
    // `-simulate` is an EXACT no-op in C (`break;`), so it must run the DEFAULT
    // simulation — in particular without turning on `-s` send events.
    let plain = spin()
        .current_dir(&dir)
        .args(["-n1", "-u5"])
        .arg(&model)
        .output()
        .unwrap();
    let simulate = spin()
        .current_dir(&dir)
        .args(["-simulate", "-n1", "-u5"])
        .arg(&model)
        .output()
        .unwrap();
    assert_eq!(plain.stdout, simulate.stdout, "-simulate must be a no-op");
}

/// `samecase` (main.c:957-992) consumes EVERY remaining `-` argument as a flag for the
/// generated verifier, `-ltl <name>` / `-link <file>` swallowing one more, and then backs
/// up one so the model file is still found. Verified against the oracle: each of these
/// reaches the same "no filename specified" vs "has a filename" decision C does.
#[test]
fn run_consumes_trailing_pan_flags() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(&model, "byte v;\nactive proctype P() { v = 1 }\n").unwrap();
    // With a model file the flags reach pan, and the model file is still found — so the
    // run never reports itself as file-less. (`-ltl p` names a claim this model does not
    // have and `-link extra.c` names a missing file, so those two legitimately fail
    // downstream in pan / the compiler; what matters is WHERE the failure comes from.)
    for extra in [vec!["-bfs"], vec!["-DNP", "-a"], vec!["-W"]] {
        let mut c = spin();
        c.current_dir(&dir).arg("-run");
        for e in &extra {
            c.arg(e);
        }
        let o = c.arg(&model).output().unwrap();
        assert!(
            !String::from_utf8_lossy(&o.stderr).contains("no filename specified"),
            "{extra:?}: the model file must still be found"
        );
        let _ = std::fs::remove_file(dir.join("pan"));
    }
    // No model file at all: the inner loop eats `-bfs`, so C reports the missing file
    // (main.c:1134) rather than the unsupported feature — the gate runs after.
    spin()
        .current_dir(&dir)
        .args(["-run", "-bfs"])
        .assert()
        .failure()
        .stderr("spin: error, no filename specified\n");
}

/// `-x` and `-run`/`-search`/`-replay` both claim the run via C's `buzzed`, so combining
/// them is fatal — with the word order depending on which came first (`main.c:951` vs
/// `:1029`). No file has been read at that point, so C's prefix is the literal
/// `nofilename:1`. Verified byte-identical against the oracle including exit code.
#[test]
fn x_combined_with_run_is_fatal() {
    let dir = tempdir();
    let model = dir.join("m.pml");
    std::fs::write(&model, "byte v;\nactive proctype P() { v = 1 }\n").unwrap();
    for flag in ["-run", "-search", "-replay"] {
        spin()
            .current_dir(&dir)
            .arg("-x")
            .arg(flag)
            .arg(&model)
            .assert()
            .failure()
            .stdout("spin: nofilename:1, Error: cannot combine -x with -run -replay or -search\n");
    }
    if !have_gcc() {
        return;
    }
    // A second `-run` is NOT fatal — the inner loop reached it first and forwarded it to
    // pan as a runtime flag. Only the OUTER loop's `case 'x'` / `samecase` guards can
    // fire. Ground truth: the oracle compiles and runs, and pan reports the forwarded
    // `-run` as a trail-replay request it cannot satisfy.
    let o = spin()
        .current_dir(&dir)
        .args(["-run", "-run"])
        .arg(&model)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("there are 0 trail files"), "stdout: {out}");
    let _ = std::fs::remove_file(dir.join("pan"));
    // `-run -x` is likewise NOT fatal: the inner loop swallows `-x` as a pan runtime flag,
    // so it never reaches spin's own `case 'x'`, and the verification runs normally.
    let o = spin()
        .current_dir(&dir)
        .args(["-run", "-x"])
        .arg(&model)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("Full statespace search for:"), "stdout: {out}");
}

/// A bare `-`: C's loop guard is only `argv[1][0] == '-'` (main.c:900), so it enters,
/// reads `argv[1][1] == '\0'` and falls to `default: usage()`. The port required
/// `len >= 2`, so `-` fell out of the loop and became the model FILENAME — cpp then read
/// stdin and it printed `0 processes created` with exit 0.
#[test]
fn bare_dash_prints_usage() {
    spin()
        .arg("-")
        .assert()
        .failure()
        .stdout(predicate::str::starts_with(
            "use: spin [-option] ... [-option] file\n",
        ));
    // Even with a model argument following it — C never gets that far.
    spin()
        .args(["-", "/no/such/file.pml"])
        .assert()
        .failure()
        .stdout(predicate::str::starts_with("use: spin"));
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
