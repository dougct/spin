//! Inline (`inline name(params) { body }`) call-site helpers.
//!
//! C performs inline expansion as **textual** substitution at lex time: the body is
//! raw-captured at its definition (never parsed there — `prep_inline`, spinlex.c:1183)
//! and re-lexed at each call `name(a0, a1, ...)` with every formal-parameter NAME
//! replaced by the corresponding actual's raw token text (`pickup_inline`/`getinline`/
//! `ReDiRect`, spinlex.c:1076/312/1851). The port reproduces that at PARSE TIME in
//! [`crate::Parser::inline_call`]: it redirects the live lexer into `{ raw_body }` with
//! the formal→actual substitution installed and parses the body block in the live
//! parser (live scope, symbol table, and inline registry). That in-scope parse is what
//! makes the per-call scope mangling (W19) and declaration-order symbol view (W21) fall
//! out, and the raw-text splice preserves C's exact actual bytes (W22).
//!
//! Only the call-site actual-variable collection remains here; the former post-parse
//! expander (`expand_inlines`/`parse_inline_body`/`canonical_actual` + the W19/W20
//! bails) was deleted once the parse-time path was proven byte-exact (M7).

use std::collections::HashSet;

use spin_ast::Expr;

/// Collect the variable names referenced in an inline CALL's actual arguments. C marks
/// each such variable accessed at the call site (`trapwonly`, main.c:1306) — an access
/// that survives even when the inline body ignores the parameter — so it is NOT
/// auto-hidden (finding-017). Recorded per call in [`crate::Parser::inline_call`] and
/// carried on `Program.1` for `spin_pangen`'s `hidden_globals`.
pub(crate) fn collect_actual_vars(e: &Expr, out: &mut HashSet<String>) {
    spin_ast::visit_expr_vars(e, &mut |vr| {
        out.insert(vr.name.clone());
    });
}
