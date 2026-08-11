//! `gen.txt` — the captured stdout of `spin -a` (NOT a pangen file). It carries
//! the per-claim `ltl <name>: <formula>` echoes (`spin.y:1114`) plus, when a model
//! has more than one never claim, the `multi_claims` block (`sched.c:602-619`).
//!
//! The formula is C's `recursive()` (`spin.y:1030`) over the *parsed* ltl tree:
//! temporal/boolean operators render as `op (X)` / `(L) op (R)`, and the
//! propositional leaves through `comment()` (the ProMeLa-expr renderer). The
//! grammar already expands `->` to `(!L) || (R)` — `spin_parser::parse_ltl`
//! reproduces that — so an `IMPLIES` node never reaches the renderer in practice.

use spin_ast::{Ltl, LtlBin, LtlUn, MtypeTable, Program, Unit};

use crate::comment::comwork_ltl;

/// Build the `gen.txt` byte stream for a parsed model. `model_path` is the
/// canonical source path (used in the multi-claim `spin -search` line). `separate` is
/// the `-S{n}` mode: under `-S2` the `spin -search` line names `_spin_nvr.tmp` instead
/// (C's `Fname` is the reparsed claim file on the claim side, sched.c:617).
pub fn build_gen_txt(
    program: &Program,
    model_path: &str,
    separate: u8,
    flow_diags: &[spin_ast::Diagnostic],
) -> Vec<u8> {
    // The parse-time diagnostics + `ltl` echoes, shared with `spin -d` (dumptab), which
    // prints the same prefix but WITHOUT the `multi_claims` block below (that block is on
    // C's `analyze`/gensrc path, sched.c:652, not the dumptab path, sched.c:630).
    let (mut out, names) = ltl_echo_prefix(program, model_path, flow_diags);

    // multi_claims block (sched.c:602-619), only with >1 never claim. C iterates the
    // `ready` ProcList for every N_CLAIM — which spans BOTH ltl-derived claims AND explicit
    // `never {}` claims, not just ltls. `ready` order = reverse of the order claims were
    // added: explicit nevers are added during the main parse, then the ltl claims are added
    // during the `_spin_nvr.tmp` reparse (prepended after), so the printed order is the ltl
    // names (reverse-declaration) followed by the explicit-never names (reverse-declaration)
    // — verified vs `./Src/spin -a`: `ltl a` + `never {}` -> "a, never_0"; `ltl a`+`ltl b` ->
    // "b, a". The `defaults`/`spin -search` lines name the last-printed claim (`q`).
    let nevers: Vec<&str> = program
        .0
        .iter()
        .filter_map(|u| match u {
            Unit::Never(n) => Some(n.name.as_str()),
            _ => None,
        })
        .collect();
    let claims_ready: Vec<&str> = names
        .iter()
        .rev()
        .map(String::as_str)
        .chain(nevers.iter().rev().copied())
        .collect();
    if claims_ready.len() > 1 {
        out.extend_from_slice(b"  the model contains ");
        out.extend_from_slice(claims_ready.len().to_string().as_bytes());
        out.extend_from_slice(b" never claims:");
        for (i, name) in claims_ready.iter().enumerate() {
            out.extend_from_slice(if i == 0 { b" " } else { b", " });
            out.extend_from_slice(name.as_bytes());
        }
        out.push(b'\n');
        out.extend_from_slice(b"  only one claim is used in a verification run\n");
        let dflt = claims_ready.last().copied().unwrap_or("--").as_bytes(); // C's `q`
        out.extend_from_slice(b"  choose which one with ./pan -a -N name (defaults to -N ");
        out.extend_from_slice(dflt);
        out.extend_from_slice(b")\n");
        out.extend_from_slice(b"  or use e.g.: spin -search -ltl ");
        out.extend_from_slice(dflt);
        out.push(b' ');
        // `multi_claims` prints the GLOBAL `Fname` (sched.c:617), which is left pointing at
        // the source file of the LAST proc the gensrc `for (p = ready) putproc(p)` walk
        // touched. Under `-S2`, `putproc` processes ONLY claims (non-claims return early,
        // pangen2.c:987-991), so the walk ends on the last claim in `ready` = the default
        // claim `q` (= `claims_ready.last()`); its file is `_spin_nvr.tmp` if `q` is
        // ltl-derived (the reparsed claim file, main.c:1171) or the model if `q` is an
        // explicit `never`. `q` is ltl-derived iff there is no explicit never (nevers sort
        // last in `ready`, so `q` is a never whenever one exists). Under `-S1`/plain the
        // walk ends on a model proctype (claims sort first in `ready`), so `Fname` = model.
        if separate == 2 && nevers.is_empty() {
            out.extend_from_slice(b"_spin_nvr.tmp");
        } else {
            out.extend_from_slice(model_path.as_bytes());
        }
        out.push(b'\n');
    }

    out
}

/// The parse-time diagnostics, `nn`-time warnings, and `ltl <name>: <formula>` echoes —
/// everything C prints during the parse (before the `_spin_nvr.tmp` re-read), shared by
/// `spin -a`'s gen.txt ([`build_gen_txt`]) and `spin -d` (dumptab). Returns the rendered
/// bytes plus the ltl claim names (declaration order) the caller may need for the
/// analyze-only `multi_claims` block.
pub(crate) fn ltl_echo_prefix(
    program: &Program,
    model_path: &str,
    flow_diags: &[spin_ast::Diagnostic],
) -> (Vec<u8>, Vec<String>) {
    let mut out = Vec::new();
    let mut names: Vec<String> = Vec::new(); // ltl claim names in declaration order
    let mut nltl = 0u32; // counter for unnamed `ltl { }` (spin.y optname2)

    // Parse-time diagnostics (M7.5d) print during C's FIRST parse, before the `ltl`
    // echoes (which fire late, when C re-reads `_spin_nvr.tmp` — sched.c). Emit them
    // first, in the source order the parser recorded them on `program.2`. Empty on
    // every corpus/valid model.
    // `close_seq(6)` label-on-option warnings (flow.c:196-207) come from `spin_flow`
    // because their test needs the BUILT option sequence, but C raises them from the
    // grammar like the rest (`close_seq` IS a parser action, spin.y:760) — so they are
    // INTERLEAVED with `program.2`, not appended after it (`in_source_order`).
    for d in spin_ast::in_source_order(&program.2, flow_diags) {
        out.extend_from_slice(d.render(model_path).as_bytes());
        out.push(b'\n');
    }

    // The `nn`-time warnings C also prints during the first parse — `enabled()`/
    // `pc_value()` outside a never claim (main.c:1409) and an initialized chan decl not
    // at proctype start (spin.y:490) — shared with the simulator (`spin_ast`). These
    // print BEFORE the `ltl` echoes (which fire late, on the `_spin_nvr.tmp` re-read).
    // W20/M6: an `enabled()` in an inline actual also warns (scanned via `program.4`).
    // Empty on every corpus model (none uses enabled/pc_value or a misplaced chan init).
    out.extend_from_slice(spin_ast::parse_time_warnings(program, model_path).as_bytes());

    // An mtype constant leaf renders via the global list (comwork's CONST case), so
    // the echo needs the model's mtype table (main.c keeps it across the re-read).
    let mtypes = MtypeTable::from_program(program);
    let proctypes = proctype_names(program);

    let (echoes, echo_names) =
        ltl_echoes(program, &mtypes, &proctypes, &mut nltl, None, model_path);
    out.extend_from_slice(&echoes);
    names.extend(echo_names);

    (out, names)
}

/// The `ltl <name>: <formula>` echo lines (`spin.y:1114`), optionally stopping after
/// `limit` of them. C translates the claims one at a time in source order and echoes each
/// as it goes, so a claim the translator REFUSES leaves exactly the echoes up to and
/// including itself on stdout — see [`crate::claim_reject_error`].
///
/// An `ltl` whose BODY did not parse contributes its `yyerror` line here INSTEAD of an
/// echo, in the same stream position: both are grammar actions on the same reduction
/// (`ltl_to_string`'s `printf` at `spin.y:1114` vs `yyerror`'s `non_fatal` at
/// `spin.y:1160`), so with several `ltl`s the errors and echoes interleave in declaration
/// order. Such a property yields no claim, so it adds no `name` — but its `optname2`
/// number IS consumed (`spin.y:235-238` reduces before `ltl_body`), which is why `nltl`
/// advances before the check.
pub(crate) fn ltl_echoes(
    program: &Program,
    mtypes: &MtypeTable,
    proctypes: &[String],
    nltl: &mut u32,
    limit: Option<usize>,
    model_path: &str,
) -> (Vec<u8>, Vec<String>) {
    let mut out = Vec::new();
    let mut names = Vec::new();
    for u in &program.0 {
        let Unit::Ltl(p) = u else { continue };
        if limit.is_some_and(|n| names.len() >= n) {
            break;
        }
        let name = match &p.name {
            Some(n) => n.clone(),
            None => {
                let s = format!("ltl_{nltl}");
                *nltl += 1;
                s
            }
        };
        if let Some(d) = &p.reject {
            out.extend_from_slice(d.render(model_path).as_bytes());
            out.push(b'\n');
            continue;
        }
        out.extend_from_slice(b"ltl ");
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(b": ");
        // The formula is raw text in the AST; parse it into the expr-leaf tree
        // and render. A parse failure leaves the formula blank (no corpus model
        // hits this — the spin-ltl golden gate covers all corpus formulas).
        if let Ok(tree) = spin_parser::parse_ltl_seeded(&p.formula, proctypes) {
            render_ltl(&mut out, &tree, mtypes);
        }
        out.push(b'\n');
        names.push(name);
    }
    (out, names)
}

/// Port of C `recursive()` (`spin.y:1030`): render the ltl tree. Unary ops are
/// `op (X)`; binary ops are `(L) op (R)`; leaves go through `comment()`.
fn render_ltl(b: &mut Vec<u8>, t: &Ltl, mtypes: &MtypeTable) {
    match t {
        Ltl::Leaf(e) => comwork_ltl(b, e, mtypes),
        Ltl::Un(op, x) => {
            b.extend_from_slice(match op {
                LtlUn::Always => b"[] (".as_slice(),
                LtlUn::Eventually => b"<> (",
                LtlUn::Next => b"X (",
                LtlUn::Not => b"! (",
            });
            render_ltl(b, x, mtypes);
            b.push(b')');
        }
        Ltl::Bin(op, l, r) => {
            b.push(b'(');
            render_ltl(b, l, mtypes);
            b.extend_from_slice(match op {
                LtlBin::Until => b") U (".as_slice(),
                LtlBin::WeakUntil => b") W (",
                LtlBin::Release => b") V (",
                LtlBin::Or => b") || (",
                LtlBin::And => b") && (",
                LtlBin::Implies => b") -> (",
                LtlBin::Equiv => b") <-> (",
            });
            render_ltl(b, r, mtypes);
            b.push(b')');
        }
    }
}

/// Render an ltl formula string to C's `recursive()` form — the `fm` text spin's
/// parser passes to `ltl_list` (`Src/main.c:1217`). `None` if it does not parse.
/// Shared with the claim lowering ([`crate::claims`]), which wraps it `!(fm)` for
/// `spin_ltl::translate_claim`. `mtypes` resolves an mtype-constant leaf to its
/// global-list name, exactly as C's `comment()` does for the `_spin_nvr.tmp` text.
pub(crate) fn render_formula(
    formula: &str,
    mtypes: &MtypeTable,
    proctypes: &[String],
) -> Option<String> {
    let tree = spin_parser::parse_ltl_seeded(formula, proctypes).ok()?;
    let mut b = Vec::new();
    render_ltl(&mut b, &tree, mtypes);
    String::from_utf8(b).ok()
}

/// The model's proctype names — seeded into the `ltl {}` parse so a remote variable
/// `P[i]:v` in the formula is recognized (§3.3). C parses claim bodies with the full
/// symbol table; this reproduces the proctype half of that.
pub(crate) fn proctype_names(program: &Program) -> Vec<String> {
    program
        .0
        .iter()
        .filter_map(|u| match u {
            Unit::Proc(p) => Some(p.name.clone()),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_ltl_yields_empty_gen_txt() {
        let prog = Program(
            Vec::new(),
            Default::default(),
            Vec::new(),
            Vec::new(),
            Default::default(),
            Vec::new(),
            Vec::new(),
            0,
        );
        assert!(build_gen_txt(&prog, "/tmp/m.pml", 0, &[]).is_empty());
    }
}
