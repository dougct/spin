//! §6.C metamorphic differential tests (plans/FINISH-PORT-PLAN.md M7.1).
//!
//! A static corpus can pass while a *structural* regression hides — a
//! name-resolution or declaration-ordering bug that only bites when identifiers
//! or global order differ from the exact spellings the corpus happens to use.
//! These tests apply semantics-preserving/-shifting transformations to small
//! base models and diff every compilable artifact (`pan.{c,h,t,m,b,p}`) of
//! `spin_pangen::generate` against the frozen oracle (`Src/spin -a`) on the
//! TRANSFORMED input:
//!
//!   1. rename every var/proctype (source order preserved) — symbol table /
//!      name resolution;
//!   2. reorder independent globals — declaration-order-dependent numbering;
//!   3. inject whitespace + comments + a `#define` macro around an inline
//!      `ltl {}` — preprocessor → claim path and source-line tracking;
//!   4. duplicate a named claim under a renamed name — the single-claim vs
//!      multi-claim (`nclaims > 1`) aggregate machinery.
//!
//! A port that stays byte-exact with the oracle across these perturbations
//! cannot carry a latent ordering/naming divergence the fixed corpus would miss.
//!
//! Oracle-differential like `stagek_oracle`: skips cleanly when `Src/spin` is
//! absent (a source-only checkout just cannot run the live-oracle lane).
//! `gen.txt` is not compared — the dumper always appends an (empty) echo the
//! oracle omits for these models (a harness artifact, not a semantic diff); the
//! never-claim is fully realized in the six pan.* artifacts, and the inline-LTL
//! echo path has its own fuzzer (`tools/oracle/ltl_echo_fuzz.sh`).

use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn root() -> String {
    {
        // Normalized, so the path handed to `preprocess` is the SAME one the oracle was
        // invoked with. cpp echoes it verbatim into its `#` line markers and the port now
        // keeps it verbatim (as C's `Fname` does), so a `..`-carrying root would put
        // `crates/spin-pangen/../../Examples/x.pml` into pan.c's `S_F_MAP` and every
        // `file:line` the goldens pin.
        let raw = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
        std::fs::canonicalize(&raw)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or(raw)
    }
}

/// Process-wide unique sequence for temp-dir names (same rationale as
/// `stagek_oracle`: parallel test threads share the pid and reuse probe names).
static RUN_SEQ: AtomicUsize = AtomicUsize::new(0);

const ARTIFACTS: [&str; 6] = ["pan.c", "pan.h", "pan.t", "pan.m", "pan.b", "pan.p"];
type Artifacts = [Vec<u8>; 6];

/// Run `Src/spin -a` (oracle) and `spin_pangen::generate` (spin-rs) on `src`,
/// returning each side's six artifacts. `Err("no oracle")` when the oracle is
/// absent (skip).
fn run_both(name: &str, src: &str) -> Result<(Artifacts, Artifacts), String> {
    let root = root();
    let oracle = format!("{root}/Src/spin");
    if !Path::new(&oracle).exists() {
        return Err("no oracle".into());
    }
    let seq = RUN_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!(
        "spinrs-metamorph-{}-{seq}-{name}",
        std::process::id()
    ));
    let odir = tmp.join("oracle");
    std::fs::create_dir_all(&odir).map_err(|e| e.to_string())?;
    let model = tmp.join(format!("{name}.pml"));
    std::fs::write(&model, src).map_err(|e| e.to_string())?;
    // ABSOLUTE model path (plans §0 footgun: a relative path from the scratch
    // CWD makes the oracle silently emit garbage).
    let abs = std::fs::canonicalize(&model).map_err(|e| e.to_string())?;

    Command::new(&oracle)
        .current_dir(&odir)
        .arg("-a")
        .arg(&abs)
        .output()
        .map_err(|e| e.to_string())?;
    let oracle_arts = ARTIFACTS.map(|n| std::fs::read(odir.join(n)).unwrap_or_default());

    let pre = spin_lexer::preprocess(&abs, &[]).map_err(|e| format!("preprocess: {e}"))?;
    let prog = spin_parser::parse_program(&pre).map_err(|e| format!("parse: {e:?}"))?;
    let pan = spin_pangen::generate(&prog, &abs.to_string_lossy())
        .map_err(|e| format!("generate: {e}"))?;
    let rust_arts = [
        pan.pan_c, pan.pan_h, pan.pan_t, pan.pan_m, pan.pan_b, pan.pan_p,
    ];

    let _ = std::fs::remove_dir_all(&tmp);
    Ok((oracle_arts, rust_arts))
}

/// Which of `pan.{c,h,t,m,b,p}` differ between the two sides.
fn artifact_diffs(oracle: &Artifacts, rust: &Artifacts) -> Vec<String> {
    ARTIFACTS
        .iter()
        .zip(oracle.iter().zip(rust.iter()))
        .filter(|(_, (o, r))| o != r)
        .map(|(n, _)| n.to_string())
        .collect()
}

/// Run `base` and each `(name, mutated)` case through the oracle and the port.
/// Assert every one is byte-exact vs the oracle AND that each mutation actually
/// CHANGES the port's six artifacts vs the base — so a transform that silently
/// no-ops (a broken mutator) fails loudly instead of passing vacuously. Skips
/// cleanly if the oracle is absent.
fn assert_metamorphic(feature: &str, base: &str, mutated: &[(&str, &str)]) {
    let (o0, base_rust) = match run_both("base", base) {
        Ok(pair) => pair,
        Err(e) if e == "no oracle" => {
            eprintln!("metamorphic {feature}: SKIPPED (no Src/spin oracle)");
            return;
        }
        Err(e) => panic!("{feature}/base: {e}"),
    };
    // A silently-empty oracle side means an invalid model wrote no pan.*.
    assert!(
        !o0.iter().all(|a| a.is_empty()),
        "{feature}/base: oracle emitted no artifacts (invalid model?)"
    );
    let d = artifact_diffs(&o0, &base_rust);
    assert!(
        d.is_empty(),
        "{feature}/base: spin-rs differs from oracle on {d:?}"
    );

    for (name, src) in mutated {
        let (o, r) = match run_both(name, src) {
            Ok(pair) => pair,
            Err(e) if e == "no oracle" => return,
            Err(e) => panic!("{feature}/{name}: {e}"),
        };
        assert!(
            !o.iter().all(|a| a.is_empty()),
            "{feature}/{name}: oracle emitted no artifacts (invalid model?)"
        );
        let d = artifact_diffs(&o, &r);
        assert!(
            d.is_empty(),
            "{feature}/{name}: spin-rs differs from oracle on {d:?}"
        );
        assert!(
            r != base_rust,
            "{feature}/{name}: the transform did not change the generated output \
             — the metamorphic case is vacuous"
        );
    }
    eprintln!(
        "metamorphic {feature}: base + {} mutation(s) byte-exact vs oracle (non-vacuous)",
        mutated.len()
    );
}

/// Replace every whole-word occurrence of `from` with `to` (identifier-boundary
/// aware: a match not flanked by another identifier char), left to right. The
/// models here are ASCII, so byte indexing stays on char boundaries.
fn rename_word(src: &str, from: &str, to: &str) -> String {
    let bytes = src.as_bytes();
    let is_id = |c: u8| c == b'_' || c.is_ascii_alphanumeric();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < bytes.len() {
        if src[i..].starts_with(from) {
            let before_ok = i == 0 || !is_id(bytes[i - 1]);
            let after = i + from.len();
            let after_ok = after >= bytes.len() || !is_id(bytes[after]);
            if before_ok && after_ok {
                out.push_str(to);
                i = after;
                continue;
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

fn rename_all(src: &str, pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .fold(src.to_string(), |s, (f, t)| rename_word(&s, f, t))
}

/// (1) Rename every declared identifier (globals, local, proctype), preserving
/// source order. A symbol-table / name-resolution bug (wrong ordering, a name
/// collided with a builtin, a dropped rename) makes the port diverge from the
/// oracle on the renamed model even though the base is byte-exact.
#[test]
fn rename_identifiers_matches_oracle() {
    let base = "byte gv_a; byte gv_b;\n\
active proctype ProcOne() {\n\
\x20 byte lv_c;\n\
\x20 lv_c = gv_a + gv_b;\n\
\x20 if\n\
\x20 :: lv_c > 0 -> printf(\"%d\\n\", lv_c)\n\
\x20 :: else -> skip\n\
\x20 fi\n\
}\n";
    let renamed = rename_all(
        base,
        &[
            ("gv_a", "alpha"),
            ("gv_b", "beta"),
            ("lv_c", "gamma_local"),
            ("ProcOne", "Worker"),
        ],
    );
    assert_metamorphic("rename", base, &[("renamed", &renamed)]);
}

/// (2) Reorder independent globals. Spin numbers state-vector slots in
/// declaration order, so a reorder shifts every downstream reference — a
/// declaration-order bug (e.g. sorting names, or a stale index) diverges.
#[test]
fn reorder_globals_matches_oracle() {
    // Same three independent globals + a reader; declaration order permuted.
    let order_xyz = "byte gx = 1;\nshort gy = 2;\nint gz = 3;\n\
active proctype P() {\n  printf(\"%d %d %d\\n\", gx, gy, gz)\n}\n";
    let order_zxy = "int gz = 3;\nbyte gx = 1;\nshort gy = 2;\n\
active proctype P() {\n  printf(\"%d %d %d\\n\", gx, gy, gz)\n}\n";
    let order_yzx = "short gy = 2;\nint gz = 3;\nbyte gx = 1;\n\
active proctype P() {\n  printf(\"%d %d %d\\n\", gx, gy, gz)\n}\n";
    assert_metamorphic(
        "reorder-globals",
        order_xyz,
        &[("zxy", order_zxy), ("yzx", order_yzx)],
    );
}

/// (3) Whitespace + comments + a `#define` macro around an inline `ltl {}`. The
/// macro expands to the base proposition (exercising the preprocessor → claim
/// path), and the injected blank lines shift the claim's source line
/// (exercising src-line tracking in the never-claim's settr comments).
#[test]
fn whitespace_macro_around_ltl_matches_oracle() {
    let base = "bool gp; bool gq;\n\
active proctype P() {\n  gp = 1; gq = 1\n}\n\
ltl fair { [] (gp -> <> gq) }\n";
    // Same claim, reached via a macro and surrounded by comments/blank lines.
    let mutated = "bool gp; bool gq;\n\n\
/* the mutator process */\n\
active proctype P() {\n  gp = 1;   /* set p */\n  gq = 1\n}\n\n\
#define IMPL (gp -> <> gq)\n\n\
ltl fair {\n   []   IMPL    /* liveness */\n}\n";
    assert_metamorphic("ltl-whitespace-macro", base, &[("mutated", mutated)]);
}

/// (4) Duplicate a named claim under a renamed name. One claim uses the
/// single-claim `#define Pclaim P0` tail; two claims switch to the
/// `nclaims > 1` aggregate state-struct (`P{nrRdy+1}` claim-select) — a
/// distinct code path the base does not reach.
#[test]
fn duplicate_named_claim_matches_oracle() {
    let one = "bool gp;\n\
active proctype P() {\n  do\n  :: gp = 1\n  :: gp = 0\n  od\n}\n\
ltl live { [] <> gp }\n";
    // The same claim body duplicated under a fresh name -> two never claims.
    let two = format!("{one}ltl live_again {{ [] <> gp }}\n");
    assert_metamorphic("duplicate-claim", one, &[("two", &two)]);
}
