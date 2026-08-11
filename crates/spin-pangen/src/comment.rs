//! `comment()`/`comwork()` (`Src/pangen3.c:286-545`) — the human-readable ProMeLa
//! expression renderer. It is used for the ltl-formula echo (gen.txt) now, and
//! later for the `settr` `"txt"` field (pan.t) and the `// STATE` comments (pan.m).
//!
//! `comment()` always runs "terse" (`terse=nocast=1`), so names render *plain* —
//! no `now.`/`((Pn *)_this)->` runtime prefixes (those belong to `putstmnt`, the
//! pan.m executable-C renderer). Binary ops are fully parenthesised
//! (`Cat1`: `(l op r)`); a `proc[idx]@label` remote ref renders as
//! `(proc[idx]@label)`.

use std::borrow::Cow;
use std::cell::Cell;

use spin_ast::{BinOp, Expr, MtypeTable, ProbeKind, RecvArg, UnOp, VarRef};
use spin_sym::SymbolTable;

/// C's `putname` (pangen2.c:3331) renders a BARE array reference (a NAME node with
/// no index child) as element `[0]` (`!n->lft && s->nel > 0`), in code AND in the
/// terse comment/`logval` label. The port's comment renderers are symbol-light —
/// they only emit an explicit `[index]` — so a caller that HAS the symbol table
/// canonicalises a bare array `VarRef` to an explicit `[0]` first, reproducing that
/// auto-index. A no-op for scalars, struct fields, and every parser-produced ref
/// (the parser always attaches an index to an array access); only the inline
/// array-list init (`build_inline_decl`, C's bare `zx`) yields such a bare ref.
pub fn array_base_zero<'a>(
    vr: &'a VarRef,
    syms: &SymbolTable,
    ctx: Option<&str>,
) -> Cow<'a, VarRef> {
    if vr.index.is_none() && vr.field.is_none() {
        if let Some(s) = syms.lookup(ctx, &vr.name) {
            if s.is_array || s.nel > 1 {
                let mut v = vr.clone();
                v.index = Some(Box::new(Expr::Const(0)));
                return Cow::Owned(v);
            }
        }
    }
    Cow::Borrowed(vr)
}

thread_local! {
    /// Nesting depth inside an array index (`v[<index>]`). C renders an array index
    /// via `putstmnt` (`putname`'s `cat3("[", n->lft, "]")`, pangen2.c) even when the
    /// surrounding expression is rendered by `comment`/`comwork` — and `putstmnt`
    /// spells the ternary conditional `( (c) ? (t) : (f) )` whereas `comwork` spells
    /// it `( (c) -> (t) : (f) )` (pangen3.c:432). So a ternary appearing INSIDE an
    /// array index must render with `?`, not `->`. C achieves this by simply using a
    /// different renderer for the index; we mirror it with a per-thread depth flag
    /// (like C's global `terse`/`in_settr`/`evalindex` renderer state). The counter is
    /// balanced by [`IndexGuard`], so a panic mid-render cannot leak the flag.
    static INDEX_DEPTH: Cell<u32> = const { Cell::new(0) };

    /// Whether this generation run has resolved a bare mtype CONSTANT against the
    /// `_unnamed_` list — i.e. whether it has reached C's `find_mtype_list("_unnamed_")`.
    ///
    /// That lookup is not read-only. `find_mtype_list` CREATES the list when it is
    /// absent (sym.c:397-401, `lst->nxt = Mtypes; Mtypes = lst;`), head-prepending an
    /// EMPTY one, and `c_wrapper` walks the very same `Mtypes` much later
    /// (pangen1.c:815) to emit `printm`. So rendering `c = blue` in a model whose mtype
    /// lists are all NAMED silently adds a list, and `printm` gains a leading
    ///
    /// ```text
    ///     if (strcmp(s, "_unnamed_") == 0)
    ///     switch (x) {
    ///     default: Printf("%d", x); return;
    ///     }
    /// ```
    ///
    /// block for it — the same empty list that made the comment render `1` instead of
    /// `blue` in the first place. This flag is C's global mutation, scoped to a run.
    /// (PD-F)
    static UNNAMED_LIST_TOUCHED: Cell<bool> = const { Cell::new(false) };
}

/// Clear [`UNNAMED_LIST_TOUCHED`] at the start of a generation run. C starts each
/// process with `Mtypes == NULL`; the port is a library that can generate many times
/// in one process, so the state is reset explicitly rather than accumulated.
pub(crate) fn reset_unnamed_list_touched() {
    UNNAMED_LIST_TOUCHED.with(|c| c.set(false));
}

/// Whether [`render_mtype_const`] has run since the last reset — i.e. whether C would
/// have an `_unnamed_` entry in `Mtypes` by the time `c_wrapper` emits `printm`.
pub(crate) fn unnamed_list_touched() -> bool {
    UNNAMED_LIST_TOUCHED.with(Cell::get)
}

/// RAII guard that raises the array-index render flag ([`INDEX_DEPTH`]) for the
/// duration of an index subtree and restores it on drop (panic-safe).
struct IndexGuard;
impl IndexGuard {
    fn enter() -> Self {
        INDEX_DEPTH.with(|c| c.set(c.get() + 1));
        IndexGuard
    }
}
impl Drop for IndexGuard {
    fn drop(&mut self) {
        INDEX_DEPTH.with(|c| c.set(c.get() - 1));
    }
}

/// Whether rendering is currently inside an array index (so a ternary uses `?`).
fn in_index() -> bool {
    INDEX_DEPTH.with(|c| c.get() > 0)
}

/// The mtype-list name of a `printm` argument (C `now->lft->sym->mtype_name->name`,
/// pangen2.c:3207-3209 / pangen3.c:470-472): the declared `mtype:<list>` of a variable
/// arg, or the list a bare mtype constant belongs to. `None` for a non-mtype arg — the
/// caller then emits `, 0` instead of `, "<list>"`/`, '<list>'`.
pub(crate) fn printm_list_name(
    syms: &SymbolTable,
    context: Option<&str>,
    e: &Expr,
) -> Option<String> {
    match e {
        // C's PRINTM reads `now->lft->sym->mtype_name` off the arg's OUTER varref node —
        // i.e. the BASE symbol (pangen3.c:470) — NOT the resolved dotted leaf. So
        // `printm(foo.mt)` on a struct base yields no list (foo has no mtype_name), even
        // when the field `mt` is an mtype; only a bare mtype variable carries a list.
        Expr::Var(vr) => syms
            .lookup(context, &vr.name)
            .and_then(|s| s.mtype_name.clone()),
        // A bare mtype CONSTANT has no `mtype_name` in C (it is set only on typed
        // *variables*, sym.c:261 / mesg.c:817), so `printm`'s `s` stays 0 and C emits
        // `printm(<value>, 0)` (pangen3.c:468-489) — never the constant's namespace.
        Expr::Mtype(_) => None,
        _ => None,
    }
}

/// Render a bare mtype CONSTANT the way C does (comwork's CONST case / `symbolic`):
/// resolve its numeric value (`ismtype`, sym.c) against the GLOBAL `_unnamed_` list
/// (`sr_buf(v, 1, "_unnamed_")`, mesg.c:707), falling back to the decimal value when
/// it has no global name. C never records a constant's declaring namespace
/// (`sym->mtype_name` is set only on typed *variables*), so a typed-mtype constant
/// like `pear` renders by its VALUE via the global list, not as `pear`.
fn render_mtype_const(b: &mut Vec<u8>, mtypes: &MtypeTable, name: &str) {
    // This IS C's `find_mtype_list("_unnamed_")` call (through `sr_buf`, mesg.c:713, or
    // `symbolic`, pangen3.c:275), and that call creates the list when it is missing.
    // Record it; `c_wrapper`'s `printm` reads the flag back. See UNNAMED_LIST_TOUCHED.
    UNNAMED_LIST_TOUCHED.with(|c| c.set(true));
    let v = mtypes.value_of(name).unwrap_or(0);
    match mtypes.name_of(MtypeTable::UNNAMED, v) {
        Some(g) => b.extend_from_slice(g.as_bytes()),
        None => b.extend_from_slice(v.to_string().as_bytes()),
    }
}

/// How a bare variable name is rendered. `comwork` defaults to [`Plain`] (the
/// name verbatim — the settr `"txt"` and ltl echo). `logval(...)` labels pass a
/// `withprocname` styler (pangen2.c:3388) so that locals render `ctx:simplified`.
pub trait NameStyle {
    /// A name in base/operand position.
    fn put(&self, b: &mut Vec<u8>, name: &str);
    /// A name in struct-field position (after a `.`). C suppresses the procname
    /// prefix here — `putname` recurses with `pre="."` and the prefix branch
    /// requires `pre != "."` (pangen2.c:3388/3453) — but still terse-simplifies a
    /// non-PREDEF field. Defaults to [`put`], which is correct for [`Plain`]
    /// (verbatim in either position).
    fn put_field(&self, b: &mut Vec<u8>, name: &str) {
        self.put(b, name);
    }
}

/// The default: no prefix, but C's terse `simplify_name` (pangen2.c:3394) still strips a
/// non-PREDEF name's leading `_`/digits — a no-op for ordinary source names, but it turns
/// a block-scoped `_f0r_t3mp_2_` counter into its display form `f0r_t3mp_2_`. PREDEF names
/// (`_pid`, …) render verbatim (the simplify is gated on `type != PREDEF`).
pub struct Plain;
impl NameStyle for Plain {
    fn put(&self, b: &mut Vec<u8>, name: &str) {
        if crate::putstmnt::is_predef_name(name) {
            b.extend_from_slice(name.as_bytes());
        } else {
            b.extend_from_slice(crate::putstmnt::simplify_name(name).as_bytes());
        }
    }
}

/// C's `dont_simplify` (`spin.y:54`, set to 1 around `recursive()` at `spin.y:1098-1100`):
/// the name is printed VERBATIM. `putname` guards its whole prefix/simplify block on
/// `!dont_simplify` (pangen2.c:3386), so inside `recursive()` — the one place C sets it,
/// and the only caller of that function — neither the `withprocname` `ctx:` prefix nor
/// the terse `simplify_name` applies. It matters because that text is not a comment: it
/// is round-tripped through `_spin_nvr.tmp` into the never claim, so stripping a leading
/// `_` renames the variable (a global `_x` becomes an undeclared `x`) and the generated
/// `pan.m` no longer compiles.
pub struct NoSimplify;
impl NameStyle for NoSimplify {
    fn put(&self, b: &mut Vec<u8>, name: &str) {
        b.extend_from_slice(name.as_bytes());
    }
}

/// Render a ProMeLa expression into `b`, matching C `comwork` in terse mode.
/// `mtypes` resolves an mtype constant's value to its global-list name (see
/// [`render_mtype_const`]).
pub fn comwork(b: &mut Vec<u8>, e: &Expr, mtypes: &MtypeTable) {
    comwork_styled(b, e, &Plain, mtypes, false);
}

/// `comwork` in `ltl_mode` (C's global `ltl_mode`, set while echoing an `ltl {}`
/// formula / building its claim text): a remote variable renders `proc[i]:var`
/// (colon) instead of the terse `proc[i].var` (dot), so a re-parse of the claim
/// text recovers the `RemoteVar` (§3.3). Used by the gen.txt echo + claim `fm`.
///
/// This is also exactly C's `dont_simplify` window: the flag is set only around
/// `recursive()` (spin.y:1098-1100) and `recursive()` is that function's only caller
/// (spin.y:1099, plus its own recursion), so every leaf rendered here takes the
/// [`NoSimplify`] policy rather than the terse [`Plain`] one.
pub fn comwork_ltl(b: &mut Vec<u8>, e: &Expr, mtypes: &MtypeTable) {
    comwork_styled(b, e, &NoSimplify, mtypes, true);
}

/// `comwork` with an explicit name-rendering policy (the `withprocname` hook used
/// by `logval` labels). `ltl` selects the remote-var `:` (ltl echo) vs `.` (settr)
/// spelling (see [`comwork_ltl`]); every non-ltl caller passes `false`.
pub fn comwork_styled(
    b: &mut Vec<u8>,
    e: &Expr,
    style: &dyn NameStyle,
    mtypes: &MtypeTable,
    ltl: bool,
) {
    match e {
        Expr::Const(n) => b.extend_from_slice(n.to_string().as_bytes()),
        Expr::Mtype(name) => render_mtype_const(b, mtypes, name),
        Expr::Var(v) => put_varref(b, v, style, mtypes, ltl),
        Expr::Bin(op, l, r) => {
            b.push(b'(');
            comwork_styled(b, l, style, mtypes, ltl);
            b.extend_from_slice(binop(*op).as_bytes());
            comwork_styled(b, r, style, mtypes, ltl);
            b.push(b')');
        }
        Expr::Un(op, x) => {
            // comwork/comment() (pangen3.c:301-303) renders unary ops with NO leading
            // space (`!(`); the putstmnt renderer's spaced form (` !(`) is in
            // `putstmnt.rs`, used for the assert source-text.
            b.extend_from_slice(match op {
                UnOp::Not => b"!(".as_slice(),
                UnOp::Neg => b"-(",
                UnOp::BitNot => b"~(",
            });
            comwork_styled(b, x, style, mtypes, ltl);
            b.push(b')');
        }
        // A `proc[idx]@label` remote ref: C builds an EQ('p','q') node and
        // comwork emits `(proc[idx]@label)` (pangen3.c:318-335).
        Expr::RemoteLabel {
            proc, index, label, ..
        } => {
            b.push(b'(');
            b.extend_from_slice(proc.as_bytes());
            if let Some(i) = index {
                b.push(b'[');
                comwork_styled(b, i, style, mtypes, ltl);
                b.push(b']');
            }
            b.push(b'@');
            b.extend_from_slice(label.as_bytes());
            b.push(b')');
        }
        // Decomposed remote-label terse forms (`putremote` terse, pangen2.c:3465;
        // `'q'` terse, 3243). `RemotePc` -> `proc[i]._p`; `RemoteLabelNum` -> the
        // label name. These render the settr `"txt"` / `//STATE` / assert-src text.
        Expr::RemotePc { proc, index } => {
            b.extend_from_slice(proc.as_bytes());
            if let Some(i) = index {
                b.push(b'[');
                comwork_styled(b, i, style, mtypes, ltl);
                b.push(b']');
            }
            b.extend_from_slice(b"._p");
        }
        Expr::RemoteLabelNum { label, .. } => {
            b.extend_from_slice(label.as_bytes());
        }
        // Remote variable ref terse form (`putremote` terse, pangen2.c:3465):
        // `proc[index].var` — the non-`ltl_mode` dot form used by every settr `"txt"`,
        // `//STATE`, and assert-source rendering (the `ltl_mode` `:` form would only
        // appear in a gen.txt LTL echo, which no corpus model exercises).
        Expr::RemoteVar {
            proc,
            index,
            var,
            var_index,
        } => {
            b.extend_from_slice(proc.as_bytes());
            if let Some(i) = index {
                b.push(b'[');
                comwork_styled(b, i, style, mtypes, ltl);
                b.push(b']');
            }
            // ltl_mode: `proc[i]:var` (colon, pangen3.c:500-506) so the claim-text
            // re-parse recovers the RemoteVar; else the terse `proc[i].var` (dot).
            b.push(if ltl { b':' } else { b'.' });
            b.extend_from_slice(var.as_bytes());
            // C's ltl_mode echo (pangen3.c:496-506) prints ONLY `proc[pid]:var` — it
            // never renders the target-variable index. The claim is then built from that
            // (lossy) echo text, so the index is dropped there too. Only the terse /
            // executable `putremote` form (ltl=false) renders `var[idx]`.
            if !ltl {
                if let Some(vi) = var_index {
                    b.push(b'[');
                    comwork_styled(b, vi, style, mtypes, ltl);
                    b.push(b']');
                }
            }
        }
        Expr::Len(v) => {
            b.extend_from_slice(b"len(");
            put_varref(b, v, style, mtypes, ltl);
            b.push(b')');
        }
        Expr::Probe(kind, v) => {
            b.extend_from_slice(match kind {
                ProbeKind::Full => b"full(".as_slice(),
                ProbeKind::Nfull => b"nfull(",
                ProbeKind::Empty => b"empty(",
                ProbeKind::Nempty => b"nempty(",
            });
            put_varref(b, v, style, mtypes, ltl);
            b.push(b')');
        }
        // Channel poll `ch?[args]` / `ch??[args]` (pangen3.c:387-394).
        Expr::Recv { chan, args, random } => {
            put_varref(b, chan, style, mtypes, ltl);
            b.extend_from_slice(if *random { b"??[" } else { b"?[" });
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    b.push(b',');
                }
                rarg(b, a, style, mtypes, ltl);
            }
            b.push(b']');
        }
        // `( (c) -> (t) : (f) )` (pangen3.c:432-438) — but inside an array index the
        // index is rendered by `putstmnt`, which spells it `( (c) ? (t) : (f) )`
        // (pangen2.c). Mirror that with the per-thread index flag (Bug C).
        Expr::Cond(c, t, f) => {
            b.extend_from_slice(b"( (");
            comwork_styled(b, c, style, mtypes, ltl);
            b.extend_from_slice(if in_index() { b") ? (" } else { b") -> (" });
            comwork_styled(b, t, style, mtypes, ltl);
            b.extend_from_slice(b") : (");
            comwork_styled(b, f, style, mtypes, ltl);
            b.extend_from_slice(b") )");
        }
        // `run name(args)` (pangen3.c:344-352). Not reachable from ltl, but kept
        // exhaustive for the shared pan.t/pan.m uses.
        Expr::Run { name, args, .. } => {
            b.extend_from_slice(b"run ");
            b.extend_from_slice(name.as_bytes());
            b.push(b'(');
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    b.push(b',');
                }
                comwork_styled(b, a, style, mtypes, ltl);
            }
            b.push(b')');
        }
        Expr::Enabled(x) => wrap(b, b"enabled(", x, style, mtypes, ltl),
        Expr::PcValue(x) => wrap(b, b"pc_value(", x, style, mtypes, ltl),
        Expr::GetPriority(x) => wrap(b, b"get_priority(", x, style, mtypes, ltl),
        Expr::Timeout => b.extend_from_slice(b"timeout"),
        Expr::Nonprogress => b.extend_from_slice(b"np_"),
        // A temporal operator reached in a ProMeLa-expression context: C's `comwork`
        // has no case for it, so its `default:` (pangen3.c:530-534) prints the raw
        // bison token number and does NOT recurse into the operand. Reproduce that
        // leak exactly — e.g. `X(…)` inside `!R & X(…)` renders as `337`.
        Expr::Ltl(l) => b.extend_from_slice(spin_ast::leak_token(l).to_string().as_bytes()),
        // c_expr settr echo: `{name}` (pangen3.c:512-513, `{%s}`).
        Expr::CExpr { name, .. } => {
            b.push(b'{');
            b.extend_from_slice(name.as_bytes());
            b.push(b'}');
        }
        // An array-list initializer `,`-node: C's `comwork` has no `,` case, so its
        // `default:` renders `'%c'` for the printable token `,` → `','` (pangen3.c).
        Expr::CommaList(_) => b.extend_from_slice(b"','"),
    }
}

fn wrap(
    b: &mut Vec<u8>,
    pre: &[u8],
    x: &Expr,
    style: &dyn NameStyle,
    mtypes: &MtypeTable,
    ltl: bool,
) {
    b.extend_from_slice(pre);
    comwork_styled(b, x, style, mtypes, ltl);
    b.push(b')');
}

/// `putname` in terse mode (pangen2.c:3331): `name[index].field`, with the bare
/// name rendered by `style` (plain for the settr/ltl echo, `withprocname` for
/// logval labels). Exposed for `logval_name`, which styles the whole ref.
pub(crate) fn put_varref(
    b: &mut Vec<u8>,
    v: &VarRef,
    style: &dyn NameStyle,
    mtypes: &MtypeTable,
    ltl: bool,
) {
    put_varref_pos(b, v, style, false, mtypes, ltl);
}

/// `put_varref` with the C `pre` position threaded: `field_pos` is set on the
/// recursive `.field` descent so a field name renders via [`NameStyle::put_field`]
/// (no procname prefix). The index is a fresh sub-expression in base position
/// regardless of nesting — C re-enters `putstmnt` for it (pangen2.c index path).
fn put_varref_pos(
    b: &mut Vec<u8>,
    v: &VarRef,
    style: &dyn NameStyle,
    field_pos: bool,
    mtypes: &MtypeTable,
    ltl: bool,
) {
    if field_pos {
        style.put_field(b, &v.name);
    } else {
        style.put(b, &v.name);
    }
    if let Some(i) = &v.index {
        b.push(b'[');
        // C renders the index via `putstmnt` (putname's `cat3`), so a ternary in the
        // index spells `?` not `->` (Bug C). Raise the flag for the whole index subtree.
        let _idx = IndexGuard::enter();
        comwork_styled(b, i, style, mtypes, ltl);
        drop(_idx);
        b.push(b']');
    }
    if let Some(f) = &v.field {
        b.push(b'.');
        put_varref_pos(b, f, style, true, mtypes, ltl);
    }
}

fn rarg(b: &mut Vec<u8>, a: &RecvArg, style: &dyn NameStyle, mtypes: &MtypeTable, ltl: bool) {
    match a {
        RecvArg::Var(v) => put_varref(b, v, style, mtypes, ltl),
        RecvArg::Eval(e) => wrap(b, b"eval(", e, style, mtypes, ltl),
        // A struct `eval` prints only its FIRST leaf: `case EVAL: if (now->lft->ntyp ==
        // ',') { Cat3("eval(", now->lft->lft, ")"); }` (pangen3.c:415-418) descends to the
        // chain's head and never walks the tail. So `q??eval(t)` on `T {byte a; byte b}`
        // reads back as `q??eval(t.a)` in the settr `"txt"`, the `//STATE` comment and the
        // `-p` trace — measured against the oracle, not a simplification.
        RecvArg::EvalList(es) => wrap(b, b"eval(", &es[0], style, mtypes, ltl),
        // A const-match arg renders its constant *bare* — a number for
        // `Const(Const)`, an mtype const via the global list for `Const(Mtype)`. This
        // reproduces C's `symbolic` (mtype → global-list name) / `comwork(CONST)`
        // (number) split (pangen3.c:381), without the `eval(...)` wrapper `Eval` gets.
        RecvArg::Const(e) => comwork_styled(b, e, style, mtypes, ltl),
    }
}

/// The C operator spelling for a binary op. Shared with the executable renderer
/// (`putstmnt.rs`): the terse and non-terse forms use the same spelling — Spin's
/// `cat1("%%")` for `%` decodes to a single `%`, matching the terse `%` here.
pub(crate) fn binop(op: BinOp) -> &'static str {
    use BinOp::*;
    match op {
        Add => "+",
        Sub => "-",
        Mul => "*",
        Div => "/",
        Mod => "%",
        BitAnd => "&",
        BitXor => "^",
        BitOr => "|",
        Eq => "==",
        Ne => "!=",
        Gt => ">",
        Lt => "<",
        Ge => ">=",
        Le => "<=",
        And => "&&",
        Or => "||",
        Shl => "<<",
        Shr => ">>",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use spin_ast::UnOp;

    /// comwork (the settr `"txt"` / ltl-echo renderer) prints unary ops with NO
    /// leading space. (The assert source-text's space-prefixed, mtype-by-value
    /// putstmnt-terse form is tested in `putstmnt.rs`.)
    #[test]
    fn comwork_unary_has_no_leading_space() {
        let e = Expr::Un(UnOp::Not, Box::new(Expr::Var(VarRef::scalar("a"))));
        let mut b = Vec::new();
        comwork(&mut b, &e, &MtypeTable::default());
        assert_eq!(String::from_utf8(b).unwrap(), "!(a)");
    }

    /// The decomposed remote-label halves render their terse source text
    /// (pangen2.c:3465/3243): `RemotePc` -> `proc[i]._p`, `RemoteLabelNum` -> the
    /// label name. Oracle settr comment for `p[0]@L` is `(p[0]._p==L)`.
    #[test]
    fn comwork_decomposed_remote_label() {
        let eq = Expr::Bin(
            spin_ast::BinOp::Eq,
            Box::new(Expr::RemotePc {
                proc: "p".into(),
                index: Some(Box::new(Expr::Const(0))),
            }),
            Box::new(Expr::RemoteLabelNum {
                proc: "p".into(),
                label: "L".into(),
                line: 1,
            }),
        );
        let mut b = Vec::new();
        comwork(&mut b, &eq, &MtypeTable::default());
        assert_eq!(String::from_utf8(b).unwrap(), "(p[0]._p==L)");
    }

    /// The recv-arg renderer (`rarg`) prints a const-match arg bare (number / mtype
    /// name), never `eval(...)`: C's `symbolic` prints an mtype const's name and
    /// `comwork(CONST)` a numeric const's value (pangen3.c:381/293), while an `Eval`
    /// arg is wrapped `eval(...)` (pangen3.c:415). Exercised via the poll-expr form
    /// `q?[ack,3,eval(y)]`, which routes each arg through `rarg`.
    #[test]
    fn recv_const_args_render_bare_not_eval() {
        // A single-namespace mtype const round-trips to its own name (`ack`), so
        // this classic case is unaffected by the global-list resolution below.
        let mut t = MtypeTable::default();
        t.add(None, &["ack".into(), "err".into()]); // err=1, ack=2
        let e = Expr::Recv {
            chan: VarRef::scalar("q"),
            args: vec![
                RecvArg::Const(Box::new(Expr::Mtype("ack".into()))),
                RecvArg::Const(Box::new(Expr::Const(3))),
                RecvArg::Eval(Box::new(Expr::Var(VarRef::scalar("y")))),
            ],
            random: false,
        };
        let mut b = Vec::new();
        comwork(&mut b, &e, &t);
        assert_eq!(String::from_utf8(b).unwrap(), "q?[ack,3,eval(y)]");
    }

    /// A bare mtype CONSTANT renders by resolving its value against the GLOBAL
    /// `_unnamed_` list, NOT its declaring namespace. C never sets `mtype_name` on a
    /// bare constant (only on typed *variables*, sym.c:261 / mesg.c:817), so
    /// `comwork`'s CONST case / `symbolic` fall to `sr_buf(v, 1, "_unnamed_")`
    /// (mesg.c:707). In `test_mtype`, `pear` (fruit, value 2) therefore renders as the
    /// global mtype's value-2 name — `two` — exactly as the oracle's `snack = two`.
    #[test]
    fn mtype_const_renders_via_global_list_not_own_namespace() {
        let mut t = MtypeTable::default();
        t.add(None, &["one".into(), "two".into(), "three".into()]); // one=3, two=2, three=1
        t.add(
            Some("fruit"),
            &["appel".into(), "pear".into(), "banana".into()],
        ); // pear=2
        let mut b = Vec::new();
        comwork(&mut b, &Expr::Mtype("pear".into()), &t);
        assert_eq!(String::from_utf8(b).unwrap(), "two");
    }

    /// When a typed mtype value exceeds the global list length it has no global name,
    /// so `sr_buf` prints the decimal value (mesg.c:725). Oracle: `mtype{a};
    /// mtype:big={xx,yy,zz}; v=xx` renders `v = 3` (xx is big's value 3).
    #[test]
    fn mtype_const_falls_back_to_number_when_no_global_name() {
        let mut t = MtypeTable::default();
        t.add(None, &["a".into()]); // a=1
        t.add(Some("big"), &["xx".into(), "yy".into(), "zz".into()]); // zz=1, yy=2, xx=3
        let mut b = Vec::new();
        comwork(&mut b, &Expr::Mtype("xx".into()), &t);
        assert_eq!(String::from_utf8(b).unwrap(), "3");
    }
}
