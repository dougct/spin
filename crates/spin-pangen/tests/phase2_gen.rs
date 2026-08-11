//! ROADMAP Stage P, Phase 2 — the generator-side steps (2.1, 2.2, 2.3, 2.5, 2.10,
//! 2.11, 2.12, 2.13), plus the second `run`-priority range check found while doing 2.2.
//!
//! Every expected string here is GROUND TRUTH captured from the frozen C oracle
//! (`tools/oracle/spin-oracle`), each run in its own empty scratch directory under
//! `/tmp` — never a shared CWD, which silently corrupts `spin -a` (it writes and then
//! reads back `pan.pre`/`_spin_nvr.tmp`). The oracle command and its output are quoted
//! above each case, so a reviewer can re-derive the expectation without the binary.
//!
//! These are PORT-SIDE assertions rather than a live differential on purpose: the
//! differential is how the values were obtained, but a test that skips when the oracle
//! is missing is a test that can silently stop checking. Nothing here needs the oracle
//! at run time and nothing here can be skipped.
//!
//! None of these models is in the 78-model corpus; each step was separately measured to
//! move zero corpus bytes (all 6 artifacts x 78 models, plus `-d`/`-pp`/3 sim modes).

use spin_pangen::{dumptab, generate};

/// Parse `src` and generate, returning the six artifacts' owner or the rendered fatal.
fn gen(src: &str) -> Result<spin_pangen::GeneratedPan, String> {
    let prog = spin_parser::parse_program(src).map_err(|e| format!("parse: {e}"))?;
    generate(&prog, "m.pml").map_err(|e| e.to_string())
}

/// The rendered fatal text for a model the port must reject, or a panic if it accepted.
fn fatal(src: &str) -> String {
    match gen(src) {
        Ok(_) => panic!("expected a fatal, got artifacts"),
        Err(e) => e,
    }
}

fn dump(src: &str) -> String {
    let prog = spin_parser::parse_program(src).expect("parse");
    // `.1` is the `_spin_nvr.tmp` text (ROADMAP 6.5); `-d`'s stdout is `.0`.
    dumptab(&prog, "m.pml").expect("dumptab").0
}

fn pan_h(src: &str) -> String {
    String::from_utf8(gen(src).expect("generate").pan_h).expect("utf8")
}

fn pan_c(src: &str) -> String {
    String::from_utf8(gen(src).expect("generate").pan_c).expect("utf8")
}

fn pan_m(src: &str) -> String {
    String::from_utf8(gen(src).expect("generate").pan_m).expect("utf8")
}

// ===========================================================================
// 2.1 — B2: `NTIM` was write-never (main.c:1382-1385).
// ===========================================================================

/// A `timeout` inside a never claim moves from `Etimeouts` to `Ntimeouts`, so pan.h
/// gets `#define NTIM 1` and NOT `ETIM`.
///
/// Oracle: `spin -a m.pml` on
/// `byte g; never { do :: timeout -> break :: else od } active proctype P(){ g=1 }`
/// emits `#define NTIM\t1` and no `ETIM`; all six pan.* then match the port exactly.
#[test]
fn ntim_counts_a_claim_timeout() {
    let h =
        pan_h("byte g;\nnever { do :: timeout -> break :: else od }\nactive proctype P(){ g=1 }\n");
    assert!(h.contains("#define NTIM\t1\n"), "pan.h lacks NTIM:\n{h}");
    assert!(
        !h.contains("#define ETIM"),
        "claim timeout leaked into ETIM"
    );
}

/// The other direction, so the `else` cannot be "always taken": a `timeout` in a
/// PROCTYPE body is still `Etimeouts`. (All four corpus timeouts are of this shape,
/// which is why NTIM stayed 0 and the missing `else` was invisible.)
#[test]
fn etim_still_counts_a_proctype_timeout() {
    let h = pan_h("byte g;\nactive proctype P(){ timeout -> g=1 }\n");
    assert!(h.contains("#define ETIM\t1\n"), "pan.h lacks ETIM:\n{h}");
    assert!(
        !h.contains("#define NTIM"),
        "proctype timeout leaked into NTIM"
    );
}

// ===========================================================================
// 2.2 — B5: `runnable`'s start-weight range check (sched.c:70-72).
// ===========================================================================

const PRIO_RANGE: &str = "spin: m.pml:1, Error: bad process priority, valid range: 1..255";

/// Oracle: `spin -a m.pml` on `active proctype Q() priority 0 { skip }`
///   exit 1, no files written, stdout `spin: m.pml:1, Error: bad process priority, valid range: 1..255`
#[test]
fn active_priority_zero_is_fatal() {
    assert_eq!(
        fatal("active proctype Q() priority 0 { skip }\n"),
        PRIO_RANGE
    );
}

/// Same at the top of the range (256 and 300 both measured).
#[test]
fn active_priority_above_255_is_fatal() {
    assert_eq!(
        fatal("active proctype Q() priority 256 { skip }\n"),
        PRIO_RANGE
    );
    assert_eq!(
        fatal("active proctype Q() priority 300 { skip }\n"),
        PRIO_RANGE
    );
}

/// `init` reaches the same `runnable` (spin.y:193).
#[test]
fn init_priority_out_of_range_is_fatal() {
    assert_eq!(fatal("init priority 0 { skip }\n"), PRIO_RANGE);
    assert_eq!(fatal("init priority 300 { skip }\n"), PRIO_RANGE);
}

/// C's `lineno` at the proctype's closing reduction is the body's `}` line, not the
/// header's. Oracle: the same model with the header on line 3 and `}` on line 8
/// reports `m.pml:8`.
#[test]
fn priority_fatal_reports_the_body_end_line() {
    let src = "byte g;\n\nactive proctype Q()\n   priority 0\n{\n   g = 1;\n   g = 2\n}\n";
    assert_eq!(
        fatal(src),
        "spin: m.pml:8, Error: bad process priority, valid range: 1..255"
    );
}

/// The exemptions — `runnable` is only called for a process C actually starts, so
/// these must NOT be rejected. Each measured on the oracle as exit 0 + six pan.*.
#[test]
fn priority_range_check_exempts_what_c_exempts() {
    // A PASSIVE proctype: `mk_rdy` only, never `runnable`.
    gen("proctype Q() priority 0 { skip }\ninit { run Q() }\n").expect("passive priority 0");
    gen("proctype Q() priority 300 { skip }\ninit { run Q() }\n").expect("passive priority 300");
    // `active [0]`: the `$1->val > 0` guard (spin.y:146) skips the whole branch.
    gen("active [0] proctype Q() priority 0 { skip }\ninit{skip}\n").expect("active [0]");
    // The valid ends of the range.
    gen("active proctype Q() priority 1 { skip }\n").expect("priority 1");
    gen("active proctype Q() priority 255 { skip }\n").expect("priority 255");
    // No clause at all is weight 1, not weight 0 — the whole reason 2.3 comes first.
    gen("active proctype Q() { skip }\n").expect("no clause");
    gen("init { skip }\n").expect("init, no clause");
}

// ===========================================================================
// 2.2b (NOT in the ROADMAP) — the SECOND range check, on a `run`
// (pangen2.c:2468-2470). Different site, different message, different range.
// ===========================================================================

/// Oracle: `spin -a m.pml` on a `run Q() priority 300` at line 5 →
///   exit 1, no files, `spin: m.pml:5, Error: bad process in run Q, valid range: 1..255`
#[test]
fn run_priority_above_255_is_fatal() {
    let src =
        "proctype Q(){skip}\nbyte g;\ninit {\n  g = 1;\n  run Q() priority 300;\n  g = 2\n}\n";
    assert_eq!(
        fatal(src),
        "spin: m.pml:5, Error: bad process in run Q, valid range: 1..255"
    );
    let src256 =
        "proctype Q(){skip}\nbyte g;\ninit {\n  g = 1;\n  run Q() priority 256;\n  g = 2\n}\n";
    assert_eq!(
        fatal(src256),
        "spin: m.pml:5, Error: bad process in run Q, valid range: 1..255"
    );
}

/// C's comment says so outright — `/* 0 itself is allowed */` — and the range test is
/// `< 0 || > 255`, not `< 1`, despite what the message says. Measured: exit 0.
#[test]
fn run_priority_zero_is_allowed() {
    gen("proctype Q(){skip}\ninit { run Q() priority 0 }\n").expect("run priority 0");
}

/// The line is the RUN's own step, not the enclosing compound's. `walk::stmt_visit`
/// descends into `if`/`do` options and `atomic`/`d_step`/block bodies, so using it per
/// step attributed every nested `run` to the `if` that contained it (review MAJOR 1);
/// the walker now visits each statement's OWN expressions and descends into
/// sub-sequences separately, so each nested step supplies its own line.
/// Ground truth: `spin -a` reports `m.pml:5` for both shapes.
#[test]
fn run_priority_fatal_reports_the_nested_run_line() {
    for (tag, src) in [
        (
            "if",
            "proctype Q() { skip }\ninit {\n  if\n  :: 1 ->\n     run Q() priority 300\n  fi\n}\n",
        ),
        (
            "atomic",
            "proctype Q() { skip }\ninit {\n  atomic {\n    skip;\n    run Q() priority 300\n  }\n}\n",
        ),
    ] {
        assert_eq!(
            fatal(src),
            "spin: m.pml:5, Error: bad process in run Q, valid range: 1..255",
            "case {tag}"
        );
    }
}

/// C reports the RUN NODE's own line (`lineno = now->ln`, pangen2.c:2394), which
/// `nn($2, RUN, $5, ZN)` stamped from the proctype-NAME token (spin.y:836, `nn` arm 1,
/// main.c:1344-1346) — not the enclosing statement's line. Both directions are pinned,
/// on a pair that differs by ONE newline, so a regression to "the step's line" fails:
///
/// * `g = run Q() priority 300` on line 4 → `m.pml:4` (node and step agree)
/// * `g =` on line 4, `run Q() priority 300` on line 5 → `m.pml:5` (they do not)
///
/// Ground truth: `spin -a` on the split form says `m.pml:5`; the port said `m.pml:4`
/// before `Expr::Run` carried a line.
#[test]
fn run_priority_fatal_reports_the_run_node_line_not_the_step() {
    let joined = fatal("proctype Q() { skip }\nbyte g;\ninit {\n  g = run Q() priority 300\n}\n");
    assert_eq!(
        joined,
        "spin: m.pml:4, Error: bad process in run Q, valid range: 1..255"
    );
    let split =
        fatal("proctype Q() { skip }\nbyte g;\ninit {\n  g =\n     run Q() priority 300\n}\n");
    assert_eq!(
        split,
        "spin: m.pml:5, Error: bad process in run Q, valid range: 1..255"
    );
}

/// KNOWN RESIDUAL, pinned so it cannot be mistaken for agreement: with ACTUAL PARAMETERS
/// C's `lineno` at the fatal is no longer the RUN node's. `putstmnt` re-enters itself per
/// argument (`cat2(", ", v->lft)`, pangen2.c:2450) and `check_param_count` then sets
/// `lineno = m->lft->ln` (sched.c:264) — the `,`-list head, which `nn(ZN, ',', $1, $3)`
/// inherits from its TAIL (`nn` arm 2), i.e. the LAST actual parameter. On `run Q(` /
/// `1,` / `2) priority 300` at lines 3-5 the oracle says `m.pml:5`; the port says
/// `m.pml:3`, the RUN node's line. Closing it needs an `ln` on every argument
/// expression — the full `nn()` widening, not a line on the RUN node.
#[test]
fn run_priority_fatal_with_args_reports_the_run_node_a_known_residual() {
    let f = fatal(
        "proctype Q(byte a; byte b) { skip }\ninit {\n  run Q(\n  1,\n  2) priority 300\n}\n",
    );
    assert_eq!(
        f,
        "spin: m.pml:3, Error: bad process in run Q, valid range: 1..255"
    );
}

// ===========================================================================
// 2.3 — B4: `priority 0` was indistinguishable from no clause (spin.y:875-876).
// ===========================================================================

/// The roadmap's probe. `run Q() priority 0` must bump `has_priority` on the CLAUSE,
/// which turns on HAS_PRIORITY + HAS_ENABLED + NOREDUCE in pan.h and adds the two
/// `if (TstOnly) return (II+1 == now._nr_pr);` blocks to pan.m.
///
/// Oracle: `spin -a m.pml` on `proctype Q(){skip} init{run Q() priority 0}` — all six
/// artifacts then match the port byte-for-byte.
#[test]
fn run_priority_zero_counts_as_a_priority_clause() {
    let src = "proctype Q(){skip}\ninit { run Q() priority 0 }\n";
    let h = pan_h(src);
    assert!(h.contains("#define HAS_PRIORITY\t1\n"), "pan.h:\n{h}");
    assert!(h.contains("#define HAS_ENABLED\t1\n"), "pan.h:\n{h}");
    assert!(
        h.contains("#ifndef NOREDUCE\n\t#define NOREDUCE\t1\n#endif\n"),
        "pan.h:\n{h}"
    );
    let m = pan_m(src);
    assert_eq!(
        m.matches("if (TstOnly)\n\t\t\treturn (II+1 == now._nr_pr);")
            .count(),
        2,
        "pan.m:\n{m}"
    );
}

/// The negative control, so the assertion above cannot pass vacuously: with NO clause
/// the same model has none of those defines.
#[test]
fn run_without_a_priority_clause_sets_nothing() {
    let h = pan_h("proctype Q(){skip}\ninit { run Q() }\n");
    assert!(!h.contains("#define HAS_PRIORITY"), "pan.h:\n{h}");
    assert!(!h.contains("#define HAS_ENABLED"), "pan.h:\n{h}");
}

/// The HEADER arm of the same production. `active proctype Q() priority 0` is a fatal
/// (2.2), so the only shape that can distinguish "clause present" from "value 0" on a
/// header is a PASSIVE proctype — `runnable` is never called for it, so nothing rejects
/// it, and C still counted the clause when it reduced.
///
/// Ground truth: `spin -a` on `proctype Q() priority 0 {skip} init{run Q()}` emits
/// `HAS_PRIORITY 1` and `HAS_ENABLED 1`; all six artifacts match the port.
#[test]
fn passive_header_priority_zero_counts_as_a_clause() {
    let h = pan_h("proctype Q() priority 0 { skip }\ninit { run Q() }\n");
    assert!(h.contains("#define HAS_PRIORITY\t1\n"), "pan.h:\n{h}");
    assert!(h.contains("#define HAS_ENABLED\t1\n"), "pan.h:\n{h}");
    // Negative control: no clause at all on the same shape sets neither.
    let plain = pan_h("proctype Q() { skip }\ninit { run Q() }\n");
    assert!(!plain.contains("#define HAS_PRIORITY"), "pan.h:\n{plain}");
}

/// The clause is still counted when it carries a normal value (regression lock on the
/// pre-existing behaviour the `Option` rewrite had to preserve).
#[test]
fn run_priority_nonzero_still_counts() {
    let h = pan_h("proctype Q(){skip}\ninit { run Q() priority 3 }\n");
    assert!(h.contains("#define HAS_PRIORITY\t1\n"), "pan.h:\n{h}");
}

/// An inline ACTUAL the body throws away still counts: C reduces `Opt_priority` while
/// parsing the actual (spin.y:875-876), long before inline substitution can discard it,
/// so `has_priority` is already bumped. `Program.3` is the port's record of those
/// actuals (W20) and `scan_inline_actuals` had no `Expr::Run` arm at all, so the whole
/// clause vanished (review BLOCKING 1).
///
/// Ground truth: `spin -a` on this model emits `HAS_PRIORITY 1`, `HAS_ENABLED 1`,
/// `NOREDUCE 1` and two `II+1 == now._nr_pr` blocks; all six artifacts then match.
#[test]
fn run_priority_clause_in_a_discarded_inline_actual_counts() {
    let src = "proctype Q() { skip }\ninline ignore(x) { skip }\n\
               init { ignore(run Q() priority 0); run Q() }\n";
    let h = pan_h(src);
    assert!(h.contains("#define HAS_PRIORITY\t1\n"), "pan.h:\n{h}");
    assert!(h.contains("#define HAS_ENABLED\t1\n"), "pan.h:\n{h}");
    assert!(
        h.contains("#ifndef NOREDUCE\n\t#define NOREDUCE\t1\n#endif\n"),
        "pan.h:\n{h}"
    );
    // The negative control: the same model without the clause sets none of them, so the
    // assertion above cannot pass for an implementation that always counts.
    let plain = pan_h(
        "proctype Q() { skip }\ninline ignore(x) { skip }\ninit { ignore(run Q()); run Q() }\n",
    );
    assert!(!plain.contains("#define HAS_PRIORITY"), "pan.h:\n{plain}");
}

// ===========================================================================
// 2.10 — PD-F: `printm()` lost its `_unnamed_` default arm (sym.c:397-401).
// ===========================================================================

const UNNAMED_ARM: &str =
    "\tif (strcmp(s, \"_unnamed_\") == 0)\n\tswitch (x) {\n\tdefault: Printf(\"%d\", x); return;\n\t}\n";

/// Rendering a bare mtype CONSTANT into a comment calls `find_mtype_list("_unnamed_")`,
/// which CREATES the list when the model declared only NAMED ones — and `printm`, emitted
/// at the end of `gensrc`, then gets a leading default-only arm for it.
///
/// Oracle: `spin -a m.pml` on the `d03_mtype_named` probe emits, in this order,
/// `_unnamed_` (default only), `Fruit`, `Colour`. All six artifacts match the port.
#[test]
fn printm_gains_the_unnamed_arm_for_a_named_mtype_constant() {
    let c = pan_c(
        "mtype:Colour = { red, green, blue };\nmtype:Fruit  = { apple, pear };\n\
         mtype:Colour c = red;\nmtype:Fruit  f = pear;\n\
         active proctype P() { c = blue; f = apple; printm(c) }\n",
    );
    let printm = c.split("printm(int x, char *s)").nth(1).expect("no printm");
    assert!(
        printm.starts_with(&format!(
            "\n{{\n\tif (!s) {{ s = \"_unnamed_\"; }}\n{UNNAMED_ARM}"
        )),
        "printm body:\n{}",
        &printm[..printm.find("\n}\n").unwrap_or(printm.len())]
    );
}

/// Four negative controls, each measured on the oracle as producing NO `_unnamed_` arm.
/// Without them the assertion above would pass for an implementation that always emits
/// the arm.
#[test]
fn printm_omits_the_unnamed_arm_when_c_does() {
    // No mtype constant is rendered anywhere.
    assert!(
        !pan_c("mtype:Colour = { red, green, blue };\nactive proctype P() { skip }\n")
            .contains(UNNAMED_ARM)
    );
    // `printm(c)` on a VARIABLE: `comwork`'s NAME case, no constant.
    assert!(!pan_c(
        "mtype:Colour = { red, green, blue };\nmtype:Colour c = red;\nactive proctype P() { printm(c) }\n"
    )
    .contains(UNNAMED_ARM));
    // `printm(blue)` on a CONSTANT: C's PRINTM arm prints the number directly and never
    // reaches `comwork` (pangen3.c:475), so the list is not created.
    assert!(
        !pan_c("mtype:Colour = { red, green, blue };\nactive proctype P() { printm(blue) }\n")
            .contains(UNNAMED_ARM)
    );
    // A global initializer is not a rendered statement.
    assert!(!pan_c(
        "mtype:Colour = { red, green, blue };\nmtype:Fruit = { apple, pear };\nactive proctype P() { skip }\n"
    )
    .contains(UNNAMED_ARM));
}

/// A DECLARED `_unnamed_` list keeps its declaration position (it is found, not
/// created), so the arm is NOT hoisted to the front and carries its real cases. This is
/// the shape the corpus has (`Examples/test_mtype.pml`), which is why 2.10 moves no
/// corpus byte. Oracle: `Colour` first, then `_unnamed_` with `two`/`one`.
#[test]
fn a_declared_unnamed_list_keeps_its_position() {
    let c = pan_c(
        "mtype = { one, two };\nmtype:Colour = { red, green, blue };\n\
         mtype:Colour c = red;\nactive proctype P() { c = blue }\n",
    );
    let printm = c.split("printm(int x, char *s)").nth(1).expect("no printm");
    let colour = printm.find("\"Colour\"").expect("no Colour arm");
    let unnamed = printm
        .find("\"_unnamed_\") == 0")
        .expect("no _unnamed_ arm");
    assert!(colour < unnamed, "the declared list was hoisted:\n{printm}");
    assert!(printm.contains("case 1: Printf(\"two\"); return;"));
}

// ===========================================================================
// 2.11 — PD-E: `-d` printed the wrong proctype count (spin.y:134 / :152).
// ===========================================================================

/// `symvar` prints `eval(sym->ini)`, which is the ACTIVE INSTANCE COUNT only when the
/// count is positive (`if (dumptab) $3->sym->ini = $1;` inside the `$1->val > 0`
/// branch) — including `active [NAME]`, resolved through NAME's const initializer.
///
/// Oracle: `spin -d m.pml` on `byte n = 3; active [n] proctype P() { skip }` prints
/// `proctype\tP\t3\t<:global:>\t<variable>\t{scope _}`.
#[test]
fn dumptab_active_name_count() {
    let d = dump("byte n = 3;\nactive [n] proctype P() { skip }\n");
    assert!(d.contains("proctype\tP\t3\t"), "-d:\n{d}");
}

/// Otherwise `ini` is still the `proctype:` node, whose `val` is the D_proctype flag —
/// 1 for `D_proctype`, 0 for `proctype`. Oracle: `proctype\tW\t1` and `proctype\tP\t0`.
#[test]
fn dumptab_dproctype_flag() {
    assert!(dump("D_proctype W() { skip }\ninit { run W() }\n").contains("proctype\tW\t1\t"));
    assert!(dump("proctype P() { skip }\ninit { run P() }\n").contains("proctype\tP\t0\t"));
}

/// The remaining measured shapes, including the two that already agreed (so the change
/// is pinned as a no-op there) and the `n == 0` corner where the count loses to the flag.
#[test]
fn dumptab_proctype_value_covers_every_shape() {
    for (src, want) in [
        ("active [3] proctype P() { skip }\n", "proctype\tP\t3\t"),
        ("active proctype P() { skip }\n", "proctype\tP\t1\t"),
        ("active D_proctype W() { skip }\n", "proctype\tW\t1\t"),
        ("active [2] D_proctype W() { skip }\n", "proctype\tW\t2\t"),
        (
            "byte n = 3;\nactive [n] D_proctype W() { skip }\n",
            "proctype\tW\t3\t",
        ),
        // `active [n]` with n == 0: the `$1->val > 0` guard fails, so the flag (0) wins.
        (
            "byte n = 0;\nactive [n] proctype P() { skip }\ninit{skip}\n",
            "proctype\tP\t0\t",
        ),
    ] {
        let d = dump(src);
        assert!(d.contains(want), "want {want:?} for {src:?}, got:\n{d}");
    }
}

// ===========================================================================
// 2.12 — PD-T: the `d_step` `illegal()` fatals lost their first line
//        (dstep.c:102-107).
// ===========================================================================

/// Oracle: `spin -a m.pml` on the `r18_dstep_remote` probe prints TWO lines,
///   illegal operator in 'd_step:' '((Q[1]._p==L))'
///   spin: m.pml:3, Error: 'remote reference in d_step'
/// The port now emits the first verbatim; the second's `<file>:<line>` prefix is a
/// documented residual (C's `lineno` there is the REMOTE REF NODE's, which the AST does
/// not carry — measured on a guard split across two lines).
#[test]
fn dstep_remote_ref_prints_the_illegal_operator_line() {
    assert_eq!(
        fatal(
            "byte g;\nproctype Q() { L: g = 1 }\n\
             active proctype P() { run Q(); d_step { (Q[1]@L) -> g = 2 } }\n"
        ),
        "illegal operator in 'd_step:' '((Q[1]._p==L))'\n\
         spin: Error: 'remote reference in d_step'\n"
    );
}

/// The rendered element is C's, not a guess: an `assert`, a remote VARIABLE, a compound
/// guard and a `run` all reproduce the oracle's exact text. Each was measured.
#[test]
fn dstep_illegal_line_matches_the_oracle_on_every_shape() {
    for (src, want) in [
        (
            "byte g;\nproctype Q() { L: g = 1 }\nactive proctype P() { run Q(); d_step { assert(Q[1]@L) } }\n",
            "illegal operator in 'd_step:' 'assert((Q[1]._p==L))'\nspin: Error: 'remote reference in d_step'\n",
        ),
        (
            "byte g;\nproctype Q() { byte v; v = 1 }\nactive proctype P() { run Q(); d_step { (Q[1]:v == 1) -> g = 2 } }\n",
            "illegal operator in 'd_step:' '((Q[1].v==1))'\nspin: Error: 'remote reference in d_step'\n",
        ),
        (
            "byte g;\nproctype Q() { L: g = 1 }\nactive proctype P() {\n  run Q();\n  d_step {\n    g = 8;\n    (1 &&\n       Q[1]@L) -> g = 2\n  }\n}\n",
            "illegal operator in 'd_step:' '((1&&(Q[1]._p==L)))'\nspin: Error: 'remote reference in d_step'\n",
        ),
        (
            "byte g;\nproctype Q() { g = 1 }\nactive proctype P() { d_step { g = 8; run Q() } }\n",
            "illegal operator in 'd_step:' '(run Q())'\nspin: Error: 'run operator in d_step'\n",
        ),
    ] {
        assert_eq!(fatal(src), want, "for {src:?}");
    }
}

/// The negative control. `'run' in d_step sequence (use atomic)` is a bare `fatal()`
/// inside `putstmnt` (pangen2.c:2443), NOT an `illegal()`, so C prints nothing before
/// it — measured, and the port must not invent a line here either.
#[test]
fn dstep_codegen_run_fatal_has_no_illegal_line() {
    assert_eq!(
        fatal("byte g;\nproctype Q() { g = 1 }\nactive proctype P() {\n  d_step {\n    g = 8;\n    g = run Q()\n  }\n}\n"),
        "spin: Error: 'run' in d_step sequence (use atomic)"
    );
}

/// KNOWN INCOMPLETE, asserted as such. When the remote reference sits in a `for` BOUND,
/// C's reported element is the loop CONDITION its `for` lowering synthesizes, and the
/// oracle prints
///
/// ```text
/// illegal operator in 'd_step:' '((i<=(Q[1]._p==L)))'
/// spin: m.pml:5, Error: 'remote reference in d_step'
/// ```
///
/// The port has no such node when `check_fatals` runs: `forsel::lower` only rewrites the
/// `for (x in …)` form, and the range form is lowered later, inside `spin_flow::build`.
/// So the port prints the message alone.
///
/// This test pins the ONE property that is actually decided — that the port does not
/// invent a line from the wrong node (an earlier draft rendered an empty `''` here) —
/// and records the oracle's real output next to it so the row cannot be mistaken for
/// agreement. It is NOT a claim that one line is correct output. The residual is tracked
/// with `pdr.dstep_for_remote`, whose sibling shape reaches a different C fatal entirely.
#[test]
fn dstep_for_bound_illegal_line_is_a_known_residual() {
    let f = fatal(
        "byte g;\nproctype Q() { L: g = 1 }\n\
         active proctype P() { run Q(); d_step { byte i; for (i : 1 .. (Q[1]@L)) { g = 2 } } }\n",
    );
    // What the port produces today...
    assert_eq!(f, "spin: Error: 'remote reference in d_step'");
    // ...which is NOT what the oracle produces. Pinned so the gap stays visible and so
    // an implementation that starts rendering a WRONG element still fails here.
    assert!(
        !f.contains("illegal operator"),
        "an `illegal operator` line appeared — if it is the oracle's \
         `illegal operator in 'd_step:' '((i<=(Q[1]._p==L)))'`, delete this test and \
         assert the full two-line output instead; if it is anything else, it is invented: {f}"
    );
}

// ===========================================================================
// 2.13 — PD-R: `unknown labelname` lost `fix_dest`'s lines (flow.c:741-746).
// ===========================================================================

/// Oracle: `spin -a m.pml` on the `r14_remote_bad_label` probe prints THREE lines,
///   spin: label 'NOSUCH' (proctype Q)
///   spin: m.pml:3, Error: unknown label 'NOSUCH' near 'NOSUCH'
///   spin: m.pml:3, Error: unknown labelname: NOSUCH
/// All three now, byte for byte. The middle one is `fix_dest`'s `non_fatal`
/// (flow.c:743) at the LABEL TOKEN's line; the third is `remotelab`'s fatal at the same
/// line (`lineno = n->ln`, sched.c:1122).
#[test]
fn unknown_remote_label_prints_the_fix_dest_line() {
    assert_eq!(
        fatal(
            "byte g;\nproctype Q() { g = 1 }\n\
             active proctype P() { run Q(); (Q[0]@NOSUCH) -> skip }\n"
        ),
        "spin: label 'NOSUCH' (proctype Q)\n\
         spin: m.pml:3, Error: unknown label 'NOSUCH' near 'NOSUCH'\n\
         spin: m.pml:3, Error: unknown labelname: NOSUCH\n"
    );
}

/// The line both `fix_dest` and `remotelab` report is the LABEL token's, not the
/// statement's and not the proctype name's: `rem_lab` builds the `'q'` and `EQ` nodes
/// from all-null `nn`s (main.c:1429-1431), stamped with the lexer `lineno` at a DEFAULT
/// reduction that pulls no lookahead. Pinned in both directions on a one-newline pair.
/// Ground truth: the oracle reports `m.pml:3` for the joined form and `m.pml:4` for the
/// split one.
#[test]
fn unknown_remote_label_line_is_the_label_token() {
    let joined = fatal(
        "byte g;\nproctype Q() { g = 1 }\n\
         active proctype P() { run Q(); (Q[0]@NOSUCH)\n-> skip }\n",
    );
    assert!(
        joined.contains("spin: m.pml:3, Error: unknown label 'NOSUCH' near 'NOSUCH'\n"),
        "{joined}"
    );
    let split = fatal(
        "byte g;\nproctype Q() { g = 1 }\n\
         active proctype P() { run Q(); (Q[0]@\nNOSUCH) -> skip }\n",
    );
    assert!(
        split.contains("spin: m.pml:4, Error: unknown label 'NOSUCH' near 'NOSUCH'\n"),
        "{split}"
    );
    assert!(
        split.contains("spin: m.pml:4, Error: unknown labelname: NOSUCH\n"),
        "{split}"
    );
}

/// `main.c:1253` appends ` near '<yytext>'` only when `strlen(yytext) > 1`, and at this
/// reduction `yytext` is the label NAME the lexer last scanned — so a ONE-CHARACTER
/// label drops the tail. Both directions, because a branch that can only be taken one
/// way is not a check. Ground truth: `@N` -> no ` near`, `@NN` -> ` near 'NN'`.
#[test]
fn unknown_remote_label_near_tail_needs_a_multichar_label() {
    let one = fatal(
        "byte g;\nproctype Q() { g = 1 }\n\
         active proctype P() { run Q(); (Q[0]@N) -> skip }\n",
    );
    assert!(
        one.contains("spin: m.pml:3, Error: unknown label 'N'\n"),
        "{one}"
    );
    let two = fatal(
        "byte g;\nproctype Q() { g = 1 }\n\
         active proctype P() { run Q(); (Q[0]@NN) -> skip }\n",
    );
    assert!(
        two.contains("spin: m.pml:3, Error: unknown label 'NN' near 'NN'\n"),
        "{two}"
    );
}

/// `fix_dest`'s third line, when the reference names the proctype it sits in
/// (`if (context == a)`, flow.c:744). Oracle prints it after the `non_fatal`.
#[test]
fn remote_ref_inside_the_same_proctype_adds_its_line() {
    assert_eq!(
        fatal("byte g;\nactive proctype P() { (P[0]@NOSUCH) -> skip }\n"),
        "spin: label 'NOSUCH' (proctype P)\n\
         spin: m.pml:2, Error: unknown label 'NOSUCH' near 'NOSUCH'\n\
         spin: cannot remote ref a label inside the same proctype\n\
         spin: m.pml:2, Error: unknown labelname: NOSUCH\n"
    );
}

/// `fix_dest` fires once per BAD REFERENCE, in source order, while the later
/// `remotelab` fatal names only one. Oracle: two `label '...'` lines (AA then BB) and
/// one `unknown labelname: AA`.
#[test]
fn every_unresolved_remote_label_gets_its_own_line() {
    assert_eq!(
        fatal(
            "byte g;\nproctype Q() { g = 1 }\nproctype R() { g = 2 }\n\
             active proctype P() { run Q(); run R(); (Q[0]@AA) -> (R[1]@BB) -> skip }\n"
        ),
        "spin: label 'AA' (proctype Q)\n\
         spin: m.pml:4, Error: unknown label 'AA' near 'AA'\n\
         spin: label 'BB' (proctype R)\n\
         spin: m.pml:4, Error: unknown label 'BB' near 'BB'\n\
         spin: m.pml:4, Error: unknown labelname: AA\n"
    );
}

/// The negative control: a remote label that RESOLVES draws none of this and the model
/// generates normally.
#[test]
fn a_resolvable_remote_label_is_silent() {
    gen("byte g;\nproctype Q() { L: g = 1 }\nactive proctype P() { run Q(); (Q[1]@L) -> skip }\n")
        .expect("valid remote label rejected");
}

// ===========================================================================
// 2.5 — B34: the dropped array `= expr` placement warning (spin.y:474-479).
//
// C emits it from the GRAMMAR, to STDERR, in every mode. So does the port now, from
// `spin_parser`'s `ivar` reduction — and the only way to observe that wiring is to run
// the built CLI and capture the two streams apart. An earlier draft asserted the pure
// scanner instead; deleting every call site left all 31 tests green (review MAJOR 4a).
// ===========================================================================

/// The port binary, next to this test binary: `target/<profile>/deps/<test>` →
/// `target/<profile>/spin`. Works for both `--release` and debug.
///
/// A HARD requirement, deliberately: a `None`-returning skip is what let the wiring go
/// untested in the first place. `cargo test --workspace` (what `run-tests.sh` step 3
/// runs) builds this binary; a bare `cargo test -p spin-pangen` does not, and the panic
/// says so rather than passing quietly.
fn port_bin() -> std::path::PathBuf {
    let mut p = std::env::current_exe().expect("current_exe");
    p.pop(); // .../deps
    p.pop(); // .../<profile>
    p.push("spin");
    assert!(
        p.exists(),
        "the port binary is missing at {}; run `cargo test --workspace` (or \
         `cargo build`) so the CLI is built - this test drives it as a subprocess \
         because the warning it checks is written straight to stderr",
        p.display()
    );
    p
}

/// Run the port on `src` as `m.pml`, in its OWN empty scratch directory (never a shared
/// CWD: `spin` writes and reads back `pan.pre`/`_spin_nvr.tmp`). Returns `(stdout, stderr)`.
fn run_cli(tag: &str, src: &str, args: &[&str]) -> (String, String) {
    static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("spinrs-p2-{}-{n}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch dir");
    std::fs::write(dir.join("m.pml"), src).expect("write model");
    let out = std::process::Command::new(port_bin())
        .current_dir(&dir)
        .args(args)
        .arg("m.pml")
        .output()
        .expect("run the port");
    let _ = std::fs::remove_dir_all(&dir);
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

const B34_MODEL: &str = "active proctype P(){byte y=2; y=3; byte a[3]=7; a[0]=a[1]}\n";
const B34_LINE: &str = "warning: m.pml:1 initialization of a[] could fail if placed here\n";

/// The wiring, one mode at a time. Ground truth: the oracle emits this on STDERR under
/// `-a`, `-d`, `-C`, `-I` AND `-n1` - it is a grammar action, so the mode cannot matter.
/// Deleting the emission, or moving it back behind one mode's entry point, fails here.
#[test]
fn array_expr_warning_reaches_stderr_in_every_mode() {
    for args in [
        &["-a"][..],
        &["-d"][..],
        &["-C"][..],
        &["-I"][..],
        &["-n1", "-u10"][..],
    ] {
        let (out, err) = run_cli("b34", B34_MODEL, args);
        assert_eq!(err, B34_LINE, "stderr for {args:?}");
        // ...and never on stdout: routing a diagnostic to the wrong stream is itself a
        // tracked finding (N1/PD-Q).
        assert!(
            !out.contains("could fail if placed here"),
            "stdout for {args:?}:\n{out}"
        );
    }
}

/// C writes it at the reduction, so it interleaves with the LEXER's own stderr warning
/// (`value out of range`, spinlex.c:1584) in source order. Oracle, on a model with the
/// array init on line 4 and an oversized literal on line 5:
///   warning: m.pml:4 initialization of a[] could fail if placed here
///   spin: value out of range: '99999999999999999999' read as '-1'
/// Emitting the array warning from a post-parse scan inverted this pair.
#[test]
fn array_expr_warning_is_source_ordered_against_the_lexer() {
    let (_out, err) = run_cli(
        "b34ord",
        "byte g;\nactive proctype P() {\n  skip;\n  byte a[2] = 7;\n  \
         g = 99999999999999999999;\n  a[0] = 1\n}\n",
        &["-a"],
    );
    assert_eq!(
        err,
        "warning: m.pml:4 initialization of a[] could fail if placed here\n\
         spin: value out of range: '99999999999999999999' read as '-1'\n"
    );
}

/// One warning per offending VARIABLE, each at its own `vardcl`'s line (measured).
#[test]
fn two_arrays_in_one_decl_warn_twice() {
    let (_o, err) = run_cli(
        "b34two",
        "active proctype P(){ skip;\n  byte a[3] = 7, b[2] = 9;\n  a[0]=1 }\n",
        &["-a"],
    );
    assert_eq!(
        err,
        "warning: m.pml:2 initialization of a[] could fail if placed here\n\
         warning: m.pml:2 initialization of b[] could fail if placed here\n"
    );
}

/// A nested scope is never `initialization_ok` (`open_seq(top=0)`, flow.c:48), and the
/// name is the pre-`disambiguate` one (`a`, not `_1_a`).
#[test]
fn array_expr_init_warns_inside_a_nested_scope() {
    let (_o, err) = run_cli(
        "b34nest",
        "active proctype P(){ skip; { byte a[3] = 7; a[0]=1 } }\n",
        &["-a"],
    );
    assert_eq!(
        err,
        "warning: m.pml:1 initialization of a[] could fail if placed here\n"
    );
}

/// `open_seq(0)` clears `initialization_ok` on ENTRY to a nested sequence, which only
/// matters when the nested sequence is the body's FIRST step — before any statement has
/// cleared the flag. Without that assignment the port keeps the body's leading `true`
/// through the `atomic`/block/option and stays silent where C warns.
/// Ground truth: all three shapes warn on the oracle.
#[test]
fn array_expr_init_warns_in_a_nested_sequence_that_opens_the_body() {
    for (tag, src) in [
        (
            "atomic",
            "active proctype P(){ atomic { byte a[3] = 7; a[0] = 1 } }\n",
        ),
        (
            "block",
            "active proctype P(){ { byte a[3] = 7; a[0] = 1 } }\n",
        ),
        (
            "option",
            "active proctype P(){ if :: byte a[3] = 7; a[0]=1 :: skip fi }\n",
        ),
    ] {
        let (_o, err) = run_cli("b34open", src, &["-a"]);
        assert_eq!(
            err, "warning: m.pml:1 initialization of a[] could fail if placed here\n",
            "case {tag}"
        );
    }
}

/// The negative controls, without which the assertions above would pass for a warning
/// that fired unconditionally. `initialization_ok` is TRUE for a GLOBAL declaration
/// (flow.c:20) and for the leading run of declarations in a body (`open_seq(1)`), and it
/// is restored to 1 by `close_seq(0)` at the end of a body - so a global declared AFTER
/// a proctype is init-ok again. The SCALAR arm of the same production emits an inline
/// element instead of a warning. All four measured silent on the oracle.
#[test]
fn array_expr_init_is_silent_where_c_is_silent() {
    for (tag, src) in [
        ("g", "byte a[3] = 7;\nactive proctype P(){ skip }\n"),
        ("t", "active proctype P(){ byte a[3] = 7; skip }\n"),
        ("s", "active proctype P(){ skip; byte y = 7; y=1 }\n"),
        // `close_seq(0)` restores init-ok for the global that follows the body.
        (
            "after",
            "active proctype P(){ skip }\nbyte a[3] = 7;\ninit { skip }\n",
        ),
    ] {
        let (_o, err) = run_cli("b34neg", src, &["-a"]);
        assert_eq!(err, "", "case {tag}");
    }
}

/// It is a plain `fprintf`, not a `non_fatal`, so it must not move `nr_errs` / the exit
/// status - the oracle exits 0 on this model.
#[test]
fn array_expr_warning_does_not_affect_the_exit_status() {
    let g = gen(B34_MODEL).expect("generate");
    assert_eq!(g.nr_errs, 0);
    let txt = String::from_utf8(g.gen_txt).expect("utf8");
    assert!(
        !txt.contains("could fail if placed here"),
        "gen.txt:\n{txt}"
    );
}
