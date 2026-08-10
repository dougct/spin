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
