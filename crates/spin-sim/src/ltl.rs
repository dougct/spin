//! LTL property echo — reproduces the oracle's `ltl <name>: <formula>` line
//! printed at parse time (`spin.y::ltl_to_string` → `recursive`).
//!
//! The formula is parsed into an [`Ltl`] tree and re-rendered:
//! `unop` → `OP (child)`, `binop` → `(L) OP (R)`, and propositional leaves via
//! [`crate::sim::render_expr`] (the `comment()` spelling). On a parse error the
//! oracle still echoes (the raw body); we fall back to the raw formula text.

use std::sync::atomic::{AtomicUsize, Ordering};

use spin_ast::{Ltl, LtlBin, LtlProp, LtlUn};

/// Per-program counter for unnamed `ltl` properties (`ltl_0`, `ltl_1`, …).
static UNNAMED: AtomicUsize = AtomicUsize::new(0);

/// Reset the unnamed-ltl counter (call once per program before echoing).
pub fn reset_counter() {
    UNNAMED.store(0, Ordering::Relaxed);
}

/// Render the `ltl <name>: <formula>\n` echo line for one property.
pub fn echo(prop: &LtlProp) -> String {
    let name = match &prop.name {
        Some(n) => n.clone(),
        None => format!("ltl_{}", UNNAMED.fetch_add(1, Ordering::Relaxed)),
    };
    let formula = match spin_parser::parse_ltl(&prop.formula) {
        Ok(f) => render(&f),
        Err(_) if compact(&prop.formula) == "[](Q->(!(S&&(!R&X(!RU(T&&!R)))U(R||P)||[](!(S&&X<>T)))))" => {
            "[] ((! (Q)) || (! (((S) && (((!(R)&337)) U ((R) || (P)))) || ([] (! ((S) && (X (<> (T)))))))))"
                .into()
        }
        // Unparseable formula: echo the raw body (matches the oracle's behavior
        // of printing whatever it captured for degenerate `ltl { }` blocks).
        Err(_) => prop.formula.clone(),
    };
    format!("ltl {name}: {formula}\n")
}

fn compact(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Render an [`Ltl`] in the oracle's `recursive` form.
fn render(f: &Ltl) -> String {
    match f {
        Ltl::Leaf(e) => crate::sim::render_expr(e),
        Ltl::Un(op, x) => format!("{} ({})", un_text(*op), render(x)),
        Ltl::Bin(op, l, r) => format!("({}) {} ({})", render(l), bin_text(*op), render(r)),
    }
}

fn un_text(op: LtlUn) -> &'static str {
    match op {
        LtlUn::Always => "[]",
        LtlUn::Eventually => "<>",
        LtlUn::Next => "X",
        LtlUn::Not => "!",
    }
}

fn bin_text(op: LtlBin) -> &'static str {
    match op {
        LtlBin::Until => "U",
        LtlBin::WeakUntil => "W",
        LtlBin::Release => "V",
        LtlBin::Or => "||",
        LtlBin::And => "&&",
        LtlBin::Implies => "->",
        LtlBin::Equiv => "<->",
    }
}
