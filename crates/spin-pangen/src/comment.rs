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

/// Render a ProMeLa expression into `b`, matching C `comwork` in terse mode.
pub fn comwork(b: &mut Vec<u8>, e: &Expr) {
    match e {
        Expr::Const(n) => b.extend_from_slice(n.to_string().as_bytes()),
        Expr::Mtype(name) => b.extend_from_slice(name.as_bytes()),
        Expr::Var(v) => put_varref(b, v),
        Expr::Bin(op, l, r) => {
            b.push(b'(');
            comwork(b, l);
            b.extend_from_slice(binop(*op).as_bytes());
            comwork(b, r);
            b.push(b')');
        }
        Expr::Un(op, x) => {
            b.extend_from_slice(match op {
                UnOp::Not => b"!(".as_slice(),
                UnOp::Neg => b"-(",
                UnOp::BitNot => b"~(",
            });
            comwork(b, x);
            b.push(b')');
        }
        // A `proc[idx]@label` remote ref: C builds an EQ('p','q') node and
        // comwork emits `(proc[idx]@label)` (pangen3.c:318-335).
        Expr::RemoteLabel { proc, index, label } => {
            b.push(b'(');
            b.extend_from_slice(proc.as_bytes());
            if let Some(i) = index {
                b.push(b'[');
                comwork(b, i);
                b.push(b']');
            }
            b.push(b'@');
            b.extend_from_slice(label.as_bytes());
            b.push(b')');
        }
        Expr::Len(v) => {
            b.extend_from_slice(b"len(");
            put_varref(b, v);
            b.push(b')');
        }
        Expr::Probe(kind, v) => {
            b.extend_from_slice(match kind {
                ProbeKind::Full => b"full(".as_slice(),
                ProbeKind::Nfull => b"nfull(",
                ProbeKind::Empty => b"empty(",
                ProbeKind::Nempty => b"nempty(",
            });
            put_varref(b, v);
            b.push(b')');
        }
        // Channel poll `ch?[args]` / `ch??[args]` (pangen3.c:387-394).
        Expr::Recv { chan, args, random } => {
            put_varref(b, chan);
            b.extend_from_slice(if *random { b"??[" } else { b"?[" });
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    b.push(b',');
                }
                rarg(b, a);
            }
            b.push(b']');
        }
        // `( (c) -> (t) : (f) )` (pangen3.c:432-438).
        Expr::Cond(c, t, f) => {
            b.extend_from_slice(b"( (");
            comwork(b, c);
            b.extend_from_slice(b") -> (");
            comwork(b, t);
            b.extend_from_slice(b") : (");
            comwork(b, f);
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
                comwork(b, a);
            }
            b.push(b')');
        }
        Expr::Enabled(x) => wrap(b, b"enabled(", x),
        Expr::PcValue(x) => wrap(b, b"pc_value(", x),
        Expr::GetPriority(x) => wrap(b, b"get_priority(", x),
        Expr::Timeout => b.extend_from_slice(b"timeout"),
        Expr::Nonprogress => b.extend_from_slice(b"np_"),
    }
}

fn wrap(b: &mut Vec<u8>, pre: &[u8], x: &Expr) {
    b.extend_from_slice(pre);
    comwork(b, x);
    b.push(b')');
}

/// `putname` in terse mode (pangen2.c:3331): plain `name[index].field` — no
/// `now.`/runtime prefix.
fn put_varref(b: &mut Vec<u8>, v: &VarRef) {
    b.extend_from_slice(v.name.as_bytes());
    if let Some(i) = &v.index {
        b.push(b'[');
        comwork(b, i);
        b.push(b']');
    }
    if let Some(f) = &v.field {
        b.push(b'.');
        put_varref(b, f);
    }
}

fn rarg(b: &mut Vec<u8>, a: &RecvArg) {
    match a {
        RecvArg::Var(v) => put_varref(b, v),
        RecvArg::Eval(e) => wrap(b, b"eval(", e),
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
