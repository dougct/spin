//! Per-model analysis facts that drive the pan.h feature `#define`s and counts.
//! These mirror the pangen global flags C sets during parse/analysis (`has_sorted`,
//! `has_ltl`, `merger`, `nrRdy`, …) and reads back in `gensrc()` (`Src/pangen2.c`).
//!
//! Only the fields needed by the implemented pan.h sections are populated so far;
//! the rest default to 0/`false` (which is correct for the "simple" corpus models
//! that exercise none of those features) and are filled in by later Phase-8 steps.

use spin_ast::{Expr, Program, Unit};

use crate::walk::seq_any;

/// Analysis flags/counts for one model. Field names track the C globals.
#[derive(Debug, Default, Clone)]
pub struct ModelFacts {
    /// Count of ready processes (proctypes + init + never + ltl-claims + trace).
    /// Drives `VERI` under `#ifdef NP` (`Src/pangen2.c:434`).
    pub nr_rdy: i32,
    /// Any `run` operator present → `NRUNS 1` (`pangen2.c:250`).
    pub runstmnts: bool,
    /// Any proctype with a `provided(...)` clause.
    pub has_provided: bool,
    /// `merger` is on by default and only forced off by `has_provided` (D7/D7b);
    /// drives `#define MERGED 1` (`pangen2.c:414`).
    pub merger: bool,
    /// Any `ltl { }` property → `HAS_LTL 1` (`pangen2.c:383`).
    pub has_ltl: bool,

    // ---- computed by later steps; default 0/false (absent for simple models) ----
    pub n_timeouts: i32,  // NTIM
    pub e_timeouts: i32,  // ETIM
    pub has_remvar: bool, // REM_VARS
    pub has_remote: i32,  // REM_REFS
    pub has_hidden: i32,  // HAS_HIDDEN
    pub has_last: i32,    // HAS_LAST
    pub has_priority: i32,
    pub has_sorted: i32,
    pub m_loss: bool,
    pub has_random: i32,
    pub has_stack: i32,
    pub has_enabled: bool,
    pub has_unless: i32,
    pub has_pcvalue: i32,
    pub has_badelse: i32,
    pub has_np: i32,
}

impl ModelFacts {
    pub fn analyze(program: &Program) -> Self {
        let is_run = |e: &Expr| matches!(e, Expr::Run { .. });
        let mut f = ModelFacts::default();
        for u in &program.0 {
            match u {
                Unit::Proc(p) => {
                    f.nr_rdy += 1;
                    if p.provided.is_some() {
                        f.has_provided = true;
                    }
                    if seq_any(&p.body, &is_run) {
                        f.runstmnts = true;
                    }
                }
                Unit::Init(i) => {
                    f.nr_rdy += 1;
                    if seq_any(&i.body, &is_run) {
                        f.runstmnts = true;
                    }
                }
                Unit::Never(n) => {
                    f.nr_rdy += 1;
                    if seq_any(&n.body, &is_run) {
                        f.runstmnts = true;
                    }
                }
                Unit::Ltl(_) => {
                    f.nr_rdy += 1;
                    f.has_ltl = true;
                }
                Unit::Trace(t) => {
                    f.nr_rdy += 1;
                    if seq_any(&t.body, &is_run) {
                        f.runstmnts = true;
                    }
                }
                _ => {}
            }
        }
        // merger defaults on; off iff a `provided` clause is present (D7/D7b).
        f.merger = !f.has_provided;
        f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_program_has_no_processes_and_merger_on() {
        let f = ModelFacts::analyze(&Program(Vec::new()));
        assert_eq!(f.nr_rdy, 0);
        assert!(!f.runstmnts);
        assert!(f.merger);
        assert!(!f.has_ltl);
    }
}
