//! `spin -C` (chanaccess) — C's `chan_check`/`chanaccess` (sym.c:617/655) driven by the
//! `setaccess` machinery (`Access`, spin.h:46 / main.c:1318) that records, per channel,
//! every place it is accessed and by whom.
//!
//! C builds the access lists DURING parse: each send/receive/run/assignment node hangs an
//! [`Access`] off the referenced channel `Symbol` (`sp->access`), keyed to the global
//! `context` symbol (the accessor proctype). `chanaccess()` then walks `all_names` and,
//! per non-`owner` `CHAN`, calls `chan_check` when `-C` is set. The port has no shared
//! `Symbol*`, so this is a POST-PARSE pass (like [`crate::dumptab`]): rebuild the symbol
//! table with [`spin_sym::build`], walk the AST bodies resolving each channel reference to
//! its symbol, and accumulate the same records keyed by the channel's `(context, name)` —
//! the exact key `lookup`/the `-d` dump use. Rendering then iterates the parse-time
//! `all_names` side-table ([`spin_ast::Program`]'s `.5`, byte-exact for `-d`) so the
//! channel order matches C's `chanaccess` walk exactly.
//!
//! `-C` short-circuits codegen: with `Caccess` set C skips `sched()`/`alldone()`
//! (main.c:1187-1194), so this builds no flow graph — only parse + symbol table.

use std::collections::HashMap;

use spin_ast::{Expr, ForRange, Program, RecvArg, Sequence, Stmt, Unit, VarRef};
use spin_sym::{SymbolTable, CHAN};

/// One accessor record — C's `Access` (spin.h:46). C stores `Symbol*` for `who`/`what`
/// but only ever prints `->name`, so the names as strings are sufficient.
#[derive(Clone, PartialEq)]
struct Access {
    /// Accessor proctype name (C's `who->name`, = `context->name`).
    who: String,
    /// The run target proctype name for an `'A'` record (C's `what->name`), else `None`.
    what: Option<String>,
    /// Parameter/argument position (1-based) for `'A'`/`'S'`/`'R'`/`'F'`, else 0.
    cnt: i32,
    /// The access kind (C's `a->typ`): one of the [`XX`] chars.
    typ: char,
}

/// The join key between an access and a channel in `all_names`: the resolved channel
/// symbol's `(context, name)` — `None` context for a global, `Some(proctype)` for a
/// local/param. Matches both `spin_sym::lookup` and the `-d` [`spin_ast::DumpSym`].
type ChanKey = (Option<String>, String);

/// Build an [`Access`] with `who = ctx` (the accessor proctype).
fn mk(ctx: &str, what: Option<&str>, cnt: i32, typ: char) -> Access {
    Access {
        who: ctx.to_string(),
        what: what.map(str::to_string),
        cnt,
        typ,
    }
}

/// The per-channel access lists, each in C's LIFO order (newest `setaccess` first).
#[derive(Default)]
struct AccessMap {
    map: HashMap<ChanKey, Vec<Access>>,
}

impl AccessMap {
    /// C's `setaccess` (main.c:1318): dedup on the full `(who, what, cnt, typ)` tuple,
    /// then PREPEND (`a->lnk = sp->access; sp->access = a`) — so a later access sorts
    /// ahead of an earlier one, which `chan_check` renders in list order.
    fn set(&mut self, key: ChanKey, a: Access) {
        let list = self.map.entry(key).or_default();
        if list.contains(&a) {
            return;
        }
        list.insert(0, a);
    }
}

/// C's `X_lkp xx[]` (sym.c:603): the access kinds and their descriptions, in the fixed
/// order `chan_check` prints its sections.
const XX: &[(char, &str)] = &[
    ('A', "exported as run parameter"),
    ('F', "imported as proctype parameter"),
    ('L', "used as l-value in asgnmnt"),
    ('V', "used as r-value in asgnmnt"),
    ('P', "polled in receive stmnt"),
    ('R', "used as parameter in receive stmnt"),
    ('S', "used as parameter in send stmnt"),
    ('r', "received from"),
    ('s', "sent to"),
];

/// Resolve a channel reference: the base symbol of `vr` as seen from `ctx`, if it is a
/// `CHAN`. Returns its `(context, name)` key. A struct-field channel (`s.c`) resolves its
/// BASE `s` (a `STRUCT`, not a `CHAN`) → `None`; C records the field symbol instead, but
/// `chanaccess` skips `owner != 0` channels so a field access never renders — dropping it
/// here is output-equivalent.
fn chan_key(table: &SymbolTable, ctx: &str, vr: &VarRef) -> Option<ChanKey> {
    let s = table.lookup(Some(ctx), &vr.name)?;
    if s.type_code == CHAN {
        Some((s.context.clone(), s.name.clone()))
    } else {
        None
    }
}

/// C's `trackchanuse` (sym.c:220): for each message/run argument that is itself a channel,
/// record `typ` with `cnt` = its 1-based position in the FULL argument list (C bumps `cnt`
/// for every arg, channel or not). `what` is the run target proctype for `'A'`, else `None`.
fn track(
    args: &[Expr],
    what: Option<&str>,
    typ: char,
    ctx: &str,
    table: &SymbolTable,
    am: &mut AccessMap,
) {
    for (i, a) in args.iter().enumerate() {
        if let Expr::Var(vr) = a {
            if let Some(key) = chan_key(table, ctx, vr) {
                am.set(key, mk(ctx, what, (i + 1) as i32, typ));
            }
        }
    }
}

/// `trackchanuse` for a receive statement's argument list (`'R'`, sym.c:220 via spin.y:591).
/// C tests `n->lft->sym->type == CHAN` on each arg node; only a BARE `varref` arg carries a
/// symbol. An `eval(x)` arg is `nn(ZN, EVAL, ...)` and a constant is `nn(ZN, CONST, ...)`
/// (spin.y:984) — both have a null `sym`, so `trackchanuse` skips them and `eval(chan)`
/// records NO `'R'` (a chan matched against a handle, not received into one).
fn track_recv(args: &[RecvArg], ctx: &str, table: &SymbolTable, am: &mut AccessMap) {
    for (i, a) in args.iter().enumerate() {
        if let RecvArg::Var(vr) = a {
            if let Some(key) = chan_key(table, ctx, vr) {
                am.set(key, mk(ctx, None, (i + 1) as i32, 'R'));
            }
        }
    }
}

/// C's `nochan_manip` (mesg.c:783) for an assignment `lhs = rhs`: a channel LHS is an
/// l-value (`'L'`), a channel used as an r-value is `'V'`. C RECURSES the r-value tree
/// (mesg.c:842-848): the array-INDEX / struct-base child of a `NAME`/`.` node is revisited
/// at depth 0 (so a channel used as an array index — even nested, e.g. `x = y + arr[c]` —
/// is an r-value `'V'`), while other operands recurse at depth 1. It does NOT descend into
/// a `len`/`run`/status-probe/receive-test r-value (those are `'A'`/`'P'`, or not an access
/// at all). A channel found at depth 1 (`x = c + 1`) or an `= const` to a channel LHS is
/// `fatal` in C — invalid input the `-C` path (no flow graph) does not surface (residual).
fn nochan_manip(lhs: &VarRef, rhs: &Expr, ctx: &str, table: &SymbolTable, am: &mut AccessMap) {
    // C's very first guard (mesg.c:788): a struct(-field) LHS is not checked here (`if a
    // struct, assignments to structure fields arent checked yet`) — `p->sym->type ==
    // STRUCT` returns immediately, so `foo.c = x` records NEITHER an `'L'` NOR a `'V'`.
    // `p` is constant through the recursion, so this guard makes the whole walk a no-op.
    if let Some(s) = table.lookup(Some(ctx), &lhs.name) {
        if s.type_code == spin_sym::STRUCT {
            return;
        }
    }
    nochan_walk(lhs, rhs, 0, ctx, table, am);
}

/// One node of C's `nochan_manip` recursion (`p` = `lhs`, `n` = `node`, `d` = `depth`).
fn nochan_walk(
    lhs: &VarRef,
    node: &Expr,
    depth: i32,
    ctx: &str,
    table: &SymbolTable,
    am: &mut AccessMap,
) {
    // C mesg.c:794-805: at depth 0 a channel LHS is an l-value; if the r-value node is
    // itself a channel, it is an r-value and the recursion stops. (A `= const` fatals — the
    // `'L'` is still recorded first, matching C's `setaccess` before the abort.)
    if depth == 0 {
        if let Some(lk) = chan_key(table, ctx, lhs) {
            am.set(lk, mk(ctx, None, 0, 'L'));
            if let Expr::Var(vr) = node {
                if let Some(nk) = chan_key(table, ctx, vr) {
                    am.set(nk, mk(ctx, None, 0, 'V'));
                    return;
                }
            }
        }
    }
    // C mesg.c:826-832: these r-value forms are not a channel r-value — stop descending.
    match node {
        Expr::Len(_) | Expr::Run { .. } | Expr::Probe(..) | Expr::Recv { .. } => return,
        _ => {}
    }
    // C mesg.c:834-840: a channel node is an r-value at depth 0 (`'V'`); at depth 1 it is
    // `fatal("invalid use of chan name")` (invalid input, not surfaced — residual).
    if let Expr::Var(vr) = node {
        if depth == 0 {
            if let Some(nk) = chan_key(table, ctx, vr) {
                am.set(nk, mk(ctx, None, 0, 'V'));
            }
        }
    }
    // C mesg.c:842-848: `e = (NAME|'.') ? 0 : 1`; recurse `lft` at `e`, `rgt` at 1. A
    // `NAME`/`.` node's array-index / field children are thus visited at depth 0; an
    // arithmetic operand at depth 1.
    match node {
        Expr::Var(vr) => walk_varref_indices(lhs, vr, ctx, table, am),
        Expr::Bin(_, l, r) => {
            nochan_walk(lhs, l, 1, ctx, table, am);
            nochan_walk(lhs, r, 1, ctx, table, am);
        }
        Expr::Un(_, x) => nochan_walk(lhs, x, 1, ctx, table, am),
        Expr::Cond(a, b, c) => {
            nochan_walk(lhs, a, 1, ctx, table, am);
            nochan_walk(lhs, b, 1, ctx, table, am);
            nochan_walk(lhs, c, 1, ctx, table, am);
        }
        _ => {}
    }
}

/// Recurse a varref's array-index expressions at depth 0 (C's `NAME`/`.` `lft`, `e == 0`),
/// walking the whole `a.b[c].d[e]` field chain so a channel used as ANY index is an r-value.
fn walk_varref_indices(
    lhs: &VarRef,
    vr: &VarRef,
    ctx: &str,
    table: &SymbolTable,
    am: &mut AccessMap,
) {
    if let Some(idx) = &vr.index {
        nochan_walk(lhs, idx, 0, ctx, table, am);
    }
    if let Some(f) = &vr.field {
        walk_varref_indices(lhs, f, ctx, table, am);
    }
}

/// The statement-level accesses `chan_check` reports: `'s'`/`'r'` on the channel of a
/// send/receive statement + the `'S'`/`'R'` message-argument records, the `'L'`/`'V'`
/// assignment records, and the receive+send-back a `for (struct in chan)` lowers to.
/// Visited over EVERY statement (via [`crate::walk::seq_visit_stmts`]); the `'A'`/`'P'`
/// (run / receive-test) records come from the expression pass ([`expr_access`]).
fn stmt_access(s: &Stmt, ctx: &str, table: &SymbolTable, am: &mut AccessMap) {
    match s {
        // A send statement: `'s'` on the channel (nn, main.c:1367) + `'S'` on each channel
        // argument (trackchanuse, spin.y:596/709).
        Stmt::Send { chan, args, .. } => {
            if let Some(key) = chan_key(table, ctx, chan) {
                am.set(key, mk(ctx, None, 0, 's'));
            }
            track(args, None, 'S', ctx, table, am);
        }
        // A receive statement (destructive or angle-poll): `'r'` on the channel + `'R'` on
        // each channel argument (spin.y:591/697/703). The bracketed `ch?[…]` receive-*test*
        // is an `Expr::Recv` (`'P'`), recorded by the expression pass.
        Stmt::Recv { chan, args, .. } => {
            if let Some(key) = chan_key(table, ctx, chan) {
                am.set(key, mk(ctx, None, 0, 'r'));
            }
            track_recv(args, ctx, table, am);
        }
        Stmt::Assign(lhs, rhs) => nochan_manip(lhs, rhs, ctx, table, am),
        // C's `for_index` (flow.c:986) branches on the LOOP VARIABLE's type: a STRUCT loop
        // var iterates a scalar channel's CONTENTS, lowering to a receive-then-send-back
        // that rotates the queue (flow.c:1013-1014) — it records BOTH `'r'` and `'s'` on the
        // source channel, so such a channel is "balanced". A non-struct loop var iterates an
        // ARRAY's indices (even a channel array, `for (j in b)`) and records nothing.
        Stmt::For {
            var,
            range: ForRange::In(src, _),
            ..
        } => {
            let var_is_struct = table
                .lookup(Some(ctx), &var.name)
                .is_some_and(|s| s.type_code == spin_sym::STRUCT);
            if let Some(key) = chan_key(table, ctx, src).filter(|_| var_is_struct) {
                am.set(key.clone(), mk(ctx, None, 0, 'r'));
                am.set(key, mk(ctx, None, 0, 's'));
            }
        }
        _ => {}
    }
}

/// The `'A'` (run) / `'P'` (receive-test) accesses — C creates these in `nn` (main.c:1369,
/// the `'R'` node → `'P'`) and `trackchanuse` (spin.y:838, the `RUN` node → `'A'`) for any
/// `run`/`ch?[…]` node WHEREVER it appears in an expression (a guard, an array index, a run
/// priority, …), so this is visited over every expression via [`crate::walk::seq_visit`].
fn expr_access(e: &Expr, ctx: &str, table: &SymbolTable, am: &mut AccessMap) {
    match e {
        Expr::Run { name, args, .. } => track(args, Some(name), 'A', ctx, table, am),
        Expr::Recv { chan, .. } => {
            if let Some(key) = chan_key(table, ctx, chan) {
                am.set(key, mk(ctx, None, 0, 'P'));
            }
        }
        _ => {}
    }
}

/// Run both access passes over one process/init/never/trace body, in source order.
fn walk_body(body: &Sequence, ctx: &str, table: &SymbolTable, am: &mut AccessMap) {
    crate::walk::seq_visit_stmts(body, &mut |s| stmt_access(s, ctx, table, am));
    crate::walk::seq_visit(body, &mut |e| expr_access(e, ctx, table, am));
}

/// Build every channel's access list by walking each process/init/never/trace body in
/// source order (C's parse order), keyed by the resolved channel `(context, name)`.
fn collect(program: &Program, table: &SymbolTable) -> AccessMap {
    let mut am = AccessMap::default();
    for unit in &program.0 {
        match unit {
            Unit::Proc(p) => {
                // `'F'` formal-channel-parameter records (setptype, sym.c:266): C runs
                // `setptype` once per declaration GROUP with `cnt` reset to 1, so two
                // channel params in separate `chan a; chan c` groups are BOTH "par 1"
                // (the per-group index, distinct from formdump's list position). Only
                // rendered under `-C -g` (a formal param is `hidden&16`, skipped otherwise).
                for decl in &p.params {
                    if let spin_ast::TypeSpec::Builtin { code, .. } = &decl.typ {
                        if *code == CHAN {
                            for (i, v) in decl.vars.iter().enumerate() {
                                am.set(
                                    (Some(p.name.clone()), v.name.clone()),
                                    mk(&p.name, None, (i + 1) as i32, 'F'),
                                );
                            }
                        }
                    }
                }
                walk_body(&p.body, &p.name, table, &mut am);
            }
            Unit::Init(i) => walk_body(&i.body, ":init:", table, &mut am),
            Unit::Never(n) => walk_body(&n.body, &n.name, table, &mut am),
            // A trace/notrace body's context is `:trace:`/`:notrace:` (spin.y:244); it
            // typically only references GLOBAL channels (resolved via the global fallback).
            Unit::Trace(t) => {
                let ctx = if t.notrace { ":notrace:" } else { ":trace:" };
                walk_body(&t.body, ctx, table, &mut am);
            }
            _ => {}
        }
    }
    am
}

/// C's `chname` (sym.c:594): the header `chan [<context>-]<name>[<[nel]>]\t`. The `owner`
/// (`<owner>.`) form never appears here — `chanaccess` skips `owner != 0` channels.
fn chname(out: &mut String, ds: &spin_ast::DumpSym) {
    out.push_str("chan ");
    if let Some(c) = &ds.context {
        out.push_str(c);
        out.push('-');
    }
    out.push_str(&ds.name);
    if ds.nel > 1 || ds.is_array {
        out.push_str(&format!("[{}]", ds.nel));
    }
    out.push('\t');
}

/// C's `chan_check` (sym.c:617) for one channel. With `verbose_g` (`-C -g`, `verbose&1`)
/// every channel reports; otherwise a "balanced" channel (both received-from AND sent-to)
/// or a formal parameter (`hidden&16`, i.e. `param_pos > 0`) is skipped.
fn chan_check(out: &mut String, ds: &spin_ast::DumpSym, accesses: &[Access], verbose_g: bool) {
    if !verbose_g {
        let mut b = 0;
        for a in accesses {
            if a.typ == 'r' {
                b |= 1;
            } else if a.typ == 's' {
                b |= 2;
            }
        }
        if b == 3 || ds.param_pos > 0 {
            return;
        }
    }
    chname(out, ds);
    let mut d = 0;
    for &(typ, desc) in XX {
        let matching: Vec<&Access> = accesses.iter().filter(|a| a.typ == typ).collect();
        if matching.is_empty() {
            continue;
        }
        d += 1;
        out.push_str(&format!("\n\t{desc} by: "));
        for (j, a) in matching.iter().enumerate() {
            out.push_str(&a.who);
            if let Some(w) = &a.what {
                out.push_str(&format!(" to {w}"));
            }
            if a.cnt != 0 {
                out.push_str(&format!(" par {}", a.cnt));
            }
            if j + 1 < matching.len() {
                out.push_str(", ");
            }
        }
    }
    if d == 0 {
        out.push_str("\n\tnever used under this name");
    }
    out.push('\n');
}

/// `spin -C` (chanaccess, sym.c:655): the `ltl` echoes (same parse-time prefix as `-a`/
/// `-d`), then, for every non-struct-field `CHAN` in `all_names` order, its `chan_check`
/// report. `verbose` carries the sim/verbose bitset (`verbose & 1` is `-g`, which forces
/// the full report).
///
/// Does not fatal. C has no "parse without building the flow graph" mode — `close_seq`
/// IS a grammar action — so the oracle's `-C` does reject e.g. a misplaced label; the
/// port's `-C` never has, and that stays a documented gap. The flow graph IS built here,
/// but only its non-aborting `close_seq(6)` warnings are consumed, so `-C` gains no new
/// rejects.
pub fn chanaccess(program: &Program, model_path: &str, verbose: u32) -> String {
    let table = spin_sym::build(program);
    let am = collect(program, &table);
    let (_syms, flow) = crate::lower_for_flow(program);

    // The parse-time diagnostics + `ltl <name>: <formula>` echoes precede the report (C
    // prints them during parse, before `chanaccess`), but NOT the analyze-only
    // `multi_claims` block — the same shared prefix `-d` uses.
    let (gen, _names) = crate::gentxt::ltl_echo_prefix(program, model_path, &flow.parse_diags);
    let mut out = String::from_utf8_lossy(&gen).into_owned();

    let verbose_g = verbose & 1 != 0;
    let empty: Vec<Access> = Vec::new();
    for ds in &program.5 {
        if ds.type_code != CHAN || ds.owner.is_some() {
            continue;
        }
        let key = (ds.context.clone(), ds.name.clone());
        let accesses = am.map.get(&key).unwrap_or(&empty);
        chan_check(&mut out, ds, accesses, verbose_g);
    }
    out
}
