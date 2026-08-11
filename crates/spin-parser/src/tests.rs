//! Expression-parser tests. Built directly against the AST enums; precedence and
//! associativity are pinned to `spin.y`'s table.

use spin_ast::{BinOp, Expr, UnOp, VarRef};

use crate::parse_expr;

fn c(n: i64) -> Expr {
    Expr::Const(n)
}
fn v(name: &str) -> Expr {
    Expr::Var(VarRef::scalar(name))
}
fn bin(op: BinOp, l: Expr, r: Expr) -> Expr {
    Expr::Bin(op, Box::new(l), Box::new(r))
}
fn un(op: UnOp, e: Expr) -> Expr {
    Expr::Un(op, Box::new(e))
}
fn p(src: &str) -> Expr {
    parse_expr(src).unwrap()
}

#[test]
fn leaves() {
    assert_eq!(p("42"), c(42));
    assert_eq!(p("x"), v("x"));
    // true/false/skip lex to CONST values
    assert_eq!(p("true"), c(1));
    assert_eq!(p("false"), c(0));
}

#[test]
fn arithmetic_precedence() {
    // * binds tighter than +
    assert_eq!(
        p("1 + 2 * 3"),
        bin(BinOp::Add, c(1), bin(BinOp::Mul, c(2), c(3)))
    );
    assert_eq!(
        p("1 * 2 + 3"),
        bin(BinOp::Add, bin(BinOp::Mul, c(1), c(2)), c(3))
    );
}

#[test]
fn left_associativity() {
    assert_eq!(
        p("1 - 2 - 3"),
        bin(BinOp::Sub, bin(BinOp::Sub, c(1), c(2)), c(3))
    );
}

#[test]
fn relational_and_arithmetic() {
    // a + b == c  ==>  (a + b) == c
    assert_eq!(
        p("a + b == c"),
        bin(BinOp::Eq, bin(BinOp::Add, v("a"), v("b")), v("c"))
    );
}

#[test]
fn logical_and_bitwise_levels() {
    // && binds tighter than ||
    assert_eq!(
        p("a && b || c"),
        bin(BinOp::Or, bin(BinOp::And, v("a"), v("b")), v("c"))
    );
    // & binds tighter than |
    assert_eq!(
        p("a | b & c"),
        bin(BinOp::BitOr, v("a"), bin(BinOp::BitAnd, v("b"), v("c")))
    );
    // + binds tighter than <<
    assert_eq!(
        p("a + b << c"),
        bin(BinOp::Shl, bin(BinOp::Add, v("a"), v("b")), v("c"))
    );
}

#[test]
fn unary_operators() {
    // unary minus binds tighter than *
    assert_eq!(p("-a * b"), bin(BinOp::Mul, un(UnOp::Neg, v("a")), v("b")));
    assert_eq!(p("~a"), un(UnOp::BitNot, v("a")));
    assert_eq!(p("!a"), un(UnOp::Not, v("a")));
    // ! binds tighter than &&
    assert_eq!(p("!a && b"), bin(BinOp::And, un(UnOp::Not, v("a")), v("b")));
    // nested prefix (right-associative)
    assert_eq!(p("- -a"), un(UnOp::Neg, un(UnOp::Neg, v("a"))));
}

#[test]
fn parentheses_override_precedence() {
    assert_eq!(
        p("(a + b) * c"),
        bin(BinOp::Mul, bin(BinOp::Add, v("a"), v("b")), v("c"))
    );
}

#[test]
fn conditional_expression() {
    // ( cond -> then : else )
    assert_eq!(
        p("(a -> b : c)"),
        Expr::Cond(Box::new(v("a")), Box::new(v("b")), Box::new(v("c")))
    );
}

#[test]
fn variable_references() {
    // array index
    assert_eq!(
        p("a[1]"),
        Expr::Var(VarRef {
            name: "a".into(),
            index: Some(Box::new(c(1))),
            field: None,
        })
    );
    // struct field after index: a[1].b
    assert_eq!(
        p("a[1].b"),
        Expr::Var(VarRef {
            name: "a".into(),
            index: Some(Box::new(c(1))),
            field: Some(Box::new(VarRef::scalar("b"))),
        })
    );
    // index expression is itself parsed
    assert_eq!(
        p("a[i + 1]"),
        Expr::Var(VarRef {
            name: "a".into(),
            index: Some(Box::new(bin(BinOp::Add, v("i"), c(1)))),
            field: None,
        })
    );
}

#[test]
fn errors_are_reported_not_panicked() {
    assert!(parse_expr("").is_err());
    assert!(parse_expr("1 +").is_err());
    assert!(parse_expr("a b").is_err()); // trailing token
    assert!(parse_expr("(a + b").is_err()); // missing ')'
}

#[test]
fn channel_status_probes() {
    use spin_ast::ProbeKind::*;
    assert_eq!(p("full(c)"), Expr::Probe(Full, VarRef::scalar("c")));
    assert_eq!(p("nfull(c)"), Expr::Probe(Nfull, VarRef::scalar("c")));
    assert_eq!(p("empty(c)"), Expr::Probe(Empty, VarRef::scalar("c")));
    assert_eq!(p("nempty(c)"), Expr::Probe(Nempty, VarRef::scalar("c")));
    // probes combine with && / ||
    assert_eq!(
        p("full(c) && nempty(d)"),
        bin(
            BinOp::And,
            Expr::Probe(Full, VarRef::scalar("c")),
            Expr::Probe(Nempty, VarRef::scalar("d")),
        )
    );
}

/// `Probe` is reachable ONLY through `Expr`, and `Expr` only through `full_expr` or
/// another `Expr` via `&&`/`||`/parens (`spin.y:898-911`) — *"an Expr cannot be negated -
/// to protect Probe expressions"* (`:897`).
///
/// Every row was measured against the oracle: an ACCEPT row exits 0 there, a REJECT row
/// exits 1 with `Error: syntax error`. All four probes behave identically — there is no
/// split — while `len(q)` and the poll-recv forms are plain `expr`s and stay legal in
/// every position, which is what makes these rows a restriction on `Probe` rather than on
/// "channel functions".
#[test]
fn a_channel_probe_is_an_expr_only_where_c_reaches_the_expr_nonterminal() {
    // A `full_expr` slot, and the productions that keep `Expr` reachable inside one.
    for src in [
        "empty(q)",
        "full(q)",
        "nfull(q)",
        "nempty(q)",
        "(empty(q))",
        "((empty(q)))",
        "empty(q) && full(q)",
        "1 && empty(q)",
        "empty(q) || 1",
        "(empty(q)) && 1",
        "empty(q) && x == 1",
        "(x == 1 && empty(q)) || full(q)",
    ] {
        assert!(
            crate::parse_expr(src).is_ok(),
            "{src}: the oracle accepts this"
        );
    }
    // Every other position is an `expr`, so either the probe token has no production to
    // shift into (rows 1-6) or the finished `Expr` has no continuation (rows 7-11).
    for src in [
        "!empty(q)",
        "-empty(q)",
        "~empty(q)",
        "len(empty(q))",
        "enabled(empty(q))",
        "1 == empty(q)",
        "empty(q) == 1",
        "empty(q) + 1",
        "empty(q) & 1",
        "(empty(q)) == 1",
        "(empty(q) -> 1 : 2)",
    ] {
        assert!(
            crate::parse_expr(src).is_err(),
            "{src}: the oracle rejects this with a syntax error"
        );
    }
    // The same positions with `len`/`q?[…]`, which ARE `expr`s: all accepted, so the
    // rejections above cannot be a blanket ban on channel builtins.
    for src in [
        "!len(q)",
        "len(q) == 1",
        "len(q) + 1",
        "!q?[1]",
        "q?[1] == 1",
    ] {
        assert!(
            crate::parse_expr(src).is_ok(),
            "{src}: an expr, not an Expr"
        );
    }
}

/// The same rule inside an `ltl {}` body, where `ltl_body`'s `full_expr` (`spin.y:207`)
/// is the only `Expr`-reachable position: a bare or `&&`-combined probe parses, one under
/// any temporal operator does not. Measured against the oracle — `ltl c { <> empty(q) }`
/// is `syntax error saw 'function-name: empty'`, `ltl c { empty(q) U 1 }` is `saw 'U'`,
/// and `ltl c { empty(q) && <> (x==1) }` is accepted.
#[test]
fn a_channel_probe_in_an_ltl_body_follows_the_same_expr_rule() {
    for src in [
        "empty(q)",
        "(empty(q))",
        "1 && empty(q)",
        "empty(q) && <> (x == 1)",
        "[] (len(q) <= 2) && empty(q)",
    ] {
        assert!(crate::parse_ltl(src).is_ok(), "{src}: the oracle accepts");
    }
    for src in [
        "<> empty(q)",
        "[] empty(q)",
        "X empty(q)",
        "!empty(q)",
        "[] (empty(q))",
        "<> (empty(q) && 1)",
        "empty(q) U 1",
        "1 U empty(q)",
        "empty(q) V 1",
        "empty(q) -> 1",
        "empty(q) <-> 1",
        "[] (len(q) <= 2) && <> empty(q)",
    ] {
        assert!(crate::parse_ltl(src).is_err(), "{src}: the oracle rejects");
    }
    // …and the temporal operators still take ordinary `expr`s, so the rejections above
    // are about `Probe`, not about `<>`/`[]`/`U` having stopped working.
    for src in ["<> len(q)", "[] (len(q) <= 2)", "len(q) U 1", "<> q?[1]"] {
        assert!(crate::parse_ltl(src).is_ok(), "{src}: an expr operand");
    }
}

#[test]
fn builtins_and_nullary() {
    assert_eq!(p("len(q)"), Expr::Len(VarRef::scalar("q")));
    assert_eq!(p("enabled(i)"), Expr::Enabled(Box::new(v("i"))));
    assert_eq!(p("pc_value(1)"), Expr::PcValue(Box::new(c(1))));
    assert_eq!(p("get_priority(p)"), Expr::GetPriority(Box::new(v("p"))));
    assert_eq!(p("timeout"), Expr::Timeout);
    assert_eq!(p("np_"), Expr::Nonprogress);
    // len participates in arithmetic
    assert_eq!(
        p("len(q) > 0"),
        bin(BinOp::Gt, Expr::Len(VarRef::scalar("q")), c(0))
    );
}

#[test]
fn run_expression() {
    assert_eq!(
        p("run worker()"),
        Expr::Run {
            name: "worker".into(),
            args: vec![],
            priority: None,
            line: 1,
        }
    );
    assert_eq!(
        p("run worker(1, x)"),
        Expr::Run {
            name: "worker".into(),
            args: vec![c(1), v("x")],
            priority: None,
            line: 1,
        }
    );
    assert_eq!(
        p("run worker(1) priority 5"),
        Expr::Run {
            name: "worker".into(),
            args: vec![c(1)],
            priority: Some(5),
            line: 1,
        }
    );
}

/// `nn($2, RUN, $5, ZN)` (spin.y:836): `s = $2 = aname`, so `nn` arm 1 stamps the
/// PROCTYPE NAME token's line (main.c:1344-1346) — not the `run` keyword's, and not the
/// last argument's. Both directions are pinned: moving the name off the keyword's line
/// must move the stamp, and keeping it on the same line must not.
#[test]
fn run_node_line_is_the_proctype_name_token() {
    let line_of = |src: &str| match p(src) {
        Expr::Run { line, .. } => line,
        other => panic!("not a run: {other:?}"),
    };
    // keyword and name on the same line
    assert_eq!(line_of("run worker(1)"), 1);
    // name one line BELOW the keyword -> the name's line, not the keyword's
    assert_eq!(line_of("run\nworker(1)"), 2);
    // arguments below the name do NOT move the node's own stamp
    assert_eq!(line_of("run worker(\n1,\n2)"), 1);
    // a priority clause below the name does not move it either
    assert_eq!(line_of("run worker(1)\npriority 5"), 1);
}

/// `rem_lab` returns `nn(ZN, EQ, tmp1, tmp3)` (main.c:1431) whose `ln` comes from
/// `tmp3`, an all-null `nn` stamped with the lexer's `lineno` at the reduction
/// (main.c:1429-1430). `PNAME '[' expr ']' '@' NAME` reduces by DEFAULT (no shift can
/// follow), so bison pulls no lookahead and that `lineno` is the LABEL token's own line
/// — not the proctype name's and not the pid's.
#[test]
fn remote_label_node_line_is_the_label_token() {
    let line_of = |src: &str| match parse_expr(src).unwrap() {
        Expr::RemoteLabel { line, .. } => line,
        other => panic!("not a remote label: {other:?}"),
    };
    assert_eq!(line_of("worker[0]@crit"), 1);
    // label below the `@` -> the label's line
    assert_eq!(line_of("worker[0]@\ncrit"), 2);
    // pid below the proctype name, label below that -> still the label's line
    assert_eq!(line_of("worker[\n0\n]@\ncrit"), 4);
    // the index-less form takes the same line
    assert_eq!(line_of("worker@\ncrit"), 2);
}

#[test]
fn receive_poll_expression() {
    use spin_ast::RecvArg;
    // ch?[x] binds a variable
    assert_eq!(
        p("ch?[x]"),
        Expr::Recv {
            chan: VarRef::scalar("ch"),
            args: vec![RecvArg::Var(VarRef::scalar("x"))],
            random: false,
        }
    );
    // ?? is the random variant
    assert_eq!(
        p("ch??[x]"),
        Expr::Recv {
            chan: VarRef::scalar("ch"),
            args: vec![RecvArg::Var(VarRef::scalar("x"))],
            random: true,
        }
    );
    // eval / const / -const args
    assert_eq!(
        p("ch?[eval(y), 3, -1]"),
        Expr::Recv {
            chan: VarRef::scalar("ch"),
            args: vec![
                RecvArg::Eval(Box::new(v("y"))),
                RecvArg::Const(Box::new(Expr::Const(3))),
                RecvArg::Const(Box::new(Expr::Const(-1))),
            ],
            random: false,
        }
    );
    // poll combines into a boolean expression
    assert_eq!(
        p("ch?[x] && c"),
        bin(
            BinOp::And,
            Expr::Recv {
                chan: VarRef::scalar("ch"),
                args: vec![RecvArg::Var(VarRef::scalar("x"))],
                random: false,
            },
            v("c"),
        )
    );
}

// ---- declarations ----
use crate::parse_decl;
use spin_ast::{ChanInit, Decl, Init, TypeSpec, VarDecl, Vis};
use spin_lexer::{BYTE, CHAN, INT, MTYPE};

fn d(src: &str) -> Decl {
    parse_decl(src).unwrap()
}
fn builtin(code: i32) -> TypeSpec {
    TypeSpec::Builtin {
        code,
        subtype: None,
    }
}
fn scalar_var(name: &str) -> VarDecl {
    VarDecl {
        name: name.into(),
        width: None,
        array: None,
        init: None,
    }
}

#[test]
fn simple_scalar_decl() {
    assert_eq!(
        d("byte x"),
        Decl {
            vis: Vis::None,
            typ: builtin(BYTE),
            vars: vec![scalar_var("x")]
        }
    );
}

#[test]
fn multi_var_decl() {
    assert_eq!(
        d("int a, b, c"),
        Decl {
            vis: Vis::None,
            typ: builtin(INT),
            vars: vec![scalar_var("a"), scalar_var("b"), scalar_var("c")],
        }
    );
}

#[test]
fn visibility_prefixes() {
    assert_eq!(d("hidden byte x").vis, Vis::Hidden);
    assert_eq!(d("show int y").vis, Vis::Show);
    assert_eq!(d("local byte z").vis, Vis::Local);
}

#[test]
fn scalar_initializer() {
    let dec = d("byte x = 5");
    assert_eq!(dec.vars[0].init, Some(Init::Scalar(Box::new(c(5)))));
}

#[test]
fn bitfield_and_array() {
    // width: NAME : CONST
    let dec = d("unsigned u : 3");
    assert_eq!(dec.vars[0].width, Some(3));
    // array: NAME [ const ]
    let dec = d("byte a[4]");
    assert_eq!(dec.vars[0].array, Some(Box::new(c(4))));
}

#[test]
fn array_initializer() {
    let dec = d("byte a[3] = {1, 2, 3}");
    assert_eq!(dec.vars[0].array, Some(Box::new(c(3))));
    assert_eq!(dec.vars[0].init, Some(Init::Array(vec![1, 2, 3])));
}

#[test]
fn channel_initializer() {
    // chan c = [2] of { byte, mtype }
    let dec = d("chan c = [2] of { byte, mtype }");
    assert_eq!(dec.typ, builtin(CHAN));
    assert_eq!(
        dec.vars[0].init,
        Some(Init::Chan(ChanInit {
            len: Box::new(c(2)),
            msg: vec![builtin(BYTE), builtin(MTYPE)],
        }))
    );
}

#[test]
fn subtype_and_user_msg_type() {
    // mtype:foo subtype on the declared type
    let dec = d("mtype:foo m");
    assert_eq!(
        dec.typ,
        TypeSpec::Builtin {
            code: MTYPE,
            subtype: Some("foo".into())
        }
    );
    // a bare name as a channel message type is a (deferred) typedef type
    let dec = d("chan c = [1] of { mystruct }");
    if let Some(Init::Chan(ci)) = &dec.vars[0].init {
        assert_eq!(ci.msg, vec![TypeSpec::User("mystruct".into())]);
    } else {
        panic!("expected chan init");
    }
}

// ---- statements & sequences ----
use crate::{parse_body, parse_stmt};
use spin_ast::{RecvArg, Sequence, Step, StepKind, Stmt};

fn s(src: &str) -> Stmt {
    parse_stmt(src).unwrap()
}

/// A bare-expression guard / `assert` takes its line from the expression's C `nn`
/// origin (`nn(ZN,'c'|ASSERT,expr,ZN)` → the expr's `nn` line = first non-null of
/// s/rl/ll → recursively the rightmost-relevant leaf / the `s`-head), NOT the last
/// token or the statement's first token.
#[test]
fn guard_line_follows_nn_origin() {
    let step0_line = |src: &str| parse_body(src).unwrap().0[0].line;

    // multi-line binary `a && b`: rl = the right operand -> `b`'s line (3).
    assert_eq!(step0_line("{\n(a &&\nb)\n}"), 3);

    // parenthesised tail with the `)` on its OWN line: `nn` uses the inner leaf `b`
    // (line 3), NOT the `)` (line 4) — the case the "last token" shortcut got wrong.
    assert_eq!(step0_line("{\n(a &&\nb\n)\n}"), 3);

    // ternary `( c -> t : e )`: `nn` resolves to the else branch `e` (line 4).
    assert_eq!(step0_line("{\n(c ->\nt :\ne)\n}"), 4);

    // bare `run`: `nn($2,RUN,$5,ZN)` → s = the proctype-name HEAD (line 2), not the
    // args' closing `)` (line 3).
    assert_eq!(step0_line("{\nrun P(\n0)\n}"), 2);

    // a BARE indexed-varref guard (no infix): `nn(ZN,'c',varref,ZN)` -> the varref
    // HEAD line (2), not the index `i` (line 3).
    assert_eq!(step0_line("{\na[\ni]\n}"), 2);

    // a single-line guard is unchanged (start == nn line).
    assert_eq!(step0_line("{\nx == 1\n}"), 2);

    // `assert` takes the expr's nn line too: `b` (line 3), not the `)` (line 4).
    assert_eq!(step0_line("{\nassert(a &&\nb\n)\n}"), 3);

    // a BARE poll-recv guard `ch?[x]`: `nn($1,'R',$1,$5)` -> s = the channel HEAD
    // (line 2), not the bracketed args (line 3). This path is parsed via
    // `varref_led_stmt` -> `recv_stmt` -> `expr_from_varref`, which bypasses `nud`.
    assert_eq!(step0_line("{\nch?\n[x]\n}"), 2);
    // random poll `ch??[x]` behaves identically.
    assert_eq!(step0_line("{\nch??\n[x]\n}"), 2);
    // poll-recv + infix: the right operand `c` (line 3) overrides the channel head,
    // matching the binary-inherits-rl rule (`led_loop` runs after the head seed).
    assert_eq!(step0_line("{\nch?[x] &&\nc\n}"), 3);
}

/// Each `if`/`do` option records its `::` (SEP) marker line on its first step —
/// distinct from the first statement's line when they differ (C's `lineno` after the
/// option, used to number a trailing nested if/do's join target).
#[test]
fn option_marker_is_the_sep_line() {
    // `::` on line 2, its statement `x` on line 3; `:: else` both on line 4.
    let st = parse_stmt("do\n::\nx -> skip\n:: else\nod").unwrap();
    let Stmt::Do(opts, ..) = st else {
        panic!("expected do")
    };
    assert_eq!(opts[0].0[0].opt_marker, Some(2));
    assert_eq!(opts[0].0[0].line, 3);
    assert_eq!(opts[1].0[0].opt_marker, Some(4));
}

#[test]
fn assignment_and_incr_decr() {
    assert_eq!(
        s("x = 5"),
        Stmt::Assign(VarRef::scalar("x"), Box::new(c(5)))
    );
    assert_eq!(s("x++"), Stmt::Incr(VarRef::scalar("x")));
    assert_eq!(s("x--"), Stmt::Decr(VarRef::scalar("x")));
    // assignment to a field/array element
    assert_eq!(
        s("a[0] = 1"),
        Stmt::Assign(
            VarRef {
                name: "a".into(),
                index: Some(Box::new(c(0))),
                field: None
            },
            Box::new(c(1))
        )
    );
}

#[test]
fn send_statements() {
    assert_eq!(
        s("ch ! 1, x"),
        Stmt::Send {
            chan: VarRef::scalar("ch"),
            args: vec![c(1), v("x")],
            sorted: false
        }
    );
    assert_eq!(
        s("ch !! 1"),
        Stmt::Send {
            chan: VarRef::scalar("ch"),
            args: vec![c(1)],
            sorted: true
        }
    );
}

#[test]
fn receive_statements() {
    assert_eq!(
        s("ch ? x"),
        Stmt::Recv {
            chan: VarRef::scalar("ch"),
            args: vec![RecvArg::Var(VarRef::scalar("x"))],
            random: false,
            poll: false,
        }
    );
    // random receive: ch ?? x
    assert_eq!(
        s("ch ?? x"),
        Stmt::Recv {
            chan: VarRef::scalar("ch"),
            args: vec![RecvArg::Var(VarRef::scalar("x"))],
            random: true,
            poll: false,
        }
    );
    // non-destructive poll: ch?<x>
    assert!(matches!(
        s("ch ? <x>"),
        Stmt::Recv {
            poll: true,
            random: false,
            ..
        }
    ));
    // bracketed ch?[x] is a poll EXPRESSION used as a guard
    assert_eq!(
        s("ch ? [x]"),
        Stmt::Expr(Box::new(Expr::Recv {
            chan: VarRef::scalar("ch"),
            args: vec![RecvArg::Var(VarRef::scalar("x"))],
            random: false,
        }))
    );
}

#[test]
fn recv_bare_mtype_is_const_match() {
    // `q?ack,x`: `ack` is an mtype, so the lexer classifies it as a `CONST` with
    // `ismtyp` set (spinlex.c:1837) — a const *match*, NOT a variable to bind and NOT
    // `eval(ack)`. It must parse as `Const(Mtype("ack"))` so the settr comment renders
    // the bare name `ack` (`symbolic`, pangen3.c:381), while `x` binds as a store var.
    let prog = parse_program(
        "mtype = { ack, nak }\nchan q = [1] of { mtype, byte }\nproctype p() { byte x; q?ack,x }",
    )
    .unwrap();
    let recv = prog
        .0
        .iter()
        .find_map(|u| match u {
            Unit::Proc(pt) => pt.body.0.iter().find_map(|st| match &st.kind {
                StepKind::Stmt(s @ Stmt::Recv { .. }) => Some(s.clone()),
                _ => None,
            }),
            _ => None,
        })
        .expect("a recv statement");
    assert_eq!(
        recv,
        Stmt::Recv {
            chan: VarRef::scalar("q"),
            args: vec![
                RecvArg::Const(Box::new(Expr::Mtype("ack".into()))),
                RecvArg::Var(VarRef::scalar("x")),
            ],
            random: false,
            poll: false,
        }
    );
}

#[test]
fn print_assert_family() {
    assert_eq!(
        s("assert(x > 0)"),
        Stmt::Assert(Box::new(bin(BinOp::Gt, v("x"), c(0))))
    );
    assert_eq!(
        s("printf(\"hi %d\", x)"),
        Stmt::Print {
            fmt: "hi %d".into(),
            args: vec![v("x")]
        }
    );
    assert_eq!(
        s("printf(\"hi\")"),
        Stmt::Print {
            fmt: "hi".into(),
            args: vec![]
        }
    );
    assert_eq!(s("printm(m)"), Stmt::Printm(Box::new(v("m"))));
    assert_eq!(
        s("set_priority(p, 3)"),
        Stmt::SetPriority(Box::new(v("p")), Box::new(c(3)))
    );
}

#[test]
fn guards_else_break_goto_label() {
    assert_eq!(s("else"), Stmt::Else);
    assert_eq!(s("break"), Stmt::Break);
    assert_eq!(s("goto done"), Stmt::Goto("done".into()));
    // a bare expression is a guard
    assert_eq!(
        s("x > 0"),
        Stmt::Expr(Box::new(bin(BinOp::Gt, v("x"), c(0))))
    );
    // skip is a CONST guard
    assert_eq!(s("skip"), Stmt::Expr(Box::new(c(1))));
    // label with a statement
    assert_eq!(
        s("again: x = 1"),
        Stmt::Label {
            name: "again".into(),
            body_line: 1,
            body_file: None,
            body: Some(Box::new(Stmt::Assign(VarRef::scalar("x"), Box::new(c(1)))))
        }
    );
}

#[test]
fn sequences_and_bodies() {
    // explicit `;` / `->` separators
    let seq = parse_body("{ byte x; x = 1; assert(x == 1) }").unwrap();
    assert_eq!(
        seq,
        Sequence(vec![
            Step::decl(d("byte x")),
            Step::stmt(Stmt::Assign(VarRef::scalar("x"), Box::new(c(1)))),
            Step::stmt(Stmt::Assert(Box::new(bin(BinOp::Eq, v("x"), c(1))))),
        ])
    );
    // `->` is also a separator; trailing separator allowed
    let seq = parse_body("{ x > 0 -> x = 0; }").unwrap();
    assert_eq!(seq.0.len(), 2);
}

// ---- control flow ----
use spin_ast::ForRange;

#[test]
fn if_and_do() {
    // if :: g1 -> s1 :: else -> s2 fi
    let st = s("if :: x > 0 -> x = 1 :: else -> x = 2 fi");
    let Stmt::If(opts, _, _) = st else {
        panic!("expected if")
    };
    assert_eq!(opts.len(), 2);
    // option 1: guard then assignment
    assert_eq!(opts[0].0.len(), 2);
    // option 2 starts with else
    assert_eq!(opts[1].0[0], Step::stmt(Stmt::Else));

    let st = s("do :: x++ :: break od");
    let Stmt::Do(opts, _, _) = st else {
        panic!("expected do")
    };
    assert_eq!(opts.len(), 2);
    assert_eq!(opts[1].0, vec![Step::stmt(Stmt::Break)]);
}

#[test]
fn atomic_dstep_block() {
    assert!(matches!(s("atomic { x = 1 }"), Stmt::Atomic(_, _, _)));
    assert!(matches!(s("d_step { x = 1; y = 2 }"), Stmt::DStep(_, _, _)));
    let st = s("{ x = 1; y = 2 }");
    let Stmt::Block(seq, _, _) = st else {
        panic!("expected block")
    };
    assert_eq!(seq.0.len(), 2);
}

#[test]
fn nested_if_inside_do() {
    let st = s("do :: if :: a -> b :: c -> d fi :: e od");
    let Stmt::Do(opts, _, _) = st else {
        panic!("expected do")
    };
    assert_eq!(opts.len(), 2);
    // first option's single step is an `if`
    assert!(matches!(
        opts[0].0[0].kind,
        StepKind::Stmt(Stmt::If(_, _, _))
    ));
}

#[test]
fn return_outside_inline_rejected() {
    // A3/C4: `return` is only valid inside an inline used as an r-value (`x = f(...)`),
    // where C's `return_statement` (spinlex.c:298) rewrites it to `x = e`. A bare `return`
    // outside such a context is rejected (C fatals / segfaults on it). There is no
    // `Stmt::Return` AST node — the rewrite/reject happens at parse time, mirroring C. The
    // valid r-value rewrite is covered byte-exact by the stagek + sim `a3_*` probes.
    assert!(parse_stmt("return x + 1").is_err());
    assert!(parse_stmt("return 5").is_err());
}

#[test]
fn unless_at_step_level() {
    // unless lives at step level, so test it through a body
    let seq = parse_body("{ a unless b }").unwrap();
    assert!(matches!(seq.0[0].kind, StepKind::Stmt(Stmt::Unless { .. })));
}

#[test]
fn for_loops_and_select() {
    // range for
    let st = s("for (i : 0 .. 9) { x = i }");
    let Stmt::For {
        var, range, body, ..
    } = st
    else {
        panic!("expected for")
    };
    assert_eq!(var, VarRef::scalar("i"));
    assert_eq!(range, ForRange::Range(Box::new(c(0)), Box::new(c(9))));
    assert_eq!(body.0.len(), 1);
    // in for (note: `in` currently lexes as a NAME; parser accepts it)
    let st = s("for (i in arr) { skip }");
    assert!(matches!(
        st,
        Stmt::For {
            range: ForRange::In(..),
            ..
        }
    ));
    // select with *non-numeric* bounds parses as Stmt::Select...
    let st = s("select (n : 1 .. hi)");
    assert!(matches!(st, Stmt::Select { .. }));
    // ...but integer-bound select is expanded by the lexer into an if/fi.
    let st = s("select (n : 1 .. 3)");
    let Stmt::If(opts, _, _) = st else {
        panic!("integer-bound select should expand to if")
    };
    assert_eq!(opts.len(), 3); // n=1, n=2, n=3
}

// ---- units & programs ----
use crate::{parse_program, parse_unit};
use spin_ast::{InitProc, Never, Typedef, Unit};

#[test]
fn passive_proctype() {
    let u = parse_unit("proctype p() { x = 1 }").unwrap();
    let Unit::Proc(pt) = u else {
        panic!("expected proctype")
    };
    assert_eq!(pt.name, "p");
    assert_eq!(pt.active, None);
    assert!(!pt.deterministic);
    assert!(pt.params.is_empty());
    assert_eq!(pt.priority, None);
    assert_eq!(pt.provided, None);
    assert_eq!(pt.body.0.len(), 1);
}

#[test]
fn active_and_dproctype_with_params() {
    // active[2] with parameters, priority, provided
    let u = parse_unit("active [2] proctype w(byte a; int b) priority 3 provided (a > 0) { skip }")
        .unwrap();
    let Unit::Proc(pt) = u else {
        panic!("expected proctype")
    };
    assert_eq!(pt.active, Some(Box::new(c(2))));
    assert_eq!(pt.params.len(), 2);
    assert_eq!(pt.priority, Some(3));
    assert!(pt.provided.is_some());
    // bare `active` defaults to 1
    let u = parse_unit("active proctype q() { skip }").unwrap();
    let Unit::Proc(pt) = u else { panic!() };
    assert_eq!(pt.active, Some(Box::new(c(1))));
    // D_proctype
    let u = parse_unit("D_proctype d() { skip }").unwrap();
    let Unit::Proc(pt) = u else { panic!() };
    assert!(pt.deterministic);
}

#[test]
fn init_unit_parses() {
    let u = parse_unit("init { run p() }").unwrap();
    assert!(matches!(u, Unit::Init(InitProc { priority: None, .. })));
    let u = parse_unit("init priority 2 { skip }").unwrap();
    let Unit::Init(i) = u else { panic!() };
    assert_eq!(i.priority, Some(2));
}

#[test]
fn never_claim_named_and_anon() {
    // An anonymous claim is named `never_0` at parse time, mirroring spin.y's
    // `optname` empty production (`sprintf(tb, "never_%d", nclaims)`).
    let u = parse_unit("never { skip }").unwrap();
    assert_eq!(
        u,
        Unit::Never(Never {
            name: "never_0".into(),
            body: parse_body("{ skip }").unwrap(),
            end_line: 1,
            end_file: None,
        })
    );
    let u = parse_unit("never watcher { skip }").unwrap();
    let Unit::Never(n) = u else { panic!() };
    assert_eq!(n.name, "watcher");
}

#[test]
fn never_claim_nclaims_counter() {
    // C's `nclaims` counts ALL claims (named + anonymous) and is read by the
    // `optname` empty production *before* its own `nclaims++` (spin.y:214,228).
    // So a named claim still advances the counter: an anonymous claim that
    // follows a named one is `never_1`, not `never_0`.
    let names = |src: &str| -> Vec<String> {
        parse_program(src)
            .unwrap()
            .0
            .iter()
            .filter_map(|u| match u {
                Unit::Never(n) => Some(n.name.clone()),
                _ => None,
            })
            .collect()
    };
    assert_eq!(
        names("never watcher { skip } never { skip }"),
        ["watcher", "never_1"]
    );
    assert_eq!(
        names("never { skip } never { skip }"),
        ["never_0", "never_1"]
    );
}

#[test]
fn typedef_unit_parses() {
    let u = parse_unit("typedef Point { int x; int y }").unwrap();
    let Unit::Typedef(Typedef { name, fields }) = u else {
        panic!()
    };
    assert_eq!(name, "Point");
    assert_eq!(fields.len(), 2);
}

#[test]
fn global_decl_unit() {
    let u = parse_unit("byte counter = 0").unwrap();
    assert!(matches!(u, Unit::Decl(_)));
}

#[test]
fn whole_program() {
    // a small but complete program: global decl, proctype, init (explicit `;`
    // unit separators — automatic-semicolon insertion is a later batch)
    let prog = parse_program("byte g; proctype p() { g++ }; init { run p() }").unwrap();
    assert_eq!(prog.0.len(), 3);
    assert!(matches!(prog.0[0], Unit::Decl(_)));
    assert!(matches!(prog.0[1], Unit::Proc(_)));
    assert!(matches!(prog.0[2], Unit::Init(_)));
}

#[test]
fn embedded_c_units_parse() {
    // All embedded-C units now parse (§3.5): c_code/c_decl fragments, and
    // c_state/c_track tracked-state declarations (2- or 3-string forms).
    assert!(parse_unit("c_code { int x; }").is_ok());
    assert!(parse_unit("c_decl { struct s { int x; }; }").is_ok());
    assert!(parse_unit("c_state \"int y\" \"Global\"").is_ok());
    assert!(parse_unit("c_state \"int q\" \"Global\" \"3\"").is_ok());
    assert!(parse_unit("c_track \"&obj\" \"sizeof(obj)\" \"UnMatched\"").is_ok());
    // ltl, inline, and trace units also parse
    assert!(parse_unit("ltl { [] p }").is_ok());
    assert!(parse_unit("inline f() { skip }").is_ok());
    assert!(parse_unit("trace { skip }").is_ok());
}

// ---- automatic semicolon insertion (ASI) ----
#[test]
fn asi_newlines_separate_steps() {
    // newline-separated statements (no explicit `;`)
    let seq = parse_body("{\n  x = 1\n  y = 2\n  assert(x == 1)\n}").unwrap();
    assert_eq!(seq.0.len(), 3);
    // mix of newline and explicit `;`
    let seq = parse_body("{ x = 1;\n y = 2 }").unwrap();
    assert_eq!(seq.0.len(), 2);
}

#[test]
fn asi_suppressed_inside_parens_and_after_operators() {
    // a newline inside parentheses is NOT a separator
    let seq = parse_body("{ x = (1 +\n 2) }").unwrap();
    assert_eq!(seq.0.len(), 1);
    // a newline after a binary operator (not a statement-ender) is not a separator
    let seq = parse_body("{ x = 1 +\n 2 }").unwrap();
    assert_eq!(seq.0.len(), 1);
}

#[test]
fn asi_in_options_and_nested_bodies() {
    // newline-separated steps within an if-option and after fi
    let st = parse_stmt("if\n:: x > 0 ->\n   x = 1\n   y = 2\n:: else ->\n   skip\nfi").unwrap();
    let Stmt::If(opts, _, _) = st else {
        panic!("expected if")
    };
    assert_eq!(opts.len(), 2);
    assert_eq!(opts[0].0.len(), 3); // guard, x=1, y=2
}

#[test]
fn asi_whole_program_no_explicit_semis() {
    // a realistic program relying on newline separators
    let prog = parse_program(
        "byte g\n\
         proctype p() {\n\
         \tg++\n\
         \tg = g + 1\n\
         }\n\
         init {\n\
         \trun p()\n\
         }\n",
    )
    .unwrap();
    assert_eq!(prog.0.len(), 3);
}

// ---- mtype declarations ----
use spin_ast::Mtype;

#[test]
fn mtype_value_declaration() {
    // mtype = { ... }
    let u = parse_unit("mtype = { red, green, blue }").unwrap();
    assert_eq!(
        u,
        Unit::Mtype(Mtype {
            name: None,
            names: vec!["red".into(), "green".into(), "blue".into()],
            line: 1,
        })
    );
    // commas are optional
    let u = parse_unit("mtype { a b c }").unwrap();
    let Unit::Mtype(m) = u else { panic!() };
    assert_eq!(m.names, vec!["a", "b", "c"]);
    // typed mtype: mtype:name = { ... }
    let u = parse_unit("mtype:colors = { r, g }").unwrap();
    let Unit::Mtype(m) = u else { panic!() };
    assert_eq!(m.name, Some("colors".into()));
    assert_eq!(m.names, vec!["r", "g"]);
}

#[test]
fn mtype_variable_decl_is_not_value_decl() {
    // `mtype x` is a normal variable declaration, not an mtype value list
    let u = parse_unit("mtype m").unwrap();
    assert!(matches!(u, Unit::Decl(_)));
    // `mtype:foo m` is a typed mtype variable, also a Decl
    let u = parse_unit("mtype:foo m").unwrap();
    assert!(matches!(u, Unit::Decl(_)));
}

#[test]
fn mtype_in_program() {
    let prog = parse_program("mtype = { ack, nak }\nbyte x\nproctype p() { x = ack }").unwrap();
    assert_eq!(prog.0.len(), 3);
    assert!(matches!(prog.0[0], Unit::Mtype(_)));
}

// ---- xr/xs assertions & remote refs ----
#[test]
fn xr_xs_channel_assertions() {
    let seq = parse_body("{ xr q1, q2 }").unwrap();
    assert_eq!(
        seq.0[0],
        Step::new(
            0,
            StepKind::Xu {
                is_send: false,
                chans: vec![VarRef::scalar("q1"), VarRef::scalar("q2")],
            }
        )
    );
    let seq = parse_body("{ xs out }").unwrap();
    assert_eq!(
        seq.0[0],
        Step::new(
            0,
            StepKind::Xu {
                is_send: true,
                chans: vec![VarRef::scalar("out")]
            }
        )
    );
}

#[test]
fn remote_label_reference() {
    // proc@label
    assert_eq!(
        parse_expr("worker@crit").unwrap(),
        Expr::RemoteLabel {
            proc: "worker".into(),
            index: None,
            label: "crit".into(),
            line: 1,
        }
    );
    // proc[index]@label
    assert_eq!(
        parse_expr("worker[2]@crit").unwrap(),
        Expr::RemoteLabel {
            proc: "worker".into(),
            index: Some(Box::new(c(2))),
            label: "crit".into(),
            line: 1,
        }
    );
    // usable in a boolean expression
    assert!(matches!(
        parse_expr("worker@crit && x").unwrap(),
        Expr::Bin(BinOp::And, _, _)
    ));
}

#[test]
fn remote_var_reference() {
    use spin_ast::Unit;
    // `P[0]:x` is a remote *variable* ref — but only because `P` is a declared
    // proctype (the `:` is otherwise a conditional-expr else-branch).
    let prog = parse_program(
        "active [2] proctype P() { int x }\nactive proctype Q() { int y; y = P[0]:x }",
    )
    .unwrap();
    let rv = prog.0.iter().find_map(|u| match u {
        Unit::Proc(pt) if pt.name == "Q" => pt.body.0.iter().find_map(|st| match &st.kind {
            spin_ast::StepKind::Stmt(Stmt::Assign(_, rhs)) => Some((**rhs).clone()),
            _ => None,
        }),
        _ => None,
    });
    assert_eq!(
        rv,
        Some(Expr::RemoteVar {
            proc: "P".into(),
            index: Some(Box::new(c(0))),
            var: "x".into(),
            var_index: None,
        })
    );

    // Target array index `P[i]:a[j]` (C's `pfld`, spin.y:868).
    let prog2 = parse_program(
        "active proctype P() { int a[3] }\nactive proctype Q() { int y; y = P[0]:a[1] }",
    )
    .unwrap();
    let rv2 = prog2.0.iter().find_map(|u| match u {
        Unit::Proc(pt) if pt.name == "Q" => pt.body.0.iter().find_map(|st| match &st.kind {
            spin_ast::StepKind::Stmt(Stmt::Assign(_, rhs)) => Some((**rhs).clone()),
            _ => None,
        }),
        _ => None,
    });
    assert_eq!(
        rv2,
        Some(Expr::RemoteVar {
            proc: "P".into(),
            index: Some(Box::new(c(0))),
            var: "a".into(),
            var_index: Some(Box::new(c(1))),
        })
    );

    // Ternary safety: `:` after a NON-proctype name stays a conditional else-branch.
    assert!(matches!(
        parse_expr("(a -> b : c)").unwrap(),
        Expr::Cond(_, _, _)
    ));

    // Statement-start: a bare `P:x` guard (P a proctype) is a remote-var expression,
    // NOT a `P:` label (C's NAME vs PNAME token split).
    let prog3 =
        parse_program("active proctype P() { int x }\nactive proctype Q() { P:x }").unwrap();
    let guard = prog3.0.iter().find_map(|u| match u {
        Unit::Proc(pt) if pt.name == "Q" => pt.body.0.first().map(|s| s.kind.clone()),
        _ => None,
    });
    let is_remote_guard = matches!(
        &guard,
        Some(spin_ast::StepKind::Stmt(Stmt::Expr(e))) if matches!(**e, Expr::RemoteVar { .. })
    );
    assert!(
        is_remote_guard,
        "bare `P:x` must be a remote-var guard, not a label: {guard:?}"
    );
}

// ---- symbol-table classification & typed messages ----
#[test]
fn typed_message_send_and_recv() {
    // ch ! tag(1, 2)  -> fields [tag, 1, 2]
    assert_eq!(
        parse_stmt("ch ! tag(1, 2)").unwrap(),
        Stmt::Send {
            chan: VarRef::scalar("ch"),
            args: vec![v("tag"), c(1), c(2)],
            sorted: false,
        }
    );
    // ch ? tag(x)  -> recv fields [tag, x]
    assert_eq!(
        parse_stmt("ch ? tag(x)").unwrap(),
        Stmt::Recv {
            chan: VarRef::scalar("ch"),
            args: vec![
                RecvArg::Var(VarRef::scalar("tag")),
                RecvArg::Var(VarRef::scalar("x"))
            ],
            random: false,
            poll: false,
        }
    );
}

#[test]
fn typedef_name_classifies_as_type() {
    let prog = parse_program("typedef Pt { int x; int y }\nPt p").unwrap();
    let Unit::Decl(d) = &prog.0[1] else {
        panic!("expected decl")
    };
    assert_eq!(d.typ, TypeSpec::User("Pt".into()));
}

#[test]
fn mtype_value_classifies_as_constant() {
    let prog = parse_program("mtype = { red, blue }\nproctype p() { byte c; c = red }").unwrap();
    let Unit::Proc(pt) = &prog.0[1] else {
        panic!("expected proctype")
    };
    assert_eq!(
        pt.body.0[1],
        Step::stmt(Stmt::Assign(
            VarRef::scalar("c"),
            Box::new(Expr::Mtype("red".into()))
        ))
    );
}

#[test]
fn inline_definition_and_call() {
    let prog =
        parse_program("inline inc(v) { v = v + 1 }\nproctype p() { byte x; inc(x) }").unwrap();
    assert!(matches!(prog.0[0], Unit::Inline(_)));
    let Unit::Proc(pt) = &prog.0[1] else {
        panic!("expected proctype")
    };
    // C expands `inc(x)` as a non-atomic block whose body has the parameter `v`
    // substituted with the argument `x`.
    let StepKind::Stmt(Stmt::Block(body, _, _)) = &pt.body.0[1].kind else {
        panic!("expected expanded inline block")
    };
    assert_eq!(
        body.0[0],
        Step::stmt(Stmt::Assign(
            VarRef::scalar("x"),
            Box::new(Expr::Bin(
                spin_ast::BinOp::Add,
                Box::new(v("x")),
                Box::new(c(1))
            ))
        ))
    );
}

#[test]
fn inline_mtype_arg_declassified_to_number() {
    // A bare mtype constant passed to an inline renders by its NUMBER after
    // substitution (C's `ismtyp=0` on the body's param); a literal mtype in the body
    // keeps its name. `mtype = {a, b}` reverses to `[b, a]`: value_of(a)=2, b=1.
    let prog = parse_program(
        "mtype = { a, b };\nchan ch = [1] of { mtype };\ninline snd(x) { ch!x; ch!b }\nactive proctype P() { snd(a) }",
    )
    .unwrap();
    let Some(Unit::Proc(pt)) = prog.0.iter().find(|u| matches!(u, Unit::Proc(_))) else {
        panic!("expected proctype")
    };
    let StepKind::Stmt(Stmt::Block(body, _, _)) = &pt.body.0[0].kind else {
        panic!("expected expanded inline block")
    };
    // `ch!x` — x bound to the mtype arg `a` -> declassified to Const(2), NOT Mtype.
    let StepKind::Stmt(Stmt::Send { args, .. }) = &body.0[0].kind else {
        panic!("expected send")
    };
    assert_eq!(args[0], c(2));
    // `ch!b` — a literal mtype in the body -> keeps its name.
    let StepKind::Stmt(Stmt::Send { args, .. }) = &body.0[1].kind else {
        panic!("expected send")
    };
    assert_eq!(args[0], Expr::Mtype("b".into()));
}

#[test]
fn inline_mtype_arg_declassified_recursively() {
    // C strips `ismtyp` from the WHOLE substituted actual, so an mtype nested in a
    // compound inline arg also renders by number (`snd(a+0)` -> `ch!(2+0)`), not just
    // a bare one. `mtype = {a, b}`: a=2, b=1.
    let prog = parse_program(
        "mtype = { a, b };\nchan ch = [1] of { mtype };\ninline snd(x) { ch!x }\nactive proctype P() { snd(a + 0) }",
    )
    .unwrap();
    let Some(Unit::Proc(pt)) = prog.0.iter().find(|u| matches!(u, Unit::Proc(_))) else {
        panic!("expected proctype")
    };
    let StepKind::Stmt(Stmt::Block(body, _, _)) = &pt.body.0[0].kind else {
        panic!("expected expanded inline block")
    };
    let StepKind::Stmt(Stmt::Send { args, .. }) = &body.0[0].kind else {
        panic!("expected send")
    };
    assert_eq!(
        args[0],
        Expr::Bin(spin_ast::BinOp::Add, Box::new(c(2)), Box::new(c(0)))
    );
}

// ---- ltl properties ----
use spin_ast::LtlProp;

#[test]
fn ltl_property_capture() {
    // anonymous ltl, formula captured verbatim (spacing preserved)
    assert_eq!(
        parse_unit("ltl { [](p -> <>q) }").unwrap(),
        Unit::Ltl(LtlProp {
            name: None,
            formula: "[](p -> <>q)".into(),
            reject: None
        })
    );
    // named ltl; trailing OS `;` is stripped
    assert_eq!(
        parse_unit("ltl safe { []!(a && b) ; }").unwrap(),
        Unit::Ltl(LtlProp {
            name: Some("safe".into()),
            formula: "[]!(a && b)".into(),
            reject: None
        })
    );
}

/// `ltl_body : '{' full_expr OS '}'` and its `| error { $$ = NULL; }` twin
/// (`spin.y:207-208`), through the unit parser: a body that does not parse carries
/// `yyerror`'s `non_fatal`, and one that does carries nothing.
///
/// The line below is the DEFERRED one: the lexer moves every `ltl` block to end of input
/// (`put_deferred`, spinlex.c:1399) and replays it there, so a 3-line model's formula is
/// lexed at line 4 — the oracle reports exactly `spin: m.pml:4, Error: …` for this model.
#[test]
fn ltl_body_syntax_error_is_recorded_and_located() {
    let src = "byte x;\nactive proctype P(){skip}\nltl c { [] }\n";
    let Unit::Ltl(l) = &parse_program(src).unwrap().0[2] else {
        panic!("expected ltl")
    };
    assert_eq!(
        l.reject.as_ref().map(|d| d.render("m.pml")),
        Some("spin: m.pml:4, Error: syntax error\tsaw ''}' = 125'".to_string())
    );
    // The OTHER direction: a well-formed body records nothing. Without it the assertion
    // above passes just as well for a parser that rejects every formula.
    let ok = "byte x;\nactive proctype P(){skip}\nltl c { [] (x < 2) }\n";
    let Unit::Ltl(l) = &parse_program(ok).unwrap().0[2] else {
        panic!("expected ltl")
    };
    assert_eq!(l.reject, None);
}

/// `OS : /* empty */ | semi` (`spin.y:766-768`) admits at most one separator in the
/// GRAMMAR, but `yylex`'s separator lookahead (spinlex.c:1945-1961) drops a SEMI whose
/// follower is another `;`, so a run of them reaches the parser as one — the oracle
/// accepts `ltl c { [](x<2) ;;; }` and so must the port (measured, both exit 0 with the
/// same echo). The suffix is C's `yychar`/`yytext` pair: an identifier lookahead longer
/// than one char adds ` near '…'` (`main.c:1253`), a one-char one does not.
#[test]
fn ltl_body_reject_reproduces_c_yychar_suffixes() {
    let cases: &[(&str, Option<&str>)] = &[
        ("[] (x < 2) }", None),
        ("[] (x < 2) ; }", None),
        ("[] (x < 2) ;;; }", None),
        ("}", Some("syntax error\tsaw ''}' = 125'")),
        (
            "p qq }",
            Some("syntax error\tsaw 'an identifier' near 'qq'"),
        ),
        ("p q }", Some("syntax error\tsaw 'an identifier'")),
    ];
    for (body, want) in cases {
        let got = crate::ltl_body_reject(body, 4, None, &[]).map(|d| match d {
            spin_ast::Diagnostic::NonFatal { msg, line, .. } => {
                assert_eq!(line, 4, "{body}");
                msg
            }
            other => panic!("{body}: unexpected {other:?}"),
        });
        assert_eq!(got.as_deref(), *want, "{body}");
    }
}

#[test]
fn ltl_in_program() {
    let prog = parse_program("bit p\nbit q\nltl resp { [](p -> <>q) }").unwrap();
    assert_eq!(prog.0.len(), 3);
    let Unit::Ltl(l) = &prog.0[2] else {
        panic!("expected ltl")
    };
    assert_eq!(l.formula, "[](p -> <>q)");
}

// ---- trace / notrace ----
#[test]
fn trace_and_notrace_units() {
    use spin_ast::TraceDecl;
    let u = parse_unit("trace { x = 1 }").unwrap();
    let Unit::Trace(TraceDecl { notrace, .. }) = u else {
        panic!("expected trace")
    };
    assert!(!notrace);
    let u = parse_unit("notrace { y = 2 }").unwrap();
    let Unit::Trace(TraceDecl { notrace, .. }) = u else {
        panic!("expected notrace")
    };
    assert!(notrace);
}

// ---- LTL operator precedence (spin.y: []/<>/X/! are %prec NEG, tightest) ----

#[test]
fn ltl_unary_temporal_binds_tighter_than_binary() {
    use crate::parse_ltl;
    use spin_ast::{Ltl, LtlBin, LtlUn};
    // `[] p U q` is `([] p) U q`, NOT `[] (p U q)` (oracle: `([] (p)) U (q)`).
    assert!(matches!(parse_ltl("[] p U q").unwrap(),
        Ltl::Bin(LtlBin::Until, a, _) if matches!(&*a, Ltl::Un(LtlUn::Always, _))));
    // `<> p V q` is `(<> p) V q`.
    assert!(matches!(parse_ltl("<> p V q").unwrap(),
        Ltl::Bin(LtlBin::Release, a, _) if matches!(&*a, Ltl::Un(LtlUn::Eventually, _))));
    // `X p U q` is `(X p) U q` (guards the already-tight Next path).
    assert!(matches!(parse_ltl("X p U q").unwrap(),
        Ltl::Bin(LtlBin::Until, a, _) if matches!(&*a, Ltl::Un(LtlUn::Next, _))));
    // `[] p || q` is `([] p) || q`.
    assert!(matches!(parse_ltl("[] p || q").unwrap(),
        Ltl::Bin(LtlBin::Or, a, _) if matches!(&*a, Ltl::Un(LtlUn::Always, _))));
    // nested unary: `<> <> p U q` is `((<> <> p) U q)`.
    assert!(matches!(parse_ltl("<> <> p U q").unwrap(),
        Ltl::Bin(LtlBin::Until, a, _)
            if matches!(&*a, Ltl::Un(LtlUn::Eventually, b)
                if matches!(&**b, Ltl::Un(LtlUn::Eventually, _)))));
    // control: explicit parens keep grouping — `[] (p U q)` stays grouped.
    assert!(matches!(parse_ltl("[] (p U q)").unwrap(),
        Ltl::Un(LtlUn::Always, a) if matches!(&*a, Ltl::Bin(LtlBin::Until, _, _))));
}

#[test]
fn expr_precedence_ladder_pins_key_pairs() {
    // Insurance net for the ProMeLa (non-LTL) precedence table (spin.y:79-97):
    // each tighter operator must nest inside the looser one.
    use spin_ast::BinOp::*;
    let bin = |s: &str| match parse_expr(s).unwrap() {
        Expr::Bin(op, l, r) => (op, *l, *r),
        other => panic!("expected Bin, got {other:?}"),
    };
    // `*` tighter than `+`:  a + b * c  =>  a + (b*c)
    assert!(matches!(bin("a + b * c"), (Add, _, Expr::Bin(Mul, _, _))));
    // comparison tighter than `&&`:  a && b < c  =>  a && (b<c)
    assert!(matches!(bin("a && b < c"), (And, _, Expr::Bin(Lt, _, _))));
    // `==` tighter than `&&`, looser than `<`:  a < b == c  =>  (a<b) == c
    assert!(matches!(bin("a < b == c"), (Eq, Expr::Bin(Lt, _, _), _)));
    // shifts tighter than comparison:  a < b << c  =>  a < (b<<c)
    assert!(matches!(bin("a < b << c"), (Lt, _, Expr::Bin(Shl, _, _))));
    // `&` tighter than `|`:  a | b & c  =>  a | (b&c)
    assert!(matches!(
        bin("a | b & c"),
        (BitOr, _, Expr::Bin(BitAnd, _, _))
    ));
}

// ---- grammar over-acceptance rejections (Phase 4 review) ----

#[test]
fn recv_poll_requires_closing_gt() {
    use crate::parse_stmt;
    assert!(parse_stmt("ch ? < x >").is_ok());
    assert!(parse_stmt("ch ? < x").is_err()); // B3: missing '>'
}

#[test]
fn if_do_options_must_be_nonempty() {
    use crate::parse_stmt;
    assert!(parse_stmt("if :: skip fi").is_ok());
    assert!(parse_stmt("if :: fi").is_err()); // B8p2
    assert!(parse_stmt("do :: :: break od").is_err()); // B8p2
                                                       // an empty block body stays legal (only options are restricted)
    assert!(parse_stmt("atomic { skip }").is_ok());
}

#[test]
fn recv_typed_group_rejects_trailing_comma() {
    use crate::parse_stmt;
    assert!(parse_stmt("ch ? tag(x, y)").is_ok());
    assert!(parse_stmt("ch ? a, b").is_ok());
    assert!(parse_stmt("ch ? tag(x), y").is_err()); // B11p2
}

#[test]
fn mtype_value_list_must_be_nonempty() {
    use crate::parse_unit;
    assert!(parse_unit("mtype = { a }").is_ok());
    assert!(parse_unit("mtype = { a, b }").is_ok());
    assert!(parse_unit("mtype = { a b }").is_ok()); // commas optional
    assert!(parse_unit("mtype = { }").is_err()); // N1p1
}

#[test]
fn printm_rejects_arbitrary_expressions() {
    use crate::parse_stmt;
    assert!(parse_stmt("printm(x)").is_ok());
    assert!(parse_stmt("printm(3)").is_ok());
    assert!(parse_stmt("printm(1 + 2)").is_err()); // N3p1
}

#[test]
fn proctype_params_reject_initializers() {
    use crate::parse_unit;
    assert!(parse_unit("proctype P(int x) { skip }").is_ok());
    assert!(parse_unit("proctype P(int x = 5) { skip }").is_err()); // N4p1
}

// ---- declaration shape validation (setptype: B4p2 / B5p2) ----

#[test]
fn decl_subtype_only_on_mtype() {
    use crate::{parse_decl, parse_unit};
    // a `: subtype` is legal only on mtype
    assert!(parse_unit("mtype = { a, b }").is_ok());
    assert!(parse_decl("mtype:foo x").is_ok());
    // subtype on a non-mtype builtin is a syntax error (spin.y:244)
    assert!(parse_decl("byte:foo x").is_err()); // B4p2
}

#[test]
fn decl_unsigned_width_validation() {
    use crate::parse_decl;
    assert!(parse_decl("unsigned u : 5").is_ok()); // valid width
    let d = parse_decl("unsigned u").unwrap(); // bare unsigned -> width 16
    assert_eq!(d.vars[0].width, Some(16));
    assert!(parse_decl("unsigned u : 0").is_err()); // width must be 0 < w < 32
    assert!(parse_decl("unsigned u : 40").is_err()); // B4p2
                                                     // C only *warns* about a width on a non-unsigned type — we accept it.
    assert!(parse_decl("int x : 40").is_ok());
}

#[test]
fn channel_message_type_validation() {
    use crate::parse_decl;
    assert!(parse_decl("chan q = [1] of { byte }").is_ok());
    assert!(parse_decl("chan q = [1] of { mtype : foo }").is_ok());
    assert!(parse_decl("chan q = [1] of { unsigned }").is_err()); // B5p2
    assert!(parse_decl("chan q = [1] of { byte : x }").is_err()); // B5p2: subtype on non-mtype
}

// ---- const_expr for array bounds / channel lengths (B6p1) ----

#[test]
fn array_and_chan_bounds_require_const_expr() {
    use crate::parse_decl;
    // constant-foldable bounds are accepted
    assert!(parse_decl("byte a[4]").is_ok());
    assert!(parse_decl("byte a[2 * 3]").is_ok());
    assert!(parse_decl("chan q = [2 + 1] of { byte }").is_ok());
    // runtime expressions are syntax errors (spin.y:519 / :495)
    assert!(parse_decl("byte a[i + 1]").is_err()); // B6p1
    assert!(parse_decl("chan q = [len(x)] of { byte }").is_err()); // B6p1
}

// ---- fold_const: wrapping arithmetic + unary (B8p1) ----

#[test]
fn fold_const_wraps_and_handles_unary() {
    use spin_ast::fold_const;
    let k = |n: i64| Box::new(Expr::Const(n));
    // i32 overflow wraps (two's complement) instead of panicking
    assert_eq!(
        fold_const(&Expr::Bin(BinOp::Add, k(i32::MAX as i64), k(1))),
        Some(i32::MIN)
    );
    // unary minus folds
    assert_eq!(fold_const(&Expr::Un(UnOp::Neg, k(5))), Some(-5));
    // div/mod by zero -> None (not a panic)
    assert_eq!(fold_const(&Expr::Bin(BinOp::Div, k(5), k(0))), None);
}

// ---- remote-label gating (B10p2): `@` only after a bare proc name ----

#[test]
fn remote_label_rejects_compound_lhs() {
    use crate::parse_expr;
    // `P@L` (bare name) is a remote-label ref...
    assert!(matches!(
        parse_expr("P@L").unwrap(),
        Expr::RemoteLabel { .. }
    ));
    assert!(matches!(
        parse_expr("P[2]@L").unwrap(),
        Expr::RemoteLabel { .. }
    ));
    // ...but `a.b@L` is not (the `@` has no bare PNAME) -> parse error.
    assert!(parse_expr("a.b@L").is_err());
}

// ---- M2: inline-actual token-text capture (C's IArg_cont, spinlex.c:1965) ----------

fn cap(src: &str) -> Vec<String> {
    crate::Parser::new(src).capture_arg_list().unwrap()
}

#[test]
fn iarg_capture_matches_c_iarg_cont() {
    // Outer call parens dropped; INNER parens KEPT (W22: f((y)) splices "(y)").
    assert_eq!(cap("((y))"), vec!["(y)".to_string()]);
    // Compound actual captured RAW, no auto-parens — fixes the latent precedence bug
    // (g(a+b) into `x=p*2` must splice `a+b`, giving a+(b*2), not (a+b)*2).
    assert_eq!(cap("(a+b)"), vec!["a+b".to_string()]);
    assert_eq!(cap("(a + b * c)"), vec!["a+b*c".to_string()]);
    // Top-level comma splits actuals.
    assert_eq!(cap("(a, b)"), vec!["a".to_string(), "b".to_string()]);
    // Index / field / len token spellings round-trip, spaceless.
    assert_eq!(cap("(q[0].f)"), vec!["q[0].f".to_string()]);
    assert_eq!(cap("(len(q))"), vec!["len(q)".to_string()]);
    // C concatenates tokens with NO separators, so `run P()` -> the mangled "runP()".
    assert_eq!(cap("(run P())"), vec!["runP()".to_string()]);
    // A const / char literal renders decimal (C's %d; char AST-equivalent to '%c').
    assert_eq!(cap("(3)"), vec!["3".to_string()]);
    assert_eq!(cap("('a')"), vec!["97".to_string()]);
    // A no-arg call captures a single empty slot (ignored against 0 formals).
    assert_eq!(cap("()"), vec![String::new()]);
}

// ===========================================================================
// ROADMAP 1.5 — `yylex`'s separator lookahead (spinlex.c:1945-1961)
// ===========================================================================

/// The whole parser diagnostic stream, rendered as C would print it.
fn diags(src: &str) -> String {
    crate::parse_program(src)
        .expect("parse")
        .2
        .iter()
        .map(|d| d.render("m.pml"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// `yylex` looks ahead the instant `lex` hands it a SEMI or an ARROW, and DROPS the
/// separator when the held token is `}`, `->` or `;` (spinlex.c:1954-1960). What bison
/// stores in `yychar` is therefore the held token, and `non_fatal` prints
/// `\tsaw '<explain>'` instead of ` statement separator`.
///
/// The minimal pair is ONE NEWLINE, and the whole point is that the two sides must
/// disagree: `fi }` (nothing between them) and `fi\n}` (an implied `;` that the lookahead
/// then omits) both report `saw ''}' = 125'`, while `fi;; }` reports ` statement
/// separator` because the token held after the FIRST `;` is the SECOND one — which is
/// also delivered, so `yytext` is `;` and there is no ` near` tail. Ground truth for all
/// four, from `spin -a`.
#[test]
fn separator_lookahead_omits_a_redundant_semi() {
    const HEAD: &str = "chan q=[1] of {byte};\nactive proctype P(){ if :: q?1 :: else -> skip fi";
    // `}` directly after `fi` — no separator was ever produced.
    assert!(
        diags(&format!("{HEAD} }}\n")).ends_with(",\tsaw ''}' = 125'"),
        "{}",
        diags(&format!("{HEAD} }}\n"))
    );
    // A NEWLINE produces an implied `;`, which the lookahead then omits.
    let nl = diags(&format!("{HEAD}\n}}\n"));
    assert!(nl.ends_with(",\tsaw ''}' = 125'"), "{nl}");
    assert_eq!(
        nl,
        "spin: m.pml:3, Error: dubious use of 'else' combined with i/o,\tsaw ''}' = 125'"
    );
    // An explicit `;` before the `}` is omitted the same way.
    let semi = diags(&format!("{HEAD}; }}\n"));
    assert!(semi.ends_with(",\tsaw ''}' = 125'"), "{semi}");
    // `;;` — the first is omitted IN FAVOUR OF the second, which IS delivered, so this
    // is the one shape that really does say ` statement separator`. The coincidence that
    // pinned the diagnosis; keep it as the negative direction.
    assert_eq!(
        diags(&format!("{HEAD};; }}\n")),
        "spin: m.pml:2, Error: dubious use of 'else' combined with i/o, statement separator"
    );
    // ...and the SAME shape with the `}` on its own line. Everything above puts the
    // follower on the delivered token's line, so it cannot tell "the collapsed `;`" from
    // "the token after it" apart; this can. C's `c = hold; hold = 0;` leaves NO held
    // token, so the delivered `;` keeps its own line 2 — reading a follower would say 3.
    assert_eq!(
        diags(&format!("{HEAD};;\n}}\n")),
        "spin: m.pml:2, Error: dubious use of 'else' combined with i/o, statement separator"
    );
    // The same, with a MULTI-CHARACTER token on the later line: the collapsed `;`'s own
    // `yytext` is `;`, one byte, so `non_fatal`'s `strlen(yytext) > 1` guard drops the
    // ` near` clause. Reading the follower would both move the line AND add ` near
    // 'assert'`. Ground truth `spin -a`.
    assert_eq!(
        diags(&format!("{HEAD};;\nassert(1)\n}}\n")),
        "spin: m.pml:2, Error: dubious use of 'else' combined with i/o, statement separator"
    );
    // A separator followed by a real statement is KEPT, and `yytext`/`lineno` are the
    // held token's — the other direction of the same stamp, on a LATER line so that it,
    // too, distinguishes the two readings.
    assert_eq!(
        diags(&format!("{HEAD}; skip }}\n")),
        "spin: m.pml:2, Error: dubious use of 'else' combined with i/o, statement separator near 'skip'"
    );
    assert_eq!(
        diags(&format!("{HEAD};\nskip }}\n")),
        "spin: m.pml:3, Error: dubious use of 'else' combined with i/o, statement separator near 'skip'"
    );
}

/// The second `yychar`-at-a-separator site, `set_lab`'s `label X redeclared` (flow.c:619,
/// W23), reads the same stamp — so the four arms of `yylex`'s lookahead are visible in a
/// second diagnostic, with a different `explain` and a different reduction. Ground truth
/// for all four, from `spin -a`.
#[test]
fn a_redeclared_label_reports_the_delivered_separator() {
    const HEAD: &str = "byte g;\nactive proctype P(){\nL: g=1;\n";
    // KEPT: the implied `;` at the end of line 4 holds the real `;` on line 5, which is
    // itself collapsed into... nothing — `hold == SEMI` omits the FIRST, so what is
    // delivered is line 5's `;`, at its own line, `yytext` `;` (one byte, no ` near`).
    assert_eq!(
        diags(&format!("{HEAD}L: g=2\n;\n}}\n")),
        "spin: m.pml:5, Error: label L redeclared statement separator"
    );
    // COLLAPSED into `}`: no separator is delivered at all, so `yychar` is the `}`.
    assert_eq!(
        diags(&format!("{HEAD}L: g=2;\n}}\n")),
        "spin: m.pml:5, Error: label L redeclared\tsaw ''}' = 125'"
    );
    // COLLAPSED into the second `;`, with the next statement on a LATER line: the
    // delivered token is line 4's second `;`, NOT line 5's `skip`.
    assert_eq!(
        diags(&format!("{HEAD}L: g=2;;\nskip\n}}\n")),
        "spin: m.pml:4, Error: label L redeclared statement separator"
    );
    // KEPT `->`, holding a multi-character token on a later line: `explain(ARROW)` plus
    // the held `yytext`, and the held token's line.
    assert_eq!(
        diags(&format!("{HEAD}L: g=2 ->\nskip\n}}\n")),
        "spin: m.pml:5, Error: label L redeclared\tsaw '->' near 'skip'"
    );
}

/// C's `lex` writes `yytext[0] = c; yytext[1] = 0` and only its string/number/identifier
/// arms overwrite that, so a token assembled by `follow()` has a ONE-BYTE `yytext` and
/// `non_fatal`'s `strlen(yytext) > 1` guard (main.c:1253) drops the ` near` clause.
/// `::` after an implied separator is the reachable case; a following keyword (scanned by
/// `check_name`, so full spelling) is the other direction.
#[test]
fn yytext_of_a_multichar_operator_is_its_first_character_only() {
    const HEAD: &str =
        "chan q=[1] of {byte};\nactive proctype P(){ do :: if :: q?1 :: else -> skip fi";
    // next token `::` -> yytext is `:`, one char, so NO ` near`
    assert_eq!(
        diags(&format!("{HEAD}\n:: skip od }}\n")),
        "spin: m.pml:3, Error: dubious use of 'else' combined with i/o, statement separator"
    );
    // next token a keyword -> `check_name` filled yytext, so the ` near` clause appears
    assert_eq!(
        diags(&format!("{HEAD}\nassert(1) od }}\n")),
        "spin: m.pml:3, Error: dubious use of 'else' combined with i/o, statement separator near 'assert'"
    );
}

/// The line a remote reference stamps on its enclosing ELEMENT — C's `Lextok->ln`,
/// which reaches `src_ln0`, `pan.t`'s `tr_2_src` and the pan.m `// STATE` comment.
/// `stmt.rs` takes it from `Parser::nn_line` for a bare-expression guard.
fn guard_step_line(src: &str) -> u32 {
    let prog = crate::parse_program(src).expect("parse");
    let p = prog
        .0
        .iter()
        .find_map(|u| match u {
            spin_ast::Unit::Proc(p) if p.name == "P" => Some(p),
            _ => None,
        })
        .expect("proctype P");
    // `atomic{ run Q() }` is step 0; the remote-ref guard is step 1.
    p.body.0[1].line
}

/// `rem_lab` (main.c:1425-1431) and `rem_var` (main.c:1444-1453) do NOT stamp the
/// reference's head. `nn` prefers `s`, then `rl`, then `ll`, then `lineno`
/// (main.c:1344-1356), and both builders pass `s = ZN`:
///
/// * `rem_lab`'s `EQ` takes `rl` = the `'q'` node = `lineno` at the reduction, and that
///   production reduces by DEFAULT, so `lineno` is the LABEL token's line.
/// * `rem_var`'s `'p'` node is `nn(ZN, 'p', tmp1, ndx)`: `rl` = the target ARRAY INDEX
///   when present, else `ll` = the `'?'` node = the PID expression's line when present,
///   else `lineno` — and `pfld : NAME` is a shift/reduce decision, so that `lineno` is
///   the token AFTER the variable name.
///
/// Each case is pinned against a same-line control, so a regression to "the head's line"
/// fails. Ground truth: `spin -a` on the four split models reports state line 5 in
/// `pan.m`/`pan.t`/`src_ln0` where the port reported 4.
#[test]
fn remote_ref_stamps_its_element_the_way_nn_does() {
    const P: &str =
        "proctype Q(){ byte v; byte w[3]; L: skip }\nactive proctype P(){\natomic{ run Q() };\n";
    // rem_lab: the label token, not the proctype name.
    assert_eq!(guard_step_line(&format!("{P}(Q[0]@L) -> skip\n}}\n")), 4);
    assert_eq!(guard_step_line(&format!("{P}(Q[0]@\nL) -> skip\n}}\n")), 5);
    // rem_lab with no pid index: same rule.
    assert_eq!(guard_step_line(&format!("{P}(Q@\nL) -> skip\n}}\n")), 5);
    // rem_var: the PID expression's line (`ll`, the `'?'` node).
    assert_eq!(
        guard_step_line(&format!("{P}(Q[\n0\n]:v) -> skip\n}}\n")),
        5
    );
    // rem_var: the TARGET array index wins over the pid (`rl` before `ll`).
    assert_eq!(
        guard_step_line(&format!("{P}(Q[0]:w[\n0\n]) -> skip\n}}\n")),
        5
    );
    // rem_var with neither: the token AFTER the variable name.
    assert_eq!(guard_step_line(&format!("{P}(Q:v\n) -> skip\n}}\n")), 5);
}
