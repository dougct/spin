//! The control-flow graph data model — `Element`/`Sequence`/`SeqList` from
//! `spin.h:136-164`, expressed with arena indices instead of raw pointers.
//!
//! The simulator's program counter is an [`ElId`] into [`FlowGraph::els`]. Each
//! [`Element`] carries its per-proctype `seqno` (the `(state N)` the oracle
//! prints), its control-flow successor `nxt`, the option subsequences `sub`
//! (for `if`/`do`), the escape subsequences `esc` (for `unless`), and the
//! atomic/end status bits.

use spin_ast::Stmt;

/// Index of an [`Element`] in [`FlowGraph::els`].
pub type ElId = usize;
/// Index of a [`Sequence`] in [`FlowGraph::seqs`].
pub type SeqId = usize;

// Status bit flags (`spin.h:224-232`) relevant to simulation.
/// Inside an `atomic`/`d_step` (non-terminal element of the chain).
pub const ATOM: u32 = 2;
/// Last element of an atomic chain (atomicity ends here).
pub const L_ATOM: u32 = 4;
/// Inside a `d_step` (deterministic step — no interleaving, blocking is an
/// error).
pub const D_ATOM: u32 = 32;
/// A valid end state (terminal `}` or an `end`-labelled element).
pub const ENDSTATE: u32 = 64;

/// What an [`Element`] does — the simulator dispatches on this (mirrors the
/// `Lextok` `ntyp` cases `eval_sub`/`eval` handle).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElNode {
    /// A leaf statement to execute: assignment, send/recv, an expression guard,
    /// `assert`, `printf`, `else`, etc.
    Stmt(Stmt),
    /// An `if`/`do` selection point. Its option branches are in [`Element::sub`].
    Branch(BranchKind),
    /// An `unless` guard. `sub[0]` is the normal sequence, `sub[1]` the escape;
    /// the escape is also wired into each normal-sequence element's `esc`.
    Unless,
    /// A synthetic `.` join/target element (the oracle renders it `.(goto)`).
    /// Created for `if`/`do` joins and `do` loop-backs; flows to `nxt`.
    Nop,
    /// A `goto`/`break`, by label. `target` is filled in by the label-fixup pass.
    Goto { label: String, target: Option<ElId> },
    /// An `atomic`/`d_step`/`{...}` wrapper element (`ATOMIC`/`D_STEP`/
    /// `NON_ATOMIC`). Its body sequence is `sub[0]`; entering it splices into the
    /// body. The body elements carry the `ATOM`/`D_ATOM` status bits.
    Seq(SeqKind),
    /// The terminal `@` end state. Reaching it terminates the process.
    Stop,
}

/// Which kind of sequence-wrapper an [`ElNode::Seq`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeqKind {
    /// `atomic { ... }`
    Atomic,
    /// `d_step { ... }`
    DStep,
    /// a bare `{ ... }` block (`NON_ATOMIC`)
    Block,
}

/// Whether a [`ElNode::Branch`] is an `if` or a `do` (a `do` loops back).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BranchKind {
    If,
    Do,
}

/// One node of the control-flow graph (`Element`, `spin.h:136`).
#[derive(Debug, Clone)]
pub struct Element {
    pub node: ElNode,
    /// Per-proctype state number — what `(state N)` shows (`e->seqno`).
    pub seqno: i32,
    /// Global unique number across all proctypes (`e->Seqno`).
    pub global: i32,
    /// Source line of the statement (cpp-mapped; `e->n->ln`). Used in the
    /// simulator's `file:line (state N)` lines.
    pub line: u32,
    pub file: Option<String>,
    /// `ATOM`/`L_ATOM`/`D_ATOM`/`ENDSTATE` bits.
    pub status: u32,
    /// `if`/`do` option subsequences.
    pub sub: Vec<SeqId>,
    /// `unless` escape subsequences (LIFO).
    pub esc: Vec<SeqId>,
    /// Control-flow successor in program order.
    pub nxt: Option<ElId>,
}

impl Element {
    fn new(node: ElNode, seqno: i32, global: i32, line: u32, file: Option<String>) -> Self {
        Element {
            node,
            seqno,
            global,
            line,
            file,
            status: 0,
            sub: Vec::new(),
            esc: Vec::new(),
            nxt: None,
        }
    }
}

/// A run of elements forming a body or option branch (`Sequence`, `spin.h:153`).
#[derive(Debug, Clone, Default)]
pub struct Sequence {
    pub frst: Option<ElId>,
    pub last: Option<ElId>,
    /// The last element of the *original* sequence, before continuations are
    /// appended (`close_seq` sets `extent = last`).
    pub extent: Option<ElId>,
    /// `1 +` the largest per-proc seqno in this sequence (`close_seq`).
    pub maxel: i32,
}

/// What kind of process a [`ProcEntry`] describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcKind {
    Proctype,
    Init,
    Never,
}

/// A registered process template (`ProcList`, `spin.h:198`): a proctype, `init`,
/// or `never` claim, with its body sequence.
#[derive(Debug, Clone)]
pub struct ProcEntry {
    /// Display name (`P`, `:init:`, `:never:` …) and symbol-table context.
    pub name: String,
    pub kind: ProcKind,
    pub body: SeqId,
    /// `active [n]` instance count (0 = passive, instantiated via `run`).
    pub active: i32,
    /// `priority N` (default 1).
    pub priority: i64,
    /// `provided (expr)` enabler.
    pub provided: Option<spin_ast::Expr>,
}

/// The whole-program control-flow graph: element + sequence arenas plus the
/// process templates.
#[derive(Debug, Clone, Default)]
pub struct FlowGraph {
    pub els: Vec<Element>,
    pub seqs: Vec<Sequence>,
    pub procs: Vec<ProcEntry>,
}

impl FlowGraph {
    pub fn el(&self, id: ElId) -> &Element {
        &self.els[id]
    }
    pub fn seq(&self, id: SeqId) -> &Sequence {
        &self.seqs[id]
    }

    /// Allocate a numbered element. `seqno`/`global` are taken from the caller's
    /// counters (mirroring `new_el`'s `Elcnt++`/`Unique++`).
    pub(crate) fn add_el(
        &mut self,
        node: ElNode,
        seqno: i32,
        global: i32,
        line: u32,
        file: Option<String>,
    ) -> ElId {
        self.els.push(Element::new(node, seqno, global, line, file));
        self.els.len() - 1
    }

    pub(crate) fn add_seq(&mut self, seq: Sequence) -> SeqId {
        self.seqs.push(seq);
        self.seqs.len() - 1
    }
}
