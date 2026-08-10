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

use spin_pangen::generate;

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

fn pan_h(src: &str) -> String {
    String::from_utf8(gen(src).expect("generate").pan_h).expect("utf8")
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

/// KNOWN RESIDUAL, pinned so it cannot be mistaken for agreement: an assignment split
/// as `g =` / `run Q() priority 300` puts the RUN node one line BELOW its step, and C
/// reports the node (`lineno = now->ln`, pangen2.c:2394) where the port reports the step.
/// Oracle says `m.pml:5`; the port says `m.pml:4`. Closing it needs a line on
/// `Expr::Run` — the same AST widening 2.12's and 2.13's missing `<file>:<line>`
/// prefixes need, so it is one follow-up, not three.
#[test]
fn run_priority_fatal_split_assignment_line_is_a_known_residual() {
    let f = fatal("proctype Q() { skip }\nbyte g;\ninit {\n  g =\n     run Q() priority 300\n}\n");
    assert_eq!(
        f,
        "spin: m.pml:4, Error: bad process in run Q, valid range: 1..255"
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
