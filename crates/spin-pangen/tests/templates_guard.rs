//! Guard: the committed `src/templates.rs` must match what
//! `tools/transcribe_templates.py` re-extracts from `Src/pangen*.h`. This catches
//! silent drift between the ported template consts and the frozen C source even
//! if the goldens predate that source (plan §2, Step 8.1c). The byte-exact corpus
//! gate already checks templates against the *goldens*; this checks them against
//! the *source* arrays. Skips gracefully when python3 is unavailable.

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

#[test]
fn templates_match_pangen_headers() {
    let root = root();
    let tool = format!("{root}/tools/transcribe_templates.py");
    if !Path::new(&tool).exists() {
        eprintln!("skipping: no {tool}");
        return;
    }
    let out = match Command::new("python3")
        .arg(&tool)
        .arg("--check")
        .current_dir(&root)
        .output()
    {
        Ok(o) => o,
        Err(e) => {
            eprintln!("skipping: python3 unavailable: {e}");
            return;
        }
    };
    assert!(
        out.status.success(),
        "templates.rs is stale vs Src/pangen*.h; run tools/transcribe_templates.py\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// R3 (batch-1 review): exercise the extractor over **every** array in
/// `Src/pangen*.h`, not just the registered ones, so escape (`\'`, R1) and
/// comment/`#if 0` (R2) surprises fail loudly the moment a new array is slated
/// for transcription — long before it reaches a byte-exact corpus gate.
#[test]
fn all_pangen_arrays_extract_cleanly() {
    let root = root();
    let tool = format!("{root}/tools/transcribe_templates.py");
    if !Path::new(&tool).exists() {
        eprintln!("skipping: no {tool}");
        return;
    }
    let out = match Command::new("python3")
        .arg(&tool)
        .arg("--selftest")
        .current_dir(&root)
        .output()
    {
        Ok(o) => o,
        Err(e) => {
            eprintln!("skipping: python3 unavailable: {e}");
            return;
        }
    };
    assert!(
        out.status.success(),
        "transcribe_templates.py --selftest failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
