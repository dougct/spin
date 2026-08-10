//! Roadmap Stage P step **0f** — extend `compile_verifier` beyond the corpus.
//!
//! `compile_verifier.rs` proves verdict-equivalence on the 78 **corpus** models.
//! Byte-equality against a captured golden is only evidence about those 78; it
//! says nothing about whether the generator emits *compilable C* for anything
//! else. AUDIT-RUST-QUALITY-2 §8 names that gap outright — *"byte-equality ≠
//! compilability, and only on the 78"* — and N4 is the standing proof: a
//! `q??eval(<struct>)` produces a `pan.m` that no C compiler accepts.
//!
//! So this lane takes a **different population** and asks a **weaker question**:
//!
//! * population — the 166 models of the fuzz probe corpus (`tools/fuzz/`,
//!   materialized on the fly by `run.py materialize`, so this lane can never
//!   drift from the corpus it claims to cover), plus the roadmap-cited extra
//!   reproducers checked in under `tests/pancompile/models/`.
//! * question — **does the emitted C build?** Generate the six `pan.*` with the
//!   port and compile `pan.c`. Verdict-equivalence against the oracle is *not*
//!   asserted here; `compile_verifier.rs` owns that, and this lane deliberately
//!   never invokes the oracle (that would need a private scratch CWD, since
//!   `spin -a` reads back its own `_spin_nvr.tmp`).
//!
//! Because no golden is involved, this lane is **worktree-safe** — unlike its
//! two siblings, which compare against `tests/golden/*` and so only run from the
//! real checkout.
//!
//! ## Dispositions
//!
//! Every model gets one, explicitly; nothing is allowed to `continue` past.
//!
//! | probe `expect` | generation | compile |
//! |---|---|---|
//! | `accept` / `nonfatal` (oracle wrote a non-empty `pan.c`) | must succeed | must succeed |
//! | `reject` (oracle wrote nothing) | may fail — accept/reject parity is 0a's lane | if it *did* generate, the C must still build |
//! | `tests/pancompile` extra | must succeed | must succeed |
//!
//! A model that breaks its disposition must have a named entry in [`SCOPE_OUTS`]
//! citing the roadmap step that closes it. The registry is cross-checked in the
//! **reverse** direction too (`tools/fuzz`'s F11a rule, commit `3ad8248`): an
//! entry whose model has started working is *stale* and fails the lane, so a fix
//! cannot silently leave a hole for the next regression to hide in.
//!
//! ## Why the counts are pinned literals
//!
//! This tree's dominant defect is a check that cannot fail — a 166→11 probe
//! collapse once stayed green because every count was derived from `PROBES`
//! itself. So `EXPECT_PROBES`/`EXPECT_EXTRAS` are **literals**, not the length of
//! whatever happened to be found, and `python3`/`cc` are hard requirements
//! rather than silent skips (the reason `cee7807` exists).
//!
//! Marked `#[ignore]`; opt in with
//!   cargo test -p spin-pangen --test compile_verifier_probes -- --ignored --nocapture
//! Env knobs, shared with `compile_verifier.rs`: `CC`, `VERIFY_MEMLIM`,
//! `VERIFY_CC_TIMEOUT`, `VERIFY_OPT`. New here: `VERIFY_JOBS` (concurrent `cc`
//! processes, default `available_parallelism`) — the compile pass is the whole
//! wall time, and serialising it costs 191 s where 72 jobs cost 9 s.
//!
//! NOTE (Phase 7 follow-up): `root`/`cc`/`memlim`/`env_u64`/`compile_at`/
//! `pick_opt`/`write_pan`/`PAN_FILES` are duplicated from `compile_verifier.rs`
//! rather than hoisted into a shared `tests/common/` module — hoisting would
//! edit files other lanes are concurrently changing. De-duplicate in Phase 7.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

// ===========================================================================
// Duplicated from compile_verifier.rs — see the Phase 7 note above.
// ===========================================================================

fn root() -> String {
    let raw = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
    std::fs::canonicalize(&raw)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or(raw)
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

/// Compile `<dir>/pan.c` at optimization level `opt` under a per-compile
/// timeout. `Err("__TIMEOUT__")` if it exceeded the budget, `Err(msg)` on a real
/// compile error.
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
        _ => {
            // Prefer the first line that actually says `error:` — gcc leads with
            // `pan.m: In function 'foo':` context lines that name no defect.
            let all = String::from_utf8_lossy(&out.stderr).into_owned();
            let first = all
                .lines()
                .find(|l| l.contains("error:"))
                .or_else(|| all.lines().next())
                .unwrap_or("")
                .trim()
                .to_string();
            Err(format!("cc {opt}: {first}"))
        }
    }
}

/// Highest optimization level that compiles `dir/pan.c` within the timeout
/// (`VERIFY_OPT` pins one). A real compile error stops the ladder immediately.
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
            Err(e) => return Err(e),
        }
    }
    Err(if timed_out.is_empty() {
        "compile failed".into()
    } else {
        timed_out
    })
}

fn write_pan(dir: &Path, files: &[(&str, &[u8])]) {
    fs::create_dir_all(dir).unwrap();
    for (n, b) in files {
        fs::write(dir.join(n), b).unwrap();
    }
}

const PAN_FILES: [&str; 6] = ["pan.c", "pan.h", "pan.t", "pan.m", "pan.b", "pan.p"];

// ===========================================================================
// The scope-out registry
// ===========================================================================

/// What a scope-out claims is broken. Distinguished so an entry cannot drift
/// from a compile failure into a generation failure (or back) unnoticed — those
/// are different defects closed by different roadmap steps.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Broken {
    /// The parse or `spin_pangen::generate` refuses the model (or panics).
    Generation,
    /// Generation succeeds; the emitted `pan.c` does not build.
    Compile,
}

struct ScopeOut {
    /// Model stem — a probe name from `tools/fuzz`'s MANIFEST, or the file stem
    /// of a `tests/pancompile/models/*.pml`.
    model: &'static str,
    broken: Broken,
    /// The roadmap step that closes it. Retire the entry in that step's commit.
    step: &'static str,
    why: &'static str,
}

/// Models known not to build today. **Every entry is cross-checked in the
/// reverse direction**: it must still be broken, in the way it says, or the lane
/// fails the entry as stale.
const SCOPE_OUTS: &[ScopeOut] = &[
    ScopeOut {
        model: "n4_eval_struct",
        broken: Broken::Compile,
        step: "1.2 (N4)",
        why: "q??eval(<struct>) emits one `, 1, <struct>` pair where \
              Src/pangen2.c:2822-2829 expands one pair per leaf field, so \
              `Q_has` (pan.m) and `unrecv` (pan.b) are handed a struct where \
              pan.h declares an int",
    },
    ScopeOut {
        model: "d06_array_name_bound",
        broken: Broken::Generation,
        step: "1.0 (PD-A)",
        why: "`byte k = 4; byte a[k]` is a false reject — Src/spin.y:520-535's \
              `vardcl : NAME '[' NAME ']'` exception for an initialized scalar \
              is unported, so the parse dies before any pan.c exists",
    },
    // The two below are `expect = reject` probes: the oracle writes nothing at
    // all, the port writes six pan.* — and they do not even build. Step 3.7
    // catalogues the silent accept; that the accepted output is uncompilable is
    // strictly worse than it records, so the entries stay until 3.7 lands.
    ScopeOut {
        model: "r02_undeclared_var",
        broken: Broken::Compile,
        step: "3.7 (B21c / PD-N)",
        why: "no name-resolution pass, so `missing_name = 1` reaches pan.m \
              verbatim and C rejects the undeclared identifier",
    },
    ScopeOut {
        model: "x02_stdin_recv",
        broken: Broken::Compile,
        step: "3.7 (B21c / PD-N)",
        why: "`STDIN?v` is accepted and emitted verbatim into pan.m, where \
              `STDIN` is an undeclared identifier",
    },
];

/// Pinned population sizes. Literals on purpose — see the module docs. Bump them
/// deliberately when the probe corpus or `tests/pancompile/models` changes.
const EXPECT_PROBES: usize = 166;
const EXPECT_EXTRAS: usize = 1;
/// `reject` probes the port also refuses at generation time. Pinned like the population:
/// only `processed` was asserted before, so this boundary could drift in EITHER direction
/// unseen — the port starting to ACCEPT more invalid models (PD-N growth) raises `built`
/// and lowers this, which is precisely the regression direction.
const EXPECT_DECLINED: usize = 17;

// ===========================================================================
// Generation + compilation of one model
// ===========================================================================

#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Built,
    GenFailed(String),
    CompileFailed(String),
}

impl Outcome {
    fn broken(&self) -> Option<Broken> {
        match self {
            Outcome::Built => None,
            Outcome::GenFailed(_) => Some(Broken::Generation),
            Outcome::CompileFailed(_) => Some(Broken::Compile),
        }
    }

    fn detail(&self) -> &str {
        match self {
            Outcome::Built => "built",
            Outcome::GenFailed(m) | Outcome::CompileFailed(m) => m,
        }
    }
}

/// Run the port's `preprocess → parse → generate` pipeline on `model`.
///
/// Panics are caught: the port does panic on some inputs, and a panic must be
/// *one model's* finding rather than the end of the run. The default hook is
/// muted for the duration so 166 backtraces cannot bury the report.
fn gen_rust(model: &Path) -> Result<[Vec<u8>; 6], String> {
    let model = model.to_path_buf();
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let r = std::panic::catch_unwind(move || -> Result<[Vec<u8>; 6], String> {
        let pre = spin_lexer::preprocess(&model, &[]).map_err(|e| format!("preprocess: {e:?}"))?;
        let prog = spin_parser::parse_program(&pre).map_err(|e| format!("parse: {e:?}"))?;
        let fname = std::fs::canonicalize(&model)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| model.to_string_lossy().into_owned());
        let pan = spin_pangen::generate(&prog, &fname).map_err(|e| format!("generate: {e}"))?;
        Ok([
            pan.pan_c, pan.pan_h, pan.pan_t, pan.pan_m, pan.pan_b, pan.pan_p,
        ])
    });
    std::panic::set_hook(prev);
    match r {
        Ok(v) => v,
        Err(p) => {
            let msg = p
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string()))
                .unwrap_or_else(|| "<non-string payload>".into());
            // A panic is not the same thing as a clean refusal, so label it.
            Err(format!("PANIC: {}", msg.lines().next().unwrap_or("")))
        }
    }
}

/// Generate one model's six artifacts into its own directory under `tmp`.
///
/// Generation is deliberately kept **serial** (see `compile_all`): it installs a
/// process-global panic hook, and `spin-pangen` carries a `thread_local`
/// (`comment.rs:42`), neither of which is something a test should be the first
/// to exercise concurrently. It is also the cheap half — the C compiler is
/// where the wall time goes.
fn generate_one(model: &Path, tmp: &Path, stem: &str) -> Result<PathBuf, String> {
    let pan = gen_rust(model)?;
    let dir = tmp.join(stem);
    write_pan(
        &dir,
        &PAN_FILES
            .iter()
            .zip(pan.iter())
            .map(|(n, b)| (*n, b.as_slice()))
            .collect::<Vec<_>>(),
    );
    Ok(dir)
}

/// Compile every prepared directory, `jobs` at a time.
///
/// Safe to parallelize because each unit is an independent `cc` process in its
/// own directory. Returns results in the input order.
fn compile_all(dirs: &[PathBuf], jobs: usize, cc_timeout: u64) -> Vec<Result<(), String>> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let slots: Vec<std::sync::Mutex<Option<Result<(), String>>>> =
        dirs.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|s| {
        for _ in 0..jobs.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= dirs.len() {
                    return;
                }
                let r = pick_opt(&dirs[i], cc_timeout).map(|_| ());
                *slots[i].lock().unwrap() = Some(r);
            });
        }
    });
    slots
        .into_iter()
        .enumerate()
        .map(|(i, m)| {
            m.into_inner()
                .unwrap()
                // A worker that never claimed a slot would silently read as a
                // pass; make it a loud failure instead.
                .unwrap_or_else(|| Err(format!("never compiled: {}", dirs[i].display())))
        })
        .collect()
}

// ===========================================================================
// Population
// ===========================================================================

struct Model {
    stem: String,
    path: PathBuf,
    /// `accept` | `nonfatal` | `reject` for probes; `accept` for the extras.
    expect: String,
    origin: &'static str,
}

impl Model {
    /// `reject` probes are the one population whose *generation* this lane does
    /// not judge: the oracle writes no `pan.c` for them, so a refusing port is
    /// right and an accepting port is step 0a's finding, not this lane's.
    fn generation_is_required(&self) -> bool {
        self.expect != "reject"
    }
}

/// Materialize `tools/fuzz`'s probe corpus into `dir` and read back its
/// MANIFEST.
///
/// `python3` is a **hard requirement**. A lane that skips itself when its own
/// population generator is missing is exactly the failure `cee7807` closed, and
/// the fuzz harness is already `run-tests.sh` step 5d, so this is no new
/// dependency.
fn probe_models(root: &str, dir: &Path) -> Vec<Model> {
    let runpy = format!("{root}/tools/fuzz/run.py");
    assert!(
        Path::new(&runpy).exists(),
        "missing {runpy} — the probe corpus is this lane's population; \
         a missing harness is a failure, not a skip"
    );
    let out = Command::new("python3")
        .args([
            runpy.as_str(),
            "materialize",
            dir.to_str().unwrap(),
            "--clean",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn python3 (a hard requirement of this lane): {e}"));
    assert!(
        out.status.success(),
        "`run.py materialize` failed ({}):\n{}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );

    let manifest = fs::read_to_string(dir.join("MANIFEST.txt"))
        .unwrap_or_else(|e| panic!("read materialized MANIFEST.txt: {e}"));
    let mut models = vec![];
    for line in manifest.lines() {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut f = line.split('\t');
        let (name, expect) = (
            f.next().unwrap_or("").to_string(),
            f.next().unwrap_or("").to_string(),
        );
        assert!(
            matches!(expect.as_str(), "accept" | "nonfatal" | "reject"),
            "probe {name}: unknown expect {expect:?} — the MANIFEST format moved \
             under this lane"
        );
        let path = dir.join("models").join(format!("{name}.pml"));
        assert!(
            path.exists(),
            "probe {name}: {} was not written",
            path.display()
        );
        models.push(Model {
            stem: name,
            path,
            expect,
            origin: "probe",
        });
    }
    models
}

/// The checked-in extra reproducers: roadmap-cited shapes the probe corpus does
/// not contain. Ordered, so the report is stable.
fn extra_models(root: &str) -> Vec<Model> {
    let dir = PathBuf::from(format!("{root}/tests/pancompile/models"));
    assert!(
        dir.is_dir(),
        "missing {} — the checked-in extras are part of this lane's population",
        dir.display()
    );
    let mut models: Vec<Model> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("read {}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "pml"))
        .map(|p| Model {
            stem: p.file_stem().unwrap().to_string_lossy().into_owned(),
            path: p,
            expect: "accept".into(),
            origin: "extra",
        })
        .collect();
    models.sort_by(|a, b| a.stem.cmp(&b.stem));
    models
}

// ===========================================================================
// The lane
// ===========================================================================

/// Every model in the population must either build or be named in
/// [`SCOPE_OUTS`]; every scope-out must still be broken in the way it claims.
#[test]
#[ignore = "0f: compiles the probe corpus's pan.c; opt in with --ignored"]
fn probe_corpus_pan_c_compiles() {
    let root = root();
    let cc_timeout = env_u64("VERIFY_CC_TIMEOUT", 45);
    let tmp = std::env::temp_dir().join(format!("spinrs-0f-{}", std::process::id()));
    fs::create_dir_all(&tmp).unwrap();

    // A missing C compiler silenced the two lanes the whole byte-identity claim
    // rests on until `cee7807`. Fail, never skip.
    let probe = Command::new(cc()).arg("--version").output();
    assert!(
        probe.as_ref().is_ok_and(|o| o.status.success()),
        "C compiler {:?} not usable ({probe:?}) — this lane is a compile check; \
         a missing cc is a failure, not a skip",
        cc()
    );

    let mut population = probe_models(&root, &tmp.join("probes"));
    let n_probes = population.len();
    let extras = extra_models(&root);
    let n_extras = extras.len();
    population.extend(extras);

    // Pinned literals: a population collapse must be loud. (A 166→11 probe
    // collapse once stayed green because every count was derived from `PROBES`.)
    assert_eq!(
        n_probes, EXPECT_PROBES,
        "probe corpus is {n_probes}, expected {EXPECT_PROBES} — if the corpus \
         legitimately changed, bump EXPECT_PROBES in the same commit"
    );
    assert_eq!(
        n_extras, EXPECT_EXTRAS,
        "tests/pancompile/models holds {n_extras} models, expected \
         {EXPECT_EXTRAS} — bump EXPECT_EXTRAS in the same commit"
    );

    // Each model gets a scratch directory named after its stem, and a scope-out
    // is keyed by stem. Two models sharing one would silently overwrite each
    // other's pan.* and halve what the lane actually measures.
    let stems: BTreeSet<&str> = population.iter().map(|m| m.stem.as_str()).collect();
    assert_eq!(
        stems.len(),
        population.len(),
        "duplicate model stem across the probe corpus and tests/pancompile — \
         they would share one scratch directory"
    );
    assert!(
        !stems.contains("probes"),
        "a model named `probes` collides with this lane's materialization dir"
    );

    let scoped: std::collections::BTreeMap<&str, &ScopeOut> =
        SCOPE_OUTS.iter().map(|s| (s.model, s)).collect();
    assert_eq!(
        scoped.len(),
        SCOPE_OUTS.len(),
        "duplicate model in SCOPE_OUTS — one entry would shadow the other"
    );

    // --- pass 1: generate (serial) -----------------------------------------
    let mut gen_err: Vec<Option<String>> = Vec::with_capacity(population.len());
    let mut dirs: Vec<PathBuf> = vec![];
    let mut dir_of: Vec<Option<usize>> = Vec::with_capacity(population.len());
    for m in &population {
        match generate_one(&m.path, &tmp, &m.stem) {
            Ok(d) => {
                dir_of.push(Some(dirs.len()));
                dirs.push(d);
                gen_err.push(None);
            }
            Err(e) => {
                dir_of.push(None);
                gen_err.push(Some(e));
            }
        }
    }

    // --- pass 2: compile (parallel; each unit is its own cc process) --------
    let jobs = std::env::var("VERIFY_JOBS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(4)
        });
    let compiled = compile_all(&dirs, jobs, cc_timeout);
    assert_eq!(
        compiled.len(),
        dirs.len(),
        "compile pass returned {} results for {} directories",
        compiled.len(),
        dirs.len()
    );

    let (mut built, mut declined) = (0usize, 0usize);
    let mut absorbed: BTreeSet<&str> = BTreeSet::new();
    let mut fails: Vec<String> = vec![];
    let mut processed = 0usize;

    for (i, m) in population.iter().enumerate() {
        processed += 1;
        let outcome = match (&gen_err[i], dir_of[i]) {
            (Some(e), _) => Outcome::GenFailed(e.clone()),
            (None, Some(d)) => match &compiled[d] {
                Ok(()) => Outcome::Built,
                Err(e) => Outcome::CompileFailed(e.clone()),
            },
            // Unreachable by construction; if it ever happens, say so loudly
            // rather than counting the model as a pass.
            (None, None) => Outcome::GenFailed("BUG: generated but no directory".into()),
        };
        let entry = scoped.get(m.stem.as_str());

        match (outcome.broken(), entry) {
            // Clean build. A scope-out claiming otherwise is handled below by
            // the reverse cross-check (it simply never lands in `absorbed`).
            (None, _) => built += 1,

            // Broken exactly as a scope-out predicts: absorb it, by name.
            (Some(b), Some(s)) if b == s.broken => {
                absorbed.insert(s.model);
                eprintln!(
                    "  SCOPED  {} [{}] {}: {}",
                    m.stem,
                    s.step,
                    match b {
                        Broken::Generation => "gen",
                        Broken::Compile => "compile",
                    },
                    outcome.detail()
                );
            }

            // Broken in a DIFFERENT way than the entry claims. Not absorbed —
            // the entry is about another defect.
            (Some(b), Some(s)) => fails.push(format!(
                "{} ({}): scope-out [{}] claims {:?} but the model {:?}: {}",
                m.stem,
                m.origin,
                s.step,
                s.broken,
                b,
                outcome.detail()
            )),

            // `reject` probes: the oracle writes no pan.c, so a refusing port is
            // correct here. Counted apart — declining to judge is something this
            // lane says out loud, not something it rounds up to a pass.
            (Some(Broken::Generation), None) if !m.generation_is_required() => {
                declined += 1;
            }

            (Some(_), None) => fails.push(format!(
                "{} ({}, expect={}): {}",
                m.stem,
                m.origin,
                m.expect,
                outcome.detail()
            )),
        }
    }
    let _ = fs::remove_dir_all(&tmp);

    // --- reverse cross-check (tools/fuzz F11a, commit 3ad8248) --------------
    // An entry that no longer absorbs its own model is stale: the defect it
    // names is fixed and the entry has become a hole for the next regression.
    let stale: Vec<&ScopeOut> = SCOPE_OUTS
        .iter()
        .filter(|s| !absorbed.contains(s.model))
        .collect();
    // ...and an entry naming a model that is not in the population never had a
    // chance to be checked at all (`--only <typo>` compared nothing, exit 0).
    let names: BTreeSet<&str> = population.iter().map(|m| m.stem.as_str()).collect();
    let unknown: Vec<&ScopeOut> = SCOPE_OUTS
        .iter()
        .filter(|s| !names.contains(s.model))
        .collect();

    eprintln!("--- 0f: probe/extra pan.c compilation ------------------------");
    eprintln!("  processed     : {processed} ({n_probes} probe + {n_extras} extra)");
    eprintln!("  compiled      : {} dirs, {jobs} jobs", dirs.len());
    eprintln!("  built         : {built}");
    eprintln!(
        "  scoped out    : {} of {}",
        absorbed.len(),
        SCOPE_OUTS.len()
    );
    eprintln!("  gen declined  : {declined} (reject probes the port also refuses)");
    eprintln!("  FAILURES      : {}", fails.len());
    for f in &fails {
        eprintln!("  FAIL: {f}");
    }
    for s in &unknown {
        eprintln!(
            "  UNKNOWN-MODEL: scope-out [{}] names {}, which is not in the population",
            s.step, s.model
        );
    }
    for s in &stale {
        eprintln!(
            "  STALE: scope-out [{}] on {} — {} — no longer reproduces; retire it",
            s.step, s.model, s.why
        );
    }

    assert!(
        unknown.is_empty(),
        "{} scope-out(s) name a model outside the population — a typo'd entry \
         checks nothing",
        unknown.len()
    );
    assert_eq!(
        processed,
        EXPECT_PROBES + EXPECT_EXTRAS,
        "processed {processed} models — a lane that measures a silent subset is \
         the defect this assertion exists for"
    );
    assert!(built > 0, "0 models built — the lane measured nothing");
    assert_eq!(
        declined, EXPECT_DECLINED,
        "the generation-declined population moved ({declined}, expected \
         {EXPECT_DECLINED}). A DROP means the port now accepts invalid input it used to \
         refuse (PD-N growth); a RISE means it refuses something it used to generate. \
         Either way it is a behaviour change, so bump EXPECT_DECLINED in the same commit \
         as the fix that caused it."
    );
    // Full accounting: every model landed in exactly one bucket, so none can be
    // dropped on the floor between the four counters and still read as a pass.
    assert_eq!(
        built + absorbed.len() + declined + fails.len(),
        processed,
        "buckets do not account for every model: built={built} \
         scoped={} declined={declined} failed={} vs processed={processed}",
        absorbed.len(),
        fails.len()
    );
    assert!(
        fails.is_empty(),
        "{} model(s) in the probe/extra population do not build; each needs a \
         fix or a named SCOPE_OUTS entry citing its roadmap step",
        fails.len()
    );
    assert!(
        stale.is_empty(),
        "{} SCOPE_OUTS entry/entries are stale — the defect is fixed, so the \
         entry must be retired in the same commit",
        stale.len()
    );
}

/// Non-vacuity tripwire: the lane's compile verdict must actually be able to say
/// no, and it must say no about the *whole artifact set*.
///
/// The population test can only demonstrate that while something in it is
/// genuinely broken; once N4 and the three other scope-outs are fixed and
/// retired, this test is what keeps the mechanism honest. It generates
/// peterson's verifier, confirms it builds, then reproduces **N4's exact defect
/// shape in N4's exact file** — a struct passed where an `int` is declared,
/// injected into `pan.m` — and requires the compile to fail.
///
/// Injecting into `pan.m` rather than `pan.c` is deliberate: only `pan.c` is
/// named on the `cc` command line, so this also proves the other five artifacts
/// are really part of the translation unit and a defect in any of them is
/// visible to this lane.
#[test]
#[ignore = "0f: compiles 2 C verifiers; opt in with --ignored"]
fn compile_check_is_not_vacuous() {
    let root = root();
    let cc_timeout = env_u64("VERIFY_CC_TIMEOUT", 45);
    let tmp = std::env::temp_dir().join(format!("spinrs-0f-neg-{}", std::process::id()));
    let model = PathBuf::from(format!("{root}/Examples/peterson.pml"));
    assert!(model.exists(), "missing {}", model.display());

    let pan = gen_rust(&model).expect("generate peterson");

    let good = tmp.join("good");
    write_pan(
        &good,
        &PAN_FILES
            .iter()
            .zip(pan.iter())
            .map(|(n, b)| (*n, b.as_slice()))
            .collect::<Vec<_>>(),
    );
    assert!(
        pick_opt(&good, cc_timeout).is_ok(),
        "peterson's generated pan.c must build for this tripwire to mean anything"
    );

    // `pan.m` is `#include`d in the middle of a function body, so the payload is
    // a self-contained compound statement (no nested function definitions).
    let bad = tmp.join("bad");
    let mut pert = pan.clone();
    let panm = String::from_utf8(pan[3].clone()).unwrap();
    assert!(
        panm.contains("switch (t->forw) {"),
        "pan.m does not look like a move switch — re-check the injection point"
    );
    pert[3] = format!(
        "{{ struct _0f_probe {{ int a; int b; }} _0f_s;\n\
         \textern int _0f_takes_int(int);\n\
         \t(void) _0f_takes_int(_0f_s); }}\n{panm}"
    )
    .into_bytes();
    write_pan(
        &bad,
        &PAN_FILES
            .iter()
            .zip(pert.iter())
            .map(|(n, b)| (*n, b.as_slice()))
            .collect::<Vec<_>>(),
    );
    let verdict = pick_opt(&bad, cc_timeout);
    let _ = fs::remove_dir_all(&tmp);

    let err =
        verdict.expect_err("the perturbed pan.m compiled — this lane's compile check is vacuous");
    // Insist on the TYPE error specifically. `_0f_takes_int` is declared and
    // never defined, so a lane that had stopped type-checking would fail at
    // LINK instead and would otherwise pass this test for the wrong reason.
    assert!(
        err.contains("incompatible type"),
        "expected the struct-for-int type error (N4's shape), got {err:?}"
    );
    eprintln!("0f non-vacuity: perturbed pan.m rejected — {err}");
}
