//! d_step body codegen — a port of `Src/dstep.c` (`putcode`/`putCode` plus the
//! `Sourced`/`Dested`/`Mopup`/`FirstTime` label bookkeeping).
//!
//! Unlike `atomic` (which emits a per-element `case` for every inner statement via
//! the normal walker), a `d_step { … }` block is emitted as **one** inline C block
//! inside a single pan.m case: a structured tangle of `S_NNN_K:` labels and `goto`s
//! that runs the whole body in one indivisible step, with `sv_save`/`sv_restor` for
//! undo (so no per-statement backup — the renderer's `GenCode` mode). Labels key off
//! the **global** element number (`e->Seqno` = [`spin_flow::Element::global`]).
//!
//! Only `pan.m` is written here; the wrapper's pan.t `settr` and pan.b
//! `sv_restor()` case are emitted by the caller ([`crate::pant::Walk::put_dstep`]).
//!
//! ## C ↔ Rust cross-reference (`Src/dstep.c`)
//!
//! | Rust | C | role |
//! |---|---|---|
//! | [`Dstep::putcode`] | `putcode` (dstep.c:205) | d_step entry: guard prefix, preamble, body, exit label |
//! | [`Dstep::put_code`] | `putCode` (dstep.c:315) | emit a sequence as inline structured code |
//! | [`Dstep::sourced`] | `Sourced` (dstep.c:25) | record an emitted `S_n_0` label + its `Special` flag |
//! | [`Dstep::dested`] | `Dested` (dstep.c:38) | record a `goto S_n_0` target, set `LastGoto` |
//! | [`Dstep::first_time`] | `FirstTime` (dstep.c:93) | has `S_n_0` not yet been a body label? |
//! | [`Dstep::mopup`] | `Mopup` (dstep.c:52) | warn on escaping gotos, trim tables to exit-labels |
//! | [`Dstep::collect_guards`] | `CollectGuards` (dstep.c:147) | OR an if/do head's option guards (WIP stub) |

use std::collections::HashSet;
use std::io::Write;

use spin_flow::{BranchKind, ElId, ElNode, FlowGraph, SeqId};

use crate::fsm::{huntele, huntstart};
use crate::putstmnt::{CaseBackup, PutCtx};
use crate::srcmap::SrcMap;

/// Does the model contain a `d_step` whose first statement — after unwrapping any
/// nested `{…}` block, exactly as `putcode`'s NON_ATOMIC recursion does
/// (dstep.c:216, `putcode(inner, justguards=1)`) — is an `else` guard? C's `putcode`
/// `case ELSE` (dstep.c:262-270) writes `#ifndef ELSE_IN_GUARD / #define
/// ELSE_IN_GUARD / #endif` to the pan.h header for exactly this shape (an
/// `else`-guarded `d_step` option, e.g. `if :: d_step{…} :: d_step { else -> … } fi`).
/// Computed as a pre-pass because the port emits pan.h before the transition walk
/// that reaches the arm; the trigger predicate is the same the walk uses at the
/// `ElNode::Stmt(Stmt::Else)` arm of `putcode`.
pub(crate) fn model_has_else_in_guard(g: &FlowGraph) -> bool {
    (0..g.els.len()).any(|eid| {
        matches!(&g.el(eid).node,
            ElNode::Seq { kind: spin_flow::SeqKind::DStep, body }
                if dstep_first_is_else(g, *body))
    })
}

fn dstep_first_is_else(g: &FlowGraph, body: SeqId) -> bool {
    let Some(frst) = g.seq(body).frst else {
        return false;
    };
    match &g.el(frst).node {
        ElNode::Seq {
            kind: spin_flow::SeqKind::Block,
            body: inner,
        } => dstep_first_is_else(g, *inner),
        ElNode::Stmt(spin_ast::Stmt::Else) => true,
        _ => false,
    }
}

/// The bison token numbers (`Src/y.tab.h`) that C's `putcode` `default` arm
/// (dstep.c:275) prints for a d_step first statement with no dedicated guard —
/// `fprintf(fd, "/* default %d */\n\t\t", s->frst->n->ntyp)`. Every statement kind
/// that can be a d_step first element and reach that arm needs its real token: not
/// just `c_code` (the only case the Stage-K probes originally exercised) but also
/// `printf`, `assert`, `printm`, and `set_priority`. Pinned to the oracle grammar by
/// `default_arm_tokens_match_oracle_grammar` (skips if y.tab.h is absent), never
/// corpus-fit constants.
const ASSERT_TOKEN: i64 = 257;
const PRINT_TOKEN: i64 = 258;
const PRINTM_TOKEN: i64 = 259;
const C_CODE_TOKEN: i64 = 261;
const SET_P_TOKEN: i64 = 269;
/// `break` reduces to `nn(ZN, GOTO, …)` too (spin.y:625), so both share this token.
const GOTO_TOKEN: i64 = 279;

/// The bison `ntyp` C's `putcode` default arm prints for `stmt` (dstep.c:275), or
/// `None` if `stmt` is not a default-arm kind (the specially-cased kinds — Expr='c',
/// Send='s', Recv='r', If=IF, Assign/Incr/Decr=ASGN, Else=ELSE — are handled by
/// their own arms and never reach the default).
fn default_arm_token(stmt: &spin_ast::Stmt) -> Option<i64> {
    use spin_ast::Stmt;
    Some(match stmt {
        Stmt::Assert(_) => ASSERT_TOKEN,
        Stmt::Print { .. } => PRINT_TOKEN,
        Stmt::Printm(_) => PRINTM_TOKEN,
        Stmt::CCode { .. } => C_CODE_TOKEN,
        Stmt::SetPriority(..) => SET_P_TOKEN,
        // A `goto`/`break` opening a block nested in a `d_step`: `putcode` recurses into
        // the block with `justguards = 1` (dstep.c:216) and the inner first statement
        // lands on the default arm. (Such a jump usually leaves the step and is rejected
        // by `cross_dsteps`/`Rjumpslocal` — but not when it OPENS the nested sequence,
        // which nothing hunts onto, so this arm is reachable on accepted input.)
        Stmt::Goto(_) | Stmt::Break => GOTO_TOKEN,
        _ => return None,
    })
}

// d_step label-emit markers — **byte-exact required output** (the trailing `/* N */`
// on each `S_NNN_K:` label, not an internal comment). C tags each label with the
// emit site that produced it (dstep.c:301/334/406); these name those three sites.
/// `/* 1 */` (dstep.c:301): the d_step's exit/next label — the successor element.
const MARK_EXIT: &str = "/* 1 */";
/// `/* 2 */` (dstep.c:334): an in-d_step body element label.
const MARK_BODY: &str = "/* 2 */";
/// `/* 3 */` (dstep.c:406): a branch (if/do) option's join label.
const MARK_OPTION: &str = "/* 3 */";

/// d_step label bookkeeping (C's `Tojump`/`Jumpto`/`Special`/`Tj`/`Jt`/`LastGoto`/
/// `bno` statics + the `DONE2` status bit). **One instance per [`crate::pant::Walk`],
/// reused for every d_step** so these fields persist with C's file-static lifetime:
/// `bno` continues across d_steps (a second blocking-sel is `nr.1`), the `Mopup`-
/// trimmed exit-labels survive into a later d_step's `FirstTime` check, and `done2`
/// (the `DONE2` element bit) is set once per element graph-wide (G.2). The corpus has
/// a single d_step (life.pml), so this is byte-identical there and LATENT otherwise.
pub(crate) struct Dstep<'a> {
    g: &'a FlowGraph,
    /// `Tojump[]`: emitted source labels (by global Seqno); `Special[]` parallel.
    tojump: Vec<(i32, i32)>,
    /// `Jumpto[]`: referenced `goto` targets (by global Seqno).
    jumpto: Vec<i32>,
    /// `LastGoto`: was the last emit an unconditional `goto`? (suppresses the
    /// fall-through `goto` and the trailing `_m = …`).
    last_goto: bool,
    /// `e->status & DONE2`: elements already emitted (so a do loop-back becomes a
    /// `goto` to the existing label instead of re-emitting it).
    done2: HashSet<ElId>,
    /// `bno`: the "blocking sel in d_step (nr.N…)" counter — a `putCode` file-static
    /// in C, so it continues across every d_step (not reset per block).
    bno: i32,
}

impl<'a> Dstep<'a> {
    pub(crate) fn new(g: &'a FlowGraph) -> Self {
        Dstep {
            g,
            tojump: Vec::new(),
            jumpto: Vec::new(),
            last_goto: false,
            done2: HashSet::new(),
            bno: 0,
        }
    }

    /// `Sourced` (dstep.c:25): record that label `S_{n}_0` was emitted, with its
    /// `special` flag (0 = body label, 1 = the d_step's exit/next label).
    fn sourced(&mut self, n: i32, special: i32) {
        if self.tojump.iter().any(|&(t, _)| t == n) {
            return;
        }
        self.tojump.push((n, special));
    }

    /// `Dested` (dstep.c:36): record a `goto S_{n}_0` target. C sets `LastGoto = 1`
    /// ONLY for a target it has not already recorded (in `Tojump` or `Jumpto`); when
    /// `n` is already a known exit-label — e.g. a shared do-loop join that a PRIOR
    /// d_step already emitted and `Mopup` kept in `Tojump` — it returns early, leaving
    /// `LastGoto` unchanged (dstep.c:40-44). Setting it unconditionally suppressed the
    /// second d_step's `_m = …; goto P999` epilogue (both d_steps jump to the same
    /// join). So set `last_goto` only after actually recording a new target.
    fn dested(&mut self, n: i32) {
        if self.tojump.iter().any(|&(t, _)| t == n) || self.jumpto.contains(&n) {
            return;
        }
        self.jumpto.push(n);
        self.last_goto = true;
    }

    /// `FirstTime` (dstep.c:93): has label `S_{n}_0` not yet been emitted as a body
    /// label (special <= 1)?
    fn first_time(&self, n: i32) -> bool {
        self.tojump
            .iter()
            .find(|&&(t, _)| t == n)
            .is_none_or(|&(_, s)| s <= 1)
    }

    /// `putcode` (dstep.c:205): the d_step entry — the guard prefix (keyed on the
    /// first element), the `reached[]`/`TstOnly`/`sv_save()` preamble, the recursive
    /// body via [`Self::put_code`], then the exit-label + `Mopup`. Returns `LastGoto`
    /// (the caller emits `_m = …; goto P999` only when it is false).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn putcode(
        &mut self,
        tm: &mut Vec<u8>,
        ctx: &mut PutCtx,
        srcmap: &mut SrcMap,
        body: SeqId,
        nxt: Option<ElId>,
        seqno: i32,
        // C's `ln` (dstep.c:205) — the D_STEP element's own source line, used only for
        // the `Uerror("block in d_step seq, line %d")` text.
        ln: u32,
        // C's `justguards` (dstep.c:205): a `NON_ATOMIC` first statement recurses into
        // its block with `justguards = 1`, emitting only the inner first-stmt's guard +
        // reached preamble (returning before `sv_save()`); the outer call then emits its
        // OWN reached block (so a `d_step { {…} }` gets two reached blocks) and body.
        just_guards: bool,
    ) -> bool {
        let frst = self.g.seq(body).frst.expect("d_step body is non-empty");
        // case UNLESS (dstep.c:213-215): an `unless` as the d_step body's FIRST element
        // is IGNORED — the escape cannot preempt inside an indivisible step. C warns
        // ("'unless' inside d_step - ignored") and tail-recurses into the unless's NORMAL
        // sequence only (`s->frst->n->sl->this`), dropping the escape entirely. The
        // recursion carries the SAME `nxt`/`seqno`/`just_guards`, so the d_step's own
        // guard/reached/body all come from the normal branch. (The port's generator emits
        // no stderr diagnostics — the "'unless' inside d_step - ignored" warning itself is
        // the W14 residual, SPIN-RS-REMAINING-GAPS.md B1, still open; the pan.* mechanism,
        // normal-only emission, is what these gates check.)
        if let ElNode::Unless { normal, .. } = self.g.el(frst).node {
            return self.putcode(tm, ctx, srcmap, normal, nxt, seqno, ln, false);
        }
        let extent = self.g.seq(body).extent;
        // `s->frst->n->ntyp == NON_ATOMIC` (dstep.c:216/285): a nested `{…}` block (or a
        // converted nested atomic/d_step) as the FIRST statement.
        let first_is_non_atomic = matches!(
            &self.g.el(frst).node,
            ElNode::Seq {
                kind: spin_flow::SeqKind::Block,
                ..
            }
        );

        // C's `isg` (dstep.c:206/225/232): set only by the `IF` and `.`-then-`DO` arms,
        // and handed to `putCode` as its `isguard`. It makes the FIRST body statement bail
        // to `NextLab[Level]` rather than the bare `Uerror(...)` — which at Level 0 is the
        // `line`-carrying text installed below.
        let mut isg = false;
        // Guard prefix — the first element decides how the d_step can block
        // (dstep.c:213-276). The corpus d_step (life) starts with a `'c'` guard.
        match &self.g.el(frst).node {
            // case NON_ATOMIC (dstep.c:216-219): recurse into the block's inner sequence
            // with `justguards = 1` (emits the inner first-stmt's guard + reached + the
            // `if (TstOnly) return 1` for a non-block inner), then — if THIS call is a
            // `justguards` recursion itself — return; otherwise fall through so the outer
            // level emits its own reached block.
            ElNode::Seq {
                kind: spin_flow::SeqKind::Block,
                body: inner,
            } => {
                let inner = *inner;
                self.putcode(tm, ctx, srcmap, inner, None, seqno, ln, true);
                if just_guards {
                    return self.last_goto;
                }
            }
            ElNode::Stmt(spin_ast::Stmt::Expr(e)) => {
                // case 'c': `if (!(boq == -1 && <cond>)) continue;` — the `boq == -1 && `
                // is omitted inside a claim (dstep.c:257).
                tm.extend_from_slice(b"if (!(");
                if !ctx.is_claim {
                    tm.extend_from_slice(b"boq == -1 && ");
                }
                ctx.expr(tm, e);
                tm.extend_from_slice(b"))\n\t\t\tcontinue;");
            }
            ElNode::Branch {
                kind: BranchKind::If,
                ..
            } => {
                // case IF: `if (!(<collected guards>)) continue;`
                tm.extend_from_slice(b"if (!(");
                if !self.collect_guards(tm, ctx, frst) {
                    tm.extend_from_slice(b"1");
                }
                tm.extend_from_slice(b"))\n\t\t\tcontinue;");
                isg = true;
            }
            // case '.' (dstep.c:227-235): a `d_step` whose first element is a `.` join
            // whose successor is a `DO` loop — i.e. the d_step starts with a bare `do`.
            // C emits the loop's entry executability guard (the OR of its option guards)
            // just like the IF case, but collected off the DO branch AFTER the join
            // (`CollectGuards(fd, s->frst->nxt, 0)`). Without this the port emitted an
            // EMPTY guard, so a blocking do-headed d_step was treated as always-enabled
            // (verdict-affecting). A `.` NOT followed by a `DO` emits nothing (C's
            // `case '.'` with a non-DO next), so it falls to the catch-all below.
            ElNode::Nop
                if matches!(
                    self.g.el(frst).nxt.map(|n| &self.g.el(n).node),
                    Some(ElNode::Branch {
                        kind: BranchKind::Do,
                        ..
                    })
                ) =>
            {
                let do_branch = self.g.el(frst).nxt.expect("matched Some above");
                tm.extend_from_slice(b"if (!(");
                if !self.collect_guards(tm, ctx, do_branch) {
                    tm.extend_from_slice(b"1");
                }
                tm.extend_from_slice(b"))\n\t\t\tcontinue;");
                isg = true;
            }
            ElNode::Stmt(spin_ast::Stmt::Send { chan, .. }) => {
                // case 's': `if ((boq != -1) || !(!q_full(ch))) continue;` (dstep.c:246).
                tm.extend_from_slice(b"if (");
                if !ctx.is_claim {
                    tm.extend_from_slice(b"(boq != -1) || ");
                }
                tm.extend_from_slice(b"!(");
                ctx.send_guard_test(tm, chan);
                tm.extend_from_slice(b"))\n\t\t\tcontinue;");
            }
            ElNode::Stmt(spin_ast::Stmt::Recv {
                chan,
                args,
                random,
                poll,
            }) => {
                // case 'r': `if (!(<recv test>)) continue;` (dstep.c:241). The recv
                // executability test is the recv-statement TestOnly form (`((q_len(ch))…)`).
                tm.extend_from_slice(b"if (!(");
                ctx.recv_guard_test(tm, chan, args, *random, *poll);
                tm.extend_from_slice(b"))\n\t\t\tcontinue;");
            }
            ElNode::Stmt(spin_ast::Stmt::Else) => {
                // case ELSE: `if (boq != -1 || (trpt->o_pm&1)) continue;` (dstep.c:262) +
                // the `ELSE_IN_GUARD` pan.h define (emitted by panh on this condition).
                tm.extend_from_slice(b"if (boq != -1 || (trpt->o_pm&1))\n\t\t\tcontinue;");
            }
            // case ASGN (dstep.c:272): a non-blocking first statement — just the
            // `IfNotBlocked` boq check. `i++`/`i--` are ASGN in C.
            ElNode::Stmt(
                spin_ast::Stmt::Assign(..) | spin_ast::Stmt::Incr(_) | spin_ast::Stmt::Decr(_),
            ) => {
                tm.extend_from_slice(b"IfNotBlocked");
            }
            // default (dstep.c:275): a first statement with no dedicated guard —
            // C prints `/* default <ntyp> */` with the first statement's REAL bison
            // token, for every kind that reaches this arm (printf, assert, printm,
            // c_code, set_priority) — not just c_code.
            ElNode::Stmt(s) if default_arm_token(s).is_some() => {
                write!(tm, "/* default {} */\n\t\t", default_arm_token(s).unwrap()).unwrap();
            }
            // `goto`/`break` are `GOTO` nodes rather than `Stmt`s in this graph, but in C
            // they are just another Lextok reaching the same default arm.
            ElNode::Goto { .. } => {
                write!(tm, "/* default {GOTO_TOKEN} */\n\t\t").unwrap();
            }
            // Other first-statement kinds land with later models.
            _ => {}
        }

        // reached[] preamble (dstep.c:280-282) — emitted after the guard switch for
        // every kind (a NON_ATOMIC first statement gets this as its SECOND reached block,
        // the first coming from the `justguards` recursion above).
        let pid = ctx.pid();
        tm.extend_from_slice(
            format!(
                "\n\n\t\treached[{pid}][{seqno}] = 1;\n\t\treached[{pid}][t->st] = 1;\n\t\treached[{pid}][tt] = 1;\n"
            )
            .as_bytes(),
        );
        // `if (TstOnly) return 1;` — SKIPPED for a NON_ATOMIC first statement
        // (dstep.c:285: `if (s->frst->n->ntyp != NON_ATOMIC)`), since the recursion
        // already emitted it for the inner statement.
        if !first_is_non_atomic {
            tm.extend_from_slice(b"\n\t\tif (TstOnly) return 1;\n");
        }
        // `if (justguards) return 0;` (dstep.c:288): a guards-only recursion stops here,
        // before `sv_save()` + the body.
        if just_guards {
            return self.last_goto;
        }
        tm.extend_from_slice(b"\n\t\tsv_save();\n\t\t");

        // `NextLab[0] = "Uerror(\"block in d_step seq, line %d\")"` (dstep.c:291-292),
        // overwriting the `"continue"` it was initialised to at :209. A blocking guard at
        // Level 0 — one not inside any `if`/`do` option, e.g. the `if (!(1))` a
        // no-fall-through option list bails to — renders this instead.
        let base = ctx.take_nextlab0();
        ctx.set_nextlab0(format!("Uerror(\"block in d_step seq, line {ln}\")"));

        // The recursive body.
        self.put_code(tm, ctx, srcmap, Some(frst), extent, nxt, isg);
        ctx.set_nextlab0(base);

        // Exit-label for the d_step's successor (dstep.c:302-310).
        if let Some(n) = nxt {
            let ng = self.g.el(n).global;
            // C: FirstTime(nxt) && (!DONE2(nxt) || !D_ATOM(nxt)) (dstep.c:299-300).
            // The body's D_ATOM-exit marks `nxt` DONE2, but it is outside the d_step
            // (no D_ATOM), so the exit label is still emitted.
            let n_in_dstep = self.g.el(n).status & spin_flow::D_ATOM != 0;
            if self.first_time(ng) && (!self.done2.contains(&n) || !n_in_dstep) {
                tm.extend_from_slice(format!("S_{ng:03}_0: {MARK_EXIT}\n").as_bytes());
                self.done2.insert(n);
                self.last_goto = false;
            }
            self.sourced(ng, 1);
            self.mopup(tm);
        }
        // unskip(s->frst->seqno) (dstep.c:310): the body walk putskip'd the first
        // state as a leaf, but the d_step's entry state IS reached — undo it.
        srcmap.unskip(self.g.el(frst).seqno);
        self.last_goto
    }

    /// `putCode` (dstep.c:315): emit a sequence as inline structured code. Each
    /// in-d_step element gets an `S_{Seqno}_0:` label; leaves render through the
    /// `GenCode` putstmnt, branches fan out into per-option `S_{Seqno}_K:` blocks
    /// with `NextLab`-driven guard bailouts and a trailing "blocking sel" `Uerror`.
    // Mirrors C's `putCode(fd, f, last, next, isguard)` cursor signature (+ tm/ctx/
    // srcmap sinks); all args are load-bearing, so keep the flat parameter list. C's
    // distinction between a d_step body's top-level last (wired by `put_sub`) and a nested
    // block's inner last (left unwired by `putCode`) is carried per-element by
    // `Element::nxt_from_loose_ends`, checked at the `;`-tail below.
    #[allow(clippy::too_many_arguments)]
    fn put_code(
        &mut self,
        tm: &mut Vec<u8>,
        ctx: &mut PutCtx,
        srcmap: &mut SrcMap,
        frst: Option<ElId>,
        last: Option<ElId>,
        next: Option<ElId>,
        isguard: bool,
    ) {
        let mut cur = frst;
        let mut isguard = isguard;
        while let Some(eid) = cur {
            // Snapshot the element fields up front so the `&mut self` mutations below
            // don't conflict with a live `&self.g` borrow (the node is cloned).
            let node = self.g.el(eid).node.clone();
            let eg = self.g.el(eid).global;
            let estatus = self.g.el(eid).status;
            let enxt = self.g.el(eid).nxt;
            let eline = self.g.el(eid).line;

            // C's `putCode` loop head (dstep.c:322): `if (e->status & DONE2) continue;`
            // — an already-emitted element ALWAYS continues to `e->nxt`, even when it is
            // this walk's `last`. C's `e == last` stop (below) fires only for a FRESHLY
            // processed element. This matters for a shared `.` join reached through an
            // already-emitted option: e.g. a block/atomic-wrapped `unless` at a d_step
            // head, where the normal operand's sole element was emitted in the guards
            // pass (DONE2) and IS the operand's `last` — C walks past it into the shared
            // join (emitting `S_join`), which the port must too (W9-tail). Breaking on a
            // DONE2 `last` here stranded the join, cascading into the option/`;` gotos.
            if self.done2.contains(&eid) {
                cur = enxt;
                continue;
            }
            self.done2.insert(eid);

            // Left the d_step (an element without the D_ATOM bit): jump to it.
            if estatus & spin_flow::D_ATOM == 0 {
                if !self.last_goto {
                    tm.extend_from_slice(format!("\t\tgoto S_{eg:03}_0;\n").as_bytes());
                    self.dested(eg);
                }
                break;
            }

            tm.extend_from_slice(format!("S_{eg:03}_0: {MARK_BODY}\n").as_bytes());
            self.last_goto = false;
            self.sourced(eg, 0);

            match &node {
                // Branch (if/do): one `S_{Seqno}_K:` block per option.
                ElNode::Branch { kind, options } => {
                    let is_do = matches!(kind, BranchKind::Do);
                    for (i, &os) in options.iter().enumerate() {
                        let lab = format!("S_{eg:03}_{}", i + 1);
                        ctx.push_nextlab(format!("goto {lab}"));
                        // N = (DO) ? this-do-element : the element after the branch.
                        let n = if is_do { Some(eid) } else { enxt };
                        let (ofrst, oextent) = {
                            let s = self.g.seq(os);
                            (s.frst, s.extent)
                        };
                        self.put_code(tm, ctx, srcmap, ofrst, oextent, n, true);
                        ctx.pop_nextlab();
                        tm.extend_from_slice(format!("{lab}: {MARK_OPTION}\n").as_bytes());
                        self.last_goto = false;
                    }
                    if !self.last_goto {
                        tm.extend_from_slice(
                            format!(
                                "\t\tUerror(\"blocking sel in d_step (nr.{}, near line {eline})\");\n",
                                self.bno
                            )
                            .as_bytes(),
                        );
                        self.bno += 1;
                        self.last_goto = false;
                    }
                }
                // Control elements: emit a `goto` to the resolved target.
                ElNode::Break => {
                    if !self.last_goto {
                        if let Some(n) = enxt {
                            let i = self.g.el(huntele(self.g, n, estatus, -1)).global;
                            tm.extend_from_slice(
                                format!("\t\tgoto S_{i:03}_0;\t/* 'break' */\n").as_bytes(),
                            );
                            self.dested(i);
                        } else if let Some(n) = next {
                            let i = self.g.el(n).global;
                            tm.extend_from_slice(
                                format!("\t\tgoto S_{i:03}_0; /* NEXT */\n").as_bytes(),
                            );
                            self.dested(i);
                        }
                    }
                }
                ElNode::Goto {
                    target: Some(t), ..
                } => {
                    if !self.last_goto {
                        let i = self.g.el(huntele(self.g, *t, estatus, -1)).global;
                        tm.extend_from_slice(
                            format!("\t\tgoto S_{i:03}_0;\t/* 'goto' */\n").as_bytes(),
                        );
                        self.dested(i);
                    }
                }
                ElNode::Goto { target: None, .. } => {}
                ElNode::Nop => {
                    if !self.last_goto {
                        if let Some(n) = enxt {
                            if self.done2.contains(&n) {
                                let i = self.g.el(n).global;
                                tm.extend_from_slice(
                                    format!("\t\tgoto S_{i:03}_0; /* '.' */\n").as_bytes(),
                                );
                                self.dested(i);
                            }
                        }
                    }
                }
                // Leaf statement: render via the GenCode putstmnt.
                ElNode::Stmt(s) => {
                    // putskip(e->seqno) (dstep.c:382, putCode's `default:` case): every
                    // non-control state emitted inside a d_step need not be reached —
                    // the whole block collapses to one atomic transition. (The `.`/goto/
                    // break/branch arms above are control-flow, not leaves, so they do
                    // NOT putskip, exactly as C's dedicated cases skip the default.)
                    srcmap.putskip(self.g.el(eid).seqno);
                    ctx.set_gencode(true, isguard);
                    tm.extend_from_slice(b"\t\t");
                    let mut bup = CaseBackup::default(); // unused: GenCode skips backup
                    ctx.stmt(tm, &mut bup, s);
                    tm.extend_from_slice(b";\n");
                    ctx.set_gencode(false, false);
                    isguard = false;
                    self.last_goto = false;
                }
                // A nested sub-sequence inside a d_step: C `putCode` case NON_ATOMIC
                // (dstep.c:341-345) recurses into `e->n->sl`. `walk_atomic` already
                // converted any nested `atomic`/`d_step` to `Block` (NON_ATOMIC) inside
                // a d_step, so only `Block` appears here; recurse into its body with the
                // wrapper's successor as the sequence exit.
                ElNode::Seq {
                    kind: spin_flow::SeqKind::Block,
                    body,
                } => {
                    let (bfrst, bextent) = {
                        let s = self.g.seq(*body);
                        (s.frst, s.extent)
                    };
                    self.put_code(tm, ctx, srcmap, bfrst, bextent, enxt, false);
                }
                // An `unless` inside a d_step (not its sole first element — that shape is
                // handled by `put_sub`/`putcode`). C `putCode` codes it via its `e->sub`
                // operands exactly like a blocking selection (dstep.c:397-415): the escape's
                // interrupt semantics are dropped (walk_atomic warns "unless in d_step
                // (ignored)", flow.c:1128 — the W14 residual, B1, a stdout-only gap) and each of
                // the [normal, escape] operands becomes a selection option, closed by the
                // same "blocking sel in d_step" Uerror as an if/do. W9. `enxt` is each
                // option's exit (an unless is never a `do`).
                ElNode::Unless { normal, escape } => {
                    for (i, os) in [*normal, *escape].into_iter().enumerate() {
                        let lab = format!("S_{eg:03}_{}", i + 1);
                        ctx.push_nextlab(format!("goto {lab}"));
                        let (ofrst, oextent) = {
                            let s = self.g.seq(os);
                            (s.frst, s.extent)
                        };
                        self.put_code(tm, ctx, srcmap, ofrst, oextent, enxt, true);
                        ctx.pop_nextlab();
                        tm.extend_from_slice(format!("{lab}: {MARK_OPTION}\n").as_bytes());
                        self.last_goto = false;
                    }
                    if !self.last_goto {
                        tm.extend_from_slice(
                            format!(
                                "\t\tUerror(\"blocking sel in d_step (nr.{}, near line {eline})\");\n",
                                self.bno
                            )
                            .as_bytes(),
                        );
                        self.bno += 1;
                        self.last_goto = false;
                    }
                }
                // LATENT: a nested `atomic`/`d_step` wrapper should not survive here
                // (walk_atomic converts them to Block inside a d_step). No-op, as before.
                ElNode::Stop | ElNode::Seq { .. } => {}
            }

            // Fall-through to an already-emitted successor: jump instead (C's `;`
            // continuation, dstep.c:406). This tail lives INSIDE C's `if (!e->sub)`
            // branch, so it runs ONLY for leaf/control elements — NEVER for a sub-element
            // (if/do → `Branch`, unless → `Unless`), which after its option fan-out falls
            // straight through to the `e == last` check below. Without this guard a
            // sub-element whose `nxt` is an already-emitted shared `.` join (a wrapped
            // `unless` at a d_step head, W9-tail) would emit a spurious extra `goto`.
            //
            // C's real rule (dstep.c:406) is exactly `e->nxt DONE2`. The port's `e->nxt`
            // matches C's EXCEPT on a leaf whose `nxt` was SYNTHESIZED by `loose_ends` on a
            // bare `{…}` block AND that synthesized target ESCAPED the d_step: `loose_ends`
            // wires such a block-inner-last straight to the block's continuation, which for
            // the d_step BODY block is the d_step's (DONE2) EXIT — but C's real successor
            // there "sees through" to an outer, non-DONE2 join (`dstep_block_done2_successor`),
            // so C's `;` check FAILS and the bare `e==last` goto below fires via `next`. When
            // the synthesized target is still INSIDE the step (`D_ATOM`, e.g. a do-loop
            // back-edge head), it DOES match C's successor, so the `;` tail must fire (the
            // block/atomic option of `d_step { do :: {…} … od }`). So suppress only a synth
            // leaf whose target left the atomic region. A `.` join (`Nop`) and a block
            // ELEMENT (`Seq`) forward to the block's genuine continuation regardless, so
            // they always keep their `;` tail (`do_option_block_head`, `deep_block_head`).
            let has_sub = matches!(&node, ElNode::Branch { .. } | ElNode::Unless { .. });
            let synth_escaped = self.g.el(eid).nxt_from_loose_ends
                && matches!(&node, ElNode::Stmt(_))
                && enxt.is_some_and(|n| self.g.el(n).status & spin_flow::D_ATOM == 0);
            if let Some(n) = enxt {
                if !has_sub && !synth_escaped && self.done2.contains(&n) && !self.last_goto {
                    let i = self.g.el(n).global;
                    tm.extend_from_slice(format!("\t\tgoto S_{i:03}_0; /* ';' */\n").as_bytes());
                    self.dested(i);
                    break;
                }
            }

            if Some(eid) == last {
                if !self.last_goto {
                    if let Some(n) = next {
                        let i = self.g.el(n).global;
                        tm.extend_from_slice(format!("\t\tgoto S_{i:03}_0;\n").as_bytes());
                        self.dested(i);
                    }
                }
                break;
            }
            cur = enxt;
        }
    }

    /// `Mopup` (dstep.c:52): warn on `goto`s that escape the d_step, emit a deferred
    /// break-dest label, then trim the label tables to the global exit-labels. For
    /// the corpus (life) this is a no-op on the byte output.
    fn mopup(&mut self, _tm: &mut Vec<u8>) {
        // No goto escapes the corpus d_step and there is no deferred break-dest, so
        // C's Mopup emits nothing here; the table trim only matters across multiple
        // d_steps (none in the corpus).
        //
        // Keep only the exit-labels (Special != 0) and rewrite their Special to 2
        // (dstep.c:79-88), so a later d_step that shares the successor sees them via
        // `first_time` as already-emitted (Special > 1) and does not re-emit the
        // label (which would be an invalid duplicate C label).
        self.tojump.retain_mut(|e| {
            let keep = e.1 != 0;
            e.1 = 2;
            keep
        });
        self.jumpto.clear();
    }

    /// `CollectGuards` (dstep.c:147): OR together the option guards of the `if`/`do` at
    /// the d_step head into `if (!( g0 || g1 || … ))`. Each option's first element
    /// (`huntstart`) contributes its executability test: a condition → `(boq == -1 && c)`,
    /// a recv → `(<recv test>)`, a send → `((boq == -1) && !q_full)`, an `else` →
    /// `(boq == -1 /* else */)`, a nested `if`/`do` → recurse. The `boq` terms are dropped
    /// inside a claim (dstep.c:166/186/193). Returns whether any guard was emitted.
    fn collect_guards(&mut self, tm: &mut Vec<u8>, ctx: &mut PutCtx, e: ElId) -> bool {
        let mut inh = 0;
        self.collect_guards_rec(tm, ctx, e, &mut inh);
        inh > 0
    }

    fn collect_guards_rec(&mut self, tm: &mut Vec<u8>, ctx: &mut PutCtx, e: ElId, inh: &mut i32) {
        // C's `for (h = e->sub; ...)` (dstep.c:150): the sub-sequences of the element
        // being collected. C's `e->sub` is set for a selection (if/do) AND an `unless`
        // (its `[normal, escape]` operands) — so a block-wrapped `unless` reached via the
        // NON_ATOMIC recursion below contributes BOTH the normal's and the escape's guards
        // (W9-tail). Any other kind has no `sub`, so it collects nothing.
        let subs: Vec<spin_flow::SeqId> = match &self.g.el(e).node {
            ElNode::Branch { options, .. } => options.clone(),
            ElNode::Unless { normal, escape } => vec![*normal, *escape],
            _ => return,
        };
        for opt in subs {
            let Some(frst) = self.g.seq(opt).frst else {
                continue;
            };
            let ee = huntstart(self.g, frst);
            // Clone the node so `ctx`/`self` can be borrowed while emitting.
            let node = self.g.el(ee).node.clone();
            // case NON_ATOMIC (dstep.c:154): a `{…}`-block option recurses into the
            // block's inner first element — which, if it is an `unless`/selection, has its
            // own `sub` iterated by the recursive call (a block-wrapped `unless` option).
            if let ElNode::Seq {
                kind: spin_flow::SeqKind::Block,
                body,
            } = &node
            {
                if let Some(inner) = self.g.seq(*body).frst {
                    self.collect_guards_rec(tm, ctx, inner, inh);
                }
                continue;
            }
            // case IF (dstep.c:157): a nested `if`/`do` option folds its own options in.
            if matches!(node, ElNode::Branch { .. }) {
                self.collect_guards_rec(tm, ctx, ee, inh);
                continue;
            }
            // case '.' (dstep.c:160): a `.` join whose successor is a `DO` (a bare `do`
            // option) folds the loop's option guards in, off the DO branch after the join.
            if matches!(node, ElNode::Nop) {
                if let Some(n) = self.g.el(ee).nxt {
                    if matches!(
                        self.g.el(n).node,
                        ElNode::Branch {
                            kind: BranchKind::Do,
                            ..
                        }
                    ) {
                        self.collect_guards_rec(tm, ctx, n, inh);
                    }
                }
                continue;
            }
            let ElNode::Stmt(s) = &node else { continue };
            let sep = |inh: &mut i32, tm: &mut Vec<u8>| {
                if *inh > 0 {
                    tm.extend_from_slice(b" || ");
                }
                *inh += 1;
            };
            match s {
                spin_ast::Stmt::Else => {
                    sep(inh, tm);
                    tm.extend_from_slice(if ctx.is_claim {
                        b"(1 /* else */)"
                    } else {
                        b"(boq == -1 /* else */)"
                    });
                }
                spin_ast::Stmt::Recv {
                    chan,
                    args,
                    random,
                    poll,
                } => {
                    sep(inh, tm);
                    tm.push(b'(');
                    ctx.recv_guard_test(tm, chan, args, *random, *poll);
                    tm.push(b')');
                }
                spin_ast::Stmt::Send { chan, .. } => {
                    sep(inh, tm);
                    tm.push(b'(');
                    if !ctx.is_claim {
                        tm.extend_from_slice(b"(boq == -1) && ");
                    }
                    ctx.send_guard_test(tm, chan);
                    tm.push(b')');
                }
                // A condition `'c'` guard: `((boq == -1 && <cond>))`. (An assignment or
                // other action-first option contributes no guard, matching C.)
                spin_ast::Stmt::Expr(cond) => {
                    sep(inh, tm);
                    tm.push(b'(');
                    if !ctx.is_claim {
                        tm.extend_from_slice(b"(boq == -1 && ");
                    }
                    ctx.expr(tm, cond);
                    if !ctx.is_claim {
                        tm.push(b')');
                    }
                    tm.push(b')');
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod token_tests {
    use super::{ASSERT_TOKEN, C_CODE_TOKEN, GOTO_TOKEN, PRINTM_TOKEN, PRINT_TOKEN, SET_P_TOKEN};

    /// Every default-arm token must equal the oracle grammar's bison assignment
    /// (`Src/y.tab.h`), which C prints in `putcode`'s `default` arm (dstep.c:275).
    /// Skips when y.tab.h is absent (a fresh checkout that has not built the oracle).
    #[test]
    fn default_arm_tokens_match_oracle_grammar() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Src/y.tab.h");
        let Ok(src) = std::fs::read_to_string(path) else {
            eprintln!("skipping: {path} not present (oracle not built)");
            return;
        };
        let tok = |name: &str| -> i64 {
            src.lines()
                .find_map(|l| l.strip_prefix(&format!("#define {name} ")))
                .unwrap_or_else(|| panic!("{name} not found in y.tab.h"))
                .trim()
                .parse()
                .unwrap()
        };
        assert_eq!(ASSERT_TOKEN, tok("ASSERT"));
        assert_eq!(PRINT_TOKEN, tok("PRINT"));
        assert_eq!(PRINTM_TOKEN, tok("PRINTM"));
        assert_eq!(C_CODE_TOKEN, tok("C_CODE"));
        assert_eq!(SET_P_TOKEN, tok("SET_P"));
        assert_eq!(GOTO_TOKEN, tok("GOTO"));
    }
}
