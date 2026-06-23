//! LTL formula tree — the parsed shape of an `ltl { ... }` body, used to
//! reproduce the oracle's `ltl <name>: <formula>` echo (`spin.y::recursive`).
//!
//! Temporal/boolean operators form the tree; the propositional leaves are
//! ordinary ProMeLa [`Expr`]s (the echo renders them with `comment()` spacing).

use crate::Expr;

/// An LTL formula.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ltl {
    /// A propositional leaf — a ProMeLa expression.
    Leaf(Box<Expr>),
    /// A unary operator applied to a sub-formula.
    Un(LtlUn, Box<Ltl>),
    /// A binary operator over two sub-formulas.
    Bin(LtlBin, Box<Ltl>, Box<Ltl>),
}

/// Unary LTL operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LtlUn {
    Always,     // []
    Eventually, // <>
    Next,       // X
    Not,        // !
}

/// Binary LTL operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LtlBin {
    Until,     // U
    WeakUntil, // W
    Release,   // V
    Or,        // ||
    And,       // &&
    Implies,   // ->
    Equiv,     // <->
}
