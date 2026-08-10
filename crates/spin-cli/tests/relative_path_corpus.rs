//! ROADMAP 0c — the relative-path corpus lane.
//!
//! Every other corpus lane hands `spin` an ABSOLUTE model path. That is not how
//! anyone runs it, and it hid a real defect until `9512133` (ROADMAP 2.4 / B3):
//! C's `Fname` is whatever cpp echoed into its `#` line marker, i.e. the path
//! EXACTLY as it appeared on the command line, with no normalization. That text
//! reaches `pan.c`'s `S_F_MAP`, `pan.m`'s `// STATE …` comments and every
//! `file:line` the simulator prints, so a port that absolutizes the path diverges
//! on every relative invocation — and no gate lane made one.
//!
//! So this lane runs the whole corpus the way a user does:
//!
//!     cd $(dirname m) && spin -a $(basename m)
//!
//! It is a **regression lock, not a bug finder**: 2.4 has landed and it passes.
//!
//! ## Why this cannot be compared against `tests/golden`
//!
//! It cannot, and must not be. The goldens were captured with absolute paths, and
//! the path is *in* the artifacts — that is the whole point of the step. The only
//! sound reference is a LIVE oracle run made the same relative way, so this lane
//! runs `tools/oracle/spin-oracle` next to the port and diffs the two.
//!
//! ## Isolation
//!
//! `spin -a` WRITES `pan.*` and `_spin_nvr.tmp` into the CWD and READS
//! `_spin_nvr.tmp` back (`ltl_list`, `Src/main.c:1205-1219`), so two oracle
//! processes sharing a CWD silently produce wrong output — measured elsewhere in
//! this repo as a lane going from 0/78 to 62/78 DIFFER. Here the CWD is *itself*
//! the thing under test, so every invocation gets its own freshly-populated
//! scratch tree under the OS temp dir, unique to this process. Nothing is ever run
//! in the repo.
//!
//! The two sides deliberately get DIFFERENT scratch directories. If either binary
//! leaked its CWD into an artifact the two would disagree, which is exactly the
//! defect this lane exists to catch; `assert_relative_path_kept` then catches the
//! symmetric case where both leak the same way.
//!
//! ## Running it
//!
//! ```text
//! cargo build --release -p spin-cli
//! cargo test -p spin-cli --test relative_path_corpus -- --ignored --nocapture
//! ```
//!
//! The corpus lane is `#[ignore]`d because it costs ~70 s, ~55 s of which is a
//! single model: `Examples/LTL/patterns.pml` has 50 `ltl {}` claims and the oracle
//! rebuilds a Büchi automaton for each one, every run, with no cache. The
//! comparator's own fault-injection self-test below is NOT ignored and runs in
//! milliseconds on every `cargo test`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Every model in `tests/corpus/MANIFEST.txt` must be processed. The lane fails
/// if it compares a subset — five corpus lanes once passed green while comparing
/// zero models (ROADMAP 0e, `cee7807`).
const CORPUS_MODELS: usize = 78;

/// How many corpus models exercise the `_spin_nvr.tmp` allowance below. Pinned
/// EXACTLY, not as a floor, so the allowance retires itself: when ROADMAP 6.5
/// lands this drops to 0 and the lane fails until the allowance is deleted. A
/// scope-out that outlives its defect is a harness defect (Stage F, F11a).
const NVR_TMP_MODELS: usize = 17;

/// How many failing models keep their scratch tree for inspection. Bounded: a
/// whole-corpus regression would otherwise leave ~100 MB of `pan.*` behind.
const KEEP_FAILING_TREES: usize = 5;

/// The six artifacts `spin -a` must produce. Asserted present on the ORACLE side
/// of every model, so "both sides wrote nothing" can never read as a match.
const PAN_ARTIFACTS: [&str; 6] = ["pan.b", "pan.c", "pan.h", "pan.m", "pan.p", "pan.t"];

/// Watchdog per invocation. Must not be tighter than the slowest legitimate run
/// or the lane reports a spurious diff (a killed process has truncated output).
/// `patterns.pml` takes ~55 s in the oracle, so 300 s keeps a real watchdog with
/// 5x headroom.
fn oracle_timeout() -> String {
    std::env::var("ORACLE_TIMEOUT").unwrap_or_else(|_| "300".to_string())
}

/// Repo root, canonicalized — a `..`-carrying root would itself end up inside
/// `pan.c`'s `S_F_MAP`.
fn root() -> PathBuf {
    let raw = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
    std::fs::canonicalize(&raw).unwrap_or_else(|e| panic!("canonicalize {raw}: {e}"))
}

/// The port preprocesses every model with `gcc -E`, exactly as Spin does, so a
/// missing gcc does not mean "skip this lane" — it means the lane cannot answer
/// the question it exists to answer. Fail loudly rather than pass vacuously
/// (ROADMAP 0e).
fn require_gcc() {
    let ok = std::process::Command::new("gcc")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    assert!(
        ok,
        "gcc is not on PATH; this lane preprocesses with `gcc -E` and cannot run without it"
    );
}

/// A required executable. Tracked in git (the oracle) or produced by the
/// documented build step (the port) — absence is a broken setup, not a lane to
/// skip. `run.sh` once reported SKIP when the port failed to build (Stage F, F8).
fn require_bin(p: PathBuf, what: &str, how: &str) -> PathBuf {
    assert!(p.is_file(), "{what} not found at {}: {how}", p.display());
    p
}

fn oracle_bin() -> PathBuf {
    require_bin(
        root().join("tools/oracle/spin-oracle"),
        "the 6.5.2 oracle",
        "it is tracked in git; a missing oracle is a broken checkout",
    )
}

/// `$SPIN_BIN`, or the release binary. A RELATIVE `$SPIN_BIN` is resolved against
/// the repo root, not the process CWD — cargo runs an integration test with the
/// CWD set to the package directory, so `run-tests.sh`'s `target/release/spin`
/// would otherwise resolve under `crates/spin-cli/` and read as "not built".
fn port_bin() -> PathBuf {
    let p = std::env::var("SPIN_BIN")
        .map(|s| {
            let p = PathBuf::from(&s);
            if p.is_absolute() {
                p
            } else {
                root().join(p)
            }
        })
        .unwrap_or_else(|_| root().join("target/release/spin"));
    require_bin(
        p,
        "the built `spin`",
        "run `cargo build --release -p spin-cli`",
    )
}

/// Everything one invocation produced: its status, both streams kept SEPARATE
/// (merging them would hide N1/PD-Q, which is about stream attribution), and the
/// bytes of every file it wrote into the CWD.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Run {
    code: Option<i32>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    /// Written files only: the model and its siblings, copied in as inputs, are
    /// subtracted. Directories appear as a name with a trailing `/`.
    files: BTreeMap<String, Vec<u8>>,
}

/// Populate `dst` with every plain file sitting beside the model. Copying the
/// whole directory is what makes `#include "App.F.defines.h"` resolve — the
/// pftp/p3xx family needs its headers, and a lane that skipped those models
/// would be measuring a subset.
fn populate(src_dir: &Path, dst: &Path) -> Vec<String> {
    std::fs::create_dir_all(dst).unwrap_or_else(|e| panic!("mkdir {}: {e}", dst.display()));
    let mut names = Vec::new();
    let rd =
        std::fs::read_dir(src_dir).unwrap_or_else(|e| panic!("read {}: {e}", src_dir.display()));
    for ent in rd {
        let ent = ent.expect("dir entry");
        if !ent.file_type().expect("file type").is_file() {
            continue;
        }
        let name = ent.file_name().to_string_lossy().into_owned();
        std::fs::copy(ent.path(), dst.join(&name)).unwrap_or_else(|e| panic!("copy {name}: {e}"));
        names.push(name);
    }
    assert!(
        !names.is_empty(),
        "no inputs copied from {} — the lane would run on an empty directory",
        src_dir.display()
    );
    names
}

/// `cd <cwd> && <bin> -a <basename>`, the relative invocation this step is about.
fn invoke(bin: &Path, cwd: &Path, basename: &str, inputs: &[String]) -> Run {
    let out = std::process::Command::new("timeout")
        .arg(oracle_timeout())
        .arg(bin)
        .arg("-a")
        .arg(basename)
        .current_dir(cwd)
        .output()
        .unwrap_or_else(|e| panic!("spawn {} in {}: {e}", bin.display(), cwd.display()));

    // 124 is `timeout`'s own status. A watchdog kill is a hang, not a diff: name
    // it rather than letting truncated output read as a mismatch.
    assert_ne!(
        out.status.code(),
        Some(124),
        "{} timed out after {}s on {basename}",
        bin.display(),
        oracle_timeout()
    );

    let mut files = BTreeMap::new();
    let rd = std::fs::read_dir(cwd).unwrap_or_else(|e| panic!("read {}: {e}", cwd.display()));
    for ent in rd {
        let ent = ent.expect("dir entry");
        let name = ent.file_name().to_string_lossy().into_owned();
        if inputs.contains(&name) {
            continue;
        }
        if ent.file_type().expect("file type").is_dir() {
            files.insert(format!("{name}/"), Vec::new());
        } else {
            let bytes = std::fs::read(ent.path()).unwrap_or_else(|e| panic!("read {name}: {e}"));
            files.insert(name, bytes);
        }
    }

    Run {
        code: out.status.code(),
        stdout: out.stdout,
        stderr: out.stderr,
        files,
    }
}

/// Compare one model's two runs.
///
/// `Ok(true)` means the runs agree but the `_spin_nvr.tmp` allowance was needed;
/// `Ok(false)` means they agree outright. `Err` describes every way they differ.
fn compare(o: &Run, p: &Run) -> Result<bool, String> {
    let mut why = Vec::new();

    if o.code != p.code {
        why.push(format!("exit: oracle {:?} vs port {:?}", o.code, p.code));
    }
    for (label, a, b) in [
        ("stdout", &o.stdout, &p.stdout),
        ("stderr", &o.stderr, &p.stderr),
    ] {
        if a != b {
            why.push(format!(
                "{label}: oracle {:?} vs port {:?}",
                String::from_utf8_lossy(a),
                String::from_utf8_lossy(b)
            ));
        }
    }

    let oracle_only: Vec<&String> = o
        .files
        .keys()
        .filter(|k| !p.files.contains_key(*k))
        .collect();
    let port_only: Vec<&String> = p
        .files
        .keys()
        .filter(|k| !o.files.contains_key(*k))
        .collect();

    // ROADMAP 6.5 (N2 / PD-1): the oracle LEAVES `_spin_nvr.tmp` in the CWD after
    // `-a` on any model with an inline `ltl {}` — C only unlinks it in `fatal()`
    // and on the `-run` path (`Src/main.c:471,1271`) — and the port never writes
    // it. Path-independent, already triaged, and scoped out for the probe corpus
    // as `known.spin_nvr_tmp_left_behind` in `tools/fuzz/data/scope.toml`. Scoped
    // out here on exactly the same terms: ONE named file, oracle-only, and
    // counted by the caller so the allowance cannot outlive the defect.
    let nvr = oracle_only.len() == 1 && oracle_only[0] == "_spin_nvr.tmp" && port_only.is_empty();
    if !nvr {
        if !oracle_only.is_empty() {
            why.push(format!("oracle-only files: {oracle_only:?}"));
        }
        if !port_only.is_empty() {
            why.push(format!("port-only files: {port_only:?}"));
        }
    }

    for (name, ob) in &o.files {
        let Some(pb) = p.files.get(name) else {
            continue;
        };
        if ob != pb {
            why.push(format!("{name}: {} vs {} bytes differ", ob.len(), pb.len()));
        }
    }

    if why.is_empty() {
        Ok(nvr)
    } else {
        Err(why.join("; "))
    }
}

/// The property the step is actually about: the path in the artifacts is the one
/// typed on the command line. Checked on BOTH sides, so it still fires if the two
/// binaries were to leak identically (which `compare` alone could not see).
fn assert_relative_path_kept(rel: &str, basename: &str, who: &str, cwd: &Path, run: &Run) {
    let pan_c = run
        .files
        .get("pan.c")
        .unwrap_or_else(|| panic!("{who} wrote no pan.c for {rel}"));
    let text = String::from_utf8_lossy(pan_c);
    assert!(
        text.contains(&format!("{{ \"{basename}\", ")),
        "{who}: pan.c's S_F_MAP should name {basename} verbatim for {rel}; .pml lines were:\n{}",
        text.lines()
            .filter(|l| l.contains(".pml"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let dir = cwd.to_string_lossy();
    assert!(
        !text.contains(dir.as_ref()),
        "{who}: pan.c absolutized the model path for {rel} (found {dir})"
    );
}

// ===========================================================================
// The lane.
// ===========================================================================

#[test]
#[ignore = "live-oracle corpus sweep (~70 s): run after `cargo build --release -p spin-cli`"]
fn relative_path_corpus_matches_oracle() {
    require_gcc();
    let root = root();
    let oracle = oracle_bin();
    let port = port_bin();

    // Tracked in git: an unreadable manifest is a broken checkout, not a lane to
    // skip (ROADMAP 0e).
    let manifest_path = root.join("tests/corpus/MANIFEST.txt");
    let manifest = std::fs::read_to_string(&manifest_path)
        .unwrap_or_else(|e| panic!("read {}: {e}", manifest_path.display()));

    let base = std::env::temp_dir().join(format!("spin-relpath-corpus-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);

    let mut processed = 0usize;
    let mut matched = 0usize;
    let mut nvr_used = 0usize;
    let mut failures: Vec<String> = Vec::new();

    for line in manifest.lines() {
        let rel = line.trim();
        if rel.is_empty() || rel.starts_with('#') {
            continue;
        }
        processed += 1;

        let src = root.join(rel);
        // The corpus is tracked; a missing model is a regression, not a model to
        // pass over. No `continue` in this loop reaches the counters.
        assert!(src.is_file(), "corpus model missing: {}", src.display());
        let src_dir = src.parent().expect("model has a parent dir");
        let basename = src
            .file_name()
            .expect("model has a file name")
            .to_string_lossy()
            .into_owned();

        let ocwd = base.join(format!("{processed}/oracle"));
        let pcwd = base.join(format!("{processed}/port"));
        let oin = populate(src_dir, &ocwd);
        let pin = populate(src_dir, &pcwd);

        let orun = invoke(&oracle, &ocwd, &basename, &oin);
        let prun = invoke(&port, &pcwd, &basename, &pin);

        // Anti-vacuity: the reference side must actually have produced the six
        // artifacts, or "they agree" would be a statement about nothing.
        for a in PAN_ARTIFACTS {
            assert!(
                orun.files.contains_key(a),
                "oracle wrote no {a} for {rel} — this lane has nothing to compare"
            );
        }
        assert_relative_path_kept(rel, &basename, "oracle", &ocwd, &orun);
        assert_relative_path_kept(rel, &basename, "port", &pcwd, &prun);

        match compare(&orun, &prun) {
            Ok(used_nvr) => {
                matched += 1;
                if used_nvr {
                    nvr_used += 1;
                }
                let _ = std::fs::remove_dir_all(base.join(processed.to_string()));
            }
            Err(why) => {
                // Keep the first few failing trees so a diff can be inspected by
                // hand, but not all of them: a whole-corpus regression left 100 MB
                // of `pan.*` under the temp dir when every model failed.
                let kept = failures.len() < KEEP_FAILING_TREES;
                let dir = base.join(processed.to_string());
                if !kept {
                    let _ = std::fs::remove_dir_all(&dir);
                }
                failures.push(format!(
                    "{rel}: {why}{}",
                    if kept {
                        format!("\n    (kept for inspection: {})", dir.display())
                    } else {
                        String::new()
                    }
                ));
            }
        }
    }

    eprintln!("relative-path corpus: {matched}/{processed} match");
    eprintln!("relative-path corpus nvr-tmp allowance: {nvr_used} models");
    for f in &failures {
        eprintln!("  DIFF {f}");
    }

    assert!(
        failures.is_empty(),
        "{} of {processed} models diverged under a relative invocation:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert_eq!(
        processed, CORPUS_MODELS,
        "expected all {CORPUS_MODELS} manifest models, processed {processed}"
    );
    assert_eq!(
        nvr_used, NVR_TMP_MODELS,
        "the `_spin_nvr.tmp` allowance fired on {nvr_used} models, expected {NVR_TMP_MODELS}: \
         if ROADMAP 6.5 has landed, DELETE the allowance in `compare` and this constant"
    );
    let _ = std::fs::remove_dir_all(&base);
}

// ===========================================================================
// The comparator's own fault injection — NOT ignored, so it runs every time.
//
// The lane above is a differential, and a differential is only worth its
// weakest comparison. This pins every axis by construction: each perturbation
// below MUST turn a match into a mismatch. Without it, a `compare` that
// returned `Ok` unconditionally would keep the corpus lane green forever.
// ===========================================================================

fn sample() -> Run {
    Run {
        code: Some(0),
        stdout: b"out".to_vec(),
        stderr: b"err".to_vec(),
        files: PAN_ARTIFACTS
            .iter()
            .map(|n| ((*n).to_string(), n.as_bytes().to_vec()))
            .collect(),
    }
}

#[test]
fn comparator_detects_every_perturbation() {
    let base = sample();
    assert_eq!(compare(&base, &base.clone()), Ok(false), "identical runs");

    let mut perturbations: Vec<(&str, Run)> = Vec::new();

    let mut r = base.clone();
    r.code = Some(1);
    perturbations.push(("exit code", r));

    let mut r = base.clone();
    r.stdout = b"other".to_vec();
    perturbations.push(("stdout bytes", r));

    let mut r = base.clone();
    r.stderr = b"other".to_vec();
    perturbations.push(("stderr bytes", r));

    // Stream attribution on its own: the same text, moved between streams. A
    // harness that merged the two with `2>&1` would call this a match, which is
    // exactly how N1/PD-Q could hide.
    let mut r = base.clone();
    r.stdout = b"err".to_vec();
    r.stderr = b"out".to_vec();
    perturbations.push(("streams swapped", r));

    let mut r = base.clone();
    r.files.insert("pan.c".into(), b"tampered".to_vec());
    perturbations.push(("one artifact's bytes", r));

    let mut r = base.clone();
    r.files.remove("pan.m");
    perturbations.push(("a missing artifact", r));

    let mut r = base.clone();
    r.files.clear();
    perturbations.push(("a port that writes nothing", r));

    let mut r = base.clone();
    r.files.insert("pan.pre".into(), b"stray".to_vec());
    perturbations.push(("a stray extra file", r));

    // The allowance is exactly one named file in exactly one direction.
    let mut r = base.clone();
    r.files.insert("_spin_nvr.tmp".into(), b"x".to_vec());
    perturbations.push(("_spin_nvr.tmp on the PORT side", r));

    for (what, p) in perturbations {
        assert!(
            compare(&base, &p).is_err(),
            "comparator missed a perturbation: {what}"
        );
    }
}

#[test]
fn nvr_tmp_allowance_is_exactly_one_file_in_one_direction() {
    let base = sample();

    // The allowance itself: oracle-only `_spin_nvr.tmp`, everything else equal.
    let mut oracle = base.clone();
    oracle
        .files
        .insert("_spin_nvr.tmp".into(), b"never".to_vec());
    assert_eq!(
        compare(&oracle, &base),
        Ok(true),
        "ROADMAP 6.5's oracle-only `_spin_nvr.tmp` must be absorbed, and reported as absorbed"
    );

    // It must not widen: a second oracle-only file alongside it is a real diff.
    let mut two = oracle.clone();
    two.files.insert("pan.pre".into(), b"also".to_vec());
    assert!(
        compare(&two, &base).is_err(),
        "the allowance must not cover a second oracle-only file"
    );

    // And it must not mask anything else about the same run.
    let mut also_bad = base.clone();
    also_bad.code = Some(1);
    assert!(
        compare(&oracle, &also_bad).is_err(),
        "the allowance must not mask an exit-code divergence"
    );
}
