//! `spin -I` (`inlineonly`) — C's `repro_src` (reprosrc.c:132).
//!
//! Reprints every process in the `ready` list from its FLOW GRAPH, i.e. the source
//! as SPIN sees it after the parse-time rewrites: inline bodies spliced in place,
//! struct message arguments expanded to their scalar leaves (`expand`, spin.y:399),
//! `for`/`select` desugared to their counting `do`-loops, `break` turned into a `goto`
//! to a generated `:bN` label, and `if`/`do` given their join / loop-back targets.
//!
//! `main.c:1182` runs this straight after `loose_ends()` and returns — BEFORE
//! `chanaccess()` and the `if(!Caccess)` block that reaches `sched()` — so `-I` wins
//! over `-C`, `-d`, `-a` and the simulator, and exits 0. Note `ltl_list` (main.c:1205)
//! only materializes `_spin_nvr.tmp` when `s_trail || analyze || dumptab`, none of which
//! `-I` sets: an `ltl {}` claim is echoed (spin.y:1114) but never translated, so no
//! generated never claim appears in the dump.
//!
//! Statements are rendered by the same `comment()` (pangen3.c:539) the generator uses
//! for the `settr` `"txt"` column, reached here through [`crate::pant::comment_node`].

use std::fmt::Write as _;

use spin_ast::{Expr, Program, Stmt};
use spin_flow::{BranchKind, ElNode, FlowGraph, ProcEntry, SeqId, SeqKind};
use spin_sym::SymbolTable;

use crate::Error;

/// The renderer state — C's file-static `indent` (reprosrc.c:14, initialized to 1 and
/// never reset by `repro_src`) plus the flow graph and symbol table `comment()` needs.
struct Repro<'a> {
    out: String,
    flow: &'a FlowGraph,
    syms: &'a SymbolTable,
    /// The current proctype's symbol-table context (C's `context`), so `comment()`
    /// resolves locals and `printm` mtype lists in the right scope.
    ctx: Option<String>,
    indent: i32,
}

impl Repro<'_> {
    /// `doindent` (reprosrc.c:21): three spaces per level. C's `for (i = 0; i < indent;
    /// i++)` emits nothing for a non-positive `indent`.
    fn doindent(&mut self) {
        for _ in 0..self.indent {
            self.out.push_str("   ");
        }
    }

    /// `comment(stdout, e->n, 0)` — the terse statement text (`terse = nocast = 1`).
    /// `in_settr` is 0 at this call site, so a `printm` mtype list is double-quoted.
    fn comment(&mut self, node: &ElNode) {
        let mut b = Vec::new();
        crate::pant::comment_node(&mut b, node, self.syms, self.ctx.as_deref(), false);
        self.out.push_str(&String::from_utf8_lossy(&b));
    }

    /// `comment(stdout, <expr>, 0)` on a bare expression — C's `provided` clause passes
    /// `p->prov` (the raw `Lextok`) straight to `comwork`, so it gets NO `'c'`-guard
    /// wrapper: `provided (g.b==0)`, not `provided ((g.b==0))`.
    fn comment_expr(&mut self, e: &Expr) {
        let mut b = Vec::new();
        crate::comment::comwork(&mut b, e, &self.syms.mtypes);
        self.out.push_str(&String::from_utf8_lossy(&b));
    }

    /// `repro_sub` (reprosrc.c:28): an `atomic`/`d_step`/`{…}` wrapper — the indented
    /// opening keyword, the body one level deeper, then a ` };` at the wrapper's level.
    fn repro_sub(&mut self, kind: SeqKind, body: SeqId) {
        self.doindent();
        self.out.push_str(match kind {
            SeqKind::DStep => "d_step {\n",
            SeqKind::Atomic => "atomic {\n",
            // `NON_ATOMIC` — note C's leading space (reprosrc.c:39).
            SeqKind::Block => " {\n",
        });
        self.indent += 1;
        self.repro_seq(body);
        self.indent -= 1;

        self.doindent();
        self.out.push_str(" };\n");
    }

    /// `repro_seq` (reprosrc.c:51): walk the `nxt` chain from `s->frst`, stopping AFTER
    /// the element that is `s->last`.
    fn repro_seq(&mut self, s: SeqId) {
        // Re-borrow the graph through its own `'a` lifetime so the element references
        // below do not borrow `self` (which the `self.out` writes need mutably).
        let flow = self.flow;
        let seq = flow.seq(s);
        let last = seq.last;
        let mut cur = seq.frst;
        while let Some(e) = cur {
            // `has_lab(e, 0)` — any label at all, including the generated `:bN` break
            // targets, and printed even for the elements that render no statement.
            if let Some(v) = flow.has_lab(e) {
                let _ = writeln!(self.out, "{v}:");
            }
            let node = &flow.el(e).node;
            match node {
                // An `unless`: both operands at the CURRENT level, and the `/* normal */ {`
                // header deliberately un-indented (C printfs it with no `doindent`).
                ElNode::Unless { normal, escape } => {
                    self.out.push_str("/* normal */ {\n");
                    self.repro_seq(*normal);
                    self.doindent();
                    self.out.push_str("} unless {\n");
                    self.repro_seq(*escape);
                    self.doindent();
                    self.out.push_str("}; /* end unless */\n");
                }
                // `e->sub`: an `if`/`do` selection. The `::` marker sits one level out
                // (`indent--; doindent(); indent++`), and every option body is followed by
                // a blank line.
                ElNode::Branch { kind, options } => {
                    self.doindent();
                    self.out.push_str(match kind {
                        BranchKind::Do => "do\n",
                        BranchKind::If => "if\n",
                    });
                    self.indent += 1;
                    for o in options {
                        self.indent -= 1;
                        self.doindent();
                        self.indent += 1;
                        self.out.push_str("::\n");
                        self.repro_seq(*o);
                        self.out.push('\n');
                    }
                    self.indent -= 1;
                    self.doindent();
                    self.out.push_str(match kind {
                        BranchKind::Do => "od;\n",
                        BranchKind::If => "fi;\n",
                    });
                }
                ElNode::Seq { kind, body } => self.repro_sub(*kind, *body),
                // `'.'` (join/loop-back), `'@'` (end state) and `BREAK` (the `do` exit
                // target) render nothing — only their label line, printed above.
                ElNode::Nop | ElNode::Stop | ElNode::Break => {}
                _ => {
                    self.doindent();
                    self.leaf(node);
                }
            }
            if Some(e) == last {
                break;
            }
            cur = flow.el(e).nxt;
        }
    }

    /// The `else` arm of `repro_seq`'s leaf case (reprosrc.c:95-107): embedded C bypasses
    /// `comment()` for its raw text, everything else is `comment(); printf(";\n")`.
    fn leaf(&mut self, node: &ElNode) {
        match node {
            // `c_code`: `printf("c_code ")` then `plunk_inline(fd, name, 1, 1)`
            // (reprosrc.c:97) — `{ ` + the optional precondition guard + the raw body +
            // ` }\n`, and NO trailing `;`. `gencode` is 1, so no `sv_save()`.
            ElNode::Stmt(Stmt::CCode {
                body, prec, line, ..
            }) => {
                self.out.push_str("c_code ");
                let mut b = Vec::new();
                crate::putstmnt::plunk_inline(&mut b, body, prec.as_deref(), *line, true);
                self.out.push_str(&String::from_utf8_lossy(&b));
            }
            // A `c_expr` guard: `c_expr { ` + `plunk_expr`'s raw body + `} ->`. C's
            // `plunk_expr` only escapes `"` while `terse && nocast`, and `comment()`
            // resets both to 0 before returning — so this call site prints verbatim.
            ElNode::Stmt(Stmt::Expr(e)) if matches!(**e, Expr::CExpr { .. }) => {
                if let Expr::CExpr { body, .. } = &**e {
                    self.out.push_str("c_expr { ");
                    self.out.push_str(body);
                    self.out.push_str("} ->\n");
                }
            }
            _ => {
                self.comment(node);
                self.out.push_str(";\n");
            }
        }
    }

    /// `repro_proc` (reprosrc.c:115). C recurses to the END of the LIFO `ready` list
    /// before printing, so processes come out in DECLARATION order — which is the order
    /// [`FlowGraph::procs`] is already built in.
    fn repro_proc(&mut self, p: &ProcEntry) {
        // C's `context` is this process's symbol scope for the whole header + body.
        self.ctx = Some(p.name.clone());
        if p.det {
            self.out.push('D');
        }
        let _ = write!(self.out, "proctype {}()", p.name);
        if let Some(prov) = &p.provided {
            self.out.push_str(" provided ");
            self.comment_expr(prov);
        }
        self.out.push_str("\n{\n");
        self.repro_seq(p.body);
        self.out.push_str("}\n");
    }
}

/// `spin -I`: the `ltl` echoes, then every process reprinted from the flow graph.
///
/// The lowering pipeline mirrors [`crate::generate_with_opts`] up to `spin_flow::build`
/// — MINUS `claims::lower_ltl`, because with `-I` alone C never re-reads
/// `_spin_nvr.tmp` (`ltl_list`, main.c:1205) and so never parses the generated claim.
/// A flow-graph `fatal()` fires during C's parse, before `repro_src` is reached, so it
/// is surfaced here as an `Err` with no dump.
pub(crate) fn repro_src(program: &Program, model_path: &str) -> Result<String, Error> {
    let lowered = crate::remote::decompose(program.clone());
    let mut syms = spin_sym::build(&lowered);
    let (lowered, for_temps) = crate::forsel::lower(lowered, &syms);
    for t in for_temps {
        syms.insert(t);
    }
    let lowered = crate::structexp::expand(lowered, &syms);
    let flow = spin_flow::build(&lowered);
    if let Some(f) = &flow.fatal {
        return Err(match f {
            spin_flow::Fatal::LabelPlaced { .. } => {
                Error::FatalVerbatim(f.placed_incorrectly_text(model_path).unwrap_or_default())
            }
            spin_flow::Fatal::NonFatal { msg, line } => {
                Error::fatal_at(msg.clone(), model_path, *line)
            }
        });
    }

    // The parse-time diagnostics + `ltl <name>: <formula>` echoes (spin.y:1114) print
    // during the parse, so they precede the dump — the same prefix `-C`/`-d` use, and
    // NOT the `multi_claims` block (that lives on the analyze path).
    let (prefix, _names) = crate::gentxt::ltl_echo_prefix(program, model_path);
    let mut r = Repro {
        out: String::from_utf8_lossy(&prefix).into_owned(),
        flow: &flow,
        syms: &syms,
        ctx: None,
        // C's static `indent` starts at 1 and `repro_src` never resets it
        // (only `pretty_print` does, reprosrc.c:318).
        indent: 1,
    };
    for p in &flow.procs {
        r.repro_proc(p);
    }
    Ok(r.out)
}
