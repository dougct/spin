//! Inline (`inline name(params) { body }`) expansion.
//!
//! C performs this as **textual** substitution at lex time: each call
//! `name(a0, a1, ...)` is replaced by the inline's body with every parameter
//! token rewritten to the corresponding argument's text. We reproduce that
//! structurally — substitute each parameter identifier (in rvalue `Expr`s and in
//! lvalue `VarRef`s) with the call argument, then splice the body in place of the
//! call. Nested inline calls are expanded recursively.

use std::collections::HashMap;

use spin_ast::{
    Expr, ForRange, InlineDef, MtypeTable, Program, RecvArg, Sequence, Step, StepKind, Stmt, Unit,
    VarRef,
};

/// Expand all inline calls in every proctype/init/never body. Returns `Err` when an
/// EMPTY inline is expanded — C splices its `{ }` body, which re-parses to a syntax
/// error (M7.5d); an empty inline that is never called stays legal (only warned).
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
    // Mtype numbering (shared with spin-sym) — a bare mtype constant passed as an
    // inline argument renders by its NUMBER after substitution (C's `ismtyp=0` on
    // the body's param), so we declassify such args to `Const(value)` below.
    let mtypes = MtypeTable::from_program(prog);
    // Every variable referenced in an inline CALL's actual argument is marked accessed
    // by C at the call site (`trapwonly`, main.c:1306) — even when the body ignores the
    // parameter — so it is NOT auto-hidden. Collected here (post-substitution, so a
    // nested call's actual resolves to the outer caller's variable) and stashed in
    // `prog.1` for `hidden_globals` (finding 017). Empty when there are no inlines.
    let mut reads = std::collections::HashSet::new();
    for unit in &mut prog.0 {
        match unit {
            Unit::Proc(p) => expand_seq(&mut p.body, &defs, &mtypes, 0, &mut reads)?,
            Unit::Init(i) => expand_seq(&mut i.body, &defs, &mtypes, 0, &mut reads)?,
            Unit::Never(n) => expand_seq(&mut n.body, &defs, &mtypes, 0, &mut reads)?,
            _ => {}
        }
    }
    prog.1 = reads;
    Ok(())
}

/// Collect every variable name referenced anywhere in an inline actual-argument
/// expression (`foo(g+h)` → {g, h}; `foo(3)` → {}). C's `trapwonly` marks each such
/// scalar read (`hidden|=128`); we over-collect (locals/consts too), harmless because
/// `hidden_globals` only consults the set for GLOBAL names.
fn collect_actual_vars(e: &Expr, out: &mut std::collections::HashSet<String>) {
    use spin_ast::visit_expr_vars;
    visit_expr_vars(e, &mut |vr| {
        out.insert(vr.name.clone());
    });
}

/// C's inline expansion is textual token substitution, which strips `ismtyp` from
/// the WHOLE substituted actual: every mtype constant anywhere in an inline argument
/// renders by NUMBER (not name) in the settr `"txt"` / `//STATE` comment
/// (`sr_mesg`/`sr_buf`, mesg.c:707; the abp divergence). Match C by converting every
/// mtype constant in the actual to its numeric value — not just a bare top-level one
/// (so `snd(msg1+0)` → `ch!(3+0)`, a ternary/`run`/`eval` arg likewise). A literal
/// mtype in the body (not a substituted param) is untouched and still renders by name.
fn declassify_mtype_arg(mut arg: Expr, mtypes: &MtypeTable) -> Expr {
    declassify_mtypes(&mut arg, mtypes);
    arg
}

/// Recursively replace every `Expr::Mtype` in a substituted actual with `Const(v)`.
fn declassify_mtypes(e: &mut Expr, mtypes: &MtypeTable) {
    match e {
        Expr::Mtype(name) => {
            if let Some(v) = mtypes.value_of(name) {
                *e = Expr::Const(v as i64);
            }
        }
        Expr::Bin(_, l, r) => {
            declassify_mtypes(l, mtypes);
            declassify_mtypes(r, mtypes);
        }
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
            declassify_mtypes(x, mtypes)
        }
        Expr::Cond(c, t, f) => {
            declassify_mtypes(c, mtypes);
            declassify_mtypes(t, mtypes);
            declassify_mtypes(f, mtypes);
        }
        Expr::Run { args, .. } => args.iter_mut().for_each(|a| declassify_mtypes(a, mtypes)),
        Expr::Recv { args, .. } => args.iter_mut().for_each(|a| match a {
            RecvArg::Eval(x) | RecvArg::Const(x) => declassify_mtypes(x, mtypes),
            RecvArg::Var(_) => {}
        }),
        // Var/Len/Probe (varref index), Const, Timeout, remote refs: no top-level
        // mtype constant to declassify (a varref name is never an mtype).
        _ => {}
    }
}

/// Expand inline calls inside a sequence, splicing call bodies in place.
fn expand_seq(
    seq: &mut Sequence,
    defs: &HashMap<String, InlineDef>,
    mtypes: &MtypeTable,
    depth: u32,
    reads: &mut std::collections::HashSet<String>,
) -> Result<(), String> {
    let mut out: Vec<Step> = Vec::new();
    for step in seq.0.drain(..) {
        match step.kind {
            StepKind::Stmt(Stmt::InlineCall { name, args }) => {
                match expand_inline_call(&name, &args, defs, mtypes, depth, reads)? {
                    // The wrapper's STATE line/file is the inline's opening `{` (C's
                    // `prep_inline` `#line dln`, at the DEFINITION), but its HEAD line/file
                    // — what a preceding if/do join looks ahead to — is the CALL SITE (C's
                    // join lookahead runs before `pickup_inline` switches `lineno`/`Fname`).
                    // So a `.` join before an inline call takes the call-site line/file,
                    // while the block-wrapper element itself takes the def (finding 005 #2
                    // / gustedt_mutex2 pan.c src table). The LABELLED case `L: name(...)`
                    // is handled in `expand_stmt`'s `Stmt::Label` arm (diskhead).
                    Some(block) => {
                        let def = &defs[&name];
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
                expand_stmt(&mut s, defs, mtypes, depth, reads)?;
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
    defs: &HashMap<String, InlineDef>,
    mtypes: &MtypeTable,
    depth: u32,
    reads: &mut std::collections::HashSet<String>,
) -> Result<(), String> {
    match s {
        Stmt::If(opts, _, _) | Stmt::Do(opts, _, _) => {
            for o in opts {
                expand_seq(o, defs, mtypes, depth, reads)?;
            }
        }
        Stmt::Atomic(b, _, _)
        | Stmt::DStep(b, _, _)
        | Stmt::Block(b, _, _)
        | Stmt::For { body: b, .. } => expand_seq(b, defs, mtypes, depth, reads)?,
        Stmt::Unless { body, escape } => {
            expand_stmt(body, defs, mtypes, depth, reads)?;
            expand_stmt(escape, defs, mtypes, depth, reads)?;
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
                if let Some(block) = expand_inline_call(name, args, defs, mtypes, depth, reads)? {
                    let def = &defs[name];
                    *body_line = def.start_line;
                    *body_file = def.start_file.clone();
                    **inner = block;
                    return Ok(());
                }
            }
            expand_stmt(inner, defs, mtypes, depth, reads)?
        }
        _ => {}
    }
    Ok(())
}

/// Expand one inline call to its `{ body }` block: clone the definition body,
/// substitute parameters with the call arguments, then recursively expand any
/// nested inlines. Returns `None` for an unknown inline or when the recursion
/// cap is hit (the caller then leaves the call untouched). The returned block
/// carries the inline's closing-brace line/file (`flow` uses it as the lookahead
/// line for a trailing `do`/`if` join target).
fn expand_inline_call(
    name: &str,
    args: &[Expr],
    defs: &HashMap<String, InlineDef>,
    mtypes: &MtypeTable,
    depth: u32,
    reads: &mut std::collections::HashSet<String>,
) -> Result<Option<Stmt>, String> {
    let Some(def) = defs.get(name) else {
        return Ok(None); // unknown inline: leave the call untouched
    };
    if depth >= 200 {
        return Ok(None); // recursion cap
    }
    // An EMPTY inline body is legal at the definition (warned) but a syntax error
    // when EXPANDED: C splices the `{ }` and the re-parse rejects the empty sequence
    // (spinlex.c, `saw '}'`). Reject here, matching the oracle (which emits no pan.*).
    if def.body.0.is_empty() {
        return Err("syntax error\tsaw ''}' = 125'".to_string());
    }
    // Mark every variable in each actual argument accessed (finding 017). Done here,
    // AFTER outer substitution has run (the args of a nested call already carry the
    // outer caller's variables), so a chain `outer(g)` → `inner(x)` records `g`.
    for a in args {
        collect_actual_vars(a, reads);
    }
    let mut body = def.body.clone();
    // Declassify bare-mtype args as they enter the param map (they render by number
    // once substituted — see `declassify_mtype_arg`).
    let map: HashMap<String, Expr> = def
        .params
        .iter()
        .cloned()
        .zip(
            args.iter()
                .cloned()
                .map(|a| declassify_mtype_arg(a, mtypes)),
        )
        .collect();
    // C rejects WRITING to a non-lvalue inline actual (W2, plans/PENDING-WORK.md):
    // `inline f(a){ a = 1 } f(3)` splices `3 = 1`, a syntax error (`ana_stmnt`). A
    // formal used as an lvalue-WRITE target (assignment LHS, `++`/`--`, or a recv
    // store) bound to a non-variable actual (a const/expr, not an lvalue) is that
    // error. An actual that is itself a variable — including `arr[i]` / `s.field` —
    // is a valid lvalue and stays accepted. Checked on the pre-substitution body.
    if body_writes_const_actual(&def.body, &map) {
        return Err("syntax error\tsaw 'operator: ='".to_string());
    }
    subst_seq(&mut body, &map);
    let (end_line, end_file) = (def.end_line, def.end_file.clone());
    expand_seq(&mut body, defs, mtypes, depth + 1, reads)?;
    Ok(Some(Stmt::Block(body, end_line, end_file)))
}

/// Does the inline body write (assign / `++` / `--` / recv-store) to a bare formal
/// whose actual is NOT a variable (so the textual splice yields e.g. `3 = 1`)? W2.
fn body_writes_const_actual(body: &Sequence, map: &HashMap<String, Expr>) -> bool {
    // A write TARGET is illegal when it is a bare formal (no index/field) whose
    // actual is a non-`Expr::Var` (a const/expr). An `Expr::Var` actual — incl.
    // `arr[i]` / `s.field` — is a valid lvalue.
    let bad = |vr: &VarRef| {
        vr.index.is_none()
            && vr.field.is_none()
            && matches!(map.get(&vr.name), Some(a) if !matches!(a, Expr::Var(_)))
    };
    fn scan(s: &Stmt, bad: &dyn Fn(&VarRef) -> bool) -> bool {
        match s {
            Stmt::Assign(vr, _) | Stmt::Incr(vr) | Stmt::Decr(vr) => bad(vr),
            // NB a recv arg bound to a const is NOT a write — it is a valid const
            // MATCH (`c?cur_msg` with `cur_msg=msg1` → `c?msg1`, abp.pml). So a recv
            // store is deliberately NOT checked here.
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
                opts.iter().any(|o| o.0.iter().any(|st| step(st, bad)))
            }
            Stmt::Atomic(seq, ..) | Stmt::DStep(seq, ..) | Stmt::Block(seq, ..) => {
                seq.0.iter().any(|st| step(st, bad))
            }
            Stmt::For { body, .. } => body.0.iter().any(|st| step(st, bad)),
            Stmt::Unless { body, escape } => scan(body, bad) || scan(escape, bad),
            Stmt::Label { body: Some(b), .. } => scan(b, bad),
            _ => false,
        }
    }
    fn step(st: &Step, bad: &dyn Fn(&VarRef) -> bool) -> bool {
        matches!(&st.kind, StepKind::Stmt(s) if scan(s, bad))
    }
    body.0.iter().any(|st| step(st, &bad))
}

// ---- parameter substitution ------------------------------------------------

fn subst_seq(seq: &mut Sequence, map: &HashMap<String, Expr>) {
    for step in &mut seq.0 {
        match &mut step.kind {
            StepKind::Stmt(s) => subst_stmt(s, map),
            StepKind::Xu { chans, .. } => {
                for c in chans {
                    subst_varref(c, map);
                }
            }
            StepKind::Decl(_) => {}
        }
    }
}

fn subst_stmt(s: &mut Stmt, map: &HashMap<String, Expr>) {
    match s {
        Stmt::Assign(vr, e) => {
            subst_varref(vr, map);
            subst_expr(e, map);
        }
        Stmt::Incr(vr) | Stmt::Decr(vr) => subst_varref(vr, map),
        Stmt::Send { chan, args, .. } => {
            subst_varref(chan, map);
            for a in args {
                subst_expr(a, map);
            }
        }
        Stmt::Recv { chan, args, .. } => {
            subst_varref(chan, map);
            for a in args {
                subst_recv_arg(a, map);
            }
        }
        Stmt::Assert(e) | Stmt::Printm(e) | Stmt::Expr(e) | Stmt::Return(e) => subst_expr(e, map),
        Stmt::Print { args, .. } => {
            for a in args {
                subst_expr(a, map);
            }
        }
        Stmt::SetPriority(a, b) => {
            subst_expr(a, map);
            subst_expr(b, map);
        }
        Stmt::InlineCall { args, .. } => {
            for a in args {
                subst_expr(a, map);
            }
        }
        Stmt::If(opts, _, _) | Stmt::Do(opts, _, _) => {
            for o in opts {
                subst_seq(o, map);
            }
        }
        Stmt::Atomic(b, _, _) | Stmt::DStep(b, _, _) | Stmt::Block(b, _, _) => subst_seq(b, map),
        // `for (var : lo .. hi)` / `for (var in src)` — substitute the loop var,
        // the range, and the body together (S1p1: previously split across the
        // match and a trailing `if let`, and the loop var was never substituted).
        Stmt::For {
            var, range, body, ..
        } => {
            subst_varref(var, map);
            match range {
                ForRange::In(vr, _) => subst_varref(vr, map),
                ForRange::Range(lo, hi) => {
                    subst_expr(lo, map);
                    subst_expr(hi, map);
                }
            }
            subst_seq(body, map);
        }
        Stmt::Unless { body, escape } => {
            subst_stmt(body, map);
            subst_stmt(escape, map);
        }
        Stmt::Label {
            body: Some(inner), ..
        } => subst_stmt(inner, map),
        Stmt::Select { var, from, to } => {
            subst_varref(var, map);
            subst_expr(from, map);
            subst_expr(to, map);
        }
        _ => {}
    }
}

fn subst_recv_arg(a: &mut RecvArg, map: &HashMap<String, Expr>) {
    match a {
        RecvArg::Var(vr) => {
            // A bare param used as a receive binding is substituted textually in C
            // and re-lexed as an rarg (spinlex.c ReDiRect + `rarg` grammar), so the
            // ACTUAL argument's kind decides the rarg kind: an mtype/const actual is a
            // const *match* (`ch?msg1` -> CONST-ismtyp), a variable actual is a store
            // *binding* (`ch?x`), and anything else falls back to an eval match. The
            // old code produced `Eval` unconditionally, which mis-rendered an mtype
            // actual as `eval(msg1)` instead of a const match (the abp divergence).
            if vr.index.is_none() && vr.field.is_none() {
                if let Some(rep) = map.get(&vr.name) {
                    *a = match rep {
                        Expr::Mtype(_) | Expr::Const(_) => RecvArg::Const(Box::new(rep.clone())),
                        Expr::Var(v) => RecvArg::Var(v.clone()),
                        other => RecvArg::Eval(Box::new(other.clone())),
                    };
                    return;
                }
            }
            subst_varref(vr, map);
        }
        RecvArg::Eval(e) => subst_expr(e, map),
        RecvArg::Const(_) => {}
    }
}

fn subst_expr(e: &mut Expr, map: &HashMap<String, Expr>) {
    match e {
        Expr::Var(vr) => {
            if vr.index.is_none() && vr.field.is_none() {
                if let Some(rep) = map.get(&vr.name) {
                    *e = rep.clone();
                    return;
                }
            }
            subst_varref(vr, map);
        }
        Expr::Mtype(name) => {
            if let Some(rep) = map.get(name) {
                *e = rep.clone();
            }
        }
        Expr::Bin(_, l, r) => {
            subst_expr(l, map);
            subst_expr(r, map);
        }
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
            subst_expr(x, map)
        }
        Expr::Cond(c, t, f) => {
            subst_expr(c, map);
            subst_expr(t, map);
            subst_expr(f, map);
        }
        Expr::Len(vr) | Expr::Probe(_, vr) => subst_varref(vr, map),
        Expr::Recv { chan, args, .. } => {
            subst_varref(chan, map);
            for a in args {
                subst_recv_arg(a, map);
            }
        }
        Expr::Run { args, .. } => {
            for a in args {
                subst_expr(a, map);
            }
        }
        Expr::RemoteLabel { index: Some(i), .. } => subst_expr(i, map),
        Expr::RemoteVar {
            index, var_index, ..
        } => {
            if let Some(i) = index {
                subst_expr(i, map);
            }
            if let Some(vi) = var_index {
                subst_expr(vi, map);
            }
        }
        _ => {}
    }
}

/// Substitute a parameter name appearing as (part of) an lvalue reference. If the
/// reference's leading name is a parameter whose argument is itself a variable
/// reference, splice the whole argument in and re-attach the original reference's
/// trailing `[index]`/`.field` at the *deepest* node of the argument's chain —
/// reproducing C's textual substitution, where `f(a.b)` with a body `x.y`
/// expands to `a.b.y` (not `a.b`).
fn subst_varref(vr: &mut VarRef, map: &HashMap<String, Expr>) {
    if let Some(Expr::Var(arg)) = map.get(&vr.name) {
        let orig_index = vr.index.take();
        let orig_field = vr.field.take();
        let mut spliced = arg.clone();
        let tail = deepest_ref(&mut spliced);
        // The deepest node has no `.field` by construction; carry over the
        // original suffix (keep the argument's own index if it already has one).
        if tail.index.is_none() {
            tail.index = orig_index;
        }
        tail.field = orig_field;
        *vr = spliced;
    }
    if let Some(i) = &mut vr.index {
        subst_expr(i, map);
    }
    if let Some(f) = &mut vr.field {
        subst_varref(f, map);
    }
}

/// The deepest node of a varref's `.field` chain (the one whose `field` is None).
fn deepest_ref(vr: &mut VarRef) -> &mut VarRef {
    let mut cur = vr;
    while cur.field.is_some() {
        cur = cur.field.as_mut().unwrap();
    }
    cur
}
