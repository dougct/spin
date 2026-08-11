//! The control-flow graph data model — `Element`/`Sequence`/`SeqList` from
//! `spin.h:136-164`, expressed with arena indices instead of raw pointers.
//!
//! The simulator's program counter is an [`ElId`] into [`FlowGraph::els`]. Each
//! [`Element`] carries its per-proctype `seqno` (the `(state N)` the oracle
//! prints) and its control-flow successor `nxt`; the option/operand/body
//! subsequences live in the [`ElNode`] variant itself (`Branch`/`Unless`/`Seq`),
//! the escape subsequences `esc` (for `unless`), and the atomic/end status bits.

use std::collections::HashMap;

use spin_ast::Stmt;

/// Index of an [`Element`] in [`FlowGraph::els`].
pub type ElId = usize;
/// Index of a [`Sequence`] in [`FlowGraph::seqs`].
pub type SeqId = usize;

// Status bit flags (`spin.h:224-232`) relevant to simulation.
/// Generic "already handled" marker (`spin.h:224`). `check_sequence` sets it on the element
/// it unlinks from a `do`/`if` option, under C's own comment `/* not unreachable */`
/// (`flow.c:128`): the pruned element stays in the global element list and keeps its state
/// number, so without the bit the unreachable-state report (`pangen5.c:749`, also
/// `verbose&32`) would flag the state slot the pruned skip left behind.
pub const DONE: u32 = 1;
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
    /// An `if`/`do` selection point with its option branches.
    Branch {
        kind: BranchKind,
        options: Vec<SeqId>,
    },
    /// An `unless` guard: `normal` is the main sequence, `escape` the handler.
    /// The escape is also wired into each normal-sequence element's `esc`.
    Unless { normal: SeqId, escape: SeqId },
    /// A synthetic `.` join/target element (the oracle renders it `.(goto)`).
    /// Created for `if`/`do` joins and `do` loop-backs; flows to `nxt`.
    Nop,
    /// A `do`-loop break target (C's `BREAK` element, `flow.c:447`): where `break`
    /// statements and the `od` exit land. The oracle renders it `break`. Behaves as
    /// a skip (flows to `nxt`) — like [`ElNode::Nop`], EXCEPT inside a rendezvous:
    /// `eval_sub` recurses through a `.` join (C `case '.'`, run.c:233-235) but a
    /// `BREAK` reaches the default path and `eval_sync` rejects it with no `Rand()`
    /// (run.c:301-303), so the simulator's `eval_sub` must NOT collapse the two there.
    Break,
    /// A `goto`/`break`, by label. `target` is filled in by the label-fixup pass.
    Goto { label: String, target: Option<ElId> },
    /// An `atomic`/`d_step`/`{...}` wrapper around `body` (`ATOMIC`/`D_STEP`/
    /// `NON_ATOMIC`); entering it splices into the body. The body elements carry
    /// the `ATOM`/`D_ATOM` status bits.
    Seq { kind: SeqKind, body: SeqId },
    /// The terminal `@` end state. Reaching it terminates the process.
    Stop,
}

/// The subsequences a node owns — option branches, `unless` operands, or a
/// wrapper body — for generic traversals (e.g. `unless` escape attachment).
pub(crate) fn child_seqs(node: &ElNode) -> Vec<SeqId> {
    match node {
        ElNode::Branch { options, .. } => options.clone(),
        ElNode::Unless { normal, escape } => vec![*normal, *escape],
        ElNode::Seq { body, .. } => vec![*body],
        _ => Vec::new(),
    }
}

/// C's `Element.sub` specifically — the `if`/`do` option list (`if_seq`, flow.c:441) and
/// the `unless` operands (`unless_seq`, flow.c:519). Deliberately NARROWER than
/// [`child_seqs`]: an `atomic`/`d_step`/`{…}` wrapper keeps its body on `n->sl` and leaves
/// `sub` null, so traversals that C writes as `for (h = f->sub; …)` must not descend into
/// one. `Rjumpslocal` is such a traversal.
pub fn sub_seqs(node: &ElNode) -> Vec<SeqId> {
    match node {
        ElNode::Branch { options, .. } => options.clone(),
        ElNode::Unless { normal, escape } => vec![*normal, *escape],
        _ => Vec::new(),
    }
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
    /// `unless` escape subsequences (LIFO).
    pub esc: Vec<SeqId>,
    /// Control-flow successor in program order.
    pub nxt: Option<ElId>,
    /// `true` when [`FlowGraph::loose_ends`] SYNTHESIZED this element's `nxt` (it was
    /// `None`, so `loose_ends` wired it to the enclosing block's continuation for the
    /// simulator + the atomic settr `to`). C never wires such a nested-block inner last
    /// (`putCode` never runs `s->last->nxt = e->nxt`; only `put_sub` wires a d_step
    /// body's TOP-LEVEL last, pangen2.c:1203) — so for the d_step `putCode` `;`-tail
    /// (dstep.c:406) this `nxt` must be treated as absent, i.e. the bare `e==last` goto
    /// fires via `next` instead (W9-tail / M7.5f `dstep_block_done2_successor`).
    pub nxt_from_loose_ends: bool,
    /// The element carries a user label (`progress:`/`accept:`/`end…:`/named).
    /// `has_lab(e, 0)` in the C: a labelled step is never merge-eligible (pangen5.c:139).
    pub has_lab: bool,
    /// C's `n->indstep` (`spin.h:30`, set by `nn`, main.c:1360) — the value of the
    /// global `DstepStart` when this element's statement node was created. `-1` outside
    /// any `d_step`; inside one, the element counter as it stood when the `d_step` opened
    /// (`rem_Seq`, flow.c:55). Two `d_step`s therefore get distinct values, and
    /// [`crate::cross_dsteps_offender`] rejects a `goto` whose target has a different one.
    ///
    /// Note `unrem_Seq` (flow.c:61) resets to `-1` rather than restoring the enclosing
    /// value, so statements that FOLLOW a nested `d_step` inside an outer one carry `-1`
    /// — reproduced here (the oracle accepts `d_step { skip; d_step{skip}; goto L }`).
    pub indstep: i32,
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
            esc: Vec::new(),
            nxt: None,
            nxt_from_loose_ends: false,
            has_lab: false,
            indstep: -1,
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
    /// A `trace { … }` event assertion (`E_TRACE`) — a monitor process.
    ETrace,
    /// A `notrace { … }` event assertion (`N_TRACE`) — a negated monitor.
    NTrace,
}

/// A registered process template (`ProcList`, `spin.h:198`): a proctype, `init`,
/// or `never` claim, with its body sequence.
#[derive(Debug, Clone)]
pub struct ProcEntry {
    /// Display name (`P`, `:init:`, `:never:` …) and symbol-table context.
    pub name: String,
    pub kind: ProcKind,
    /// `D_proctype` (`ProcList->det`, spin.h:200): `spin -I` prefixes the header with a
    /// bare `D` (`repro_proc`, reprosrc.c:120).
    pub det: bool,
    pub body: SeqId,
    /// The start element computed at C parse-time `runnable` for active
    /// instances. Later `fix_dest` rewrites do not update already-created PCs.
    pub active_start: Option<ElId>,
    /// `active [n]` instance count (0 = passive, instantiated via `run`).
    pub active: i32,
    /// `priority N` (default 1).
    pub priority: i64,
    /// `provided (expr)` enabler.
    pub provided: Option<spin_ast::Expr>,
    /// Synthetic local variables this proctype's lowering introduced (the
    /// `for (x in …)` counter temps); the runtime registers them as INT locals.
    pub synth_locals: Vec<String>,
    /// User label name → the element it marks, for THIS proctype (C's `labtab`
    /// entries scoped to this context). Used by `find_lab` to resolve a remote
    /// label reference `proc[i]@label` to the target element's `seqno`
    /// (`remotelab`, sched.c:1119).
    pub labels: HashMap<String, ElId>,
}

/// The whole-program control-flow graph: element + sequence arenas plus the
/// process templates.
#[derive(Debug, Clone, Default)]
pub struct FlowGraph {
    pub els: Vec<Element>,
    pub seqs: Vec<Sequence>,
    pub procs: Vec<ProcEntry>,
    /// A flow-time `fatal()` the oracle raises on invalid input (M7.5c) — e.g. an
    /// undefined-label `goto` (`get_lab(n, 1)`, flow.c:688) or a misplaced label
    /// (`close_seq`, flow.c:161). `spin_pangen::generate` turns it into an `Err` and the
    /// simulator renders + stops before running, matching the oracle (which aborts before
    /// any artifact / process output). `None` on every valid model. See [`Fatal`].
    pub fatal: Option<Fatal>,
    /// WHERE in C's pipeline [`fatal`](Self::fatal) is raised. The simulator interleaves
    /// its `creates proc` block with parsing, so this decides how much of that block
    /// precedes the error. See [`FatalStage`].
    pub fatal_stage: FatalStage,
    /// For a [`FatalStage::Parse`] fatal: how many initial processes C had already
    /// announced (`runnable(); announce(":root:")`, spin.y:149-150) when it fired —
    /// i.e. the instance count of every `active`/`init` unit declared ahead of it.
    /// Processes declared after it are never announced, because the parse stops.
    pub fatal_announced: usize,
    /// Gensrc-time `non_fatal` diagnostics the flow builder detects (M7.5d), rendered
    /// into `gen.txt` by `spin_pangen::generate` while pan.* stays byte-exact.
    /// Currently the `cannot use an array list initializer here` warning (pangen2.c:
    /// 3170) — an array `= {list}` used as an inline element (declared at a non-
    /// `init_ok` point), recorded in flow-build (source) order. Empty on the corpus.
    pub warnings: Vec<spin_ast::Diagnostic>,
    /// PARSE-time diagnostics the flow builder detects — C prints these while the parser
    /// reduces, i.e. BEFORE the `ltl` echoes and before every [`warnings`](Self::warnings)
    /// entry. Currently just `close_seq(6)` (flow.c:196-207): a label on the first element
    /// of a `do`/`if` OPTION, which unlike `nottop` 1-5 does not abort. It lives here
    /// rather than in the parser because C's test is `has_lab(s->frst, 0)` on the BUILT
    /// option sequence — see [`Builder::check_close_seq`](crate::build). Empty on the
    /// corpus.
    pub parse_diags: Vec<spin_ast::Diagnostic>,
    /// `check_sequence`'s redundant-skip candidates (`flow.c:122-124`), in the order C's
    /// parser reduces the `if`/`do`s that produce them — every element for which C would
    /// print `spin: <file>:<line>, redundant skip`, whether or not it went on to unlink it.
    ///
    /// Kept SEPARATE from [`parse_diags`](Self::parse_diags) because C's `printf` is gated
    /// on `verbose&32` while everything in `parse_diags` prints unconditionally. The gate
    /// belongs to the caller, which is the only place that knows the flags; a mode that
    /// does not have `-v` simply ignores this list. Always empty for a never claim's own
    /// options — `prune_opts` returns before `check_sequence` there (`flow.c:145`).
    pub redundant_skips: Vec<spin_ast::Diagnostic>,
    /// Every `set_lab` (flow.c:610) in INTERNING order — C's global `labtab`, which
    /// `set_lab` builds by PREPENDING (`l->nxt = labtab`), i.e. newest-first. Includes the
    /// generated `:bN` break targets (`pushbreak`, flow.c:819), which the per-proctype
    /// [`ProcEntry::labels`] map also holds but which `dumplabels` filters out. Scanned by
    /// [`FlowGraph::has_lab`]; elements are globally unique, so one list covers all
    /// proctypes exactly as C's single `labtab` does.
    pub labtab: Vec<(String, ElId)>,
    /// C's `has_accept` (flow.c:21, set at flow.c:623): the model has an `accept…` label
    /// other than `accept_all…`. Read by `final_fiddle` (main.c:149) on the `-run` path.
    pub has_accept: bool,
}

/// When C raises a given [`Fatal`], which fixes how much simulator output precedes it.
///
/// `spin -p` prints its `creates proc` lines DURING the parse — one as each `active`/`init`
/// declaration is reduced (spin.y:149-150) — so the two stages below bracket that block
/// rather than both following it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FatalStage {
    /// A grammar action raised it mid-parse: `close_seq`'s misplaced label and
    /// `Rjumpslocal` (flow.c:161/216), `break_dest`'s misplaced `break` (flow.c:830),
    /// `for_index`'s bad arrayname (flow.c:1042), `nn`'s `np_` check (main.c:1413).
    /// Only the processes declared BEFORE it were announced.
    #[default]
    Parse,
    /// Deferred to the post-parse `ana_src(dataflow, merger)` sweep (main.c:1193), which
    /// runs between the last `creates proc` line and the first simulation step: it walks
    /// every element through `huntele`, so this is where an undefined-label `goto`
    /// (`get_lab(n,1)`, flow.c:688) surfaces if nothing reached it sooner.
    ///
    /// "Sooner" is possible: `runnable` resolves each process's START element with its own
    /// `huntele` (sched.c:62) just before that process is announced. The simulator
    /// reproduces that separately — see `Sim::emit_creates_and_startup_fatals`.
    AnaSrc,
}

/// A flow-time fatal — invalid input the oracle rejects before emitting any artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fatal {
    /// C's `non_fatal`/`fatal` (main.c:1232): rendered `spin: <file>:<line>, Error:
    /// <msg>` by the simulator (`spin -a` uses the bare `Error:` form). `line` is the
    /// source line, `msg` the error text (e.g. `undefined label X`, `misplaced break
    /// statement near 'break'`).
    NonFatal { line: u32, msg: String },
    /// C's `close_seq` "label placed incorrectly" (flow.c:162-207) — a bespoke multi-line
    /// stdout block with NO `spin: … Error:` prefix and its own `(file:line)`. `nottop`
    /// (1-5) selects the hint pair: 1 = an escape-guard leading label, 2 = a bare `unless`
    /// normal, 3 = `atomic`, 4 = `d_step`, 5 = a `{…}` block. W18. (`nottop` 6, a label on
    /// a do/if option, is a WARNING not a fatal — not modelled here.)
    LabelPlaced {
        line: u32,
        file: Option<String>,
        name: String,
        nottop: u8,
    },
}

impl Fatal {
    /// The source line the fatal points at.
    pub fn line(&self) -> u32 {
        match self {
            Fatal::NonFatal { line, .. } | Fatal::LabelPlaced { line, .. } => *line,
        }
    }

    /// The exact stdout text C prints for a [`Fatal::LabelPlaced`] (`close_seq`,
    /// flow.c:162-207), resolving a `None` file to `model_path` (C's single-file
    /// `Fname`). Ends with a trailing newline, like C's final `printf`. Returns `None`
    /// for a [`Fatal::NonFatal`], which its consumers render with the `spin: … Error:`
    /// prefix instead.
    pub fn placed_incorrectly_text(&self, model_path: &str) -> Option<String> {
        let Fatal::LabelPlaced {
            line,
            file,
            name,
            nottop,
        } = self
        else {
            return None;
        };
        let f = file.as_deref().unwrap_or(model_path);
        let mut s = format!("error: ({f}:{line}) label {name} placed incorrectly\n");
        // The hint pair, verbatim from `close_seq`'s `switch (nottop)` printfs.
        s.push_str(match nottop {
            1 => "=====> stmnt unless Label: stmnt\nsorry, cannot jump to the guard of an\nescape (it is not a unique state)\n",
            2 => "=====> instead of  \"Label: stmnt unless stmnt\"\n=====> always use  \"Label: { stmnt unless stmnt }\"\n",
            3 => "=====> instead of  \"atomic { Label: statement ... }\"\n=====> always use  \"Label: atomic { statement ... }\"\n",
            4 => "=====> instead of  \"d_step { Label: statement ... }\"\n=====> always use  \"Label: d_step { statement ... }\"\n",
            _ => "=====> instead of  \"{ Label: statement ... }\"\n=====> always use  \"Label: { statement ... }\"\n",
        });
        Some(s)
    }
}

impl FlowGraph {
    pub fn el(&self, id: ElId) -> &Element {
        &self.els[id]
    }
    pub fn seq(&self, id: SeqId) -> &Sequence {
        &self.seqs[id]
    }

    /// C's `has_lab(e, 0)` (flow.c:694): the name of the label attached to `e`, or `None`.
    /// C walks the newest-first `labtab` and returns the FIRST match, so for `L1: L2: stmt`
    /// — where the inner `L2` is interned before the outer `L1` — the answer is `L1`.
    /// [`labtab`](Self::labtab) is in interning order, so scan it in reverse.
    pub fn has_lab(&self, e: ElId) -> Option<&str> {
        self.labtab
            .iter()
            .rev()
            .find(|(_, l)| *l == e)
            .map(|(n, _)| n.as_str())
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
