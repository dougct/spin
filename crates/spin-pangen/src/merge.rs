//! 8.F0 — the always-on merge-annotation side-table (`FSM_MERGER`, `pangen5.c`),
//! keyed by `ElId`. The full statement-merging pass lands in 8.F1/8.F2; this is
//! the minimal no-op-capable version the Stage-E walker reads: every element is
//! marked reachable (`merge_in = 1`), with no merge chains. That is correct for
//! models with contiguous STATE numbering (no merging), and `case_cache` treats
//! `merger && merge_in == 0` as a nominally-unreachable merge-chain state.

use spin_flow::{ElId, FlowGraph};

/// Per-element merge annotation (`FSM_MERGER`'s `merge_in`/`merge_start`/`merge`/
/// `merge_mark`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Merge {
    pub merge_in: i32,
    pub merge_start: i32,
    pub merge: i32,
    pub merge_mark: i32,
}

/// The merge side-table for a model.
pub struct MergeFacts {
    per_el: Vec<Merge>,
    /// `merger` is off for models with a `provided` clause (D7b, pathfinder.pml).
    pub merger: bool,
}

impl MergeFacts {
    /// No-op merge pass: mark every element reachable. `merger` follows D7/D7b.
    pub fn analyze(g: &FlowGraph, merger: bool) -> Self {
        let per_el = vec![
            Merge {
                merge_in: 1,
                ..Default::default()
            };
            g.els.len()
        ];
        MergeFacts { per_el, merger }
    }

    pub fn get(&self, id: ElId) -> Merge {
        self.per_el[id]
    }
}
