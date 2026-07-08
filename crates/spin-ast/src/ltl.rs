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

impl LtlUn {
    /// The bison token number `spin.y` assigns this operator's `ntyp`
    /// (`Src/y.tab.h`). C's `comwork` (`Src/pangen3.c:530-534`) prints this raw
    /// number when a temporal node is reached in a ProMeLa-expression context (the
    /// `default:` leak — see [`crate::Expr::Ltl`]). Cross-checked against
    /// `Src/y.tab.h` by a test in this module; `!` is not a temporal token (comwork
    /// renders it as `!(…)`, never a leak) so it has no token value.
    pub fn token(self) -> i64 {
        match self {
            LtlUn::Always => 332,
            LtlUn::Eventually => 333,
            LtlUn::Next => 337,
            LtlUn::Not => 0, // handled by comwork's '!' case, never leaked
        }
    }
}

impl LtlBin {
    /// The bison token number `spin.y` assigns this operator's `ntyp`
    /// (`Src/y.tab.h`); see [`LtlUn::token`]. `Or`/`And` are handled by comwork
    /// (`||`/`&&`) and never leak; `Implies`/`WeakUntil` are expanded away at parse
    /// time (`spin.y:885-890`) and never reach a renderer. The rest (`Until`,
    /// `Release`, `Equiv`) leak their number when reached from comwork.
    pub fn token(self) -> i64 {
        match self {
            LtlBin::Implies => 328,
            LtlBin::Equiv => 329,
            LtlBin::Or => 330,
            LtlBin::And => 331,
            LtlBin::Until => 334,
            LtlBin::WeakUntil => 335,
            LtlBin::Release => 336,
        }
    }
}

/// The token number C's `comwork` leaks (`Src/pangen3.c:530`, `fprintf("%d",
/// now->ntyp)`) for the root operator of a temporal sub-formula reached in a
/// ProMeLa-expression context — the [`crate::Expr::Ltl`] leak. Only the *root*
/// operator's number is printed; the operand subtree is dropped, exactly as
/// comwork's non-recursing `default:` case does.
pub fn leak_token(l: &Ltl) -> i64 {
    match l {
        Ltl::Un(op, _) => op.token(),
        Ltl::Bin(op, _, _) => op.token(),
        // A bare leaf is never wrapped in `Expr::Ltl` (the ltl→expr conversion
        // unwraps it directly), so this arm is unreachable in practice; render its
        // expression rather than a bogus number if it ever occurs.
        Ltl::Leaf(_) => 0,
    }
}

#[cfg(test)]
mod token_tests {
    use super::*;

    /// The operator→token map must equal the oracle grammar's bison assignment. C
    /// prints these raw numbers when a temporal node leaks through `comwork`
    /// (`Src/pangen3.c:530`), so a drift would silently corrupt an LTL echo. Read
    /// the generated `Src/y.tab.h` (a build artifact — skip when absent, e.g. a
    /// fresh checkout that has not built the oracle) and cross-check every mapping.
    #[test]
    fn operator_tokens_match_oracle_grammar() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Src/y.tab.h");
        let Ok(src) = std::fs::read_to_string(path) else {
            eprintln!("skipping: {path} not present (oracle not built)");
            return;
        };
        let want = |name: &str| -> i64 {
            let needle = format!("#define {name} ");
            for line in src.lines() {
                if let Some(rest) = line.strip_prefix(&needle) {
                    return rest.trim().parse().unwrap();
                }
            }
            panic!("token {name} not found in y.tab.h");
        };
        assert_eq!(LtlUn::Always.token(), want("ALWAYS"));
        assert_eq!(LtlUn::Eventually.token(), want("EVENTUALLY"));
        assert_eq!(LtlUn::Next.token(), want("NEXT"));
        assert_eq!(LtlBin::Implies.token(), want("IMPLIES"));
        assert_eq!(LtlBin::Equiv.token(), want("EQUIV"));
        assert_eq!(LtlBin::Or.token(), want("OR"));
        assert_eq!(LtlBin::And.token(), want("AND"));
        assert_eq!(LtlBin::Until.token(), want("UNTIL"));
        assert_eq!(LtlBin::WeakUntil.token(), want("WEAK_UNTIL"));
        assert_eq!(LtlBin::Release.token(), want("RELEASE"));
    }
}
