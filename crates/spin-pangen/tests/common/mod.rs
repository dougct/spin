//! Helpers shared by the three verifier-compilation lanes: `compile_verifier.rs`
//! (Stage J verdict-equivalence on the 78 corpus models), `compile_verifier_variants.rs`
//! (the same under `-DSAFETY`/`-DBFS`/`-DBITSTATE`) and `compile_verifier_probes.rs`
//! (ROADMAP 0f — does the emitted C build, over the 166 probe models).
//!
//! They were copied into all three, and the copies had already drifted apart on the day
//! 0f landed — `root()`'s comment, the one explaining WHY the path is normalized, only
//! ever existed in the original. The code was still identical, so nothing was broken;
//! what was lost was the reason, which is exactly the part a reader needs. Hoisting them
//! is the fix the Phase 0 adversarial review asked for.
//!
//! `compile_at`/`pick_opt` take the `defs` slice the variants lane needs; the other two
//! pass `&[]`, which produces a byte-identical command line to the version they had.

// Rust compiles `tests/common/mod.rs` separately into EVERY test binary that declares
// `mod common;`, so any helper a given binary does not call is dead code there. With
// `-D warnings` that fails the build, and there is no per-binary way to express "used
// elsewhere". This is the standard shape for `tests/common` and the only alternative is
// to keep the copies.
#![allow(dead_code)]

use std::fs;
use std::path::Path;
use std::process::Command;

/// The repo root, NORMALIZED.
///
/// The normalization is load-bearing, not tidiness: the path handed to `preprocess` must
/// be the SAME one the oracle was invoked with. cpp echoes it verbatim into its `#` line
/// markers and the port keeps it verbatim (as C's `Fname` does, ROADMAP 2.4/B3), so a
/// `..`-carrying root would put `crates/spin-pangen/../../Examples/x.pml` into pan.c's
/// `S_F_MAP` and into every `file:line` the goldens pin.
pub fn root() -> String {
    let raw = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
    std::fs::canonicalize(&raw)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or(raw)
}

pub fn cc() -> String {
    std::env::var("CC").unwrap_or_else(|_| "cc".into())
}

pub fn env_u64(key: &str, default: u64) -> u64 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// Memory bound (MB) baked into every verifier so intractable models abort at the SAME
/// deterministic point on both sides instead of OOMing.
pub fn memlim() -> u64 {
    env_u64("VERIFY_MEMLIM", 512)
}

/// Write a generated `pan.*` set into `dir`, creating `dir` first — every caller hands
/// in a scratch directory that does not exist yet.
pub fn write_pan(dir: &Path, files: &[(&str, &[u8])]) {
    fs::create_dir_all(dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    for (name, bytes) in files {
        fs::write(dir.join(name), bytes)
            .unwrap_or_else(|e| panic!("write {}/{name}: {e}", dir.display()));
    }
}

/// `cc <opt> -DMEMLIM=<n> <defs…> -o pan pan.c` in `dir`, under a timeout.
///
/// `Err("__TIMEOUT__")` is distinguished from a real compile error because `pick_opt`
/// must react to them differently: a timeout means try a lower optimization level, a
/// compile error means stop.
pub fn compile_at(dir: &Path, opt: &str, defs: &[&str], cc_timeout: u64) -> Result<(), String> {
    let (t, cc, memarg) = (
        cc_timeout.to_string(),
        cc(),
        format!("-DMEMLIM={}", memlim()),
    );
    let mut args: Vec<String> = vec![t, cc, opt.to_string(), memarg];
    args.extend(defs.iter().map(|d| (*d).to_string()));
    args.extend(["-o".into(), "pan".into(), "pan.c".into()]);
    let out = Command::new("timeout")
        .current_dir(dir)
        .args(&args)
        .output()
        .map_err(|e| format!("spawn cc: {e}"))?;
    match out.status.code() {
        Some(0) => Ok(()),
        Some(124) => Err("__TIMEOUT__".into()),
        _ => {
            // Prefer the first line that actually says `error:` — gcc leads with
            // `pan.m: In function 'foo':` and `In file included from pan.c:5869:`
            // context lines that name no defect. This is the one place the three
            // copies had genuinely diverged in BEHAVIOUR rather than in comments:
            // only the 0f lane learned it, and it learned it because its own
            // vacuity check asserts on the message text. Taking the better version
            // is the point of hoisting.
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

/// The highest optimization level that compiles `dir/pan.c` within the timeout
/// (`VERIFY_OPT` pins one level and skips the ladder).
///
/// The verdict is optimization-independent, so a caller comparing two sides compiles
/// BOTH at the returned level — apples to apples. Returns an error if even `-O0` fails.
pub fn pick_opt(dir: &Path, defs: &[&str], cc_timeout: u64) -> Result<&'static str, String> {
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
            Err(e) => return Err(e), // real compile error -> stop
        }
    }
    Err(if timed_out.is_empty() {
        "cc failed at every optimization level".to_string()
    } else {
        timed_out
    })
}
