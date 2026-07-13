//! Expand a struct-typed channel send/receive argument into its scalar leaf
//! fields — C's `expand`/`mk_explicit` (`Src/structs.c:576-643`), driven at parse
//! time by `Expand_Ok` (spin.y:399 for send args, spin.y:588 for recv args).
//!
//! A `chan x = [N] of { m }` carries a whole `m` per slot, but the transition
//! machinery only ever moves *scalar* values: C rewrites `x!foo` into
//! `x!foo.b,foo.i,foo.c` (one arg per scalar leaf, in field-declaration order,
//! recursively through nested structs) and likewise `x?foo`. Run this on the
//! *lowered* program before flow build so every downstream renderer (settr `"txt"`,
//! `qsend`/`qrecv`, undo arity) sees the already-expanded scalar arg list — exactly
//! as C's later passes do.
//!
//! Only a struct-*typed* argument expands; an already-explicit scalar leaf
//! (`foo.b`) is left alone (C's `is_explicit`, structs.c:560). Expansion is
//! independent of `for`/`select` — C's `in_for` guard suppresses expansion only
//! inside a `for (v in ch)` header, never for a plain send/receive.

use spin_ast::{Expr, Program, RecvArg, Sequence, StepKind, Stmt, Unit, VarRef};
use spin_sym::{SymbolTable, STRUCT};

/// Rewrite every struct-typed send/receive argument in the flowed units into its
/// scalar leaf-field list. `syms` supplies the struct layouts and per-context type
/// resolution (a proctype's locals shadow globals, like C's `lookup`).
pub(crate) fn expand(mut prog: Program, syms: &SymbolTable) -> Program {
    for unit in &mut prog.0 {
        match unit {
            Unit::Proc(p) => expand_seq(&mut p.body, syms, Some(&p.name)),
            // `init`/`never` use the fixed context names the C lexer gives them
            // (matching `spin_sym::build`), so a local struct var resolves.
            Unit::Init(i) => {
                let body = &mut i.body;
                expand_seq(body, syms, Some(":init:"));
            }
            Unit::Never(n) => {
                let ctx = n.name.clone();
                expand_seq(&mut n.body, syms, Some(&ctx));
            }
            // A trace is a ready process too (spin.y:244); no corpus trace uses a
            // struct channel, and `spin_sym::build` does not register trace locals,
            // so leave trace bodies unexpanded (faithfulness gap noted, not a hazard:
            // an unexpanded struct arg would simply keep the walker's existing bail).
            _ => {}
        }
    }
    prog
}

fn expand_seq(seq: &mut Sequence, syms: &SymbolTable, ctx: Option<&str>) {
    for step in &mut seq.0 {
        if let StepKind::Stmt(s) = &mut step.kind {
            expand_stmt(s, syms, ctx);
        }
    }
}

fn expand_stmt(s: &mut Stmt, syms: &SymbolTable, ctx: Option<&str>) {
    match s {
        Stmt::Send { args, .. } => {
            let mut out: Vec<Expr> = Vec::with_capacity(args.len());
            for a in args.drain(..) {
                match &a {
                    Expr::Var(vr) if expandable_arg(syms, ctx, vr) => {
                        let sn = struct_name_of(syms, ctx, vr).unwrap();
                        for leaf in leaves(syms, vr, &sn) {
                            out.push(Expr::Var(leaf));
                        }
                    }
                    // A struct arg with an unexpandable shape (array-of-struct, which C's
                    // `Cnt_flds` fatals on, structs.c:258) is left intact so the walker's
                    // defensive `seq_has_struct_chan_arg` gate bails — never wrong bytes.
                    _ => out.push(a),
                }
            }
            *args = out;
        }
        Stmt::Recv { args, .. } => {
            let mut out: Vec<RecvArg> = Vec::with_capacity(args.len());
            for a in args.drain(..) {
                match &a {
                    RecvArg::Var(vr) if expandable_arg(syms, ctx, vr) => {
                        let sn = struct_name_of(syms, ctx, vr).unwrap();
                        for leaf in leaves(syms, vr, &sn) {
                            out.push(RecvArg::Var(leaf));
                        }
                    }
                    _ => out.push(a),
                }
            }
            *args = out;
        }
        // `run Q(structvar)` — C's Expand_Ok (spin.y:830) expands a struct ACTUAL into
        // its scalar leaves at parse time, exactly like a send arg (the callee's struct
        // FORMAL is kept whole in the P-struct; genaddproc assigns par%d per leaf). A run
        // can be a bare guard (`Stmt::Expr(Run)`), a captured pid (`Assign(_, Run)`), or
        // returned. The SAME Expand_Ok also fires around a poll `ch?[args]`'s rargs
        // (spin.y `'R'` rule), so a struct poll arg is leaf-expanded too — both handled
        // by the recursive [`expand_expr`] (a poll can be nested in any guard). (§3.7)
        Stmt::Expr(e) | Stmt::Assign(_, e) | Stmt::Return(e) => expand_expr(e, syms, ctx),
        // Recurse into compound statements (a send/recv can be nested anywhere).
        Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
            opts.iter_mut().for_each(|o| expand_seq(o, syms, ctx))
        }
        Stmt::Atomic(b, ..) | Stmt::DStep(b, ..) | Stmt::Block(b, ..) => expand_seq(b, syms, ctx),
        Stmt::Unless { body, escape } => {
            expand_stmt(body, syms, ctx);
            expand_stmt(escape, syms, ctx);
        }
        Stmt::For { body, .. } => expand_seq(body, syms, ctx),
        Stmt::Label {
            body: Some(inner), ..
        } => expand_stmt(inner, syms, ctx),
        _ => {}
    }
}

/// Recursively expand struct-typed `run` and poll (`ch?[args]` / `ch??[args]`)
/// arguments in an expression, in place — C's Expand_Ok `mk_explicit` path, which
/// fires at parse time around BOTH a run's args (spin.y:830) and a poll's rargs (the
/// `'R'` rule). A run arg expands only when the struct is FLAT (all-scalar): C's
/// genaddproc fatals on an array in a parameter list (pangen1.c:1172). A poll arg
/// expands like a recv arg (the looser [`expandable_arg`], which allows a scalar-array
/// field). Both recurse — a poll can be nested arbitrarily deep in a guard expression.
fn expand_expr(e: &mut Expr, syms: &SymbolTable, ctx: Option<&str>) {
    match e {
        Expr::Run { args, .. } => {
            let mut out: Vec<Expr> = Vec::with_capacity(args.len());
            for mut a in args.drain(..) {
                match &a {
                    Expr::Var(vr)
                        if struct_name_of(syms, ctx, vr)
                            .is_some_and(|sn| flat_expandable(syms, &sn)) =>
                    {
                        let sn = struct_name_of(syms, ctx, vr).unwrap();
                        for leaf in leaves(syms, vr, &sn) {
                            out.push(Expr::Var(leaf));
                        }
                    }
                    _ => {
                        expand_expr(&mut a, syms, ctx);
                        out.push(a);
                    }
                }
            }
            *args = out;
        }
        Expr::Recv { args, .. } => {
            let mut out: Vec<RecvArg> = Vec::with_capacity(args.len());
            for mut a in args.drain(..) {
                match &a {
                    RecvArg::Var(vr) if expandable_arg(syms, ctx, vr) => {
                        let sn = struct_name_of(syms, ctx, vr).unwrap();
                        for leaf in leaves(syms, vr, &sn) {
                            out.push(RecvArg::Var(leaf));
                        }
                    }
                    _ => {
                        if let RecvArg::Eval(x) | RecvArg::Const(x) = &mut a {
                            expand_expr(x, syms, ctx);
                        }
                        out.push(a);
                    }
                }
            }
            *args = out;
        }
        Expr::Bin(_, l, r) => {
            expand_expr(l, syms, ctx);
            expand_expr(r, syms, ctx);
        }
        Expr::Un(_, x) | Expr::Enabled(x) | Expr::PcValue(x) | Expr::GetPriority(x) => {
            expand_expr(x, syms, ctx)
        }
        Expr::Cond(c, t, f) => {
            expand_expr(c, syms, ctx);
            expand_expr(t, syms, ctx);
            expand_expr(f, syms, ctx);
        }
        _ => {}
    }
}

/// A struct type is FLAT-expandable iff every field (recursively) is a scalar non-array.
/// This is the constraint a struct *parameter* must satisfy — C's genaddproc fatals on
/// an array in a parameter list (pangen1.c:1172), so a `run` actual (and its matching
/// formal) may only be leaf-expanded when the struct is flat. Stricter than
/// [`expandable`], which allows a scalar-array field in a send/recv message.
fn flat_expandable(syms: &SymbolTable, struct_name: &str) -> bool {
    match syms.struct_def(struct_name) {
        Some(sd) => sd.fields.iter().all(|f| {
            !(f.is_array || f.nel > 1)
                && match &f.user_type {
                    Some(ut) => flat_expandable(syms, ut),
                    None => true,
                }
        }),
        None => false,
    }
}

/// Whether a send/recv arg is a struct that this pass can faithfully expand — a
/// struct-typed ref whose type contains no array-of-struct field (C's `Cnt_flds`
/// fatals on an array of structures, structs.c:258, so such a model is invalid; we
/// decline to expand it and let the walker bail rather than emit a wrong field list).
fn expandable_arg(syms: &SymbolTable, ctx: Option<&str>, vr: &VarRef) -> bool {
    match struct_name_of(syms, ctx, vr) {
        Some(sn) => expandable(syms, &sn),
        None => false,
    }
}

/// A struct type is expandable iff every field is a scalar/scalar-array, or a
/// (non-array) nested struct that is itself expandable. An array-of-struct field
/// makes it unexpandable (C fatals in `Cnt_flds`).
fn expandable(syms: &SymbolTable, struct_name: &str) -> bool {
    match syms.struct_def(struct_name) {
        Some(sd) => sd.fields.iter().all(|f| match &f.user_type {
            Some(ut) => !(f.is_array || f.nel > 1) && expandable(syms, ut),
            None => true,
        }),
        None => false,
    }
}

/// The typedef name of the *leaf* a varref names, if that leaf is a struct — else
/// `None`. Walks `.field` chains through struct layouts like `resolve`, but returns
/// the struct type (which `RefInfo` drops). A bare struct var (`foo`) or a
/// struct-typed field (`foo.sub`) yields `Some(typename)`; a scalar leaf (`foo.b`)
/// yields `None`, so `mk_explicit`'s "already explicit" case is a no-op here.
fn struct_name_of(syms: &SymbolTable, ctx: Option<&str>, vr: &VarRef) -> Option<String> {
    let base = syms.lookup(ctx, &vr.name)?;
    let mut user = base.user_type.clone();
    let mut field = vr.field.as_deref();
    while let Some(f) = field {
        let sd = syms.struct_def(user.as_deref()?)?;
        user = sd
            .fields
            .iter()
            .find(|x| x.name == f.name)?
            .user_type
            .clone();
        field = f.field.as_deref();
    }
    // A struct type_code without a resolvable layout is not expandable.
    if base.type_code == STRUCT || user.is_some() {
        user
    } else {
        None
    }
}

/// The scalar leaf-field refs of struct `struct_name` under `base`, in declaration
/// order (`Cnt_flds`/`retrieve`, structs.c:531/632). A nested struct recurses; a
/// scalar array field yields one indexed leaf per element (`retrieve` sets the
/// element index); a plain scalar yields `base.field` with no index (C's `putname`
/// omits `[0]` for a non-array field).
fn leaves(syms: &SymbolTable, base: &VarRef, struct_name: &str) -> Vec<VarRef> {
    let mut out = Vec::new();
    let Some(sd) = syms.struct_def(struct_name) else {
        return out;
    };
    for f in &sd.fields {
        if let Some(ut) = &f.user_type {
            // Nested struct: `base.f`, then recurse into its leaves.
            let sub = append_field(base, VarRef::scalar(&f.name));
            out.extend(leaves(syms, &sub, ut));
        } else if f.is_array || f.nel > 1 {
            for k in 0..f.nel {
                let mut leaf = VarRef::scalar(&f.name);
                leaf.index = Some(Box::new(Expr::Const(k as i64)));
                out.push(append_field(base, leaf));
            }
        } else {
            out.push(append_field(base, VarRef::scalar(&f.name)));
        }
    }
    out
}

/// `base` with `leaf` appended at the deepest `.field` position — deep-copies `base`
/// and extends its field chain (`foo` + `b` -> `foo.b`; `foo.sub` + `a` -> `foo.sub.a`).
fn append_field(base: &VarRef, leaf: VarRef) -> VarRef {
    let mut root = base.clone();
    let mut cur = &mut root;
    while cur.field.is_some() {
        cur = cur.field.as_mut().unwrap();
    }
    cur.field = Some(Box::new(leaf));
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use spin_ast::Step;

    /// Parse + lower a model and return its symbol table for expansion tests.
    fn build(src: &str) -> Program {
        let pre = format!("{src}\n");
        spin_parser::parse_program(&pre).expect("parse")
    }

    fn send_args_of(prog: &Program, proc: &str) -> Vec<String> {
        for u in &prog.0 {
            let body = match u {
                Unit::Init(i) if proc == ":init:" => &i.body,
                Unit::Proc(p) if p.name == proc => &p.body,
                _ => continue,
            };
            for step in &body.0 {
                if let StepKind::Stmt(Stmt::Send { args, .. }) = &step.kind {
                    return args
                        .iter()
                        .map(|a| {
                            let mut b = Vec::new();
                            crate::comment::comwork(&mut b, a, &spin_ast::MtypeTable::default());
                            String::from_utf8(b).unwrap()
                        })
                        .collect();
                }
            }
        }
        Vec::new()
    }

    /// A struct-typed send arg expands to one scalar leaf per field, in order.
    #[test]
    fn struct_send_arg_expands_to_leaves() {
        let prog = build(
            "typedef m { bool b; int i; chan c; }\n\
             chan x = [8] of { m };\n\
             init { m foo; x!foo }",
        );
        let syms = spin_sym::build(&prog);
        let out = expand(prog, &syms);
        assert_eq!(
            send_args_of(&out, ":init:"),
            vec!["foo.b", "foo.i", "foo.c"]
        );
    }

    /// A nested struct expands recursively; a scalar leaf arg is left alone.
    #[test]
    fn nested_struct_expands_recursively() {
        let prog = build(
            "typedef inner { bool a; byte z; }\n\
             typedef outer { inner sub; int q; }\n\
             chan x = [2] of { outer };\n\
             init { outer foo; x!foo }",
        );
        let syms = spin_sym::build(&prog);
        let out = expand(prog, &syms);
        assert_eq!(
            send_args_of(&out, ":init:"),
            vec!["foo.sub.a", "foo.sub.z", "foo.q"]
        );
    }

    /// A non-struct arg is untouched, and an already-explicit scalar leaf does not
    /// re-expand.
    #[test]
    fn scalar_and_explicit_args_untouched() {
        let prog = build(
            "typedef m { bool b; int i; }\n\
             chan x = [8] of { int };\n\
             init { m foo; int k; x!foo.i, k }",
        );
        let syms = spin_sym::build(&prog);
        let out = expand(prog, &syms);
        assert_eq!(send_args_of(&out, ":init:"), vec!["foo.i", "k"]);
    }

    // Silence unused-import warnings if the parser shape changes.
    #[allow(dead_code)]
    fn _touch(_: Step) {}
}
