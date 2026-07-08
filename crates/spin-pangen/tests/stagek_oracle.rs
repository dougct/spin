//! Stage-K synthetic-oracle differential tests.
//!
//! Each Stage-K feature (§3 of `plans/REMAINING-WORK-PLAN.md`) is a *no-corpus*
//! gap: reachable by valid `spin -a` input, but no corpus model exercises it. To
//! prove a port GENERALIZES (four-pillars "no hacks") we run the frozen oracle
//! (`Src/spin -a`) on hand-written probes and diff every compilable artifact
//! (`pan.{c,h,t,m,b,p}`) against `spin_pangen::generate`. This is the permanent
//! regression net for those features, complementing the 78-model corpus gate.
//!
//! Skips gracefully when the oracle binary is absent (like `corpus_gen` skips
//! without goldens). `gen.txt` is NOT compared: the probes are non-LTL, so the
//! oracle writes no stdout, while the dumper always emits an (empty) echo — a
//! harness artifact, not a semantic diff.

use std::path::Path;
use std::process::Command;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

const ARTIFACTS: [&str; 6] = ["pan.c", "pan.h", "pan.t", "pan.m", "pan.b", "pan.p"];

/// Run `Src/spin -a` on `src` and diff `pan.{c,h,t,m,b,p}` against
/// `spin_pangen::generate`. `Ok(vec![])` = byte-exact; `Ok(diffs)` = the files
/// that differ; `Err("no oracle")` = the oracle binary is absent (skip).
fn diff_oracle(name: &str, src: &str) -> Result<Vec<String>, String> {
    let root = root();
    let oracle = format!("{root}/Src/spin");
    if !Path::new(&oracle).exists() {
        return Err("no oracle".into());
    }
    let tmp = std::env::temp_dir().join(format!("spinrs-stagek-{}-{name}", std::process::id()));
    let odir = tmp.join("oracle");
    std::fs::create_dir_all(&odir).map_err(|e| e.to_string())?;
    let model = tmp.join(format!("{name}.pml"));
    std::fs::write(&model, src).map_err(|e| e.to_string())?;
    // ABSOLUTE model path (plans §0 footgun: a relative path from the scratch CWD
    // makes the oracle silently emit garbage).
    let abs = std::fs::canonicalize(&model).map_err(|e| e.to_string())?;

    // Oracle side (nonzero exit is fine as long as the artifacts are written).
    Command::new(&oracle)
        .current_dir(&odir)
        .arg("-a")
        .arg(&abs)
        .output()
        .map_err(|e| e.to_string())?;

    // Rust side.
    let pre = spin_lexer::preprocess(&abs, &[]).map_err(|e| format!("preprocess: {e}"))?;
    let prog = spin_parser::parse_program(&pre).map_err(|e| format!("parse: {e:?}"))?;
    let pan = spin_pangen::generate(&prog, &abs.to_string_lossy())
        .map_err(|e| format!("generate: {e}"))?;
    let got: [(&str, &[u8]); 6] = [
        ("pan.c", &pan.pan_c),
        ("pan.h", &pan.pan_h),
        ("pan.t", &pan.pan_t),
        ("pan.m", &pan.pan_m),
        ("pan.b", &pan.pan_b),
        ("pan.p", &pan.pan_p),
    ];

    let mut diffs = Vec::new();
    for (n, bytes) in got {
        debug_assert!(ARTIFACTS.contains(&n));
        let ob = std::fs::read(odir.join(n)).unwrap_or_default();
        if ob.as_slice() != bytes {
            diffs.push(n.to_string());
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(diffs)
}

/// Assert every probe is byte-exact against the oracle (or skip if no oracle).
fn assert_all(feature: &str, cases: &[(&str, &str)]) {
    let mut skipped = false;
    for (name, src) in cases {
        match diff_oracle(name, src) {
            Ok(diffs) => assert!(
                diffs.is_empty(),
                "{feature}/{name}: spin-rs differs from oracle on {diffs:?}"
            ),
            Err(e) if e == "no oracle" => skipped = true,
            Err(e) => panic!("{feature}/{name}: {e}"),
        }
    }
    if skipped {
        eprintln!("stagek {feature}: SKIPPED (no Src/spin oracle)");
    } else {
        eprintln!(
            "stagek {feature}: {} probes byte-exact vs oracle",
            cases.len()
        );
    }
}

/// §3.4 `unless` — the `put_escp` escape-clause + FSM escape edges. C only accepts
/// `unless` when the normal body ends in `}` (a `{...}` block / `atomic`), because
/// automatic-semicolon-insertion breaks any other statement-ender before `unless`.
#[test]
fn unless_matches_oracle() {
    assert_all(
        "unless",
        &[
            // single-statement block normal body
            (
                "blk",
                "active proctype P() {\n  byte x;\n  { x = 3 }\n  unless\n  { x == 5 -> x = 10 }\n}\n",
            ),
            // multi-statement normal + multi-statement escape (merge chain)
            (
                "multi",
                "active proctype P() {\n  byte x; byte y;\n  { x = 1; y = 2; x = 3 }\n  unless\n  { x == 5 -> y = 9; x = 10 }\n}\n",
            ),
            // do-loop normal body (branch inside the escape scope)
            (
                "doloop",
                "active proctype P() {\n  byte x;\n  { do :: x < 3 -> x++ :: else -> break od }\n  unless\n  { x == 2 -> x = 10 }\n}\n",
            ),
            // atomic normal body (escape attaches to every atomic stmt)
            (
                "atomic",
                "active proctype P() {\n  byte x;\n  { atomic { x = 1; x = 2 } }\n  unless\n  { x == 9 -> x = 10 }\n}\n",
            ),
            // nested unless (an element carries two escapes)
            (
                "nest",
                "active proctype P() {\n  byte x;\n  { { x = 1 } unless { x==7 -> x=8 } }\n  unless\n  { x == 5 -> x = 10 }\n}\n",
            ),
            // unless as one option inside a do-loop
            (
                "inopt",
                "active proctype P() {\n  byte x;\n  do\n  :: { x = 1 } unless { x == 4 -> x = 8 }\n  :: else -> break\n  od\n}\n",
            ),
            // global var in the normal body (no merge; escape reads a global)
            (
                "glob",
                "byte g;\nactive proctype P() {\n  { g = 1 }\n  unless\n  { g == 5 -> g = 10 }\n}\n",
            ),
        ],
    );
}
