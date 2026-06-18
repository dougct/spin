//! Preprocessing — Spin does **not** implement a C preprocessor; it shells out
//! to the system `cpp` (`main.c:106` defines the command, `main.c:606` runs it as
//! `<cpp> <-D args...> "<file>"`). To stay byte-identical, spin-rs must invoke the
//! *same* command rather than reimplement macro expansion / `#include` / `#if`.
//!
//! The default command mirrors `main.c`'s `CPP` macro exactly. A caller may
//! substitute its own (the `-P` CLI override) via [`preprocess_with`]. The
//! preprocessed text still carries `# <n> "file"` line markers, which the
//! [`crate::Lexer`] consumes to keep line numbers aligned with the oracle.

use std::path::Path;
use std::process::Command;

/// The default preprocessor command + flags, matching `main.c`'s `CPP` macro:
/// `gcc -std=gnu99 -Wno-unknown-warning-option -Wformat-overflow=0 -E -x c`.
/// `-x c` makes gcc treat the `.pml` as C so only `#` directives/macros are
/// touched; ProMeLa syntax passes through untouched.
pub const DEFAULT_CPP: &[&str] = &[
    "gcc",
    "-std=gnu99",
    "-Wno-unknown-warning-option",
    "-Wformat-overflow=0",
    "-E",
    "-x",
    "c",
];

/// Preprocess `path` with the default `cpp`, passing `extra` verbatim (the
/// `-D NAME[=val]` args Spin collects from its own `-D` flags into `PreArg`).
/// Returns the preprocessed source, or an error string (cpp missing / failed).
pub fn preprocess(path: &Path, extra: &[String]) -> Result<String, String> {
    preprocess_with(DEFAULT_CPP, path, extra)
}

/// Like [`preprocess`] but with an explicit command (Spin's `-P` override).
/// `cpp[0]` is the program; `cpp[1..]` and `extra` are arguments; the file is
/// appended last (matching Spin: the `-E` flag must stay at the end of `cpp`).
pub fn preprocess_with(cpp: &[&str], path: &Path, extra: &[String]) -> Result<String, String> {
    let (prog, args) = cpp.split_first().ok_or("empty cpp command")?;
    let out = Command::new(prog)
        .args(args)
        .args(extra)
        .arg(path)
        .output()
        .map_err(|e| format!("failed to run preprocessor {prog:?}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "preprocessing failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("preprocessor output not UTF-8: {e}"))
}
