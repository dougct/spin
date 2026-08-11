//! ProMeLa parser — hand-written recursive descent + Pratt expressions
//! (architecture decision D2 in `plans/archive/spin-rust-migration-phase4.md`).
//!
//! The parser pulls tokens from [`spin_lexer::Lexer`] on demand so it can drive
//! the lexer ↔ parser feedback loop ("the lexer hack"):
//!
//! * **Automatic semicolon insertion.** A newline that follows a
//!   statement-ending token, while inside a sequence (`in_seq > 0`) and outside
//!   parentheses (`par_cnt == 0`), is turned into a synthetic `SEMI`
//!   ([`Parser::follows_token`] mirrors Spin's `specials[]`; the `} unless` pair
//!   is exempt). `par_cnt` is maintained as `(`/`)` are consumed and `in_seq` is
//!   raised while parsing a sequence (see `stmt::sequence`).
//!
//! Identifier classification (`NAME` → `UNAME`/`PNAME`/`INAME`/mtype-`CONST`) is
//! the other half of the loop. The two halves are not independent: C classifies in
//! the LEXER, so the token `specials[]` is tested against is the CLASSIFIED one, and
//! a `typedef`/`proctype`/`inline` name implies no semicolon — which is why
//! [`Parser::follows_token`] is a method and reads the parser's tables.

#![allow(dead_code)]

mod decl;
mod diag;
mod expr;
mod inline;
mod stmt;
mod unit;

#[cfg(test)]
mod tests;

pub use decl::parse_decl;
pub use stmt::{parse_body, parse_stmt};
pub use unit::{
    parse_claim_reparse, parse_program, parse_program_with_origin,
    parse_program_with_origin_seeded, parse_unit,
};

use std::collections::{HashMap, HashSet, VecDeque};

use spin_ast::{Expr, InlineDef, MtypeTable, VarRef};
use spin_lexer::{Lexer, Tok, Token};

/// How a declared name should be classified when later referenced — the
/// symbol-table half of `check_name` (`spinlex.c`). Populated as declarations are
/// parsed (one pass, so a name is classified by what precedes it).
///
/// The variants are in `check_name`'s TEST order, which is therefore also their
/// PRIORITY: C asks `ismtype` (`spinlex.c:1837-1842`, → `CONST`), then `isutype`
/// (`:1894`, → `UNAME`), `isproctype` (`:1896`, → `PNAME`), `iseqname` (`:1898`,
/// → `INAME`), returning on the first hit. Those four read four INDEPENDENT lists —
/// `Mtypes` (`sym.c:480-493`), `Unames` and `Pnames` (`structs.c:23-24`) and
/// `seqnames` (`spinlex.c:202`) — and no declaration ever removes a name from a list
/// it is already in. So a name that lands in several resolves to the earliest-tested
/// one *whatever order it was declared in*, which is why the derived `Ord` is
/// load-bearing: [`Parser::declare`] keeps the MINIMUM.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum NameKind {
    /// An `mtype` value → a constant.
    Mtype,
    /// A `typedef` name → `UNAME` (a user type).
    Typedef,
    /// A `proctype` name → `PNAME` (for remote references).
    Proctype,
    /// An `inline` name → `INAME` (for inline calls).
    Inline,
}

/// Parse a single ProMeLa expression from source text. The port's own entry point,
/// with no C counterpart; it parses a `full_expr`
/// (`spin.y:879`) because a standalone expression is a complete phrase only in the six
/// positions where C admits one, and every one of those is a `full_expr`.
pub fn parse_expr(src: &str) -> Result<Expr, String> {
    let mut p = Parser::new(src);
    let e = p.full_expr()?;
    p.finish()?;
    Ok(e)
}

/// Parse an `ltl { }` formula body into an [`Ltl`] tree (for the `ltl <name>:`
/// echo). The lexer runs in `ltl_mode` so `[]`/`<>`/`U`/`->` lex as temporal
/// operators.
pub fn parse_ltl(src: &str) -> Result<spin_ast::Ltl, String> {
    parse_ltl_seeded(src, &[])
}

/// Like [`parse_ltl`], but pre-classifies `proctypes` as proctype names so a remote
/// variable reference `P[i]:v` inside the formula is recognized (spin.y `rem_var`,
/// main.c:1444). C parses `ltl {}` bodies with the full program symbol table; the
/// generator threads the model's proctype names in here for the same effect (an
/// unseeded `P:v` would parse the `:` as a ternary else-branch and fail).
pub fn parse_ltl_seeded(src: &str, proctypes: &[String]) -> Result<spin_ast::Ltl, String> {
    Ok(parse_ltl_seeded_full(src, proctypes)?.tree)
}

/// A parsed `ltl { }` body, plus the bookkeeping a *feature-counting* pass needs that
/// the finished tree cannot supply.
#[derive(Clone, Debug)]
pub struct LtlParse {
    /// The formula tree, `->`/`W` expanded exactly as `spin.y:885-890` expands them.
    pub tree: spin_ast::Ltl,
    /// Every subtree the `W` rewrite COPIED, one entry per `W` reduced.
    ///
    /// `spin.y:885-887` is the only production in the grammar that puts one subtree in
    /// two places: `$$ = nn(ZN, ALWAYS, $1, ZN); $$ = nn(ZN, OR, $$, nn(ZN, UNTIL, $1,
    /// $3));` — the same `Lextok *` is attached twice. C's parse-time counters have all
    /// fired before that reduction runs (the lexer bumps `has_last`/`_priority` per
    /// TOKEN, spinlex.c:1846/1849; the grammar bumps `has_np`/`has_pcvalue`/`has_enabled`
    /// per REDUCTION, spin.y:861/864/841; `nn()` bumps `Etimeouts` per node CREATION,
    /// main.c:1362; `rem_lab`/`rem_var` fire per reduction, main.c:1423/1447), so the
    /// alias re-fires nothing and C's counts stay per *source occurrence*.
    ///
    /// The port's [`spin_ast::Ltl`] is owned, so the alias has to be a `clone`, and a
    /// walk over the finished tree sees the left operand of every `W` twice. Subtracting
    /// these subtrees' counts restores the source-occurrence count exactly — including
    /// for nested `W`s, because an outer alias is recorded AFTER the inner rewrite and so
    /// carries the inner duplication with it.
    ///
    /// Only `W` needs this. Verified against the oracle: `->`, `<->`, `U` and `V` reuse
    /// each operand once (`spin.y:883-891`), and a `W` in the RIGHT operand is not
    /// duplicated either.
    pub weak_aliases: Vec<spin_ast::Ltl>,
}

/// [`parse_ltl_seeded`] plus the `W`-rewrite bookkeeping — see [`LtlParse`]. Shares the
/// one memoized parse, so asking for the aliases costs no extra lexical scan (which
/// would duplicate the scan's stderr side effects; see the note below).
pub fn parse_ltl_seeded_full(src: &str, proctypes: &[String]) -> Result<LtlParse, String> {
    // MEMOIZED, and that is load-bearing rather than an optimization. C scans an `ltl {…}`
    // body ONCE, from `lex()`, so every side effect of scanning it happens once — including
    // the `strtol` out-of-range warning (`spinlex.c:1578-1585`), which goes straight to
    // stderr as the token is read. The port instead raw-captures the body at parse time
    // (`Parser::ltl_unit` -> `scan_braced_body`, mirroring C's deferral of ltl bodies to
    // `_spin_nvr.tmp`, spinlex.c:1398) and re-parses that text at every downstream use —
    // `hidden_globals` x4, `facts`, `render_formula`, `emit_tables`, `ltl_echo_prefix`.
    // That was 8 re-parses for `spin -a`, hence 8 copies of a warning the oracle prints
    // once. Parsing once and handing back a clone restores C's single scan.
    //
    // The key includes `proctypes` because it seeds the name table, so the same text can
    // legitimately parse differently in two models — which matters in a test process that
    // runs many.
    /// `(formula text, seeded proctype names)` -> the parse result.
    type LtlMemo = HashMap<(String, Vec<String>), Result<LtlParse, String>>;
    thread_local! {
        static MEMO: std::cell::RefCell<LtlMemo> = std::cell::RefCell::new(HashMap::new());
    }
    let key = (src.to_string(), proctypes.to_vec());
    if let Some(hit) = MEMO.with(|m| m.borrow().get(&key).cloned()) {
        return hit;
    }
    let out = parse_ltl_seeded_uncached(src, proctypes);
    MEMO.with(|m| m.borrow_mut().insert(key, out.clone()));
    out
}

/// Check an `ltl {…}` body against C's `ltl_body : '{' full_expr OS '}'` production
/// (`Src/spin.y:207`) and, when it does not parse, build the diagnostic `yyerror`
/// prints for it.
///
/// `body` is the RAW body text with its closing `}` put back on — that brace is C's
/// last `ltl_body` token, so it is the `yychar` a truncated formula errors on
/// (`ltl q { [] }` → `saw ''}' = 125'`). `origin_line`/`file` place the text where C
/// lexes it: the lexer DEFERS every `ltl` block to end of input (`put_deferred`,
/// spinlex.c:1399) and replays it there, so the body's lines continue from the lineno
/// the main scan reached at EOF. The port's lexer defers identically, so the caller
/// just passes its own position after the opening `{`.
///
/// `Some(d)` is `spin.y:208`'s `ltl_body : error { $$ = NULL; }` case: a
/// `non_fatal("syntax error")` (`spin.y:1160`) at the offending token, with
/// `main.c:1244-1255`'s `\tsaw '<explain(yychar)>'[ near '<yytext>']` suffix. It
/// counts toward `nr_errs`, so it carries the exit status — but C's parse CONTINUES
/// (the `error` alternative reduces and `spin.y:203` still runs `has_ltl = 1`), which
/// is why the oracle still writes all six `pan.*` for a model whose only fault is an
/// unparsable formula.
///
/// The scan is muted ([`spin_lexer::Lexer::mute_scan_warnings`]): C lexes an ltl body
/// once, and the port's own single scan of it is the memoized
/// [`parse_ltl_seeded_full`] that every renderer shares.
pub fn ltl_body_reject(
    body: &str,
    origin_line: u32,
    file: Option<String>,
    proctypes: &[String],
) -> Option<spin_ast::Diagnostic> {
    let mut p = Parser::with_origin(body, origin_line, file);
    p.lx.ltl_mode = true;
    p.lx.mute_scan_warnings();
    for name in proctypes {
        p.declare(name, NameKind::Proctype);
    }
    let ok = p.ltl_full_expr().is_ok()
        // `OS : /* empty */ | semi` and `semi : SEMI | ARROW` (spin.y:766-772) — one
        // optional separator. A RUN of them still parses: `yylex`'s separator lookahead
        // (spinlex.c:1945-1961) drops a SEMI whose follower is another `;`, so
        // `ltl q { p ;;; }` reaches the parser as a single one (measured — the oracle
        // accepts it). That collapsing is the lexer's, so one `bump` is right here.
        && {
            if matches!(p.peek(), Tok::Semi | Tok::Arrow) {
                p.bump();
            }
            *p.peek() == Tok::Char('}')
        }
        && {
            p.bump();
            p.finish().is_ok()
        };
    if ok {
        return None;
    }
    // C's `non_fatal` reports the LEXER's position and the parser's LOOKAHEAD
    // (main.c:1236/1245). The recursive-descent parse stops ON the offending token, so
    // `peek` is that `yychar` and `peek_at_text(0)` its raw `yytext` spelling.
    let line = p.peek_line();
    let file = p.peek_file();
    let yychar = p.peek().clone();
    let yytext = p.peek_at_text(0);
    Some(spin_ast::Diagnostic::NonFatal {
        line,
        file,
        msg: format!("syntax error{}", crate::diag::nn_suffix(&yychar, &yytext)),
        counts: true,
    })
}

fn parse_ltl_seeded_uncached(src: &str, proctypes: &[String]) -> Result<LtlParse, String> {
    let mut p = Parser::new(src);
    p.lx.ltl_mode = true;
    for name in proctypes {
        p.declare(name, NameKind::Proctype);
    }
    let f = p.ltl_full_expr()?;
    p.finish()?;
    Ok(LtlParse {
        tree: f,
        weak_aliases: p.weak_aliases,
    })
}

/// A pull-based token cursor over the lexer, with a small lookahead buffer.
struct Parser {
    lx: Lexer,
    /// Lookahead buffer, lazily filled by [`Parser::ensure`].
    buf: VecDeque<Token>,
    /// The most recently consumed token (drives `follows_token` for ASI).
    last: Tok,
    /// Open-parenthesis depth (`(`..`)`); ASI is suppressed while `> 0`.
    par_cnt: i32,
    /// Sequence-nesting depth; ASI is active while `> 0`.
    in_seq: i32,
    /// First lexer error encountered (surfaced by [`Parser::finish`]).
    lex_err: Option<String>,
    /// Identifier classification table (the lexer-hack's symbol-table half).
    syms: HashMap<String, NameKind>,
    /// Number of `never`/claim units seen so far (`spin.y`'s `nclaims`). Read by
    /// an anonymous claim to synthesize its `never_<n>` name, then incremented —
    /// for every claim, named or not.
    nclaims: u32,
    /// The C `nn` origin line of the most-recently-parsed expression — the line C's
    /// `nn(s, t, ll, rl)` (main.c:1344-1356) would stamp: the first non-null of
    /// `s`/`rl`/`ll`. A bare-expression guard (`c`) and `assert` take this line
    /// (`nn(ZN, t, expr, ZN)`, spin.y:685/712), not the statement's start. Set by the
    /// expression parser at each leaf/head; binary inherits its right operand (rl),
    /// prefix/paren/ternary/`enabled`-family their operand (ll).
    nn_line: u32,
    /// The [`Self::nn_line`] of the ARRAY INDEX the most recent [`Self::cmpnd_raw`]
    /// parsed (`None` when that varref had none). C keeps the index as `Lextok->lft` of
    /// the varref node and `rem_var` reads it back as the `b` of `nn(ZN, '?', b, ZN)`
    /// (main.c:1451), whose `ln` the `'p'` node then inherits — so the port has to carry
    /// the index's own `nn` line out of the varref parse to reproduce it.
    vr_index_nn_line: Option<u32>,
    /// C's lexer block-scope counter (`scope_seq`/`scope_level`, spinlex.c:54/1708):
    /// each `{` does `scope_seq[scope_level++]++`, each `}` does `scope_level--`.
    /// Monotonic per level across the whole file (never reset). Tracked as tokens are
    /// consumed (in [`Parser::bump`]) so it matches C's lex-time counting; read by
    /// [`Parser::cur_scope`] to name for-in-channel temps.
    scope_seq: Vec<i32>,
    scope_level: usize,
    /// Block-scope symbol frames for `disambiguate` (sym.c:50): one map per open `{`
    /// (pushed/popped in [`Parser::bump`]), recording each nested-block declaration's
    /// original→mangled (`_seq_..._name`) name so later references in the same or an
    /// inner scope resolve to the mangled name. Only NESTED declarations (at
    /// `scope_level` above 1) are recorded; top-level proctype locals and globals stay
    /// unmangled, so a reference to them falls through unchanged. Empty unless a model
    /// declares a variable inside a `{}`/atomic/d_step block (no corpus model does).
    scope_frames: Vec<std::collections::HashMap<String, String>>,
    /// `prep_inline`'s running `c_code` counter (spinlex.c:1188, `static int c_code
    /// = 1`): every `c_code`/`c_decl`/`c_expr` block (global fragment, statement, or
    /// expression) is named `c_code<N>` in parse order, from a single shared
    /// counter. Read by [`Parser::next_c_code_name`].
    c_code_count: u32,
    /// Parse-time diagnostics (`spin -a` stdout warnings/errors, M7.5d), recorded in
    /// source order as each offending construct reduces, then moved onto `Program.2`
    /// by [`Parser::program`]. Empty on every corpus/valid model.
    diags: Vec<spin_ast::Diagnostic>,
    /// C's `has_xu` (spin.y, `XU vref_lst`): an `xr`/`xs` assertion has been seen. Read
    /// by the `else`+i/o check to pick `fatal` over `non_fatal` (flow.c:429).
    pub(crate) has_xu: bool,
    /// Active inline-actual token-text capture (C's `IArg_cont`, spinlex.c:1965-2017).
    /// Set by [`Self::begin_iarg`] around an inline call's arg list; each consumed
    /// token's C-style spelling is accumulated in [`Self::bump`]. `None` = not
    /// capturing (the normal state). This raw token text is the formal→actual splice
    /// (`inline_call`), reproducing C's `anms[j] = IArg_cont[j]` (spinlex.c:1094).
    iarg: Option<IargCapture>,
    /// Inline definitions parsed SO FAR (name → def), for the parse-time inline-call
    /// reduce (C's `find_inline` at `pickup_inline`). Populated by `inline_def` as each
    /// definition parses, so a call sees only inlines declared before it — C's
    /// declaration-order `INAME` classification (a forward call finds nothing).
    inline_defs: HashMap<String, InlineDef>,
    /// Mtype value table built incrementally as `mtype = {…}` decls parse. An mtype
    /// name's value is stable once its group is added (later groups only append), so at
    /// an inline call this yields the same value `MtypeTable::from_program` would for any
    /// actual declared before the call — used by the [`Self::bump`] IArg capture to render
    /// an mtype actual by its decimal value (C's CONST `%d` rule, spinlex.c:1987).
    mtypes: MtypeTable,
    /// Variables read in an inline call's actual arguments (C `trapwonly`, main.c:1306):
    /// accessed at the call site so NOT auto-hidden (finding-017). Collected at each
    /// call; moved onto `Program.1` by [`crate::unit`]'s `parse_program`.
    inline_reads: HashSet<String>,
    /// Actual-argument expressions of every inline CALL, tagged with the enclosing body
    /// context ([`Self::cur_ctx`]), retained for the call-site accounting C does at parse
    /// time (W20, M6): `enabled`/`get_priority`/`_priority`/`_last`/remote in an actual
    /// counts ONCE per call regardless of body use, and a remote ref marks the label +
    /// interns `_p` in the caller's context. Moved onto `Program.3` by `parse_program`.
    inline_actuals: Vec<(String, Vec<Expr>)>,
    /// The body-bearing unit currently being parsed (proctype name / `:init:` / never /
    /// trace), used to tag each inline call's actuals with its caller (W20 per-caller
    /// remote effects). `None` at top level (an inline call can only occur inside a body).
    cur_ctx: Option<String>,
    /// Set by `inline_call` to the just-expanded inline's DEFINITION line/file (C's
    /// `dln`/`dfn`). Read+cleared by `step()` / the labelled-call path to stamp the
    /// wrapper element's `line`/`file` at the def while its `head_*` stay the call site
    /// (finding-005#2). `None` except immediately after an inline-call reduce.
    inline_wrapper_loc: Option<(u32, Option<String>)>,
    /// C's `labtab` (flow.c:634) as label declarations are reduced — for the
    /// `label X redeclared` non_fatal (W23, `set_lab` flow.c:614). One entry per
    /// labeled statement, keyed by name + context + inline instance + block scope.
    label_decls: Vec<LabelDecl>,
    /// C's `initialization_ok` (flow.c:20), tracked HERE and not post-parse because the
    /// diagnostic it guards is a grammar action: `ivar : vardcl ASGN expr` writes its
    /// array-placement warning to STDERR the moment the declaration reduces
    /// (spin.y:474-479), interleaved with the lexer's own stderr warnings. Its
    /// lifecycle is C's exactly:
    ///   * `1` at start-up — a GLOBAL declaration is always init-ok (flow.c:20);
    ///   * `open_seq(top)` sets `1` for a proctype/init/never/trace body and `0` for
    ///     every nested sequence (flow.c:44-49) — see `top_body_pending`;
    ///   * `stmnt` sets `0`, for BOTH its alternatives (spin.y:572-573);
    ///   * `close_seq(0)` — the end of a `body`, and only that (spin.y:354) — restores
    ///     `1`, which is what makes a global declared AFTER a proctype init-ok again.
    ///
    /// `spin_ast::parsewarn` models the same flag post-parse for the STDOUT sibling at
    /// spin.y:487 (`place initialized chan decl …`); that one is a `non_fatal` collected
    /// into the ordered diagnostic stream, so it does not need to fire mid-parse. Folding
    /// the two models into one is a follow-up. (B34)
    init_ok: bool,
    /// Armed by a unit parser immediately before its `body`, and consumed by the next
    /// `sequence` — C's `open_seq(top)` parameter (flow.c:44).
    top_body_pending: bool,
    /// C's `is_inline()` (spinlex.c:353): the id of the inline definition whose body
    /// is currently being re-lexed, or 0 in a proctype/init/claim body. Set by
    /// [`Self::inline_call`] around the body parse; part of a label's redeclare key so
    /// a label in an inline body never collides with the caller's or another inline's.
    cur_uiid: u32,
    /// Per-inline-definition id (C's `uiid`, spinlex.c:231 `cnt+1`), assigned in
    /// declaration order as each `inline` is parsed. The value is used only for
    /// equality partitioning of labels, so a per-def-unique 1-based id is faithful.
    inline_uiids: HashMap<String, u32>,
    /// C's `Inline_stub[Inlining]->rval` (spinlex.c:301): the l-value target of the
    /// inline call currently being expanded — `Some((x, line, file))` for `x = f(...)`
    /// (the `varref ASGN INAME` rule, spin.y:745), `None` for a plain call `f(...)`. One
    /// entry per active (possibly nested) inline call, pushed/popped by
    /// [`Self::inline_call`]. A `return e` inside the body reads the top: `Some` rewrites
    /// it to `x = e` (`return_statement`, spinlex.c:298); `None`/empty is `return outside
    /// inline` (A3). The `line`/`file` are the CALL SITE's (where `x` was parsed) — C's
    /// `nn(h, ASGN, h, n)` stamps the assign with `h`'s (the target's) origin, not the
    /// re-lexed body's def line — surfaced via [`Self::pending_return_loc`].
    inline_rval: Vec<Option<(VarRef, u32, Option<String>)>>,
    /// Call-site `(line, file)` to stamp on the assignment a `return e` was just rewritten
    /// into (set in [`Self::stmt`]'s `Return` arm, consumed by [`Self::step`]). Mirrors C's
    /// `nn(h, ASGN, …)` taking the r-value target's line, not the body-relex line.
    pending_return_loc: Option<(u32, Option<String>)>,
    /// Body contexts (proctype/`:init:`/never/trace) in which a `return e` was rewritten to
    /// an assignment (C's `lookup("rv_")`, spinlex.c:304, which registers a type-0 `rv_`
    /// local there). Moved onto `Program.4` by `parse_program`; the generator's `k` gate
    /// counts it so such a proctype gets the empty `#ifdef VAR_RANGES` block (A3).
    return_inline_ctxs: HashSet<String>,
    /// C's `all_names` (sym.c:19) for `spin -d`: every declared symbol in creation
    /// order with its ORIGINAL name + `{scope}` (E5-d). Moved onto `Program.5` by
    /// `parse_program`. Purely additive — never affects the AST or any other output.
    dump_syms: Vec<spin_ast::DumpSym>,
    /// The process context (`context`, spin.y) for the `-d` dump, set BEFORE a
    /// proctype's parameter list (unlike [`Self::cur_ctx`], set before the body) so a
    /// param records `<proctype>` — matching C's `context` timing. `None` at top level.
    dump_ctx: Option<String>,
    /// The typedef currently being parsed (`owner`, structs.c:21): a field it declares
    /// records `<:struct-field:>` with this owner. `None` outside a `typedef` body.
    dump_owner: Option<String>,
    /// `Some(running-count)` while parsing a proctype's parameter list: each param var
    /// gets the next 1-based position (C's `formdump` `Nid = -pos`, sched.c:181). `None`
    /// for a body local / global / struct field (`param_pos == 0`).
    dump_param: Option<i32>,
    /// Whether C's global `context` (Symbol*) is set — the `if (context)` guard in
    /// `set_cur_scope` (spinlex.c:1326): TRUE inside a proctype/init body (so a body local
    /// / label gets the `_<seq>_` path), FALSE elsewhere (global / struct field / mtype ->
    /// `_`). C sets `context` in the proctype/init mid-action BEFORE the body `{`, but for a
    /// `never`/claim it runs AFTER the `optname` lookahead has already lexed the body `{`
    /// with `context` still NULL — so a source never's top-level names get `_`. The
    /// `_spin_nvr.tmp` re-read of an ltl-generated claim DOES have `context` set at the body
    /// brace, so [`Self::claim_reparse`] flips this on for that re-parse.
    dump_ctx_active: bool,
    /// True only while re-parsing `lower_ltl`'s `_spin_nvr.tmp` claim text: the ltl-derived
    /// claim's body brace sees `context` set (its labels get `_<seq>_`, unlike a source
    /// never). Off for the normal parse.
    claim_reparse: bool,
    /// Per-`one_decl` scratch: each `vardcl` pushes its ORIGINAL name + creation-time
    /// `{scope}` + context/owner/param here (the scope must be captured at the name, not
    /// at decl end — a chan initializer's `{…}` bumps the counter mid-decl); `one_decl`
    /// drains it, pairs each with its type/init, and appends [`spin_ast::DumpSym`]s.
    pending_dump: Vec<PendingDump>,
    /// C's `Symbol.ini` (`spin.h`), reduced to the one field the `vardcl : NAME '[' NAME ']'`
    /// exception reads: `ini->val` (`spin.y:526-528`). Absent or `None` is C's NULL `ini`
    /// pointer — an unmatched name (for which `lookup` mints a fresh zeroed `Symbol`), or
    /// the non-array scalar C clears at `spin.y:484`; `Some(v)` is an `ini` Lextok whose
    /// `val` is `v`. mtype CONSTANTS are deliberately absent: `check_name` hands them to
    /// the parser as `CONST` (`spinlex.c:1837-1842`), so they can never reach the
    /// `NAME '[' NAME ']'` production. Keyed and resolved by [`Parser::sym_ini_lookup`].
    sym_ini: HashMap<SymKey, Option<i64>>,
    /// Every subtree the `W` rewrite had to COPY — see [`LtlParse::weak_aliases`].
    weak_aliases: Vec<spin_ast::Ltl>,
}

/// A `sym_ini` key: C's three symbol-identity fields, in the order `lookup` tests them
/// (`sym.c:113-141`) — `context` (the enclosing proctype, NULL for a global), `owner`
/// (the enclosing `typedef`, NULL outside one) and the name. Block scope (`bscp` vs
/// `CurScope`) is already folded into the name by `declare_scoped`/`resolve_scoped`,
/// the port's `disambiguate` (`sym.c:50`).
type SymKey = (Option<String>, Option<String>, String);

/// One `vardcl` captured for the `-d` dump before its type is known (see
/// [`Parser::pending_dump`]).
pub(crate) struct PendingDump {
    pub name: String,
    pub bscp: String,
    pub context: Option<String>,
    pub owner: Option<String>,
    pub param_pos: i32,
}

/// One label declaration reduced at parse time — C's `labtab` entry (flow.c:628).
/// `scope` is C's block-scope string (`CurScope`, [`Parser::cur_scope`]); the
/// redeclare check treats an earlier same-name label as visible when its `scope` is a
/// string prefix of the new label's (C reuses the in-scope symbol, so its exact-`bscp`
/// `strcmp` at flow.c:617 behaves as ancestor-or-equal visibility). W23.
struct LabelDecl {
    name: String,
    scope: String,
    ctx: String,
    uiid: u32,
}

/// Accumulator for [`Parser::begin_iarg`] — C's `IArg_cont[]` + `IArg_nst` (spinlex.c:
/// 1965). `slots` holds one raw-token-text string per actual (comma-split at any depth,
/// reproducing C's *unconditional* `,` split, spinlex.c:1968); `nest` tracks paren
/// depth so the outermost call parens are dropped and inner parens kept (spinlex.c:
/// 1970-1981). Constants render decimal like C's `%d` (a char literal also renders
/// decimal here — AST-equivalent to C's `'%c'`: both re-lex to the same CONST, so the
/// rendered pan.* bytes match; the raw-text-scan difference is observationally inert).
#[derive(Default)]
struct IargCapture {
    slots: Vec<String>,
    nest: i32,
}

/// A consumed token's C `IArg_cont` spelling (spinlex.c:1983-2016): a NAME's text, a
/// CONST's decimal value, or an operator's fixed spelling. `(`/`)`/`,` are handled by
/// the nesting state machine in [`Parser::bump`], not here.
fn tok_iarg_text(t: &Tok) -> String {
    match t {
        Tok::Const(v) => v.to_string(),
        Tok::Name(w) => w.clone(),
        Tok::Str(s) => format!("\"{s}\""),
        // named multi-char operators (spinlex.c:1994-2013)
        Tok::Arrow => "->".into(),
        Tok::Sep => "::".into(),
        Tok::Semi => ";".into(),
        Tok::Decr => "--".into(),
        Tok::Incr => "++".into(),
        Tok::Lshift => "<<".into(),
        Tok::Rshift => ">>".into(),
        Tok::Le => "<=".into(),
        Tok::Lt => "<".into(),
        Tok::Ge => ">=".into(),
        Tok::Gt => ">".into(),
        Tok::Eq => "==".into(),
        Tok::Asgn => "=".into(),
        Tok::Ne => "!=".into(),
        Tok::RRcv => "??".into(),
        Tok::Rcv => "?".into(),
        Tok::OSnd => "!!".into(),
        Tok::Snd => "!".into(),
        Tok::And => "&&".into(),
        Tok::Or => "||".into(),
        Tok::DotDot => "..".into(),
        // expression-reachable keywords (yytext retains the keyword spelling in C's
        // `else` fall-through, spinlex.c:1991)
        Tok::Enabled => "enabled".into(),
        Tok::Len => "len".into(),
        Tok::Run => "run".into(),
        Tok::GetP => "get_priority".into(),
        Tok::PcVal => "pc_value".into(),
        Tok::Timeout => "timeout".into(),
        Tok::Nonprogress => "np_".into(),
        Tok::Full => "full".into(),
        Tok::Nfull => "nfull".into(),
        Tok::Empty => "empty".into(),
        Tok::Nempty => "nempty".into(),
        Tok::Eval => "eval".into(),
        // single-char operators/punctuation (`[ ] . : ~ ^ & | + - * / % @ { }`), C's
        // raw char code. `( ) ,` never reach here (handled in `bump`).
        Tok::Char(c) => c.to_string(),
        // Not reachable inside a valid inline actual expression (the arg parse would
        // have errored first); a visibly-wrong fallback so any surprise fails loudly.
        other => format!("{other:?}"),
    }
}

impl Parser {
    fn new(src: &str) -> Self {
        Self::with_lexer(Lexer::new(src))
    }

    /// A parser whose lexer starts at an explicit line/file — for re-parsing a
    /// generated file the way C does (`lineno = N; Fname = file`).
    fn with_origin(src: &str, line: u32, file: Option<String>) -> Self {
        Self::with_lexer(Lexer::with_origin(src, line, file))
    }

    fn with_lexer(lx: Lexer) -> Self {
        Parser {
            lx,
            buf: VecDeque::new(),
            last: Tok::Eof,
            par_cnt: 0,
            in_seq: 0,
            lex_err: None,
            syms: HashMap::new(),
            nclaims: 0,
            nn_line: 0,
            vr_index_nn_line: None,
            scope_seq: Vec::new(),
            scope_level: 0,
            scope_frames: Vec::new(),
            c_code_count: 1,
            diags: Vec::new(),
            has_xu: false,
            iarg: None,
            inline_defs: HashMap::new(),
            mtypes: MtypeTable::default(),
            inline_reads: HashSet::new(),
            inline_actuals: Vec::new(),
            cur_ctx: None,
            inline_wrapper_loc: None,
            label_decls: Vec::new(),
            init_ok: true,
            top_body_pending: false,
            cur_uiid: 0,
            inline_uiids: HashMap::new(),
            inline_rval: Vec::new(),
            pending_return_loc: None,
            return_inline_ctxs: HashSet::new(),
            dump_syms: Vec::new(),
            dump_ctx: None,
            dump_owner: None,
            dump_param: None,
            dump_ctx_active: false,
            claim_reparse: false,
            pending_dump: Vec::new(),
            sym_ini: HashMap::new(),
            weak_aliases: Vec::new(),
        }
    }

    /// Begin capturing inline-actual token text (C sets `IArgs` at the INAME before the
    /// arg list, spinlex.c:1965 / spin.y:738). Call BEFORE consuming the call's `(` so
    /// the outer paren is seen as the nesting-0 opener (and dropped). Each token
    /// consumed by [`Self::bump`] until [`Self::end_iarg`] is accumulated.
    fn begin_iarg(&mut self) {
        self.iarg = Some(IargCapture {
            slots: vec![String::new()],
            nest: 0,
        });
    }

    /// End the capture (C clears `IArgs` after the arg list, spin.y:741) and return one
    /// raw-token-text string per actual — C's `IArg_cont[0..=IArgno]`. For a no-arg call
    /// `f()` this is a single empty slot (unused: the arity/subst zip against the def's
    /// formals ignores it).
    fn end_iarg(&mut self) -> Vec<String> {
        self.iarg.take().map(|c| c.slots).unwrap_or_default()
    }

    /// `prep_inline`'s `sprintf(s->name, "c_code%d", c_code++)` (spinlex.c:1200):
    /// the next `c_code<N>` name, in parse order, from the shared counter.
    fn next_c_code_name(&mut self) -> String {
        let n = self.c_code_count;
        self.c_code_count += 1;
        format!("c_code{n}")
    }

    /// `disambiguate` (sym.c:60-81) at declaration time: a variable declared in a NESTED
    /// block (scope_level > 1 — inside a `{}`/atomic/d_step within a proctype body, whose
    /// own top-level is level 1) is renamed `<cur_scope><name>` (`_seq0_seq1_..._name`).
    /// The original→mangled mapping is recorded in the innermost scope frame so later
    /// references resolve ([`Parser::resolve_scoped`]). A top-level local (level 1) or a
    /// global (level 0) is returned unchanged and not recorded.
    fn declare_scoped(&mut self, name: String) -> String {
        if self.scope_level <= 1 {
            return name;
        }
        let mangled = format!("{}{name}", self.cur_scope());
        if let Some(frame) = self.scope_frames.last_mut() {
            frame.insert(name, mangled.clone());
        }
        mangled
    }

    /// Resolve a reference's base name against the open block-scope frames (innermost
    /// first): a name declared in an enclosing nested block resolves to its mangled name;
    /// anything else (global, top-level local, field) is returned unchanged.
    fn resolve_scoped(&self, name: &str) -> String {
        for frame in self.scope_frames.iter().rev() {
            if let Some(m) = frame.get(name) {
                return m.clone();
            }
        }
        name.to_string()
    }

    /// C's `set_cur_scope` (spinlex.c:1319): `_` followed by `scope_seq[i]_` for each
    /// active level. Callers use it only inside a proctype body (C guards on `context`),
    /// which is where every for-in temp is created, so the guard is implicit here.
    fn cur_scope(&self) -> String {
        let mut s = String::from("_");
        for i in 0..self.scope_level {
            s.push_str(&self.scope_seq.get(i).copied().unwrap_or(0).to_string());
            s.push('_');
        }
        s
    }

    /// C's `set_lab` (flow.c:607): record a label and, if a same-name label in the same
    /// context + inline instance is still IN SCOPE (its scope is a prefix of `scope`),
    /// emit the `label X redeclared` non_fatal (flow.c:619). Called AFTER the labeled
    /// statement is parsed, so [`Self::peek`] is the parser lookahead C's `non_fatal`
    /// reads for the `saw`/`near` suffix (same model as the else+i/o diagnostic). W23.
    fn note_label_decl(&mut self, name: &str, scope: String) {
        let ctx = self.cur_ctx.clone().unwrap_or_default();
        let uiid = self.cur_uiid;
        // C's `set_lab` `break`s at the first match, so at most one diagnostic per decl.
        let redeclared = self.label_decls.iter().any(|d| {
            d.name == name && d.ctx == ctx && d.uiid == uiid && scope.starts_with(&d.scope)
        });
        if redeclared {
            // `set_lab` runs from `add_seq` (flow.c:600), so C's `yychar` is the parser
            // lookahead at that per-step reduction, and `lineno`/`yytext` the lexer state
            // that goes with it. [`Parser::delivered_sep`] has already stamped a delivered
            // separator with the state C holds while it is the lookahead, so the whole
            // diagnostic reads off the SAME buffered token — no `peek_at(1)`.
            //
            // A trailing separator before the block's `}` never reaches here as a SEMI:
            // the lookahead collapses it into the `}` (`spinlex.c:1955-1960`), which is
            // why the OS of `'{' sequence OS '}'` (spin.y:353) reports `saw ''}' = 125'`.
            // `Tok::Semi` renders as ` statement separator`; `Tok::Arrow` as `saw '->'`
            // (via `explain`).
            let yychar = self.peek().clone();
            let (yytext, line, file) = (self.peek_at_text(0), self.peek_line(), self.peek_file());
            let suffix = crate::diag::nn_suffix(&yychar, &yytext);
            self.diags.push(spin_ast::Diagnostic::NonFatal {
                line,
                file,
                msg: format!("label {name} redeclared{suffix}"),
                counts: true,
            });
        }
        self.label_decls.push(LabelDecl {
            name: name.to_string(),
            scope,
            ctx,
            uiid,
        });
    }

    /// Record a declared name's classification, keeping the highest-priority one the
    /// name has acquired — see [`NameKind`] for why priority, and not recency, is the
    /// rule.
    ///
    /// This map flattens four lists C keeps separate, and an `insert` here modelled a
    /// list that does not exist: it let a later declaration ERASE an earlier one.
    /// `typedef T { byte a }; inline T() { skip }` then classified `T` as an `INAME`,
    /// where `check_name` still answers `UNAME` because `def_inline` (`spinlex.c:232-233`)
    /// only appends to `seqnames` and leaves `Unames` alone. Measured on the model
    /// `typedef T { byte a }; inline T() { skip }; active proctype P() { T s; s.a = 1 }`,
    /// which has no newline for the implied-semicolon rule to act on: with the
    /// overwrite the port lost the declaration entirely and answered
    /// `spin: expected '}', found Name("s")`.
    fn declare(&mut self, name: &str, kind: NameKind) {
        let slot = self.syms.entry(name.to_string()).or_insert(kind);
        *slot = (*slot).min(kind);
    }

    /// Whether `name` was declared with the given classification.
    fn is_kind(&self, name: &str, kind: NameKind) -> bool {
        self.syms.get(name) == Some(&kind)
    }

    /// `follows_token` (`spinlex.c:1348-1361`, over `specials[]`): the tokens after
    /// which a newline becomes an implied `SEMI`.
    ///
    /// It is a method, and not the free function it was, because `specials[]` is
    /// compared against `last_token` — **the token `check_name` returned**
    /// (`spinlex.c:1659`, `last_token = c`), not the raw spelling. C decides that in
    /// the LEXER; this port defers identifier classification to the parser, so the
    /// decision has to read the parser's tables. `specials[]` lists `NAME`, and
    /// `check_name` returns `NAME` only once all three of
    ///
    /// * `isutype`    (`spinlex.c:1894`, `structs.c:72-79`)   → `UNAME`,
    /// * `isproctype` (`spinlex.c:1896`, `structs.c:673-680`) → `PNAME`,
    /// * `iseqname`   (`spinlex.c:1898`, `spinlex.c:288-296`) → `INAME`
    ///
    /// have said no. None of those three is in `specials[]`, so C implies **no**
    /// semicolon after a typedef / proctype / inline name — where this port used to
    /// imply one and reject valid input. An `mtype` value is the opposite case:
    /// `check_name` hands it back as `CONST` (`spinlex.c:1837-1842`), and `CONST` *is*
    /// special, as is the plain `NAME` of an ordinary or undeclared variable. Both
    /// keep implying a semicolon. (B22 / ROADMAP 1.1.)
    fn follows_token(&self, t: &Tok) -> bool {
        match t {
            // `Unames`/`Pnames` are `syms`, written at exactly C's two points (the
            // `utype` closing action, and before a proctype body) — and read through
            // [`Self::is_kind`], so a name that is in two of C's lists answers with the
            // one `check_name` would reach first (see [`NameKind`]).
            //
            // `seqnames` is `inline_defs`, and deliberately NOT `syms`' `Inline` entry:
            // that one is pre-seeded for the WHOLE FILE (`unit::prescan_inline_names`) to
            // model C re-lexing an inline BODY at its call site, by which time every
            // inline is defined. `seqnames` itself is appended by `def_inline` only once
            // a definition's body has been scanned (`spinlex.c:232-233`, from
            // `prep_inline`'s call at `:1266`), which is where `inline_defs` is filled —
            // so a name whose `inline` comes LATER in the file is still a plain `NAME`
            // here, and still implies a semicolon, in C and now here.
            Tok::Name(w) => {
                !self.is_kind(w, NameKind::Typedef)
                    && !self.is_kind(w, NameKind::Proctype)
                    && !self.inline_defs.contains_key(w)
            }
            _ => matches!(
                t,
                Tok::Char('}')
                    | Tok::Char(')')
                    | Tok::Char(']')
                    | Tok::Od
                    | Tok::Fi
                    | Tok::Else
                    | Tok::Break
                    | Tok::CCode(_)
                    | Tok::CExpr(_)
                    | Tok::CDecl(_)
                    | Tok::Const(_)
                    | Tok::Incr
                    | Tok::Decr
            ),
        }
    }

    /// Fill the lookahead buffer to at least `n` tokens, applying automatic
    /// semicolon insertion as each token is pulled.
    fn ensure(&mut self, n: usize) {
        while self.buf.len() < n {
            // The token preceding the one we are about to pull, for ASI.
            let prev = self
                .buf
                .back()
                .map(|t| t.tok.clone())
                .unwrap_or_else(|| self.last.clone());
            let (tok, nl) = self.pull_raw();
            // (a) newline-based implied semi (spinlex.c:1504-1530, in `lex`): a
            // newline after a statement-ender, inside a sequence and outside parens.
            let insert_nl = nl
                && self.in_seq > 0
                && self.par_cnt == 0
                && self.follows_token(&prev)
                && !(prev == Tok::Char('}') && tok.tok == Tok::Unless);
            // (b),(c) the two SAME-LINE implied-semi rules in `yylex` (spinlex.c:1919
            // & 1928): after `else`, or after `}`, insert a SEMI unless the next token
            // is one that must abut. These fire regardless of a newline. They mirror
            // C's layering: the newline SEMI is produced first (by `lex`), so `yylex`
            // sees the follower as SEMI and does not double-insert — hence the
            // `!insert_nl` guard (when the newline rule fired, the token after `prev`
            // is the SEMI we are about to push, not `tok`).
            let insert_else = !insert_nl
                && prev == Tok::Else
                && !matches!(tok.tok, Tok::Semi | Tok::Arrow | Tok::Fi);
            let insert_brace = !insert_nl
                && prev == Tok::Char('}')
                && !matches!(
                    tok.tok,
                    Tok::Proctype
                        | Tok::Init
                        | Tok::Claim
                        | Tok::Sep
                        | Tok::Fi
                        | Tok::Od
                        | Tok::Char('}')
                        | Tok::Unless
                        | Tok::Semi
                        | Tok::Arrow
                        | Tok::Eof
                );
            // (d) `yylex`'s SEPARATOR LOOKAHEAD (spinlex.c:1945-1961) — the piece that
            // makes `yychar` at a `non_fatal` the token AFTER the separator whenever the
            // separator is redundant:
            //
            //     if (c == SEMI || c == ARROW)
            //     {   hold = lex();      /* look ahead */
            //         if (hold == '}' || hold == ARROW || hold == SEMI)
            //         {   c = hold; hold = 0;   /* omit ';' */
            //     }   }
            //
            // Two consequences, both observable:
            //   * the separator is DROPPED when the next token is `}`, `->` or `;`, so
            //     bison's `yychar` is that token and `non_fatal` prints `saw '<it>'`
            //     instead of ` statement separator`;
            //   * when it is KEPT, the lexer has nonetheless already scanned the next
            //     token, so C's `lineno`/`Fname`/`yytext` describe THAT one for as long
            //     as the separator is the parser's lookahead — see
            //     [`Parser::delivered_sep`], which is where this port records it.
            //
            // It applies to whatever `lex()` produced, i.e. to a real `;`/`->` AND to the
            // newline-implied SEMI (case (a)) — but NOT to the two `yylex` insertions
            // (b)/(c), which `return SEMI` before reaching it, nor to a token taken from
            // `hold`, which skips the whole block. Measured on one-newline pairs:
            // `fi }` -> oracle `saw ''}' = 125'`; `fi;; }` -> ` statement separator`
            // (the FIRST `;` is dropped and the second delivered, so `yytext` is `;`);
            // `fi; skip }` -> ` statement separator near 'skip'`.
            const OMITS_SEPARATOR: fn(&Tok) -> bool =
                |t| matches!(t, Tok::Char('}') | Tok::Arrow | Tok::Semi);
            if insert_else || insert_brace {
                // (b)/(c): `return SEMI` with `tok` held — never collapsed.
                self.buf.push_back(Self::delivered_sep(Tok::Semi, &tok));
                self.buf.push_back(tok);
            } else if insert_nl {
                // (a): `lex()` returned SEMI and `tok` is the very next token, so it is
                // the `hold = lex()` of rule (d) — no extra pull is needed.
                if !OMITS_SEPARATOR(&tok.tok) {
                    self.buf.push_back(Self::delivered_sep(Tok::Semi, &tok));
                }
                self.buf.push_back(tok);
            } else if matches!(tok.tok, Tok::Semi | Tok::Arrow) {
                // A real `;`/`->` from the source: pull rule (d)'s `hold`.
                let (nxt, _nl) = self.pull_raw();
                if !OMITS_SEPARATOR(&nxt.tok) {
                    self.buf.push_back(Self::delivered_sep(tok.tok, &nxt));
                }
                self.buf.push_back(nxt);
            } else {
                // Delivered straight from `lex()`, or out of `hold` — either way the
                // lexer state is this token's own.
                self.buf.push_back(tok);
            }
        }
    }

    /// One raw token from the lexer — C's `lex()`, before `yylex`'s insertion and
    /// separator-lookahead rules. The `bool` is "a newline preceded this token", which
    /// drives the implied-semicolon rule inside C's own `lex` (spinlex.c:1504-1530).
    fn pull_raw(&mut self) -> (Token, bool) {
        match self.lx.pull() {
            Ok(x) => x,
            Err(e) => {
                self.lex_err.get_or_insert(e);
                (
                    Token {
                        tok: Tok::Eof,
                        line: 0,
                        file: None,
                        text: String::new(),
                    },
                    false,
                )
            }
        }
    }

    /// A separator `yylex` DELIVERS while still holding the token after it — stamped
    /// with the lexer state C has at that moment, which is `hold`'s, not the
    /// separator's own.
    ///
    /// C keeps exactly one `lineno`/`Fname`/`yytext`, advanced by `lex()`. All three
    /// paths that deliver a separator have already called `lex()` one more time before
    /// returning:
    ///
    /// * `hold = c; last_token = SEMI; return SEMI;` — the `else` and `}` insertions
    ///   (`spinlex.c:1919-1926`, `:1928-1943`), where `c` is the token `lex()` just
    ///   scanned;
    /// * `hold = lex(); ... return c;` with `c` still SEMI/ARROW — the kept arm of the
    ///   separator lookahead (`spinlex.c:1945-1960`).
    ///
    /// Neither writes `yytext` or rewinds `lineno`, so for as long as bison's `yychar`
    /// is that separator, C's `lineno`/`yytext` describe **`hold`**. The COLLAPSED arm
    /// (`c = hold; hold = 0;`) is the opposite case and does not come through here: the
    /// token delivered there is `hold` itself, so its state is its own.
    ///
    /// Recording it on the buffered token — rather than making each consumer re-derive
    /// it from `peek_at(1)` — is what makes the two readings agree: after a collapse
    /// there IS no `hold`, and `peek_at(1)` would name a token C has not yet scanned.
    fn delivered_sep(sep: Tok, hold: &Token) -> Token {
        Token {
            tok: sep,
            line: hold.line,
            file: hold.file.clone(),
            text: hold.text.clone(),
        }
    }

    /// The current token (`Eof` past the end).
    fn peek(&mut self) -> &Tok {
        self.ensure(1);
        &self.buf[0].tok
    }

    /// The source line of the current token (cpp-mapped; 0 past the end).
    fn peek_line(&mut self) -> u32 {
        self.ensure(1);
        self.buf[0].line
    }

    fn peek_file(&mut self) -> Option<String> {
        self.ensure(1);
        self.buf[0].file.clone()
    }

    /// The token `n` positions ahead.
    fn peek_at(&mut self, n: usize) -> &Tok {
        self.ensure(n + 1);
        &self.buf[n].tok
    }

    /// The source line of the token `n` positions ahead (0 past the end).
    fn peek_at_line(&mut self, n: usize) -> u32 {
        self.ensure(n + 1);
        self.buf[n].line
    }

    /// The source file of the token `n` positions ahead.
    fn peek_at_file(&mut self, n: usize) -> Option<String> {
        self.ensure(n + 1);
        self.buf[n].file.clone()
    }

    /// The raw source spelling (C's `yytext`) of the token `n` positions ahead — used
    /// for a diagnostic's ` near '<yytext>'` clause, where a keyword-CONST must keep its
    /// word form (`skip`/`true`/`false`), which the folded [`Tok`] no longer carries.
    fn peek_at_text(&mut self, n: usize) -> String {
        self.ensure(n + 1);
        self.buf[n].text.clone()
    }

    /// Advance, returning the consumed token, and update ASI state.
    fn bump(&mut self) -> Tok {
        self.ensure(1);
        let t = self.buf.pop_front().map(|t| t.tok).unwrap_or(Tok::Eof);
        // Inline-actual token-text capture (C's `IArg_cont` state machine, spinlex.c:
        // 1965-2017), active only between [`Self::begin_iarg`] and [`Self::end_iarg`]
        // around an inline call's arg list. Inert otherwise (`iarg` is `None`).
        // C renders every CONST — a number OR an mtype constant, both lexed as CONST — as
        // its decimal value (%d, spinlex.c:1987). The port's lexer emits a bare `Name` for
        // an mtype (classification is the parser's job via the lexer hack), so resolve it
        // to its value HERE, where the incrementally-built mtype table is in scope, before
        // the mutable `iarg` borrow below (only when capturing; a non-mtype name is `None`
        // and keeps its spelling).
        let iarg_mtype_val = match &t {
            Tok::Name(w) if self.iarg.is_some() => self.mtypes.value_of(w),
            _ => None,
        };
        if let Some(cap) = self.iarg.as_mut() {
            match &t {
                Tok::Char('(') => {
                    if cap.nest == 0 {
                        // outermost call paren: reset + drop (C `IArg_nst++ == 0`, :1970)
                        cap.slots.clear();
                        cap.slots.push(String::new());
                    } else if let Some(last) = cap.slots.last_mut() {
                        last.push('('); // inner paren kept (:1975-1976)
                    }
                    cap.nest += 1;
                }
                Tok::Char(')') => {
                    cap.nest -= 1;
                    if cap.nest > 0 {
                        if let Some(last) = cap.slots.last_mut() {
                            last.push(')'); // inner close kept (:1978-1981)
                        }
                    }
                    // the outermost `)` (nest -> 0) is dropped
                }
                Tok::Char(',') => {
                    // C splits on `,` UNCONDITIONALLY, at any nesting depth (:1968-1969)
                    cap.slots.push(String::new());
                }
                other => {
                    let s = match iarg_mtype_val {
                        Some(v) => v.to_string(),
                        None => tok_iarg_text(other),
                    };
                    if let Some(last) = cap.slots.last_mut() {
                        last.push_str(&s);
                    }
                }
            }
        }
        match t {
            Tok::Char('(') => self.par_cnt += 1,
            Tok::Char(')') => self.par_cnt -= 1,
            // C's lexer scope counting (spinlex.c:1708): `{` bumps this level's counter
            // then descends; `}` ascends. Counted at consume-time (not lookahead) so the
            // for-in head's `cur_scope` excludes the not-yet-consumed body `{`, matching
            // C's mid-rule `for_index` (which runs before the body is lexed).
            Tok::Char('{') => {
                if self.scope_seq.len() <= self.scope_level {
                    self.scope_seq.resize(self.scope_level + 1, 0);
                }
                self.scope_seq[self.scope_level] += 1;
                self.scope_level += 1;
                self.scope_frames.push(std::collections::HashMap::new());
            }
            Tok::Char('}') => {
                self.scope_level = self.scope_level.saturating_sub(1);
                self.scope_frames.pop();
            }
            _ => {}
        }
        self.last = t.clone();
        t
    }

    /// Consume the single-char token `c`, or error.
    fn expect_char(&mut self, c: char) -> Result<(), String> {
        if *self.peek() == Tok::Char(c) {
            self.bump();
            Ok(())
        } else {
            Err(format!("expected '{c}', found {:?}", self.peek()))
        }
    }

    /// Consume a specific token, erroring (rather than silently skipping) if the
    /// next token is something else.
    fn expect_tok(&mut self, t: Tok) -> Result<(), String> {
        if *self.peek() == t {
            self.bump();
            Ok(())
        } else {
            Err(format!("expected {t:?}, found {:?}", self.peek()))
        }
    }

    fn expect_eof(&mut self) -> Result<(), String> {
        if *self.peek() == Tok::Eof {
            Ok(())
        } else {
            Err(format!("unexpected trailing token {:?}", self.peek()))
        }
    }

    /// End of parse: surface any lexer error, then require end of input.
    fn finish(&mut self) -> Result<(), String> {
        if let Some(e) = self.lex_err.take() {
            return Err(e);
        }
        self.expect_eof()
    }
}
