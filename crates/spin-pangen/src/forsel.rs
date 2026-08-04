//! `for (var in channel)` lowering — C's `for_index` STRUCT branch (flow.c:966-1021)
//! plus `for_body` (flow.c:1046). A pre-flow AST pass, run after `spin_sym::build` and
//! **before** [`crate::structexp`] so the synthesized `chan?var`/`chan!var` (which carry
//! the struct index variable) get expanded into their scalar leaf fields exactly like a
//! source-level struct send/recv.
//!
//! C lowers this during parsing:
//! ```text
//! for (goo in ch) { BODY }   =>   _f0r_t3mp<scope> = 0;
//!                                 do
//!                                 :: (_f0r_t3mp<scope> < len(ch)) ->
//!                                    ch ? goo; ch ! goo;   /* pop + push back = rotate */
//!                                    BODY;
//!                                    _f0r_t3mp<scope> = (_f0r_t3mp<scope> + 1)
//!                                 :: else -> break
//!                                 od
//! ```
//! The synthetic counter is named `_f0r_t3mp` + `CurScope` (the block-scope path captured
//! at parse time, [`ForRange::In`]'s string) and typed `byte` (`short` if the channel has
//! more than 255 slots, flow.c:1002). Its state-vector member name gets C's block-scope
//! `bscp` prefix when it lives in a nested block (see [`mangle_temp_name`]).
//!
//! The for-in-*array* and for-range/`select` forms are NOT touched here — they reuse the
//! user's index variable and are lowered in `spin_flow::build` (`build_for_in`'s array
//! branch / `build_for_range` / `build_select`). Discrimination matches C's `for_index`:
//! the index variable's type is `STRUCT` ⇒ for-in-channel.
//!
//! ZERO-CORPUS GAP (codex review): a for-in-channel inside an `inline` captures its
//! `CurScope` when the inline *definition* is parsed, whereas C re-lexes the inline body at
//! each call site (`pickup_inline`), so C's `for_index` sees the call-site braces. The temp
//! name (and its state-vector member) would then differ. No corpus model puts a `for` in an
//! inline; a faithful fix would re-derive the scope during the AST-level inline expansion.

use std::collections::HashMap;

use spin_ast::{
    BinOp, Decl, Expr, ForRange, Init, Program, RecvArg, Sequence, Step, StepKind, Stmt, Unit,
    VarRef,
};
use spin_sym::{Symbol, SymbolTable, BYTE, CHAN, SHORT, STRUCT};

/// Lower every `for (structvar in chan)` in the program to its counting `do`-loop,
/// returning the rewritten program and the synthetic counter symbols to register in the
/// symbol table (in the order C interns them: outer loop before the nested loops it
/// contains, so `all_names` — hence the P-struct / `dolocal` order — matches).
pub fn lower(prog: Program, syms: &SymbolTable) -> (Program, Vec<Symbol>) {
    let chan_bufs = collect_chan_bufs(&prog);
    let mut temps: Vec<Symbol> = Vec::new();
    // Preserve the inline-actual read set (finding 017); parse diagnostics (`.2`)
    // stay on the original program, so we drop them here.
    let spin_ast::Program(mut units, reads, _diags, actuals, ret_ctxs, _dump, _dlabels, _sc0) =
        prog;
    for unit in &mut units {
        match unit {
            Unit::Proc(p) => lower_seq(&mut p.body, Some(&p.name), syms, &chan_bufs, &mut temps),
            Unit::Init(i) => lower_seq(&mut i.body, Some(":init:"), syms, &chan_bufs, &mut temps),
            Unit::Never(n) => lower_seq(&mut n.body, Some(&n.name), syms, &chan_bufs, &mut temps),
            _ => {}
        }
    }
    // `.3` (inline call-site actuals) and `.4` (return-inline contexts) are preserved
    // through lowering — the k-gate / W20 per-caller remote effects
    // (`collect_check2`/`body_refs_remote`/`put_pinit`) run on the lowered program.
    (
        Program(
            units,
            reads,
            Vec::new(),
            actuals,
            ret_ctxs,
            Vec::new(),
            Vec::new(),
            0,
        ),
        temps,
    )
}

/// Lower every for-in-channel step in `seq` (recursing into every nested body first so an
/// inner loop is fully lowered before its enclosing loop, and so nested loops in
/// non-channel `for`/`if`/`do`/`atomic`/`unless` bodies are reached too).
fn lower_seq(
    seq: &mut Sequence,
    ctx: Option<&str>,
    syms: &SymbolTable,
    chan_bufs: &HashMap<(Option<String>, String), i64>,
    temps: &mut Vec<Symbol>,
) {
    let mut out: Vec<Step> = Vec::with_capacity(seq.0.len());
    for mut step in seq.0.drain(..) {
        // Is this a for-in-channel? (index var is a STRUCT — C's `for_index` test.)
        let is_chan_for = matches!(
            &step.kind,
            StepKind::Stmt(Stmt::For { var, range: ForRange::In(..), .. })
                if syms.resolve(ctx, var).map(|r| r.type_code) == Some(STRUCT)
        );
        if is_chan_for {
            let head = step_meta(&step);
            let StepKind::Stmt(Stmt::For {
                var,
                range,
                mut body,
                end_line,
                end_file,
            }) = step.kind
            else {
                unreachable!()
            };
            let ForRange::In(src, scope) = range else {
                unreachable!()
            };
            // C creates the counter (for_index) BEFORE parsing the body, then the body's
            // own nested loops are lowered as they parse — so register this temp first,
            // then recurse. Keeps `all_names` order = outer-before-inner.
            let temp = make_temp(ctx, &scope, &src, chan_bufs, temps);
            lower_seq(&mut body, ctx, syms, chan_bufs, temps);
            let close = StepMeta {
                line: end_line,
                file: end_file,
            };
            let (assign, do_step) = build_for_in_channel(&head, &close, &temp, &var, &src, body);
            out.push(assign);
            out.push(do_step);
        } else {
            // Not a for-in-channel: recurse into any nested bodies, keep the step.
            if let StepKind::Stmt(s) = &mut step.kind {
                lower_stmt_children(s, ctx, syms, chan_bufs, temps);
            }
            out.push(step);
        }
    }
    seq.0 = out;
}

/// Recurse into a statement's child sequences to lower nested for-in-channels.
fn lower_stmt_children(
    s: &mut Stmt,
    ctx: Option<&str>,
    syms: &SymbolTable,
    chan_bufs: &HashMap<(Option<String>, String), i64>,
    temps: &mut Vec<Symbol>,
) {
    match s {
        Stmt::If(opts, ..) | Stmt::Do(opts, ..) => {
            opts.iter_mut()
                .for_each(|o| lower_seq(o, ctx, syms, chan_bufs, temps));
        }
        Stmt::Atomic(b, ..) | Stmt::DStep(b, ..) | Stmt::Block(b, ..) => {
            lower_seq(b, ctx, syms, chan_bufs, temps)
        }
        Stmt::For { body, .. } => lower_seq(body, ctx, syms, chan_bufs, temps),
        Stmt::Unless { body, escape } => {
            lower_stmt_children(body, ctx, syms, chan_bufs, temps);
            lower_stmt_children(escape, ctx, syms, chan_bufs, temps);
        }
        Stmt::Label {
            body: Some(inner), ..
        } => lower_stmt_children(inner, ctx, syms, chan_bufs, temps),
        _ => {}
    }
}

/// `for_index`'s struct-index branch requires a CHANNEL source (`a5->sym->type != CHAN`
/// -> `for ( %s in .channel_name ) { ... }`, flow.c:981-983). C decides this at PARSE
/// time, for every mode; the port's simulator gets it from `spin_flow`'s own `for_index`
/// port, but the GENERATION path rewrites the loop here first, so the check has to run
/// as a pre-pass — before [`lower`] erases the construct.
///
/// Returns the offending index variable and its line.
///
/// RESIDUAL: C's two further checks on the channel — `bad channel type %s in for` (it
/// must carry exactly one STRUCT message field, flow.c:986-991) and `type of %s does not
/// match chan` (`match_struct`, flow.c:993) — need the channel's message-type list, which
/// the symbol table does not carry per-symbol. Both stay accepted.
pub(crate) fn check_chan_source(prog: &Program, syms: &SymbolTable) -> Option<(String, u32)> {
    fn seq(s: &Sequence, ctx: Option<&str>, syms: &SymbolTable) -> Option<(String, u32)> {
        s.0.iter().find_map(|step| match &step.kind {
            StepKind::Stmt(st) => stmt(st, step.line, ctx, syms),
            _ => None,
        })
    }
    fn stmt(s: &Stmt, line: u32, ctx: Option<&str>, syms: &SymbolTable) -> Option<(String, u32)> {
        if let Stmt::For {
            var,
            range: ForRange::In(src, _),
            ..
        } = s
        {
            let idx_struct = syms.resolve(ctx, var).map(|r| r.type_code) == Some(STRUCT);
            let src_chan = syms
                .lookup(ctx, &src.name)
                .is_some_and(|sy| sy.type_code == CHAN);
            if idx_struct && !src_chan {
                return Some((var.name.clone(), line));
            }
        }
        match s {
            Stmt::If(opts, ..) | Stmt::Do(opts, ..) => opts.iter().find_map(|o| seq(o, ctx, syms)),
            Stmt::Atomic(b, ..) | Stmt::DStep(b, ..) | Stmt::Block(b, ..) => seq(b, ctx, syms),
            Stmt::For { body, .. } => seq(body, ctx, syms),
            Stmt::Unless { body, escape } => {
                stmt(body, line, ctx, syms).or_else(|| stmt(escape, line, ctx, syms))
            }
            Stmt::Label {
                body: Some(inner), ..
            } => stmt(inner, line, ctx, syms),
            _ => None,
        }
    }
    prog.0.iter().find_map(|u| match u {
        Unit::Proc(p) => seq(&p.body, Some(&p.name), syms),
        Unit::Init(i) => seq(&i.body, Some(":init:"), syms),
        Unit::Never(n) => seq(&n.body, Some(&n.name), syms),
        _ => None,
    })
}

/// (line, file) of the `for` head — C stamps every synthesized node with `lineno` at
/// `for_index`/`for_body` time, i.e. the `for` keyword's line (the body statements keep
/// their own).
struct StepMeta {
    line: u32,
    file: Option<String>,
}

fn step_meta(step: &Step) -> StepMeta {
    StepMeta {
        line: step.line,
        file: step.file.clone(),
    }
}

/// Create (and register, unless an identical one already exists) the `_f0r_t3mp` counter
/// symbol for a for-in-channel at block scope `scope`, iterating channel `src`.
fn make_temp(
    ctx: Option<&str>,
    scope: &str,
    src: &VarRef,
    chan_bufs: &HashMap<(Option<String>, String), i64>,
    temps: &mut Vec<Symbol>,
) -> VarRef {
    let name = mangle_temp_name(scope);
    // C: `z0->val > 255 ? SHORT : BYTE` (flow.c:1002) — the counter must hold a slot index.
    // `a5->sym` is the resolved channel (lookup: same-context first, then global), so a
    // proctype iterating a GLOBAL channel still sizes off that channel — fall back to the
    // global (`None`) decl when there is no same-context one.
    let buf = chan_bufs
        .get(&(ctx.map(str::to_string), src.name.clone()))
        .or_else(|| chan_bufs.get(&(None, src.name.clone())))
        .copied()
        .unwrap_or(0);
    let type_code = if buf > 255 { SHORT } else { BYTE };
    // C's `lookup` reuses an existing same-name/same-context symbol (two sibling loops at the
    // same scope share one counter); dedupe to match `all_names`. But C's `for_index` re-sets
    // `sp->type` off THIS loop's channel buffer on EVERY call (flow.c:1002), so the LAST
    // sibling loop's size wins — update the existing temp's type_code, don't keep the first
    // (F3: a small-buffer loop then a >255-buffer loop makes the shared counter SHORT).
    if let Some(t) = temps
        .iter_mut()
        .find(|t| t.name == name && t.context.as_deref() == ctx)
    {
        t.type_code = type_code;
    } else {
        let mut sym = Symbol::new(name.clone(), type_code);
        sym.context = ctx.map(str::to_string);
        // C's `for_index` creates the counter via `lookup`, not the declaration rule, so its
        // `ini` stays NULL — `put_pinit` emits no `= 0` for it (the loop's runtime `temp = 0`
        // initializes it). Distinct from a source `byte b;`, whose `ini` defaults to `CONST 0`.
        sym.no_init = true;
        temps.push(sym);
    }
    VarRef::scalar(name)
}

/// C's block-scope name mangling (`sym.c:55-82`): a local's state-vector member name gets
/// its `bscp` (block-scope path) prepended UNLESS the block is the proctype's own top
/// level. The counter's raw name is `_f0r_t3mp` + scope; the top-level test reduces to
/// "does the scope have more than one level" — a single-level scope (`_2_`) is the
/// proctype base (no prefix), a deeper scope (`_2_4_`) gets the prefix.
fn mangle_temp_name(scope: &str) -> String {
    let raw = format!("_f0r_t3mp{scope}");
    let levels = scope.split('_').filter(|s| !s.is_empty()).count();
    if levels > 1 {
        format!("{scope}{raw}")
    } else {
        raw
    }
}

/// Build the two replacement steps for a for-in-channel: the `counter = 0` initializer and
/// the `do` loop. C splits the line stamping: nodes built from the index var / channel
/// tokens (`for_index`: counter init, `<` guard, recv, send, `counter++`) take the `for`
/// HEAD line (`head`); the structural nodes `for_body` builds with bare `nn(ZN,…)` (`do`,
/// join, `else`, `goto :b`) take `lineno` at `for_body` time — the for-body CLOSING `}`
/// (`close`). The `body`'s own steps keep their own lines.
fn build_for_in_channel(
    head: &StepMeta,
    close: &StepMeta,
    temp: &VarRef,
    var: &VarRef,
    src: &VarRef,
    body: Sequence,
) -> (Step, Step) {
    let at_head = |s: Stmt| Step::new_at(head.line, head.file.clone(), StepKind::Stmt(s));
    let at_close = |s: Stmt| Step::new_at(close.line, close.file.clone(), StepKind::Stmt(s));

    // Main option: (counter < len(src)); src?var; src!var; BODY; counter++ — all `for_index`
    // nodes at the head line (the body keeps its own).
    let guard = Stmt::Expr(Box::new(Expr::Bin(
        BinOp::Lt,
        Box::new(Expr::Var(temp.clone())),
        Box::new(Expr::Len(src.clone())),
    )));
    let recv = Stmt::Recv {
        chan: src.clone(),
        args: vec![RecvArg::Var(var.clone())],
        random: false,
        poll: false,
    };
    let send = Stmt::Send {
        chan: src.clone(),
        args: vec![Expr::Var(var.clone())],
        sorted: false,
    };
    let mut main = vec![at_head(guard), at_head(recv), at_head(send)];
    main.extend(body.0);
    main.push(at_head(Stmt::Incr(temp.clone())));

    // Else option: else -> break (C's `for_body(_, with_else=1)`) — `for_body` nodes at the
    // for-body close line.
    let els = vec![at_close(Stmt::Else), at_close(Stmt::Break)];

    // The `do` (its head + break-target) is a `for_body` node → close line; its `Stmt::Do`
    // end-line (the last option's join lookahead) is also the close line.
    let do_stmt = Stmt::Do(
        vec![Sequence(main), Sequence(els)],
        close.line,
        close.file.clone(),
    );
    let assign = at_head(Stmt::Assign(temp.clone(), Box::new(Expr::Const(0))));
    (
        assign,
        Step::new_at(close.line, close.file.clone(), StepKind::Stmt(do_stmt)),
    )
}

/// Map every declared channel's `(context, name)` to its buffer length (slot count), so
/// [`make_temp`] can size the counter. Scans global decls, proctype params, and every
/// proctype/init/never body's declaration steps (channels are usually declared local).
fn collect_chan_bufs(prog: &Program) -> HashMap<(Option<String>, String), i64> {
    fn scan_decl(m: &mut HashMap<(Option<String>, String), i64>, ctx: Option<&str>, d: &Decl) {
        for v in &d.vars {
            if let Some(Init::Chan(ci)) = &v.init {
                if let Some(len) = spin_ast::fold_const(&ci.len) {
                    m.insert((ctx.map(str::to_string), v.name.clone()), len as i64);
                }
            }
        }
    }
    fn scan_body(
        m: &mut HashMap<(Option<String>, String), i64>,
        ctx: Option<&str>,
        body: &Sequence,
    ) {
        for step in &body.0 {
            if let StepKind::Decl(d) = &step.kind {
                scan_decl(m, ctx, d);
            }
        }
    }
    let mut m = HashMap::new();
    for unit in &prog.0 {
        match unit {
            Unit::Decl(d) => scan_decl(&mut m, None, d),
            Unit::Proc(p) => {
                for d in &p.params {
                    scan_decl(&mut m, Some(&p.name), d);
                }
                scan_body(&mut m, Some(&p.name), &p.body);
            }
            Unit::Init(i) => scan_body(&mut m, Some(":init:"), &i.body),
            Unit::Never(n) => scan_body(&mut m, Some(&n.name), &n.body),
            _ => {}
        }
    }
    m
}
