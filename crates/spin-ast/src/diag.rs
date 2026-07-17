//! Parse-time diagnostics — the `spin -a` stdout messages the port reproduces in
//! `gen.txt` (M7.5d). C prints these to stdout as it lexes/parses the model (they are
//! captured into `gen.txt` by the `2>&1` redirect the differential harness uses); the
//! port collects them on the [`crate::Program`] (the `.2` side-table) as the parser
//! reduces each construct, then [`spin_pangen`](../spin_pangen) renders them into
//! `gen.txt` in the same order. None of the 78 corpus models exercise a diagnostic,
//! so this is empty on every corpus/valid model.
//!
//! Each variant renders to the exact C bytes. The model FILE is resolved by the
//! emitter from the path `spin -a` was invoked with (C's `Fname` for a single-file
//! model); a per-diagnostic `file` overrides it when a cpp `#line` marker gave the
//! token a different origin.

/// One parse-time diagnostic, ready to render into `gen.txt`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Diagnostic {
    /// C's `non_fatal(msg)` (`main.c:1232`): `spin: <file>:<line>, Error: <msg>`.
    /// `msg` already carries the `yychar`/`yytext` suffix the C call site produced
    /// (` statement separator` / `\tsaw '…'` / ` near '…'`), computed from the
    /// parser lookahead at the reduction point (`spin_parser`'s `explain`/`nn_suffix`).
    /// Covers `else` combined with i/o (`flow.c:433`), the c_state array-init error
    /// (`spinlex.c:484`), and c_expr side-effects (`spinlex.c:1056`).
    NonFatal {
        line: u32,
        file: Option<String>,
        msg: String,
    },
    /// C's empty-inline `printf` (`spinlex.c:1267`): `%3d: <file>, warning: empty
    /// inline definition (<name>)` — a distinct format (line first, 3-wide, no
    /// `Error:`), emitted at the inline definition when its body is empty.
    EmptyInline {
        line: u32,
        file: Option<String>,
        name: String,
    },
}

impl Diagnostic {
    /// Render to a single `gen.txt` line (no trailing newline). `model_file` is the
    /// path the oracle was invoked with — used unless the diagnostic carries its own
    /// (cpp `#line`) file.
    pub fn render(&self, model_file: &str) -> String {
        match self {
            Diagnostic::NonFatal { line, file, msg } => {
                let f = file.as_deref().unwrap_or(model_file);
                format!("spin: {f}:{line}, Error: {msg}")
            }
            Diagnostic::EmptyInline { line, file, name } => {
                let f = file.as_deref().unwrap_or(model_file);
                // C's `printf("%3d: %s, warning: empty inline definition (%s)\n", ...)`.
                format!("{line:3}: {f}, warning: empty inline definition ({name})")
            }
        }
    }
}
