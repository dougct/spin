//! `gen.txt` — the captured stdout of `spin -a` (NOT a pangen file). It carries
//! the per-claim `ltl <name>: <formula>` echoes (`spin.y:1114`) plus, when a model
//! has more than one never claim, the `multi_claims` block (`sched.c:602-619`).
//!
//! ## Status (Stage B / 8.2)
//!
//! The **61** corpus models with no `ltl` claim emit an empty `gen.txt`, matched
//! here. The **17** non-empty models echo each formula via C's `recursive()`
//! (`Src/spin.y:1030`) over the *parsed* ltl tree, which:
//!   1. expands `->` to `(!L) || (R)` at grammar level (the tree never holds
//!      IMPLIES — verified: no `->` appears in any gen.txt formula), and
//!   2. renders propositional leaves through `comment()` — the ProMeLa-expression
//!      renderer — so `mutex == 1` becomes `(mutex==1)`, `seen < N` becomes
//!      `(seen<4)`, etc.
//!
//! `spin-ltl` keeps predicates as raw text (verified: `translate("[] (mutex ==
//! 1)")` echoes `mutex == 1` verbatim), so it cannot produce this echo. The
//! formula renderer therefore depends on the `comment()` port (Stage **8.E15**);
//! the non-empty echoes + the multi-claim block are completed at Stage **8.I0**.
//! See `plans/spin-rust-migration-phase8.md` §1.7 / Stage B for the recorded
//! finding.

use spin_ast::Program;

/// Build the `gen.txt` byte stream for a parsed model.
///
/// Currently emits the empty stream that the 61 claim-free corpus models produce.
/// Claim-bearing models need the `comment()`-based formula echo (see module docs)
/// and are completed at 8.I0; until then they remain below `FLOOR_GEN_TXT`.
pub fn build_gen_txt(_program: &Program, _model_path: &str) -> Vec<u8> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_ltl_yields_empty_gen_txt() {
        let prog = Program(Vec::new());
        assert!(build_gen_txt(&prog, "/tmp/m.pml").is_empty());
    }
}
