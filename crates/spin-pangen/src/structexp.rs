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

pub(crate) fn expand_stmt(s: &mut Stmt, syms: &SymbolTable, ctx: Option<&str>) {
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
                    _ => out.push(expand_eval_arg(a, syms, ctx)),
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
        Stmt::Expr(e) | Stmt::Assign(_, e) => expand_expr(e, syms, ctx),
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
                        out.push(expand_eval_arg(a, syms, ctx));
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

/// `mk_explicit` on an `eval(<operand>)`'s operand — the last `varref` C expands under
/// `Expand_Ok` that this pass did not yet cover.
///
/// `rarg: EVAL l_par expr r_par` (spin.y:984) builds `nn(ZN, EVAL, $3, ZN)`, and `$3`
/// reached `varref: cmpnd { mk_explicit($1, Expand_Ok, NAME) }` (spin.y:538) with
/// `Expand_Ok` already raised by the enclosing `varref RCV`/`varref R_RCV` rule
/// (spin.y:588/687/693/699/843/847). So a struct-typed operand is a `,`-chain of scalar
/// leaf fields *under* the single `EVAL` node — it stays ONE receive argument spanning
/// several message fields, which is why every consumer carries its own `if
/// (v->lft->lft->ntyp == ',')` walk. [`RecvArg::EvalList`] is that shape.
///
/// A non-varref operand, or a varref that is not struct-typed, is C's plain `EVAL`
/// (`mk_explicit` returns `n` unchanged) and is passed through untouched.
///
/// **An EMPTY leaf list is also passed through**, and that is C's rule, not a defensive
/// crouch: `mk_explicit` opens with `Lextok *bld = ZN` and builds the chain in
/// `for (i = cnt-1; i >= 0; i--)` (`structs.c:632`), so `cnt == 0` runs the loop zero times
/// and it returns `ZN` — **no `,` node is created at all**, and not one of the
/// `v->lft->lft->ntyp == ','` branches this pass feeds can be entered. `Cnt_flds` sums
/// `tl->sym->nel` (`structs.c:265`), so a struct whose every field is a zero-length array
/// (`typedef T { byte a[0] }`) counts 0. Manufacturing a zero-element [`RecvArg::EvalList`]
/// for that shape would be a chain C never builds — and it panicked five consumers that
/// (correctly, per C) assume a non-empty chain.
///
/// C never reaches this at all, because `byte a[0]` is rejected far earlier with
/// `bad array size for 'a'`; the port does not yet make that rejection (a separate,
/// pre-existing gap), so it must at least not invent the node.
fn expand_eval_arg(a: RecvArg, syms: &SymbolTable, ctx: Option<&str>) -> RecvArg {
    let RecvArg::Eval(e) = &a else { return a };
    let Expr::Var(vr) = e.as_ref() else { return a };
    if !expandable_arg(syms, ctx, vr) {
        return a;
    }
    let sn = struct_name_of(syms, ctx, vr).expect("expandable_arg implies a struct type");
    let ls = leaves(syms, vr, &sn);
    if ls.is_empty() {
        return a; // `cnt == 0` -> `mk_explicit` returns ZN (structs.c:632)
    }
    RecvArg::EvalList(ls.into_iter().map(Expr::Var).collect())
}

/// Does the (already expanded) program contain a struct `eval` in a receive *statement*
/// whose renderer C cannot emit?
///
/// C has a `,`-chain case at every `'r'`/`'R'` site EXCEPT the three match tests, which
/// hand `v->lft->lft` straight to `putstmnt`:
///
/// | C site | reached by |
/// |---|---|
/// | `pangen2.c:2805` | a NON-random recv statement (`now->val == 0 \|\| == 2`) |
/// | `pangen2.c:2712` | its `TestOnly` d_step-guard twin, same `now->val` test |
/// | `pangen2.c:2681`  | the **event-trace** `'r'` renderer — **whatever `now->val` is** |
///
/// `putstmnt` has **no** `','` case, so all three fall to
/// `default: printf("spin: error, %s:%d, bad node type %d (.m)"); alldone(1)`
/// (pangen2.c:3310-3314) — node type 44 being `','`. Measured: `spin -a` on
/// `chan q=[2] of {T}; … q?eval(t)` prints `spin: error, m.pml:9, bad node type 44 (.m)`,
/// exits 1, and leaves TRUNCATED `pan.b/c/h/m/t` behind (`alldone` does not unlink, so the
/// artifacts stop mid-write).
///
/// Reproducing a partial-artifact abort is a different mechanism from this pass, so the
/// port refuses the model outright instead. That is strictly closer to C than what it did
/// before (accept, exit 0, write six `pan.*` that `gcc` rejects), and never emits bytes.
///
/// The bracketed poll `ch?[eval(<struct>)]` is NOT included: C *does* have a `,` case
/// there (`usertype2`, pangen2.c:3069-3077) and emits — uncompilable — C, which the
/// renderer reproduces byte-for-byte.
///
/// **The event-trace row is why this scans `Unit::Trace` too, and why it ignores `random`
/// there.** It finds nothing today: [`expand`] leaves trace bodies unexpanded (see its
/// `Unit::Trace` arm), so no `RecvArg::EvalList` can exist in one. It is written this way
/// so that the day a trace becomes a fully lowered ready process, the port REFUSES exactly
/// where C aborts, instead of reaching the `unreachable!()` in `putstmnt`'s event-trace
/// arm and dying with a Rust panic — the one outcome ROADMAP 1.4 established a drop-in
/// replacement may never produce.
pub(crate) fn unrenderable_struct_eval(prog: &Program) -> bool {
    // `any_recv` is `true` for the event-trace bodies (C's `:2681` has no `now->val`
    // guard) and `false` elsewhere (only C's non-random `:2805`/`:2712` are affected).
    fn in_seq(seq: &Sequence, any_recv: bool) -> bool {
        let mut hit = false;
        crate::walk::seq_visit_stmts(seq, &mut |s: &Stmt| {
            if let Stmt::Recv { args, random, .. } = s {
                if any_recv || !*random {
                    hit |= args.iter().any(|a| matches!(a, RecvArg::EvalList(_)));
                }
            }
        });
        hit
    }
    prog.0.iter().any(|u| match u {
        Unit::Proc(p) => in_seq(&p.body, false),
        Unit::Init(i) => in_seq(&i.body, false),
        Unit::Never(n) => in_seq(&n.body, false),
        Unit::Trace(t) => in_seq(&t.body, true),
        _ => false,
    })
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

    /// Render one expression the way the settr `"txt"` does, for readable assertions.
    fn render(e: &Expr) -> String {
        let mut b = Vec::new();
        crate::comment::comwork(&mut b, e, &spin_ast::MtypeTable::default());
        String::from_utf8(b).unwrap()
    }

    fn recv_args_of(prog: &Program, proc: &str) -> Vec<RecvArg> {
        for u in &prog.0 {
            let body = match u {
                Unit::Init(i) if proc == ":init:" => &i.body,
                Unit::Proc(p) if p.name == proc => &p.body,
                _ => continue,
            };
            for step in &body.0 {
                if let StepKind::Stmt(Stmt::Recv { args, .. }) = &step.kind {
                    return args.clone();
                }
            }
        }
        Vec::new()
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

    /// `eval(<struct>)` becomes ONE argument carrying the leaf chain (C keeps the `,`
    /// under the single `EVAL` node), while `eval(<scalar>)` is left as a plain `Eval`.
    #[test]
    fn struct_eval_operand_expands_into_one_evallist_arg() {
        let prog = build(
            "typedef T { byte a; byte b; }\n\
             chan q = [2] of { T };\n\
             init { T t; byte v; q??eval(t), eval(v) }",
        );
        let syms = spin_sym::build(&prog);
        let out = expand(prog, &syms);
        let args = recv_args_of(&out, ":init:");
        assert_eq!(args.len(), 2, "the struct eval must stay ONE argument");
        match &args[0] {
            RecvArg::EvalList(es) => assert_eq!(
                es.iter().map(render).collect::<Vec<_>>(),
                vec!["t.a", "t.b"]
            ),
            other => panic!("expected an EvalList, got {other:?}"),
        }
        assert!(matches!(&args[1], RecvArg::Eval(e) if render(e) == "v"));
    }

    /// A struct whose leaf list is EMPTY must NOT become an `EvalList`: `mk_explicit`'s
    /// `for (i = cnt-1; i >= 0; i--)` never runs at `cnt == 0` and returns `ZN`
    /// (structs.c:632), so C builds no `,` node and no consumer can index one.
    #[test]
    fn zero_field_struct_eval_builds_no_chain() {
        for src in [
            "typedef T { byte a[0]; }\nchan q = [2] of { T };\ninit { T t; q??eval(t) }",
            // the same, one level down: an all-zero-array nested struct also counts 0
            "typedef I { byte a[0]; }\ntypedef T { I i; }\n\
             chan q = [2] of { T };\ninit { T t; q??eval(t) }",
        ] {
            let prog = build(src);
            let syms = spin_sym::build(&prog);
            let out = expand(prog, &syms);
            let args = recv_args_of(&out, ":init:");
            assert!(
                args.iter().all(|a| !matches!(a, RecvArg::EvalList(_))),
                "an empty leaf list must stay a plain Eval, got {args:?}"
            );
        }
    }

    /// The refusal, and the fix it guards, pinned end-to-end at the `generate` boundary.
    ///
    /// Both halves matter and neither is covered by a golden: the corpus contains no
    /// struct `eval` at all, so without this a regression to the old SILENT ACCEPT (six
    /// `pan.*` that `gcc` rejects) — or forward into a panic — moves no lane. The
    /// `tests/reject/MANIFEST.txt` row covers the CLI 5-tuple; this covers the library.
    #[test]
    fn generate_refuses_the_unrenderable_form_and_expands_the_renderable_one() {
        let hdr = "typedef T { byte a; byte b; }\nchan q = [2] of { T };\n";

        let refused = build(&format!(
            "{hdr}active proctype P() {{ T t; q!t; q?eval(t) }}"
        ));
        match crate::generate(&refused, "m.pml") {
            Err(crate::Error::Unsupported(w)) => {
                assert!(w.contains("eval(<struct>)"), "unexpected refusal text: {w}")
            }
            other => panic!("a non-random struct eval must be refused, got {other:?}"),
        }

        let ok = build(&format!(
            "{hdr}active proctype P() {{ T t; q!t; q??eval(t) }}"
        ));
        let pan = crate::generate(&ok, "m.pml").expect("the random form must still generate");
        // One `, 1, <leaf>` pair per leaf field (pangen2.c:2822-2829) — the oracle's exact
        // bytes — and `unrecv` re-sending the FIRST leaf (pangen4.c:99-101).
        let m = String::from_utf8_lossy(&pan.pan_m).into_owned();
        let b = String::from_utf8_lossy(&pan.pan_b).into_owned();
        assert!(
            m.contains("Q_has(now.q, 1, ((int)((P0 *)_this)->t.a), 1, ((int)((P0 *)_this)->t.b))"),
            "pan.m lost the per-leaf Q_has expansion:\n{m}"
        );
        assert!(
            b.contains("unrecv(now.q, XX-1, 0, ((int)((P0 *)_this)->t.a), 1);"),
            "pan.b lost the first-leaf unrecv:\n{b}"
        );
    }

    /// The refusal gate fires for the three renderers C cannot emit — a NON-random recv
    /// statement, its `TestOnly` twin, and an event-trace body at ANY `random` — and not
    /// for the random forms C does emit.
    #[test]
    fn unrenderable_struct_eval_is_detected_and_renderable_is_not() {
        let hdr = "typedef T { byte a; byte b; }\nchan q = [2] of { T };\n";
        for (src, want) in [
            ("init { T t; q?eval(t) }", true),
            ("init { T t; q?<eval(t)> }", true),
            ("init { T t; q??eval(t) }", false),
            ("init { T t; q??<eval(t)> }", false),
            ("init { byte v; q?eval(v) }", false),
            // A zero-leaf struct builds no chain at all, so nothing to refuse.
            (
                "typedef Z { byte z[0]; }\nchan p = [2] of { Z };\ninit { Z t; p?eval(t) }",
                false,
            ),
        ] {
            let prog = build(&format!("{hdr}{src}"));
            let syms = spin_sym::build(&prog);
            let out = expand(prog, &syms);
            assert_eq!(
                unrenderable_struct_eval(&out),
                want,
                "gate verdict for {src:?}"
            );
        }
    }

    /// The event-trace arm of the gate, exercised directly: `expand` deliberately leaves
    /// `Unit::Trace` bodies alone, so the arm cannot fire through the normal pipeline
    /// today. Build the expanded shape by hand and assert the gate would refuse it —
    /// C's `:2681` renderer has no `,` case and no `now->val` guard, so this is the
    /// difference between refusing and hitting `putstmnt`'s `unreachable!()`.
    #[test]
    fn gate_refuses_a_struct_eval_in_an_event_trace_at_any_random() {
        for random in [false, true] {
            let prog = build(
                "typedef T { byte a; byte b; }\nchan q = [2] of { T };\n\
                 active proctype P() { T t; q!t }\ntrace { q?eval(t) }",
            );
            let syms = spin_sym::build(&prog);
            let mut out = expand(prog, &syms);
            let mut planted = false;
            for u in &mut out.0 {
                if let Unit::Trace(t) = u {
                    for step in &mut t.body.0 {
                        if let StepKind::Stmt(Stmt::Recv {
                            args, random: r, ..
                        }) = &mut step.kind
                        {
                            *r = random;
                            *args = vec![RecvArg::EvalList(vec![
                                Expr::Var(VarRef::scalar("x")),
                                Expr::Var(VarRef::scalar("y")),
                            ])];
                            planted = true;
                        }
                    }
                }
            }
            assert!(planted, "the trace body did not parse into a Recv");
            assert!(
                unrenderable_struct_eval(&out),
                "an event-trace struct eval must be refused at random={random}"
            );
        }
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
