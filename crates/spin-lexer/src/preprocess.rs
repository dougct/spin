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
    // C runs cpp through `e_system` -> `system()` (main.c:607), which INHERITS stderr:
    // only stdout is redirected, into `pan.pre`. So the preprocessor's own diagnostics —
    // a `#warning` on a successful run, cc1's errors on a failing one — go straight to
    // the terminal, interleaved where cpp emitted them. Capturing them (as `output()`
    // does) swallowed every successful-run warning and re-quoted the failing ones inside
    // the port's own message.
    let out = Command::new(prog)
        .args(args)
        .args(extra)
        .arg(path)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::inherit())
        .spawn()
        .map_err(|e| format!("failed to run preprocessor {prog:?}: {e}"))?
        .wait_with_output()
        .map_err(|e| format!("failed to run preprocessor {prog:?}: {e}"))?;
    if !out.status.success() {
        // cpp has already written its own diagnosis to the inherited stderr, exactly as
        // it does for C — so there is nothing to quote here.
        return Err(format!("preprocessing failed ({})", out.status));
    }
    // RESIDUAL (G04) — non-UTF-8 model input is rejected here; C is byte-based and
    // accepts it. `printf("caf\xe9\n")` makes the oracle emit `Printf("caf\xe9\n");`
    // into pan.m verbatim, while the port dies with "preprocessor output not UTF-8".
    //
    // This is NOT fixable inside spin-lexer. Measured (a throwaway latin-1 decode here,
    // `out.stdout.iter().map(|&b| b as char).collect()`, built and diffed against the
    // oracle):
    //   * the lexer/parser/AST are already byte-transparent under such a decode — one
    //     `char` per input byte keeps `chars`/`pos` byte-accurate, and every character
    //     class is `is_ascii_*`, which agrees with C's "C"-locale `isalpha`/`isdigit`
    //     for bytes >= 0x80. The full corpus stayed byte-exact (78/78 x 7 artifacts).
    //   * the break is on the OUTPUT side: pan.* are `Vec<u8>` filled by ~950 `write!`
    //     sites that UTF-8-encode their `String` arguments, so U+00E9 lands as `c3 a9`.
    //     On the repro only pan.t (+1 byte) and pan.m (+2) differ — but each is wrong.
    // A whole-buffer latin-1 re-encode at the writers is NOT a valid shortcut: the
    // simulator's `Vec<u8>` already mixes raw bytes into UTF-8 text (`%c` pushes
    // `j & 0xff` verbatim, spin-sim/src/sim.rs:1715, run.c:556), so such a buffer is not
    // decodable. Doing this properly means carrying source text as bytes end-to-end
    // (~37 `String` fields in spin-ast, plus `Tok::Str`/`Tok::Name`/`CBody.body` here).
    //
    // Other UTF-8 chokepoints on the same input, all outside this crate: `-pp`'s
    // `stdin().read_to_string` (spin-cli/src/main.rs:541), `-F`'s `fs::read_to_string`
    // (main.rs:525), `_spin_nvr.tmp`'s re-read (spin-pangen/src/claims.rs:167),
    // `env::args()` for a non-UTF-8 *filename* (main.rs:193), and the LOSSY
    // `from_utf8_lossy` round-trips in `-d`/`-C` (dumptab.rs:127, chanaccess.rs:410).
    String::from_utf8(out.stdout).map_err(|e| format!("preprocessor output not UTF-8: {e}"))
}
