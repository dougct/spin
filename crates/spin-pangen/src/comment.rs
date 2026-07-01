//! `comment()`/`comwork()` (`Src/pangen3.c:286-545`) — the human-readable ProMeLa
//! expression renderer. It is used for the ltl-formula echo (gen.txt) now, and
//! later for the `settr` `"txt"` field (pan.t) and the `// STATE` comments (pan.m).
//!
//! `comment()` always runs "terse" (`terse=nocast=1`), so names render *plain* —
//! no `now.`/`((Pn *)_this)->` runtime prefixes (those belong to `putstmnt`, the
//! pan.m executable-C renderer). Binary ops are fully parenthesised
//! (`Cat1`: `(l op r)`); a `proc[idx]@label` remote ref renders as
//! `(proc[idx]@label)`.

use spin_ast::{BinOp, Expr, ProbeKind, RecvArg, UnOp, VarRef};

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

    /// The `pre(operand)` spelling of a prefix operator. `comwork`/`comment()`
    /// (pangen3.c:301-303) emits `!(`/`-(`/`~(`; `putstmnt` (pangen2.c:2399-2401)
    /// prefixes each with a SPACE. The two renderers are otherwise identical for
    /// terse output, so a style override is all that distinguishes them. Defaults to
    /// the comwork form (used by the settr `"txt"` and the ltl echo).
    fn unary(&self, op: UnOp) -> &'static [u8] {
        match op {
            UnOp::Not => b"!(",
            UnOp::Neg => b"-(",
            UnOp::BitNot => b"~(",
        }
    }
}

/// The default: emit the name verbatim (terse, no prefix, no simplify).
pub struct Plain;
impl NameStyle for Plain {
    fn put(&self, b: &mut Vec<u8>, name: &str) {
        b.extend_from_slice(name.as_bytes());
    }
}

/// `putstmnt` in terse mode (pangen2.c, `terse = nocast = 1`): identical to [`Plain`]
/// (verbatim names, full parenthesisation) except each prefix operator carries a
/// leading space. C renders the `spin_assert(...)` source-text argument this way
/// (pangen2.c:3282-3284) — same expression printer as the executable body, just with
/// plain names — so `assert(!(a))` echoes as `" !(a)"`, not comwork's `"!(a)"`.
pub struct PutstmntTerse;
impl NameStyle for PutstmntTerse {
    fn put(&self, b: &mut Vec<u8>, name: &str) {
        b.extend_from_slice(name.as_bytes());
    }
    fn unary(&self, op: UnOp) -> &'static [u8] {
        match op {
            UnOp::Not => b" !(",
            UnOp::Neg => b" -(",
            UnOp::BitNot => b" ~(",
        }
    }
}

/// Render a ProMeLa expression as C's `putstmnt`-terse would (the `spin_assert`
/// source-text form): like [`comwork`] but with space-prefixed unary operators.
pub fn comwork_assert_src(b: &mut Vec<u8>, e: &Expr) {
    comwork_styled(b, e, &PutstmntTerse);
}

/// Render a ProMeLa expression into `b`, matching C `comwork` in terse mode.
pub fn comwork(b: &mut Vec<u8>, e: &Expr) {
    comwork_styled(b, e, &Plain);
}

/// `comwork` with an explicit name-rendering policy (the `withprocname` hook used
/// by `logval` labels).
pub fn comwork_styled(b: &mut Vec<u8>, e: &Expr, style: &dyn NameStyle) {
    match e {
        Expr::Const(n) => b.extend_from_slice(n.to_string().as_bytes()),
        Expr::Mtype(name) => b.extend_from_slice(name.as_bytes()),
        Expr::Var(v) => put_varref(b, v, style),
        Expr::Bin(op, l, r) => {
            b.push(b'(');
            comwork_styled(b, l, style);
            b.extend_from_slice(binop(*op).as_bytes());
            comwork_styled(b, r, style);
            b.push(b')');
        }
        Expr::Un(op, x) => {
            b.extend_from_slice(style.unary(*op));
            comwork_styled(b, x, style);
            b.push(b')');
        }
        // A `proc[idx]@label` remote ref: C builds an EQ('p','q') node and
        // comwork emits `(proc[idx]@label)` (pangen3.c:318-335).
        Expr::RemoteLabel { proc, index, label } => {
            b.push(b'(');
            b.extend_from_slice(proc.as_bytes());
            if let Some(i) = index {
                b.push(b'[');
                comwork_styled(b, i, style);
                b.push(b']');
            }
            b.push(b'@');
            b.extend_from_slice(label.as_bytes());
            b.push(b')');
        }
        Expr::Len(v) => {
            b.extend_from_slice(b"len(");
            put_varref(b, v, style);
            b.push(b')');
        }
        Expr::Probe(kind, v) => {
            b.extend_from_slice(match kind {
                ProbeKind::Full => b"full(".as_slice(),
                ProbeKind::Nfull => b"nfull(",
                ProbeKind::Empty => b"empty(",
                ProbeKind::Nempty => b"nempty(",
            });
            put_varref(b, v, style);
            b.push(b')');
        }
        // Channel poll `ch?[args]` / `ch??[args]` (pangen3.c:387-394).
        Expr::Recv { chan, args, random } => {
            put_varref(b, chan, style);
            b.extend_from_slice(if *random { b"??[" } else { b"?[" });
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    b.push(b',');
                }
                rarg(b, a, style);
            }
            b.push(b']');
        }
        // `( (c) -> (t) : (f) )` (pangen3.c:432-438).
        Expr::Cond(c, t, f) => {
            b.extend_from_slice(b"( (");
            comwork_styled(b, c, style);
            b.extend_from_slice(b") -> (");
            comwork_styled(b, t, style);
            b.extend_from_slice(b") : (");
            comwork_styled(b, f, style);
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
                comwork_styled(b, a, style);
            }
            b.push(b')');
        }
        Expr::Enabled(x) => wrap(b, b"enabled(", x, style),
        Expr::PcValue(x) => wrap(b, b"pc_value(", x, style),
        Expr::GetPriority(x) => wrap(b, b"get_priority(", x, style),
        Expr::Timeout => b.extend_from_slice(b"timeout"),
        Expr::Nonprogress => b.extend_from_slice(b"np_"),
    }
}

fn wrap(b: &mut Vec<u8>, pre: &[u8], x: &Expr, style: &dyn NameStyle) {
    b.extend_from_slice(pre);
    comwork_styled(b, x, style);
    b.push(b')');
}

/// `putname` in terse mode (pangen2.c:3331): `name[index].field`, with the bare
/// name rendered by `style` (plain for the settr/ltl echo, `withprocname` for
/// logval labels). Exposed for `logval_name`, which styles the whole ref.
pub(crate) fn put_varref(b: &mut Vec<u8>, v: &VarRef, style: &dyn NameStyle) {
    put_varref_pos(b, v, style, false);
}

/// `put_varref` with the C `pre` position threaded: `field_pos` is set on the
/// recursive `.field` descent so a field name renders via [`NameStyle::put_field`]
/// (no procname prefix). The index is a fresh sub-expression in base position
/// regardless of nesting — C re-enters `putstmnt` for it (pangen2.c index path).
fn put_varref_pos(b: &mut Vec<u8>, v: &VarRef, style: &dyn NameStyle, field_pos: bool) {
    if field_pos {
        style.put_field(b, &v.name);
    } else {
        style.put(b, &v.name);
    }
    if let Some(i) = &v.index {
        b.push(b'[');
        comwork_styled(b, i, style);
        b.push(b']');
    }
    if let Some(f) = &v.field {
        b.push(b'.');
        put_varref_pos(b, f, style, true);
    }
}

fn rarg(b: &mut Vec<u8>, a: &RecvArg, style: &dyn NameStyle) {
    match a {
        RecvArg::Var(v) => put_varref(b, v, style),
        RecvArg::Eval(e) => wrap(b, b"eval(", e, style),
        RecvArg::Const(n) => b.extend_from_slice(n.to_string().as_bytes()),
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

    fn render<F: Fn(&mut Vec<u8>, &Expr)>(f: F, e: &Expr) -> String {
        let mut b = Vec::new();
        f(&mut b, e);
        String::from_utf8(b).unwrap()
    }

    /// `!(a && !b)`: comwork (settr/ltl-echo) uses `!(`; the assert source-text form
    /// (putstmnt-terse) space-prefixes every unary op. Binary ops render identically.
    #[test]
    fn unary_spacing_differs_between_comwork_and_assert_src() {
        let e = Expr::Un(
            UnOp::Not,
            Box::new(Expr::Bin(
                spin_ast::BinOp::And,
                Box::new(Expr::Var(VarRef::scalar("a"))),
                Box::new(Expr::Un(
                    UnOp::Not,
                    Box::new(Expr::Var(VarRef::scalar("b"))),
                )),
            )),
        );
        assert_eq!(render(comwork, &e), "!((a&&!(b)))");
        assert_eq!(render(comwork_assert_src, &e), " !((a&& !(b)))");
    }
}
