//! Per-model analysis facts that drive the pan.h feature `#define`s and counts.
//! These mirror the pangen global flags C sets during parse/analysis (`has_sorted`,
//! `has_ltl`, `merger`, `nrRdy`, …) and reads back in `gensrc()` (`Src/pangen2.c`).
//!
//! Only the fields needed by the implemented pan.h sections are populated so far;
//! the rest default to 0/`false` (which is correct for the "simple" corpus models
//! that exercise none of those features) and are filled in by later Phase-8 steps.

use spin_ast::{Expr, Program, Sequence, Unit};

use crate::walk::seq_visit;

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
    /// `timeout` exprs in non-claim bodies → `ETIM` (`pangen2.c:361`). The corpus
    /// has none in claims, so `Ntimeouts`/`NTIM` stays 0.
    pub e_timeouts: i32,
    /// Any `enabled()` (in a parsed process body) → `HAS_ENABLED 1`
    /// (`pangen2.c:393`; also set by `has_priority`).
    pub has_enabled: bool,

    // ---- claim block (pangen2.c:440-448): emitted when claimproc is set ----
    /// A `never`/`ltl` claim is present (claimproc != NULL in C).
    pub has_claim: bool,
    /// Number of never claims (`never` + `ltl`) → `NCLAIMS`.
    pub nclaims: i32,
    /// Process index (`tn`) of the default claim = the *last* claim declared →
    /// claim `VERI` under `#ifndef NP` (`claimnr = fproc(claimproc)`).
    pub claimnr: i32,

    // ---- computed by later steps; default 0/false (absent for simple models) ----
    pub n_timeouts: i32,  // NTIM
    pub has_remvar: bool, // REM_VARS
    pub has_remote: i32,  // REM_REFS
    pub has_hidden: i32,  // HAS_HIDDEN
    pub has_last: i32,    // HAS_LAST
    pub has_priority: i32,
    pub has_sorted: i32,
    pub m_loss: bool,
    pub has_random: i32,
    pub has_stack: i32,
    pub has_unless: i32,
    pub has_pcvalue: i32,
    pub has_badelse: i32,
    pub has_np: i32,
}

impl ModelFacts {
    pub fn analyze(program: &Program) -> Self {
        let mut f = ModelFacts::default();
        // `tn` is the process index assigned in definition order; each process
        // unit (proctype/init/never/ltl/trace) consumes one.
        for u in &program.0 {
            let tn = f.nr_rdy; // index of this process, if any
            match u {
                Unit::Proc(p) => {
                    f.nr_rdy += 1;
                    if p.provided.is_some() {
                        f.has_provided = true;
                    }
                    f.scan_body(&p.body, true);
                }
                Unit::Init(i) => {
                    f.nr_rdy += 1;
                    f.scan_body(&i.body, true);
                }
                Unit::Never(n) => {
                    f.nr_rdy += 1;
                    f.note_claim(tn);
                    f.scan_body(&n.body, false); // claim body: timeouts -> Ntimeouts
                }
                Unit::Ltl(_) => {
                    f.nr_rdy += 1;
                    f.has_ltl = true;
                    f.note_claim(tn);
                    // ltl formula is raw text (not parsed) -> nothing to scan.
                }
                Unit::Trace(t) => {
                    f.nr_rdy += 1;
                    f.scan_body(&t.body, true);
                }
                _ => {}
            }
        }
        // merger defaults on; off iff a `provided` clause is present (D7/D7b).
        f.merger = !f.has_provided;
        f
    }

    /// Record a never/ltl claim at process index `tn`. `claimnr` keeps the *last*
    /// claim (claimproc is reassigned per claim in `spin.y:219`).
    fn note_claim(&mut self, tn: i32) {
        self.has_claim = true;
        self.nclaims += 1;
        self.claimnr = tn;
    }

    /// Visit a process body, accumulating run/timeout/enabled flags. `countable`
    /// is false for claim bodies, whose timeouts move to `Ntimeouts` (NTIM), not
    /// `Etimeouts` (ETIM) -- the corpus has none, so it only affects ETIM here.
    fn scan_body(&mut self, body: &Sequence, countable: bool) {
        let (mut run, mut etim, mut en, mut remote) = (false, 0i32, false, 0i32);
        seq_visit(body, &mut |e| match e {
            Expr::Run { .. } => run = true,
            Expr::Timeout => etim += 1,
            Expr::Enabled(_) => en = true,
            // `proc@label` remote-label ref -> has_remote++ (rem_lab, main.c:1423).
            // The `proc:var` remote-var form (REM_VARS) is absent in the corpus
            // and not modelled in the AST.
            Expr::RemoteLabel { .. } => remote += 1,
            _ => {}
        });
        if run {
            self.runstmnts = true;
        }
        if en {
            self.has_enabled = true;
        }
        self.has_remote += remote;
        if countable {
            self.e_timeouts += etim;
        }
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
