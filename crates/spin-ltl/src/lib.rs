pub mod lexer;
pub mod tl;

/// Back-compat alias: the public entry point lives in [`tl`]. Existing callers
/// (`spin_ltl::translate::translate`) keep working.
pub mod translate {
    pub use crate::tl::translate;
}

/// The standalone `spin -f`/`-F` driver (`tl_main`): translate an LTL formula to a
/// never claim, returning the stdout text + exit code (byte-exact error banner
/// included). Used by the CLI when no model file is given.
pub use tl::{translate_f, TlF};
