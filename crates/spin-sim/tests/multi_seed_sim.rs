//! §6.E multi-seed simulator differential gate.
//!
//! The `corpus_sim` golden gate pins `spin_sim::simulate` byte-for-byte against
//! the oracle at **seed 1** only. This test extends that to arbitrary seeds by
//! re-running the LIVE oracle (`Src/spin -n<seed> -u200`) per model per seed and
//! diffing the port's output — catching scheduler/RNG paths the fixed seed-1
//! golden never reaches (plans/REMAINING-WORK-PLAN.md §6.E).
//!
//! Opt-in and `#[ignore]` (it shells out to the oracle N×seeds times): driven by
//! the `SIM_SEEDS` env var (comma-separated). `run-tests.sh` runs it under
//! `SIM_SEEDS=…`; with `SIM_SEEDS` unset it is a no-op. Skips gracefully when the
//! oracle binary or the corpus is absent.

use std::path::Path;
use std::process::Command;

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

/// Run the frozen oracle `spin -n<seed> -u200 <abs>` exactly as the goldens were
/// captured (temp CWD for `pan.pre`, `</dev/null`, stdout+stderr folded, a
/// wall-clock timeout via `timeout`). Returns the combined output.
fn oracle_sim(oracle: &str, model_abs: &str, seed: u32) -> Option<String> {
    let tmp = std::env::temp_dir().join(format!(
        "spinrs-msim-{}-{}-{seed}",
        std::process::id(),
        Path::new(model_abs).file_name()?.to_str()?
    ));
    std::fs::create_dir_all(&tmp).ok()?;
    // `timeout 60 spin -n<seed> -u200 <abs>` — the `-u200` step bound already
    // caps runnable models; the wrapper only guards a pathological hang.
    let out = Command::new("timeout")
        .arg("60")
        .arg(oracle)
        .arg(format!("-n{seed}"))
        .arg("-u200")
        .arg(model_abs)
        .current_dir(&tmp)
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    let _ = std::fs::remove_dir_all(&tmp);
    // capture_golden.sh folds stderr into stdout (2>&1).
    let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
    s.push_str(&String::from_utf8_lossy(&out.stderr));
    Some(s)
}

#[test]
#[ignore = "opt-in: SIM_SEEDS=1,2,3,4,5,17,99 (shells out to the oracle per model per seed)"]
fn multi_seed_matches_oracle() {
    let root = root();
    // The frozen 6.5.2 oracle: the in-repo `tools/oracle/spin-oracle` (present in a
    // worktree) or `Src/spin` (a full checkout). `/home/dougct/Spin/Src/spin` is the
    // canonical absolute fallback (plans §0).
    let oracle = ["tools/oracle/spin-oracle", "Src/spin"]
        .iter()
        .map(|p| format!("{root}/{p}"))
        .find(|p| Path::new(p).exists())
        .or_else(|| {
            let m = "/home/dougct/Spin/Src/spin".to_string();
            Path::new(&m).exists().then_some(m)
        });
    let Some(oracle) = oracle else {
        eprintln!("multi-seed sim: SKIPPED (no oracle binary)");
        return;
    };
    let seeds: Vec<u32> = std::env::var("SIM_SEEDS")
        .unwrap_or_else(|_| "1,2,3,4,5,17,99".into())
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    if seeds.is_empty() {
        eprintln!("multi-seed sim: SKIPPED (SIM_SEEDS empty)");
        return;
    }
    let manifest =
        std::fs::read_to_string(format!("{root}/tests/corpus/MANIFEST.txt")).unwrap_or_default();

    let mut total = 0usize;
    let mut ok = 0usize;
    let mut fails: Vec<String> = Vec::new();
    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let base = Path::new(line).file_name().unwrap().to_str().unwrap();
        let model = format!("{root}/{line}");
        let Ok(pre) = spin_lexer::preprocess(Path::new(&model), &[]) else {
            continue;
        };
        let Ok(prog) = spin_parser::parse_program(&pre) else {
            continue;
        };
        let abs = std::fs::canonicalize(&model)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or(model.clone());
        for &seed in &seeds {
            let Some(oref) = oracle_sim(&oracle, &abs, seed) else {
                continue;
            };
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                spin_sim::simulate(&prog, seed, 200, &abs)
            }))
            .unwrap_or_default();
            total += 1;
            if got == oref {
                ok += 1;
            } else if fails.len() < 20 {
                fails.push(format!("{base}@seed{seed}"));
            }
        }
    }
    eprintln!("multi-seed sim: {ok}/{total} match  (seeds {seeds:?})");
    for f in &fails {
        eprintln!("  DIFF: {f}");
    }
    assert_eq!(ok, total, "multi-seed sim divergence(s): {fails:?}");
}
