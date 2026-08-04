//! Stage-J compile VARIANTS (plans/FINISH-PORT-PLAN.md M7.3) — **non-gating
//! follow-up**.
//!
//! The default Stage-J gate (`compile_verifier.rs`) compiles every generated
//! verifier with only `-DMEMLIM` (a resource cap). This harness additionally
//! compiles+runs a SAMPLE of corpus verifiers under the alternative search-mode
//! defines the oracle also supports — `-DSAFETY` (safety-only), `-DBFS`
//! (breadth-first), `-DBITSTATE` (bitstate/supertrace hashing) — and asserts the
//! Rust-generated `pan.c` stays verdict-equivalent to the oracle golden under
//! each mode. `-DSAFETY`/`-DBFS`/`-DBITSTATE` compile DIFFERENT `#ifdef`-guarded
//! regions of `pan.c` than the default `-DMEMLIM`-only build.
//!
//! HONEST SCOPE (same caveat `compile_verifier.rs` states about the default
//! gate): on a byte-exact corpus the two sides are IDENTICAL `pan.c`, so this is
//! largely compiling+running the same file twice under each `-D` mode — mostly
//! tautological. Its value is (1) a compile-mode SMOKE that the mode-guarded
//! regions actually build+run at all (the default gate never compiles them),
//! (2) a regression tripwire, and (3) the exact plumbing the differential fuzzer
//! reuses on NOVEL (non-byte-exact) models, where it stops being tautological. It
//! mirrors `tools/oracle/diff_gen_compile.sh`'s already scaffolded
//! `safety|bfs|bitstate` modes.
//!
//! This is EXPLICITLY not a completion gate (plans §1: the -D* variants "do not
//! gate completion"). It lives in its OWN test file so the `--test
//! compile_verifier` invocation in `VERIFY_PAN=1 ./run-tests.sh` does not pull it
//! in. Marked `#[ignore]`; run on demand with:
//!
//!   cargo test -p spin-pangen --test compile_verifier_variants -- --ignored --nocapture
//!
//! Env knobs match `compile_verifier`: VERIFY_TIMEOUT, VERIFY_MEMLIM,
//! VERIFY_CC_TIMEOUT, VERIFY_OPT, CC.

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

fn env_u64(key: &str, default: u64) -> u64 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn memlim() -> u64 {
    env_u64("VERIFY_MEMLIM", 512)
}

/// Mirror of `tools/oracle/pan_normalize.sh`: drop only non-semantic volatile
/// lines (kept identical to `compile_verifier.rs::normalize`).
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

/// Compile `<dir>/pan.c` at `opt` with `-DMEMLIM` plus the mode `defs` (e.g.
/// `-DSAFETY`), under a per-compile timeout. `Err("__TIMEOUT__")` on timeout.
fn compile_at(dir: &Path, opt: &str, defs: &[&str], cc_timeout: u64) -> Result<(), String> {
    let (t, cc, memarg) = (
        cc_timeout.to_string(),
        cc(),
        format!("-DMEMLIM={}", memlim()),
    );
    let mut args: Vec<String> = vec![t, cc, opt.to_string(), memarg];
    args.extend(defs.iter().map(|d| d.to_string()));
    args.extend(["-o".into(), "pan".into(), "pan.c".into()]);
    let out = Command::new("timeout")
        .current_dir(dir)
        .args(&args)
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

/// Pick the highest opt level that compiles `dir/pan.c` (with `defs`) in time.
fn pick_opt(dir: &Path, defs: &[&str], cc_timeout: u64) -> Result<&'static str, String> {
    let ladder: &[&'static str] = match std::env::var("VERIFY_OPT").ok().as_deref() {
        Some("-O0") => &["-O0"],
        Some("-O1") => &["-O1"],
        Some("-O2") => &["-O2"],
        Some("-O3") => &["-O3"],
        _ => &["-O2", "-O1", "-O0"],
    };
    let mut timed_out = String::new();
    for opt in ladder {
        match compile_at(dir, opt, defs, cc_timeout) {
            Ok(()) => return Ok(opt),
            Err(e) if e == "__TIMEOUT__" => timed_out = format!("cc timed out at {opt}"),
            Err(e) => return Err(e),
        }
    }
    Err(if timed_out.is_empty() {
        "compile failed".into()
    } else {
        timed_out
    })
}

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

fn write_pan(dir: &Path, files: &[(&str, &[u8])]) {
    fs::create_dir_all(dir).unwrap();
    for (n, b) in files {
        fs::write(dir.join(n), b).unwrap();
    }
}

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

/// The alternative compile modes (name, extra defines). Same set as
/// `diff_gen_compile.sh` (default excluded — that is the gating `compile_verifier`).
const MODES: [(&str, &[&str]); 3] = [
    ("safety", &["-DSAFETY"]),
    ("bfs", &["-DBFS"]),
    ("bitstate", &["-DBITSTATE"]),
];

/// A small, diverse, fast SAMPLE of corpus models: trivial, mutex, if/do,
/// channel(s), and an LTL/never-claim model — enough to exercise every major
/// `#ifdef`-guarded region without the runtime of all 78 × 3 modes.
const SAMPLE: [&str; 6] = [
    "Examples/hello.pml",
    "Examples/peterson.pml",
    "Examples/Exercises/ex_1a.pml",
    "Examples/Book_1991/p101.pml",
    "Examples/snoopy.pml",
    "Examples/LTL/mobile1.pml",
];

#[test]
#[ignore = "Stage-J variant follow-up (non-gating): compiles+runs sample verifiers under -DSAFETY/-DBFS/-DBITSTATE; opt in with --ignored"]
fn verifier_variant_equivalence() {
    let root = root();
    let gdir = format!("{root}/tests/golden");
    if !Path::new(&gdir).exists() {
        eprintln!("skipping: no tests/golden");
        return;
    }
    let timeout_s = env_u64("VERIFY_TIMEOUT", 120);
    let cc_timeout = env_u64("VERIFY_CC_TIMEOUT", 45);
    let tmp = std::env::temp_dir().join(format!("spinrs-stagej-var-{}", std::process::id()));

    let mut fails: Vec<String> = vec![];
    let mut per_mode: Vec<(String, usize, usize)> = vec![];

    for (mode, defs) in MODES {
        let mut ok = 0usize;
        let mut n = 0usize;
        for rel in SAMPLE {
            n += 1;
            let base = Path::new(rel).file_name().unwrap().to_str().unwrap();
            let model = format!("{root}/{rel}");
            let rust = gen_rust(&model);
            let odir = tmp.join(format!("{base}.{mode}.oracle"));
            let rdir = tmp.join(format!("{base}.{mode}.rust"));
            let orc: Vec<(&str, Vec<u8>)> = PAN_FILES
                .iter()
                .map(|nm| {
                    let g = fs::read(format!("{gdir}/{base}/{nm}"))
                        .unwrap_or_else(|e| panic!("read golden {base}/{nm}: {e}"));
                    (*nm, g)
                })
                .collect();
            write_pan(
                &odir,
                &orc.iter()
                    .map(|(nm, b)| (*nm, b.as_slice()))
                    .collect::<Vec<_>>(),
            );
            write_pan(
                &rdir,
                &PAN_FILES
                    .iter()
                    .zip(rust.iter())
                    .map(|(nm, b)| (*nm, b.as_slice()))
                    .collect::<Vec<_>>(),
            );

            let outcome = (|| -> Result<(), String> {
                let opt = pick_opt(&odir, defs, cc_timeout).map_err(|e| format!("oracle {e}"))?;
                compile_at(&rdir, opt, defs, cc_timeout).map_err(|e| format!("spin-rs {e}"))?;
                let o = run_pan(&odir, timeout_s).map_err(|e| format!("oracle {e}"))?;
                let r = run_pan(&rdir, timeout_s).map_err(|e| format!("spin-rs {e}"))?;
                if o == r {
                    Ok(())
                } else {
                    Err(format!("verdict differs — {}", first_diff(&o, &r)))
                }
            })();

            match outcome {
                Ok(()) => ok += 1,
                Err(e) => fails.push(format!("{base} [{mode}]: {e}")),
            }
            let _ = fs::remove_dir_all(&odir);
            let _ = fs::remove_dir_all(&rdir);
        }
        eprintln!("verifier variant {mode}: {ok}/{n} match");
        per_mode.push((mode.to_string(), ok, n));
    }
    let _ = fs::remove_dir_all(&tmp);

    for f in &fails {
        eprintln!("  DIFF: {f}");
    }
    for (mode, ok, n) in &per_mode {
        assert_eq!(
            ok, n,
            "variant {mode} verdict-equivalence regressed ({ok}/{n})"
        );
    }
}
