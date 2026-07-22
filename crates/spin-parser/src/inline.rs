//! Inline (`inline name(params) { body }`) expansion.
//!
//! C performs this as **textual** substitution at lex time: the body is raw-captured
//! at its definition (never parsed there — `prep_inline`, spinlex.c:1183) and
//! re-lexed at each call `name(a0, a1, ...)`, with every formal-parameter NAME
//! replaced by the corresponding actual argument's text (`getinline`/`ReDiRect`,
//! spinlex.c:1076/1851). We reproduce that faithfully: the parser stores each
//! inline's raw body text ([`spin_ast::InlineDef::raw_body`]); here we re-parse it
//! per call with the actuals textually spliced in for the formals (the lexer does the
//! splice — see `spin_lexer::Lexer::set_inline_subst`), then splice the resulting
//! block in place of the call. Nested inline calls are expanded recursively.
//!
//! Because the body is parsed only when the inline is CALLED, an UNUSED inline whose
//! body would not parse (e.g. `inline f() { ; }`) is accepted — only warned —
//! matching C (W10). And writing to a non-lvalue actual (`inline f(a){a=1} f(3)`
//! splices `3 = 1`) surfaces as the real re-parse error, with no heuristic (W2).

use std::collections::{HashMap, HashSet};

use spin_ast::{
    BinOp, Expr, InlineDef, MtypeTable, ProbeKind, Program, RecvArg, Sequence, Step, StepKind,
    Stmt, UnOp, Unit, VarRef,
};

use crate::NameKind;

/// Immutable context shared across the whole expansion: the inline definitions, the
/// mtype numbering (mtype actuals render by their value), and the symbol seed that
/// pre-classifies the program's mtype/typedef/proctype/inline names so a re-lexed
/// body's references classify correctly.
struct Ctx {
    defs: HashMap<String, InlineDef>,
    mtypes: MtypeTable,
    seed: Vec<(String, NameKind)>,
}

/// Expand all inline calls in every proctype/init/never body. Returns `Err` when a
/// called inline's (substituted) body fails to re-parse — C's call-site re-lex error
/// (e.g. an empty inline spliced as `{ }`, or a non-lvalue actual written to).
pub fn expand_inlines(prog: &mut Program) -> Result<(), String> {
    let defs: HashMap<String, InlineDef> = prog
        .0
        .iter()
        .filter_map(|u| match u {
            Unit::Inline(d) => Some((d.name.clone(), d.clone())),
            _ => None,
        })
        .collect();
    if defs.is_empty() {
        return Ok(());
    }
    let mtypes = MtypeTable::from_program(prog);
    let seed = build_seed(prog);
    let ctx = Ctx { defs, mtypes, seed };
    // Every variable referenced in an inline CALL's actual argument is marked accessed
    // by C at the call site (`trapwonly`, main.c:1306) — even when the body ignores the
    // parameter — so it is NOT auto-hidden. Collected here (post-substitution, so a
    // nested call's actual resolves to the outer caller's variable) and stashed in
    // `prog.1` for `hidden_globals` (finding 017). Empty when there are no inlines.
    let mut reads = HashSet::new();
    // A VALID inline shape the post-parse (isolated re-parse) expansion cannot render
    // byte-exact — surfaced by `generate` as `Error::Unsupported` (a detectable bail,
    // never wrong bytes), tracked for a full port. First one wins.
    let mut bail: Option<String> = None;
    for unit in &mut prog.0 {
        match unit {
            Unit::Proc(p) => expand_seq(&mut p.body, &ctx, 0, &mut reads, &mut bail)?,
            Unit::Init(i) => expand_seq(&mut i.body, &ctx, 0, &mut reads, &mut bail)?,
            Unit::Never(n) => expand_seq(&mut n.body, &ctx, 0, &mut reads, &mut bail)?,
            _ => {}
        }
    }
    prog.1 = reads;
    prog.3 = bail;
    Ok(())
}

/// Does any statement in `seq` (recursively) DECLARE a local variable? C re-lexes an
/// inline body inside the enclosing proctype scope, so a body local is scope-mangled
/// per call site (`_1_1_x`, `_1_2_x`, …); the port's isolated per-call re-parse cannot
/// reproduce that lex-order scope counting, so such an inline is bailed (Opus review
/// #1). A full port needs parse-time (in-scope) expansion.
pub(crate) fn seq_declares_local(seq: &Sequence) -> bool {
    fn stmt_decl(s: &Stmt) -> bool {
        match s {
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) => opts.iter().any(seq_declares_local),
            Stmt::Atomic(b, ..)
            | Stmt::DStep(b, ..)
            | Stmt::Block(b, ..)
            | Stmt::For { body: b, .. } => seq_declares_local(b),
            Stmt::Unless { body, escape } => stmt_decl(body) || stmt_decl(escape),
            Stmt::Label { body: Some(b), .. } => stmt_decl(b),
            _ => false,
        }
    }
    seq.0.iter().any(|st| match &st.kind {
        StepKind::Decl(_) => true,
        StepKind::Stmt(s) => stmt_decl(s),
        _ => false,
    })
}

/// Does an inline actual carry a parse-time-accounted feature C counts at the call
/// site (`enabled`/`get_priority`/`_last`/`_priority`/a remote ref, spinlex.c:1837-
/// 1848, main.c:1423)? The port's post-parse `facts` only walks the expanded body, so
/// it miscounts these for an inline actual (unused → dropped; used remote → single-
/// counted): HAS_ENABLED/NOREDUCE/HAS_LAST/REM_REFS then diverge, changing the
/// verifier. Bailed (Opus review #2) until the call-site accounting is ported.
pub(crate) fn actual_has_accounted_feature(e: &Expr) -> bool {
    let mut hit = false;
    spin_ast::visit_expr(e, &mut |x| {
        hit |= matches!(
            x,
            Expr::Enabled(_)
                | Expr::GetPriority(_)
                | Expr::RemoteLabel { .. }
                | Expr::RemoteVar { .. }
        );
        // `_last` / `_priority` are ordinary NAME variables at the AST level.
        if let Expr::Var(vr) = x {
            if vr.name == "_last" || vr.name == "_priority" {
                hit = true;
            }
        }
    });
    hit
}

/// Pre-classify the program's mtype value names, typedef names, proctype names, and
/// inline names — the symbol-table classifications a re-lexed inline body needs. C
/// re-lexes each body at its call site, after all definitions, so the full symbol
/// table is in scope (a proctype/mtype declared after the inline def is still known).
fn build_seed(prog: &Program) -> Vec<(String, NameKind)> {
    let mut seed = Vec::new();
    for u in &prog.0 {
        match u {
            Unit::Mtype(m) => {
                for n in &m.names {
                    seed.push((n.clone(), NameKind::Mtype));
                }
            }
            Unit::Typedef(t) => seed.push((t.name.clone(), NameKind::Typedef)),
            Unit::Proc(p) => seed.push((p.name.clone(), NameKind::Proctype)),
            Unit::Inline(d) => seed.push((d.name.clone(), NameKind::Inline)),
            _ => {}
        }
    }
    seed
}

/// Collect every variable name referenced anywhere in an inline actual-argument
/// expression (`foo(g+h)` → {g, h}; `foo(3)` → {}). C's `trapwonly` marks each such
/// scalar read (`hidden|=128`); we over-collect (locals/consts too), harmless because
/// `hidden_globals` only consults the set for GLOBAL names.
pub(crate) fn collect_actual_vars(e: &Expr, out: &mut HashSet<String>) {
    spin_ast::visit_expr_vars(e, &mut |vr| {
        out.insert(vr.name.clone());
    });
}

/// Expand inline calls inside a sequence, splicing call bodies in place.
fn expand_seq(
    seq: &mut Sequence,
    ctx: &Ctx,
    depth: u32,
    reads: &mut HashSet<String>,
    bail: &mut Option<String>,
) -> Result<(), String> {
    let mut out: Vec<Step> = Vec::new();
    for step in seq.0.drain(..) {
        match step.kind {
            StepKind::Stmt(Stmt::InlineCall { name, args }) => {
                match expand_inline_call(&name, &args, ctx, depth, reads, bail)? {
                    // The wrapper's STATE line/file is the inline's opening `{` (C's
                    // `prep_inline` `#line dln`, at the DEFINITION), but its HEAD line/file
                    // — what a preceding if/do join looks ahead to — is the CALL SITE (C's
                    // join lookahead runs before `pickup_inline` switches `lineno`/`Fname`).
                    // So a `.` join before an inline call takes the call-site line/file,
                    // while the block-wrapper element itself takes the def (finding 005 #2
                    // / gustedt_mutex2 pan.c src table). The LABELLED case `L: name(...)`
                    // is handled in `expand_stmt`'s `Stmt::Label` arm (diskhead).
                    Some(block) => {
                        let def = &ctx.defs[&name];
                        out.push(Step {
                            line: def.start_line,
                            head_line: step.head_line,
                            file: def.start_file.clone(),
                            head_file: step.head_file,
                            kind: StepKind::Stmt(block),
                            opt_marker: step.opt_marker,
                        });
                    }
                    // Unknown inline / recursion cap: keep the call as a no-op.
                    None => out.push(Step {
                        line: step.line,
                        head_line: step.head_line,
                        file: step.file,
                        head_file: step.head_file,
                        kind: StepKind::Stmt(Stmt::InlineCall { name, args }),
                        opt_marker: step.opt_marker,
                    }),
                }
            }
            StepKind::Stmt(mut s) => {
                expand_stmt(&mut s, ctx, depth, reads, bail)?;
                out.push(Step {
                    line: step.line,
                    head_line: step.head_line,
                    file: step.file,
                    head_file: step.head_file,
                    kind: StepKind::Stmt(s),
                    opt_marker: step.opt_marker,
                });
            }
            other => out.push(Step {
                line: step.line,
                head_line: step.head_line,
                file: step.file,
                head_file: step.head_file,
                kind: other,
                opt_marker: step.opt_marker,
            }),
        }
    }
    seq.0 = out;
    Ok(())
}

/// Recurse into a statement's nested sequences/sub-statements to expand inlines.
fn expand_stmt(
    s: &mut Stmt,
    ctx: &Ctx,
    depth: u32,
    reads: &mut HashSet<String>,
    bail: &mut Option<String>,
) -> Result<(), String> {
    match s {
        Stmt::If(opts, _, _) | Stmt::Do(opts, _, _) => {
            for o in opts {
                expand_seq(o, ctx, depth, reads, bail)?;
            }
        }
        Stmt::Atomic(b, _, _)
        | Stmt::DStep(b, _, _)
        | Stmt::Block(b, _, _)
        | Stmt::For { body: b, .. } => expand_seq(b, ctx, depth, reads, bail)?,
        Stmt::Unless { body, escape } => {
            expand_stmt(body, ctx, depth, reads, bail)?;
            expand_stmt(escape, ctx, depth, reads, bail)?;
        }
        Stmt::Label {
            body: Some(inner),
            body_line,
            body_file,
            ..
        } => {
            // A labelled inline call (`L: name(...)`) expands to `L: { body }`. C
            // splices the inline text, switching BOTH `lineno` and `Fname` to the
            // inline definition before lexing the body (spinlex.c pickup_inline),
            // so the block's opening `{` — the wrapper element the label targets —
            // takes the inline's start line AND file, not the call site (diskhead's
            // `progress_N: Serve_client(N)` wrappers are the inline's `{` at line 14).
            if let Stmt::InlineCall { name, args } = inner.as_ref() {
                if let Some(block) = expand_inline_call(name, args, ctx, depth, reads, bail)? {
                    let def = &ctx.defs[name];
                    *body_line = def.start_line;
                    *body_file = def.start_file.clone();
                    **inner = block;
                    return Ok(());
                }
            }
            expand_stmt(inner, ctx, depth, reads, bail)?
        }
        _ => {}
    }
    Ok(())
}

/// Expand one inline call to its `{ body }` block: re-parse the definition's raw body
/// text (C never parsed it) with each formal textually replaced by its actual's text,
/// then recursively expand any nested inlines the re-parse produced. Returns `None`
/// for an unknown inline or when the recursion cap is hit (the caller then leaves the
/// call untouched); `Err` when the substituted body fails to re-parse (C's call-site
/// re-lex error). The returned block carries the inline's closing-brace line/file
/// (`flow` uses it as the lookahead line for a trailing `do`/`if` join target).
fn expand_inline_call(
    name: &str,
    args: &[Expr],
    ctx: &Ctx,
    depth: u32,
    reads: &mut HashSet<String>,
    bail: &mut Option<String>,
) -> Result<Option<Stmt>, String> {
    let Some(def) = ctx.defs.get(name) else {
        return Ok(None); // unknown inline: leave the call untouched
    };
    if depth >= 200 {
        return Ok(None); // recursion cap
    }
    // C's `pickup_inline` (spinlex.c:1089): the call's arity must match the def's.
    if args.len() != def.params.len() {
        return Err(format!("wrong nr of params on call of '{name}'"));
    }
    // Mark every variable in each actual accessed (finding 017). Done AFTER outer
    // substitution has run (a nested call's args already carry the outer caller's
    // variables), so a chain `outer(g)` → `inner(x)` records `g`.
    for a in args {
        collect_actual_vars(a, reads);
        // (#2) an actual carrying a parse-time-accounted feature (enabled/get_priority/
        // _last/_priority/remote) would miscount HAS_ENABLED/NOREDUCE/HAS_LAST/REM_REFS
        // → a different (potentially unsound) verifier. Bail rather than emit it.
        if bail.is_none() && actual_has_accounted_feature(a) {
            *bail = Some(format!(
                "inline actual with a parse-time-accounted feature (enabled/get_priority/_last/_priority/remote) in call of '{name}'"
            ));
        }
    }
    // C captures each actual's raw token text (`IArg_cont`, spinlex.c:1965), rendering
    // every CONST — a number OR an mtype (both lexed as CONST) — as its decimal value,
    // so a substituted mtype renders by NUMBER. Reproduce that per actual.
    let subst: Vec<(String, String)> = def
        .params
        .iter()
        .cloned()
        .zip(args.iter())
        .map(|(p, a)| Ok::<_, String>((p, canonical_actual(a, &ctx.mtypes)?)))
        .collect::<Result<_, _>>()?;
    // Re-lex + parse the raw body with the actuals spliced in for the formals — C's
    // call-site re-lex. An empty result means the body was `{ }` (an empty/whitespace
    // inline), which C rejects at use as a syntax error (spliced `{ }` has no step).
    let mut body = crate::stmt::parse_inline_body(
        name,
        &def.raw_body,
        def.start_line,
        def.start_file.clone(),
        &ctx.seed,
        subst,
    )?;
    if body.0.is_empty() {
        return Err("syntax error\tsaw ''}' = 125'".to_string());
    }
    // (#1) a body that declares a local is scope-mangled per call site by C; the
    // isolated re-parse cannot reproduce that lex-order scope counting → bail.
    if bail.is_none() && seq_declares_local(&body) {
        *bail = Some(format!(
            "inline '{name}' declares a local variable (per-call scope mangling not yet ported)"
        ));
    }
    expand_seq(&mut body, ctx, depth + 1, reads, bail)?;
    Ok(Some(Stmt::Block(body, def.end_line, def.end_file.clone())))
}

// ---- actual-argument un-parsing (C's `IArg_cont`, spinlex.c:1965) --------------

/// Render an inline actual argument to the text C splices at the formal's position.
/// C captures the raw token stream but renders every CONST (a number OR an mtype
/// constant, both lexed as CONST) as its decimal value (spinlex.c:1987); everything
/// else keeps its token spelling. We reproduce that from the parsed [`Expr`], fully
/// parenthesizing compound expressions so the re-parse recovers the same tree
/// regardless of the original source's parenthesization (only the tree matters — the
/// downstream pan.* output is a function of the AST, not the actual's exact spelling).
pub(crate) fn canonical_actual(e: &Expr, mtypes: &MtypeTable) -> Result<String, String> {
    Ok(match e {
        Expr::Const(n) => n.to_string(),
        Expr::Mtype(name) => match mtypes.value_of(name) {
            // An mtype is a CONST → its number (C's `%d`); the body re-lexes it as a
            // plain constant, so a substituted mtype renders by value, not by name.
            Some(v) => v.to_string(),
            None => name.clone(),
        },
        Expr::Var(vr) => canonical_varref(vr, mtypes)?,
        Expr::Bin(op, l, r) => format!(
            "({}{}{})",
            canonical_actual(l, mtypes)?,
            binop_str(*op),
            canonical_actual(r, mtypes)?
        ),
        Expr::Un(op, x) => format!("({}{})", unop_str(*op), canonical_actual(x, mtypes)?),
        Expr::Cond(c, t, f) => format!(
            "({} -> {} : {})",
            canonical_actual(c, mtypes)?,
            canonical_actual(t, mtypes)?,
            canonical_actual(f, mtypes)?
        ),
        Expr::Timeout => "timeout".to_string(),
        Expr::Nonprogress => "np_".to_string(),
        Expr::Len(vr) => format!("len({})", canonical_varref(vr, mtypes)?),
        Expr::Enabled(x) => format!("enabled({})", canonical_actual(x, mtypes)?),
        Expr::PcValue(x) => format!("pc_value({})", canonical_actual(x, mtypes)?),
        Expr::GetPriority(x) => format!("get_priority({})", canonical_actual(x, mtypes)?),
        Expr::Probe(k, vr) => format!("{}({})", probe_str(*k), canonical_varref(vr, mtypes)?),
        Expr::Run {
            name,
            args,
            priority,
        } => {
            let a = args
                .iter()
                .map(|x| canonical_actual(x, mtypes))
                .collect::<Result<Vec<_>, _>>()?;
            // C's `IArg_cont` concatenates the actual's tokens with NO separators
            // (spinlex.c:1965), so `run Q()` is captured as the single mangled
            // identifier `runQ()` — which the body re-lex then rejects as an
            // undeclared variable. Emit it spaceless to reproduce that (a `run`
            // expression is never a usable inline actual in C). Priority, if written,
            // is likewise concatenated (`runQ()priority3`) and equally rejected.
            let _ = priority;
            format!("run{}({})", name, a.join(","))
        }
        Expr::Recv { chan, args, random } => {
            let sep = if *random { "??" } else { "?" };
            let a = args
                .iter()
                .map(|x| canonical_recv_arg(x, mtypes))
                .collect::<Result<Vec<_>, _>>()?;
            format!(
                "{}{}[{}]",
                canonical_varref(chan, mtypes)?,
                sep,
                a.join(",")
            )
        }
        Expr::RemoteLabel { proc, index, label } => {
            format!("{}{}@{}", proc, canonical_opt_index(index, mtypes)?, label)
        }
        Expr::RemoteVar {
            proc,
            index,
            var,
            var_index,
        } => format!(
            "{}{}:{}{}",
            proc,
            canonical_opt_index(index, mtypes)?,
            var,
            canonical_opt_index(var_index, mtypes)?
        ),
        // Decomposition-only nodes and non-expression forms can never be a parsed
        // inline actual.
        other => return Err(format!("inline actual not representable: {other:?}")),
    })
}

/// Render a variable reference (`name`, `name[idx]`, `s.f`, `s.a[g].b`) as source text.
fn canonical_varref(vr: &VarRef, mtypes: &MtypeTable) -> Result<String, String> {
    let mut s = vr.name.clone();
    s.push_str(&canonical_opt_index(&vr.index, mtypes)?);
    if let Some(f) = &vr.field {
        s.push('.');
        s.push_str(&canonical_varref(f, mtypes)?);
    }
    Ok(s)
}

/// Render an optional `[index]` suffix (empty string when absent).
fn canonical_opt_index(index: &Option<Box<Expr>>, mtypes: &MtypeTable) -> Result<String, String> {
    Ok(match index {
        Some(i) => format!("[{}]", canonical_actual(i, mtypes)?),
        None => String::new(),
    })
}

/// Render a receive argument (`x` bind / `eval(x)` / const match) as source text.
fn canonical_recv_arg(a: &RecvArg, mtypes: &MtypeTable) -> Result<String, String> {
    Ok(match a {
        RecvArg::Var(vr) => canonical_varref(vr, mtypes)?,
        RecvArg::Eval(x) => format!("eval({})", canonical_actual(x, mtypes)?),
        RecvArg::Const(x) => canonical_actual(x, mtypes)?,
    })
}

fn binop_str(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::Mod => "%",
        BinOp::BitAnd => "&",
        BinOp::BitXor => "^",
        BinOp::BitOr => "|",
        BinOp::Eq => "==",
        BinOp::Ne => "!=",
        BinOp::Gt => ">",
        BinOp::Lt => "<",
        BinOp::Ge => ">=",
        BinOp::Le => "<=",
        BinOp::And => "&&",
        BinOp::Or => "||",
        BinOp::Shl => "<<",
        BinOp::Shr => ">>",
    }
}

fn unop_str(op: UnOp) -> &'static str {
    match op {
        UnOp::BitNot => "~",
        UnOp::Neg => "-",
        UnOp::Not => "!",
    }
}

fn probe_str(k: ProbeKind) -> &'static str {
    match k {
        ProbeKind::Full => "full",
        ProbeKind::Nfull => "nfull",
        ProbeKind::Empty => "empty",
        ProbeKind::Nempty => "nempty",
    }
}
