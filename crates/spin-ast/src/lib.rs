//! ProMeLa abstract syntax tree — idiomatic typed enums (architecture decision
//! D1b in `plans/archive/spin-rust-migration-phase4.md`).
//!
//! Built incrementally over Phase 4. This first slice covers **expressions**
//! (`spin.y`'s `expr`/`varref` productions). Statements, declarations, and units
//! are added in later batches. A lowering bridge to the C `Lextok`'s `ntyp`/`lft`/
//! `rgt` shape (for the byte-identical pretty-printer and codegen) is added at the
//! Phase 6/8 boundary; until then these enums are the source of truth.

#![allow(dead_code)]

mod decl;
mod diag;
mod dump;
mod expr;
mod ltl;
mod mtype;
mod parsewarn;
mod query;
mod stmt;
mod unit;
pub use decl::*;
pub use diag::*;
pub use dump::*;
pub use expr::*;
pub use ltl::*;
pub use mtype::*;
pub use parsewarn::*;
pub use query::*;
pub use stmt::*;
pub use unit::*;
