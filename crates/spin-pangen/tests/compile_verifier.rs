//! Stage J: verifier verdict-equivalence gate.
//!
//! Byte-exact `pan.*` is a proxy; the end goal is that the generated verifier
//! actually COMPILES and produces the same verification RESULT. For every corpus
//! model this test compiles+runs two verifiers — the captured oracle `pan.c`
//! (`tests/golden/<model>/pan.c`) and the freshly `spin_pangen::generate`-d Rust
//! `pan.c` — normalizes away only the volatile lines (elapsed time + the memory
//! stats block, per `tools/oracle/pan_normalize.sh`), and compares the semantic
//! verification summary: the search-mode banner, verdict/error text, State-vector,
//! depth reached, errors, states stored/matched, transitions, atomic steps, and
//! every `unreached in ...` block.
//!
//! On a byte-exact corpus this is largely tautological (identical `pan.c` →
//! identical behavior); its value is (1) proving the generated C actually builds
//! and runs, (2) a regression tripwire, and (3) reuse by the differential fuzzer
//! on NOVEL models where Rust ≠ oracle byte-wise but must stay verdict-equivalent.
//! `verifier_gate_is_not_vacuous` proves the comparator is not vacuous by catching
//! an intentional perturbation of a generated verifier.
//!
//! Each verifier is compiled with `-DMEMLIM=N` (a shared resource cap, NOT a
//! semantic mode change) so intractable models — the pftp protocols explore many
//! millions of states / many GB — abort at the SAME deterministic point on both
//! sides instead of running the machine out of RAM; models that fit still reach a
//! full verdict.
//!
//! Marked `#[ignore]` (it compiles+runs 156 C programs); opt in with
//!   cargo test -p spin-pangen --test compile_verifier -- --ignored --nocapture
//! or via `VERIFY_PAN=1 ./run-tests.sh`. Env knobs: VERIFY_TIMEOUT (per-run secs,
//! default 120), VERIFY_MEMLIM (verifier memory cap MB, default 512),
//! VERIFY_CC_TIMEOUT (per-compile secs, default 45), VERIFY_OPT (pin an
//! optimization level, e.g. -O0, skipping the -O2→-O1→-O0 ladder), CC.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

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

fn cc() -> String {
    std::env::var("CC").unwrap_or_else(|_| "cc".into())
}

/// Memory bound (MB) baked into every verifier so intractable models abort at the
/// SAME deterministic point on both sides instead of OOMing (see module docs).
fn memlim() -> u64 {
    env_u64("VERIFY_MEMLIM", 512)
}

fn env_u64(key: &str, default: u64) -> u64 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// Mirror of `tools/oracle/pan_normalize.sh` (single source of truth there):
/// delete ONLY the non-semantic volatile lines, keep everything else verbatim.
fn normalize(s: &str) -> String {
    s.lines()
        .filter(|l| {
            !(l.contains("pan: elapsed time")
                || l.contains("pan: rate")
                || l.contains("Stats on memory usage")
                || l.contains("memory usage for states")
                || l.contains("memory used for")
                || l.contains("total actual memory usage")
                || l.starts_with("Depth="))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Compile `<dir>/pan.c` at optimization level `opt`, wrapped in a per-compile
/// timeout. `Ok(())` on success; `Err("__TIMEOUT__")` if it exceeded the budget
/// (GCC's optimizer is superlinear on SPIN's giant move-switch — patterns.pml's
/// 500KB+ pan.c never finishes -O1/-O2); `Err(msg)` on a real compile error.
fn compile_at(dir: &Path, opt: &str, cc_timeout: u64) -> Result<(), String> {
    let (t, cc, memarg) = (
        cc_timeout.to_string(),
        cc(),
        format!("-DMEMLIM={}", memlim()),
    );
    let out = Command::new("timeout")
        .current_dir(dir)
        .args([&t, &cc, opt, &memarg, "-o", "pan", "pan.c"])
        .output()
        .map_err(|e| format!("spawn cc: {e}"))?;
    match out.status.code() {
        Some(0) => Ok(()),
        Some(124) => Err("__TIMEOUT__".into()),
        _ => Err(format!(
            "cc {opt}: {}",
            String::from_utf8_lossy(&out.stderr)
                .lines()
                .next()
                .unwrap_or("")
        )),
    }
}

/// Pick the highest optimization level that compiles `dir/pan.c` within the
/// timeout (VERIFY_OPT pins one level). The verdict is optimization-independent,
/// so the caller compiles BOTH sides at the returned level for an apples-to-apples
/// comparison. Returns the level used, or an error if even -O0 fails.
fn pick_opt(dir: &Path, cc_timeout: u64) -> Result<&'static str, String> {
    let ladder: &[&'static str] = match std::env::var("VERIFY_OPT").ok().as_deref() {
        Some("-O0") => &["-O0"],
        Some("-O1") => &["-O1"],
        Some("-O2") => &["-O2"],
        Some("-O3") => &["-O3"],
        _ => &["-O2", "-O1", "-O0"],
    };
    let mut timed_out = String::new();
    for opt in ladder {
        match compile_at(dir, opt, cc_timeout) {
            Ok(()) => return Ok(opt),
            Err(e) if e == "__TIMEOUT__" => timed_out = format!("cc timed out at {opt}"),
            Err(e) => return Err(e), // real compile error -> stop
        }
    }
    Err(if timed_out.is_empty() {
        "compile failed".into()
    } else {
        timed_out
    })
}

/// Run `<dir>/pan </dev/null` under a timeout and return normalized output. A
/// non-zero pan exit (it found an error) is fine; only a timeout is fatal.
fn run_pan(dir: &Path, timeout_s: u64) -> Result<String, String> {
    let out = Command::new("timeout")
        .current_dir(dir)
        .arg(timeout_s.to_string())
        .arg("./pan")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("spawn pan: {e}"))?;
    if out.status.code() == Some(124) {
        return Err(format!("run timed out (>{timeout_s}s)"));
    }
    let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
    s.push_str(&String::from_utf8_lossy(&out.stderr));
    Ok(normalize(&s))
}

/// Write a full set of pan.* artifacts into `dir` (only pan.c is compiled, but the
/// rest are written for parity with a real `spin -a` working directory).
fn write_pan(dir: &Path, files: &[(&str, &[u8])]) {
    fs::create_dir_all(dir).unwrap();
    for (n, b) in files {
        fs::write(dir.join(n), b).unwrap();
    }
}

/// First differing line window, for a legible failure message.
fn first_diff(a: &str, b: &str) -> String {
    let (av, bv): (Vec<_>, Vec<_>) = (a.lines().collect(), b.lines().collect());
    for i in 0..av.len().max(bv.len()) {
        let (x, y) = (
            av.get(i).copied().unwrap_or("<eof>"),
            bv.get(i).copied().unwrap_or("<eof>"),
        );
        if x != y {
            return format!("line {}:\n    oracle: {x}\n    spinrs: {y}", i + 1);
        }
    }
    "identical".into()
}

const PAN_FILES: [&str; 6] = ["pan.c", "pan.h", "pan.t", "pan.m", "pan.b", "pan.p"];

fn gen_rust(model: &str) -> [Vec<u8>; 6] {
    let base = Path::new(model).file_name().unwrap().to_str().unwrap();
    let pre = spin_lexer::preprocess(Path::new(model), &[])
        .unwrap_or_else(|e| panic!("preprocess {base}: {e:?}"));
    let prog = spin_parser::parse_program(&pre).unwrap_or_else(|e| panic!("parse {base}: {e:?}"));
    let fname = std::fs::canonicalize(model)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| model.to_string());
    let pan =
        spin_pangen::generate(&prog, &fname).unwrap_or_else(|e| panic!("generate {base}: {e}"));
    [
        pan.pan_c, pan.pan_h, pan.pan_t, pan.pan_m, pan.pan_b, pan.pan_p,
    ]
}

#[test]
#[ignore = "Stage J: compiles+runs 156 C verifiers; opt in with --ignored"]
fn verifier_verdict_equivalence() {
    let root = root();
    let gdir = format!("{root}/tests/golden");
    if !Path::new(&gdir).exists() {
        eprintln!("skipping: no tests/golden");
        return;
    }
    let manifest = fs::read_to_string(format!("{root}/tests/corpus/MANIFEST.txt")).unwrap();
    let timeout_s = env_u64("VERIFY_TIMEOUT", 120);
    let cc_timeout = env_u64("VERIFY_CC_TIMEOUT", 45);
    let tmp = std::env::temp_dir().join(format!("spinrs-stagej-{}", std::process::id()));

    let mut total = 0;
    let mut matched = 0;
    let mut fails: Vec<String> = vec![];

    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let base = Path::new(line).file_name().unwrap().to_str().unwrap();
        let model = format!("{root}/{line}");
        total += 1;

        // Oracle side = captured goldens; Rust side = fresh generate.
        let rust = gen_rust(&model);
        let odir = tmp.join(format!("{base}.oracle"));
        let rdir = tmp.join(format!("{base}.rust"));
        let orc: Vec<(&str, Vec<u8>)> = PAN_FILES
            .iter()
            .map(|n| {
                let g = fs::read(format!("{gdir}/{base}/{n}"))
                    .unwrap_or_else(|e| panic!("read golden {base}/{n}: {e}"));
                (*n, g)
            })
            .collect();
        write_pan(
            &odir,
            &orc.iter()
                .map(|(n, b)| (*n, b.as_slice()))
                .collect::<Vec<_>>(),
        );
        write_pan(
            &rdir,
            &PAN_FILES
                .iter()
                .zip(rust.iter())
                .map(|(n, b)| (*n, b.as_slice()))
                .collect::<Vec<_>>(),
        );

        // Same optimization level on both sides (verdict is opt-independent).
        let outcome = (|| -> Result<bool, String> {
            let opt = pick_opt(&odir, cc_timeout).map_err(|e| format!("oracle {e}"))?;
            compile_at(&rdir, opt, cc_timeout).map_err(|e| format!("spin-rs {e}"))?;
            let o = run_pan(&odir, timeout_s).map_err(|e| format!("oracle {e}"))?;
            let r = run_pan(&rdir, timeout_s).map_err(|e| format!("spin-rs {e}"))?;
            if o == r {
                Ok(true)
            } else {
                Err(format!("verdict differs — {}", first_diff(&o, &r)))
            }
        })();

        match outcome {
            Ok(true) => matched += 1,
            Ok(false) => unreachable!(),
            Err(e) => fails.push(format!("{base}: {e}")),
        }
        let _ = fs::remove_dir_all(&odir);
        let _ = fs::remove_dir_all(&rdir);
    }
    let _ = fs::remove_dir_all(&tmp);

    eprintln!("verifier corpus default: {matched}/{total} match");
    for f in &fails {
        eprintln!("  DIFF: {f}");
    }
    assert_eq!(
        total, 78,
        "expected all 78 corpus models, processed {total}"
    );
    assert_eq!(matched, total, "verifier verdict-equivalence regressed");
}

/// Non-vacuity tripwire (plans §5 exit criterion): a genuine perturbation of a
/// GENERATED verifier must change the normalized summary, so the gate would flag
/// it. We generate peterson's Rust verifier (byte-exact, depth 24 / 40 states),
/// confirm it matches the oracle, then cap the generated DFS depth (`maxdepth`)
/// and confirm the run summary CHANGES — proving the comparator is not vacuous.
#[test]
#[ignore = "Stage J: compiles+runs verifiers; opt in with --ignored"]
fn verifier_gate_is_not_vacuous() {
    let root = root();
    let gdir = format!("{root}/tests/golden");
    if !Path::new(&gdir).exists() {
        eprintln!("skipping: no tests/golden");
        return;
    }
    let base = "peterson.pml";
    let model = format!("{root}/Examples/{base}");
    let cc_timeout = env_u64("VERIFY_CC_TIMEOUT", 45);
    let timeout_s = env_u64("VERIFY_TIMEOUT", 120);
    let tmp = std::env::temp_dir().join(format!("spinrs-stagej-neg-{}", std::process::id()));

    let rust = gen_rust(&model);
    let panc_rust = String::from_utf8(rust[0].clone()).unwrap();
    assert!(
        panc_rust.contains("maxdepth=10000"),
        "perturbation target `maxdepth=10000` missing from generated pan.c"
    );

    // Oracle baseline.
    let odir = tmp.join("oracle");
    let orc: Vec<(&str, Vec<u8>)> = PAN_FILES
        .iter()
        .map(|n| (*n, fs::read(format!("{gdir}/{base}/{n}")).unwrap()))
        .collect();
    write_pan(
        &odir,
        &orc.iter()
            .map(|(n, b)| (*n, b.as_slice()))
            .collect::<Vec<_>>(),
    );

    // Rust baseline (unperturbed).
    let rdir = tmp.join("rust");
    write_pan(
        &rdir,
        &PAN_FILES
            .iter()
            .zip(rust.iter())
            .map(|(n, b)| (*n, b.as_slice()))
            .collect::<Vec<_>>(),
    );

    // Rust perturbed: cap the DFS depth (a real, compile-safe edit to pan.c).
    let pdir = tmp.join("perturbed");
    let mut pert = rust.clone();
    pert[0] = panc_rust
        .replacen("maxdepth=10000", "maxdepth=5", 1)
        .into_bytes();
    write_pan(
        &pdir,
        &PAN_FILES
            .iter()
            .zip(pert.iter())
            .map(|(n, b)| (*n, b.as_slice()))
            .collect::<Vec<_>>(),
    );

    let opt = pick_opt(&odir, cc_timeout).expect("compile oracle peterson");
    compile_at(&rdir, opt, cc_timeout).expect("compile rust peterson");
    compile_at(&pdir, opt, cc_timeout).expect("compile perturbed peterson");

    let o = run_pan(&odir, timeout_s).expect("run oracle peterson");
    let r = run_pan(&rdir, timeout_s).expect("run rust peterson");
    let p = run_pan(&pdir, timeout_s).expect("run perturbed peterson");
    let _ = fs::remove_dir_all(&tmp);

    // Sanity: the honest Rust verifier matches the oracle.
    assert_eq!(
        o,
        r,
        "peterson: Rust verifier diverges from oracle:\n{}",
        first_diff(&o, &r)
    );
    // Non-vacuity: the perturbed verifier does NOT — the gate would catch it.
    assert_ne!(
        r, p,
        "perturbation did not change the verifier summary — the gate is vacuous"
    );
    eprintln!("verifier gate non-vacuity: perturbation detected (peterson depth-cap)");
}
