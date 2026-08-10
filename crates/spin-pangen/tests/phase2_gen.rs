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
