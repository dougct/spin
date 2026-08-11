//! `prune_opts`/`check_sequence` (`flow.c:109-149`, called from `spin.y:616`/`:623`):
//! the second and each later element of a run of unlabelled `is_skip`s in a `do`/`if`
//! OPTION is unlinked from that option, and reported under `-v`.
//!
//! Every expectation here was read off the oracle first (`spin -v -I`, whose dump shows
//! the surviving elements and whose `redundant skip` lines show every candidate C
//! considered) and is pinned as an exact literal, so a regression in either direction
//! fails: the chains pin what SURVIVES, `redundant_skips` pins what was REPORTED, and the
//! never-claim / `for` / nested-body cases pin what must NOT be touched.

use spin_ast::Diagnostic;
use spin_flow::{build, ElId, ElNode, FlowGraph, SeqId, DONE};
use spin_parser::parse_program;

fn graph(src: &str) -> FlowGraph {
    build(&parse_program(src).expect("parse"))
}

/// The option sequences of the `n`th `if`/`do` in element order.
fn options(g: &FlowGraph, n: usize) -> Vec<SeqId> {
    g.els
        .iter()
        .filter_map(|e| match &e.node {
            ElNode::Branch { options, .. } => Some(options.clone()),
            _ => None,
        })
        .nth(n)
        .expect("no such branch")
}

/// The per-proctype `seqno`s an option sequence actually LINKS: walk `nxt` from `frst`,
/// stopping at `last` (which, after `if_seq`, is the shared `.` join). This is the walk
/// codegen and the simulator do, and the one `check_sequence` edits — an element pruned
/// out of it is still in the arena, so `g.els` cannot see the difference.
fn chain(g: &FlowGraph, s: SeqId) -> Vec<i32> {
    let seq = g.seq(s);
    let mut out = Vec::new();
    let mut cur = seq.frst;
    while let Some(e) = cur {
        out.push(g.el(e).seqno);
        if Some(e) == seq.last {
            break;
        }
        cur = g.el(e).nxt;
    }
    out
}

/// The arena element with per-proctype `seqno` `n` (unique within one proctype).
fn by_seqno(g: &FlowGraph, n: i32) -> ElId {
    g.els
        .iter()
        .position(|e| e.seqno == n)
        .expect("no such seqno")
}

/// The `(line, file)` of every `redundant skip` C would report.
fn reports(g: &FlowGraph) -> Vec<(u32, Option<String>)> {
    g.redundant_skips
        .iter()
        .map(|d| match d {
            Diagnostic::RedundantSkip { line, file } => (*line, file.clone()),
            other => panic!("not a RedundantSkip: {other:?}"),
        })
        .collect()
}

// ---- the removal itself ---------------------------------------------------

#[test]
fn second_of_two_skips_is_unlinked_but_stays_numbered() {
    // Oracle: `spin -v -I` prints one `spin: m.pml:5, redundant skip` and dumps the first
    // option as `(1); x = 1;` — one skip, not two.
    let g =
        graph("byte x;\nactive proctype P()\n{\n  if\n  :: skip; skip; x=1\n  :: x=2\n  fi\n}\n");
    let opts = options(&g, 0);
    // seqnos: 1,2 = the two skips, 3 = x=1, 4 = x=2, 5 = guard, 6 = join, 7 = `@`.
    assert_eq!(chain(&g, opts[0]), vec![1, 3, 6]);
    assert_eq!(chain(&g, opts[1]), vec![4, 6]);
    // The pruned element keeps its slot AND its number — that is why `pan.h`'s state
    // counts do not move and `pan.c` shows `src_ln 0` for the vacated state.
    assert_eq!(g.els.len(), 7);
    assert_eq!(
        g.els.iter().map(|e| e.seqno).collect::<Vec<_>>(),
        vec![1, 2, 3, 4, 5, 6, 7]
    );
    // C's `e->status |= DONE; /* not unreachable */` (flow.c:128), on the pruned element
    // and on nothing else.
    let pruned = by_seqno(&g, 2);
    assert_eq!(g.el(pruned).status & DONE, DONE);
    assert!(g
        .els
        .iter()
        .enumerate()
        .all(|(i, e)| i == pruned || e.status & DONE == 0));
    assert_eq!(reports(&g), vec![(5, None)]);
}

#[test]
fn a_run_of_four_loses_three() {
    // `cnt` is reset only by the `else` arm, never after a removal, and `e = le` rewinds
    // the cursor — so skips 2, 3 and 4 all go. Oracle: three `redundant skip` lines, and
    // `spin -I` dumps a single `(1)`.
    let g = graph(
        "byte x;\nactive proctype P()\n{\n  if\n  :: skip; skip; skip; skip; x=1\n  :: x=2\n  fi\n}\n",
    );
    let opts = options(&g, 0);
    assert_eq!(chain(&g, opts[0]), vec![1, 5, 8]);
    assert_eq!(reports(&g), vec![(5, None), (5, None), (5, None)]);
    for n in [2, 3, 4] {
        assert_eq!(g.el(by_seqno(&g, n)).status & DONE, DONE);
    }
}

#[test]
fn a_do_option_is_pruned_like_an_if_option() {
    // Both `IF options FI` (spin.y:616) and `DO options OD` (:623) call `prune_opts`.
    let g =
        graph("byte x;\nactive proctype P()\n{\n  do\n  :: skip; skip; x=1\n  :: break\n  od\n}\n");
    let opts = options(&g, 0);
    // seqnos: 1,2 skips; 3 = x=1; 4 = the `break` goto; 5 = the `do` guard, 6 = the
    // loop-back `.` join (each option's `last`), 7 = the `:b0` break target.
    assert_eq!(chain(&g, opts[0]), vec![1, 3, 6]);
    assert_eq!(reports(&g), vec![(5, None)]);
}

// ---- the guards -----------------------------------------------------------

#[test]
fn a_skip_that_is_the_options_last_is_reported_but_kept() {
    // The `verbose&32` printf sits OUTSIDE `e != s->frst && e != s->last && e != s->extent`
    // (flow.c:122 vs :125), so C reports a candidate it then declines to remove. Oracle:
    // one `redundant skip` line, and `spin -I` still dumps two `(1)`s.
    let g = graph("byte x;\nactive proctype P()\n{\n  if\n  :: skip; skip\n  :: x=2\n  fi\n}\n");
    let opts = options(&g, 0);
    assert_eq!(chain(&g, opts[0]), vec![1, 2, 5]);
    assert_eq!(reports(&g), vec![(5, None)]);
    assert!(g.els.iter().all(|e| e.status & DONE == 0));
}

#[test]
fn a_labelled_skip_resets_the_run() {
    // `is_skip(n) && !has_lab(e, 0)` — a labelled element takes the `else` arm and zeroes
    // `cnt`, so it can never reach `cnt > 1` itself and cannot carry a run into the next
    // element either. Oracle: no `redundant skip`, and `spin -I` keeps both `(1)`s.
    let g = graph(
        "byte x;\nactive proctype P()\n{\n  if\n  :: skip; L: skip; x=1\n  :: x=2\n  fi\n}\n",
    );
    let opts = options(&g, 0);
    assert_eq!(chain(&g, opts[0]), vec![1, 2, 3, 6]);
    assert_eq!(reports(&g), vec![]);
    assert!(g.els.iter().all(|e| e.status & DONE == 0));
}

#[test]
fn a_run_interrupted_by_a_real_statement_is_two_runs() {
    let g = graph(
        "byte x;\nactive proctype P()\n{\n  if\n  :: skip; x=1; skip; x=2\n  :: x=3\n  fi\n}\n",
    );
    let opts = options(&g, 0);
    assert_eq!(chain(&g, opts[0]), vec![1, 2, 3, 4, 7]);
    assert_eq!(reports(&g), vec![]);
}

#[test]
fn only_a_const_one_guard_counts_as_a_skip() {
    // `n->lft->ntyp == CONST && n->lft->val == 1`: `skip` and `true` both lex to CONST 1
    // (spinlex.c:1801), `2` does not. Oracle reports lines 5 and 7 and leaves option 2
    // with both `(2)`s.
    let g = graph(
        "byte x;\nactive proctype P()\n{\n  if\n  :: 1; 1; x=1\n  :: 2; 2; x=2\n  :: true; true; x=3\n  fi\n}\n",
    );
    let opts = options(&g, 0);
    assert_eq!(chain(&g, opts[0]), vec![1, 3, 11]);
    assert_eq!(chain(&g, opts[1]), vec![4, 5, 6, 11]);
    assert_eq!(chain(&g, opts[2]), vec![7, 9, 11]);
    assert_eq!(reports(&g), vec![(5, None), (7, None)]);
}

// ---- `is_skip` is wider than `skip` ---------------------------------------

#[test]
fn a_print_extends_the_run_but_is_never_the_element_removed() {
    // `is_skip` matches PRINT/PRINTM (flow.c:100-101) so the printf keeps `cnt` climbing,
    // while the separate `n->ntyp != PRINT && n->ntyp != PRINTM` test (flow.c:120-121)
    // stops it from ever being removed. Result: the THIRD element goes, with a print
    // sitting between the two surviving skips. Oracle: `(1); printf('h\n'); x = 1;`.
    let g = graph(
        "byte x;\nactive proctype P()\n{\n  if\n  :: skip; printf(\"h\\n\"); skip; x=1\n  :: x=2\n  fi\n}\n",
    );
    let opts = options(&g, 0);
    assert_eq!(chain(&g, opts[0]), vec![1, 2, 4, 7]);
    assert_eq!(reports(&g), vec![(5, None)]);
    assert_eq!(g.el(by_seqno(&g, 3)).status & DONE, DONE);
}

#[test]
fn a_run_of_prints_alone_is_never_reported() {
    let g = graph(
        "byte x;\nactive proctype P()\n{\n  if\n  :: printf(\"a\\n\"); printf(\"b\\n\"); printf(\"c\\n\"); x=1\n  :: x=2\n  fi\n}\n",
    );
    let opts = options(&g, 0);
    assert_eq!(chain(&g, opts[0]), vec![1, 2, 3, 4, 7]);
    assert_eq!(reports(&g), vec![]);
}

// ---- what `prune_opts` must NOT reach -------------------------------------

#[test]
fn a_never_claim_is_exempt_but_a_proctype_in_the_same_model_is_not() {
    // `prune_opts` returns early when `context->name == claimproc` (flow.c:145), so the
    // claim's identical `if` keeps both skips AND draws no report — while `P`, parsed
    // after the claim with `claimproc` still set, is pruned. Measured on the oracle: one
    // `redundant skip` line, for `P`'s line only.
    let g = graph(
        "byte x;\nnever {\nS:\n  if\n  :: skip; skip; goto S\n  :: goto S\n  fi\n}\nactive proctype P()\n{\n  if\n  :: skip; skip; x=1\n  :: x=2\n  fi\n}\n",
    );
    let claim = options(&g, 0);
    let proc = options(&g, 1);
    assert_eq!(chain(&g, claim[0]), vec![1, 2, 3, 6]);
    assert_eq!(chain(&g, proc[0]), vec![1, 3, 6]);
    assert_eq!(reports(&g), vec![(12, None)]);
}

#[test]
fn a_for_body_is_not_pruned() {
    // `for_body` (flow.c:1053) builds its `do` without calling `prune_opts`, so the two
    // skips survive — measured: `spin -v` on this model prints nothing.
    let g = graph(
        "byte x;\nactive proctype P()\n{\n  byte i;\n  for (i : 1 .. 3) { skip; skip; x=1 }\n}\n",
    );
    let opts = options(&g, 0);
    // seqnos: 1 = i=1 (the `for` init), 2 = the `(i<=3)` guard, 3,4 = the two skips,
    // 5 = x=1, 6 = i=i+1; 7,8 = the synthesized `else`/`break` option; 9 = the `do`
    // guard and 10 = the loop-back join. All five body elements stay linked.
    assert_eq!(chain(&g, opts[0]), vec![2, 3, 4, 5, 6, 10]);
    assert_eq!(reports(&g), vec![]);
}

#[test]
fn a_nested_body_inside_an_option_is_not_visited() {
    // `prune_opts` walks `n->sl` — the option list — and does not recurse. An
    // `atomic`/`d_step`/`{…}` is ONE element in the option; its body is a different
    // sequence nothing calls `check_sequence` on.
    for src in [
        "byte x;\nactive proctype P()\n{\n  if\n  :: atomic { skip; skip; x=1 }\n  :: x=2\n  fi\n}\n",
        "byte x;\nactive proctype P()\n{\n  if\n  :: { skip; skip; x=1 }\n  :: x=2\n  fi\n}\n",
        "byte x;\nactive proctype P()\n{\n  if\n  :: d_step { skip; skip; x=1 }\n  :: x=2\n  fi\n}\n",
    ] {
        let g = graph(src);
        assert_eq!(reports(&g), vec![], "{src}");
        let body = g
            .els
            .iter()
            .find_map(|e| match &e.node {
                ElNode::Seq { body, .. } => Some(*body),
                _ => None,
            })
            .expect("wrapper");
        assert_eq!(chain(&g, body), vec![1, 2, 3], "{src}");
    }
}

#[test]
fn a_top_level_run_of_skips_is_not_pruned() {
    // Nothing calls `prune_opts` on a proctype body — only on `if`/`do` options.
    let g = graph("byte x;\nactive proctype P()\n{\n  skip; skip; x=1\n}\n");
    assert_eq!(reports(&g), vec![]);
    assert_eq!(g.el(by_seqno(&g, 1)).nxt, Some(by_seqno(&g, 2)));
}
