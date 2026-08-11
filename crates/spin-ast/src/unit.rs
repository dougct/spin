//! Top-level program units — `spin.y`'s `program`/`units`/`unit` (102-128) and
//! `proc`/`init`/`claim`/`utype` (129-293).
//!
//! Scope: proctypes, `init`, `never` claims, `typedef`s, `mtype` value lists,
//! `inline` definitions, `ltl { }` properties, `trace`/`notrace` event
//! assertions, and global declarations. Only `c_code`/`c_state` embedded-C
//! units remain unmodelled.

use std::collections::HashSet;

use crate::{fold_const, Decl, Diagnostic, DumpLabel, DumpSym, Expr, Init, Sequence};

/// A whole ProMeLa program: a sequence of top-level units (`.0`), the set of
/// GLOBAL-or-any variable names referenced in an INLINE CALL's actual arguments
/// (`.1`), and the parse-time diagnostics `spin -a` prints to stdout (`.2`, M7.5d).
///
/// `.1`: C marks each such actual accessed at the call site (`trapwonly`,
/// `hidden|=128`, main.c:1306-1313) — an access that survives even when the inline
/// body ignores the parameter. The port expands inlines textually before codegen, so
/// the call sites are gone by then; the parser captures the referenced names here so
/// the dead-var auto-hide (`hidden_globals`) does not over-hide a write-only global
/// merely passed to an inline (finding 017).
///
/// `.2`: the parser records each [`Diagnostic`] as it reduces the offending construct
/// (else+i/o, empty inline, c_state/c_expr); `spin_pangen::generate` renders them into
/// `gen.txt`. Empty on every corpus/valid model — no corpus model emits a diagnostic.
///
/// Both side-tables are empty on any transformed/rebuilt program (transforms carry
/// only `.0`); `generate` reads them from the original parsed program.
#[derive(Debug, Clone)]
pub struct Program(
    pub Vec<Unit>,
    pub HashSet<String>,
    pub Vec<Diagnostic>,
    /// `.3` — the actual-argument expressions of every inline CALL, tagged with the
    /// enclosing body context (proctype name / `:init:` / never / trace), retained for the
    /// call-site accounting C does at PARSE time (W20): an `enabled`/`get_priority`/
    /// `_priority`/`_last`/remote ref in an actual is counted ONCE per call regardless of
    /// whether the body uses the parameter (additive with the per-use count from the
    /// expanded body — spin.y:841 / spinlex.c:1846-1849), and `rem_lab` (main.c:1420) also
    /// marks the referenced label globally (CHECK2) and interns `_p` in the CALLER's
    /// context (VAR_RANGES/`c_splurge`) even when the body ignores the actual. The context
    /// tag lets those per-caller effects fire without the call site being in a body.
    /// `facts::scan_inline_actuals` does the counting; `collect_check2` the label marking;
    /// `body_refs_remote`/`proc_makes_remote_label_ref` the per-caller VAR_RANGES/splurge.
    /// UN-decomposed (holds `RemoteLabel`, like a source body). Unlike `.1/.2` this is
    /// PRESERVED through lowering (the codegen passes above run on the lowered program).
    pub Vec<(String, Vec<Expr>)>,
    /// `.4` — the body contexts (proctype name / `:init:` / never / trace) in which a
    /// `return e` was rewritten to `x = e` (an inline used as an r-value, `x = f(...)`,
    /// A3). C's `return_statement` does `lookup("rv_")` (spinlex.c:304), which registers a
    /// type-0 `rv_` local in that context — it emits no state slot / init / logval but
    /// bumps `dolocal`'s local count `k` (sym.c:132, pangen1.c:579), so the proctype gets
    /// an (otherwise empty) `#ifdef VAR_RANGES` block even with no other locals. The
    /// generator's `k` gate (`put_pinit`) reads this, alongside the other type-0 k-bumpers
    /// (forward `run` targets, remote refs). PRESERVED through lowering, like `.3`.
    pub std::collections::HashSet<String>,
    /// `.5` — the ordered `all_names` symbol dump for `spin -d` (C's `Ordered *all_names`,
    /// sym.c:19), captured at PARSE time in symbol-creation order with each name's ORIGINAL
    /// (pre-`disambiguate`) spelling + `{scope}` (see [`DumpSym`]). Filled by the parser;
    /// read only by `spin_pangen::dumptab`. Empty on a transformed/rebuilt program.
    pub Vec<DumpSym>,
    /// `.6` — the `labtab` for `spin -d`'s `dumplabels` (see [`DumpLabel`]), captured at
    /// PARSE time in creation order with each label's `{scope}`; the element `seqno` is
    /// joined from the flow graph and the list reversed by the renderer. Filled by the
    /// parser (and by `lower_ltl`'s claim re-parse for the ltl-generated claim labels).
    pub Vec<DumpLabel>,
    /// `.7` — the lexer's `scope_seq[0]` at end of parse (the count of top-level `{` tokens):
    /// C's global block-scope counter that the `_spin_nvr.tmp` claim re-read CONTINUES, so
    /// `lower_ltl` seeds its claim re-parse with this to reproduce the ltl-claim labels'
    /// `{scope _<K>_}` (`-d`). 0 on a transformed/rebuilt program.
    pub i32,
);

// Equality ignores the derived side-tables (`.1` inline-actual reads, `.2` parse
// diagnostics, `.3` inline call-site actuals, `.4` return-inline contexts, `.5` the `-d`
// symbol dump, `.6` the `-d` label dump), so structural comparisons and tests are
// unaffected by them.
impl PartialEq for Program {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for Program {}

/// Resolve an `active [n]` process count to its constant value, mirroring C's
/// `inst` production (spin.y:171-188): a bare `active` or a constant expression
/// folds directly (`const_expr->val`); a NAME resolves to its GLOBAL scalar
/// initializer's constant value (`sym->ini->val`, spin.y:187). Anything the port
/// cannot fold defaults to 1 (assume runnable — never miscount / false-reject).
/// C additionally `fatal`s on an undeclared / non-const-initialized NAME; those
/// invalid-input corners are not reproduced here (documented residual — they never
/// occur in valid input). Shared by `spin-flow`'s `Addproc` count and
/// `spin-pangen`'s `no runable process` check so the two never disagree.
pub fn active_count(e: &Expr, prog: &Program) -> i32 {
    if let Some(v) = fold_const(e) {
        return v;
    }
    // A bare NAME (`active [Z]`): use Z's global scalar initializer (spin.y:187).
    if let Expr::Var(vr) = e {
        if vr.index.is_none() && vr.field.is_none() {
            if let Some(v) = global_scalar_init_const(prog, &vr.name) {
                return v;
            }
        }
    }
    1
}

/// The `active [NAME]` fatal C raises when the count index is not a usable constant
/// (spin.y:177-188). Reported by [`active_count_fatal`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveCountFatal {
    /// `NAME` is not a declared symbol — C's `!sym->type` (`undeclared variable %s`).
    Undeclared(String),
    /// `NAME` is a declared global variable whose initializer is not a `CONST`
    /// (`need constant initializer for %s\n` — note C's trailing newline).
    NeedConst(String),
}

/// C's `active [NAME]` validation (spin.y:177-188), the invalid half of [`active_count`].
/// `prior_units` are the top-level units DECLARED BEFORE the proctype (C resolves the NAME
/// at the parse-time reduction of the header, so only earlier globals are visible — a
/// forward reference is undeclared). Matching C exactly: `active [const_expr]` (a foldable
/// literal expression IN the clause) is valid; a NAME not declared as a global before the
/// clause is `!sym->type` → `undeclared variable %s`; a declared NAME whose initializer is
/// not a literal `CONST` node is `ini->ntyp != CONST` → `need constant initializer for %s`
/// (C does NOT fold a variable initializer, so `3+4`/`-3`/`Y` are all non-const; parens
/// create no AST node, so `(3)` IS a `Const`); a declared NAME that is uninitialized (C's
/// `ini` defaults to `CONST 0`) or has a literal `CONST` initializer is valid. (C5,
/// tightened per the adversarial review: the earlier fold-based check wrongly ACCEPTED a
/// foldable arithmetic init `int Z = 3+4`, and a whole-program scan wrongly accepted a
/// forward reference.)
pub fn active_count_fatal(e: &Expr, prior_units: &[Unit]) -> Option<ActiveCountFatal> {
    if fold_const(e).is_some() {
        return None;
    }
    if let Expr::Var(vr) = e {
        if vr.index.is_none() && vr.field.is_none() {
            // The FIRST global scalar decl of `name` among the units before the proctype.
            let decl_init = prior_units.iter().find_map(|u| match u {
                Unit::Decl(d) => d.vars.iter().find(|v| v.name == vr.name).map(|v| &v.init),
                _ => None,
            });
            return match decl_init {
                None => Some(ActiveCountFatal::Undeclared(vr.name.clone())), // !sym->type
                Some(None) => None, // uninitialized -> `CONST 0` (valid)
                Some(Some(Init::Scalar(inner))) if matches!(**inner, Expr::Const(_)) => None,
                Some(Some(_)) => Some(ActiveCountFatal::NeedConst(vr.name.clone())), // non-CONST ini
            };
        }
    }
    None
}

/// The constant value of a GLOBAL scalar variable's initializer. An `= expr`
/// initializer folds to its constant; an uninitialized numeric global is 0 in C
/// (`sym->ini` defaults to `CONST 0`). `None` when `name` is not a global scalar
/// decl or its initializer is a non-scalar (array/channel) form.
fn global_scalar_init_const(prog: &Program, name: &str) -> Option<i32> {
    for u in &prog.0 {
        if let Unit::Decl(d) = u {
            for v in &d.vars {
                if v.name == name {
                    return match &v.init {
                        Some(Init::Scalar(e)) => fold_const(e),
                        None => Some(0),
                        _ => None,
                    };
                }
            }
        }
    }
    None
}

/// One top-level unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unit {
    Proc(Proctype),
    Init(InitProc),
    Never(Never),
    Typedef(Typedef),
    /// An `mtype` value declaration.
    Mtype(Mtype),
    /// An `inline name(params) { body }` definition.
    Inline(InlineDef),
    /// An `ltl [name] { formula }` property.
    Ltl(LtlProp),
    /// A `trace`/`notrace` event assertion.
    Trace(TraceDecl),
    /// A global variable/channel declaration.
    Decl(Decl),
    /// A global embedded-C fragment: `c_code { ... }` or `c_decl { ... }`.
    CFrag(CFrag),
    /// A `c_state`/`c_track` tracked-state declaration.
    CState(CState),
}

/// A global embedded-C fragment — `c_code { ... }` ([`CFragKind::Code`]) or
/// `c_decl { ... }` ([`CFragKind::Decl`]). C's `prep_inline` (`spinlex.c:1183`)
/// captures the raw body and assigns a running `c_code<N>` name (shared with
/// `c_expr` and c_code statements) used by `gencodetable`/`plunk_reverse` when the
/// fragment is emitted verbatim into `pan.c`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CFrag {
    pub kind: CFragKind,
    /// The `c_code<N>` name assigned in parse order.
    pub name: String,
    /// Raw C text strictly between the outer braces (C's `cn`).
    pub body: String,
    /// Optional `[precondition]` text (captured but unused for a global fragment).
    pub prec: Option<String>,
    pub line: u32,
    pub file: Option<String>,
}

/// Which flavor of global embedded-C fragment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CFragKind {
    /// `c_code { ... }` — a `CODE_FRAG`, plunked into `pan.c` via `plunk_c_fcts`
    /// (after the global verifier vars).
    Code,
    /// `c_decl { ... }` — a `CODE_DECL`, plunked earlier via `plunk_c_decls` (before
    /// `#include "pan.h"`, so declared C types are visible in the state vector).
    Decl,
}

/// A `c_state "decl" "scope" ["init"]` or `c_track "obj" "size" ["Matched"...]`
/// tracked-state declaration (`spin.y`'s `cstate`, `spinlex.c`'s `c_state`/
/// `c_track`). The strings are stored verbatim (quotes included, as C keeps them).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CState {
    /// `true` for `c_track`, `false` for `c_state`.
    pub track: bool,
    /// First string: the C object/decl (e.g. `"int x"` or `"&obj"`).
    pub obj: String,
    /// Second string: the scope (`"Global"`/`"Local P"`/`"Hidden"`) or size.
    pub scope: String,
    /// Optional third string: the initializer, or `c_track`'s
    /// `"Matched"`/`"UnMatched"`/`"StackOnly"`.
    pub ival: Option<String>,
    pub line: u32,
    pub file: Option<String>,
}

/// A `trace { ... }` / `notrace { ... }` event-sequence assertion (`spin.y`'s
/// `events`). `notrace` negates the asserted event ordering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceDecl {
    pub notrace: bool,
    pub body: Sequence,
    /// Source line/file of the body's closing `}` — the terminal `@` state's line.
    pub end_line: u32,
    pub end_file: Option<String>,
}

/// An `ltl` property (`spin.y`'s `ltl`). The formula is captured as raw text (the
/// `spin-ltl` translator parses formula strings); the C renders it via
/// `ltl_to_string` for codegen, which is a later concern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LtlProp {
    pub name: Option<String>,
    pub formula: String,
    /// C's `ltl_body : error { $$ = NULL; }` (`Src/spin.y:208`) — the body did not
    /// parse, so bison error-recovered to the `error` alternative and `ltl_body`
    /// yielded NULL. `spin.y:202`'s guard is `if ($4) ltl_list(...)`, so a rejected
    /// body reaches neither `ltl_to_string` (no `ltl <name>: …` echo, `spin.y:1114`)
    /// nor `ltl_list` (no `_spin_nvr.tmp`, no never claim) — while `spin.y:203`'s
    /// `has_ltl = 1` still runs, so `pan.h` keeps `#define HAS_LTL 1`.
    ///
    /// The payload is `yyerror`'s `non_fatal("syntax error")` (`spin.y:1160` →
    /// `main.c:1232`), already carrying the `yychar`/`yytext` suffix, and it counts
    /// toward `nr_errs` — hence the process exit status. `None` = the body parsed.
    pub reject: Option<crate::Diagnostic>,
}

/// How much every rejected `ltl` body adds to C's `nr_errs` — one `non_fatal` each
/// ([`LtlProp::reject`], `spin.y:1160`), and `alldone(nr_errs)` (`main.c:1196`) makes
/// that the process exit status. Kept beside the AST rather than folded into
/// `Program.2` because C prints these INTERLEAVED with the `ltl` echoes, not with the
/// rest of the parse-time stream (see `spin_pangen::gentxt::ltl_echoes`).
pub fn ltl_reject_errs(prog: &Program) -> u32 {
    prog.0
        .iter()
        .filter(|u| matches!(u, Unit::Ltl(p) if p.reject.is_some()))
        .count() as u32
}

/// An `inline` macro definition (`spin.y`'s `ns`). The body is parsed as a
/// sequence here (the C raw-scans it for later textual expansion; for the AST we
/// keep it structured). Parameter substitution at call sites is deferred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineDef {
    pub name: String,
    pub params: Vec<String>,
    /// The body's RAW source text between its braces, captured verbatim (cpp `#`
    /// markers stripped) — never parsed at the definition, exactly as C's
    /// `prep_inline` stores it (spinlex.c:1183). It is re-lexed/parsed at each call
    /// site with the actual arguments textually spliced in for the formals, so an
    /// UNUSED inline whose body would not parse is still accepted (only warned), and
    /// a write to a non-lvalue actual surfaces as the real re-parse error.
    pub raw_body: String,
    /// C's `firstchar` (spinlex.c:1267): the body held only whitespace/markers, i.e.
    /// the "empty inline definition" warning fires. Carried so the parser can emit
    /// that diagnostic at the definition (M7.5d).
    pub empty: bool,
    /// Source line of the inline body's opening `{` (C's `dln`), the `#line` the body
    /// is re-lexed at. Textual expansion makes the synthetic non-atomic wrapper
    /// element carry this line.
    pub start_line: u32,
    pub start_file: Option<String>,
    /// Source line of the body's closing `}`. When the inline is spliced in, a
    /// trailing `do`/`if` join target's lookahead line is this brace (matching
    /// C's textual expansion), not the call site's continuation.
    pub end_line: u32,
    pub end_file: Option<String>,
}

/// An `mtype` value declaration: `mtype [: name] [=] { n0, n1, ... }`
/// (`spin.y`'s `vis TYPE asgn '{' nlst '}'` alternative of `one_decl`). `name`
/// is the optional typed-mtype subtype. The symbol-table effects (each name
/// becoming a `CONST` later) are part of identifier classification, deferred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mtype {
    pub name: Option<String>,
    pub names: Vec<String>,
    /// Source line of the list's FIRST name (C's `m->ln` — the head list node's line,
    /// which `setmtype` restores into `lineno` for the "name %s appears twice in mtype
    /// declaration" fatal, sym.c:412/442). `0` if the list is empty. Used only for that
    /// reject (B12).
    pub line: u32,
}

/// A `proctype` (or `D_proctype`) definition (`proc`, 129).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proctype {
    /// `None` = passive; `Some(n)` = `active [n]` (a bare `active` is `Some(1)`).
    pub active: Option<Box<Expr>>,
    /// Source line of the `active` keyword (C's `lineno` while reducing the `inst`
    /// production, spin.y:171-188), `0` when passive. Used to attribute the `active [NAME]`
    /// undeclared / non-const-initializer fatals to the clause's line (C5 / B6).
    pub active_line: u32,
    /// `true` for `D_proctype` (deterministic).
    pub deterministic: bool,
    pub name: String,
    /// Formal-parameter declarations (`( decl )`).
    pub params: Vec<Decl>,
    /// `priority N` (`Opt_priority`, spin.y:875-876). `None` = no clause.
    ///
    /// The distinction matters twice over: `has_priority++` fires on the clause's
    /// PRESENCE, and the auto-start weight is `$9 ? $9->val : 1` (spin.y:149), so a
    /// written `priority 0` is weight 0 (which `runnable` then rejects, sched.c:70)
    /// while an absent clause is weight 1. (B4)
    pub priority: Option<i64>,
    /// `provided ( expr )` enabler (`Opt_enabler`).
    pub provided: Option<Box<Expr>>,
    pub body: Sequence,
    /// Source line of the body's closing `}` — the terminal `@` state's line.
    pub end_line: u32,
    pub end_file: Option<String>,
}

/// The `init { ... }` process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitProc {
    /// `priority N` (`Opt_priority`, spin.y:875-876). `None` = no clause; the start
    /// weight is `$3 ? $3->val : 1` (spin.y:195). See [`Proctype::priority`]. (B4)
    pub priority: Option<i64>,
    pub body: Sequence,
    pub end_line: u32,
    pub end_file: Option<String>,
}

/// A `never { ... }` claim (`claim`). The parser always assigns a name (`optname`):
/// the given name, or `never_<nclaims>` synthesized for an anonymous claim — exactly
/// as `spin.y` does, so the name is never absent post-parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Never {
    pub name: String,
    pub body: Sequence,
    pub end_line: u32,
    pub end_file: Option<String>,
}

/// A `typedef NAME { fields }` user struct (`utype`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typedef {
    pub name: String,
    pub fields: Vec<Decl>,
}
