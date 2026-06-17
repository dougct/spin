#![allow(dead_code)]

pub mod lexer;
pub mod tl;

/// Back-compat alias: the public entry point lives in [`tl`]. Existing callers
/// (`spin_ltl::translate::translate`) keep working.
pub mod translate {
    pub use crate::tl::translate;
}

#[cfg(test)]
mod smoke {
    #[test]
    fn it_builds() {}
}
