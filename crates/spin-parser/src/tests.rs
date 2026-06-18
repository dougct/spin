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
            priority: 0,
        }
    );
    assert_eq!(
        p("run worker(1, x)"),
        Expr::Run {
            name: "worker".into(),
            args: vec![c(1), v("x")],
            priority: 0,
        }
    );
    assert_eq!(
        p("run worker(1) priority 5"),
        Expr::Run {
            name: "worker".into(),
            args: vec![c(1)],
            priority: 5,
        }
    );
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
                RecvArg::Const(3),
                RecvArg::Const(-1),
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
use spin_ast::{RecvArg, Sequence, Step, Stmt};

fn s(src: &str) -> Stmt {
    parse_stmt(src).unwrap()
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
        Stmt::Label(
            "again".into(),
            Some(Box::new(Stmt::Assign(VarRef::scalar("x"), Box::new(c(1)))))
        )
    );
}

#[test]
fn sequences_and_bodies() {
    // explicit `;` / `->` separators
    let seq = parse_body("{ byte x; x = 1; assert(x == 1) }").unwrap();
    assert_eq!(
        seq,
        Sequence(vec![
            Step::Decl(d("byte x")),
            Step::Stmt(Stmt::Assign(VarRef::scalar("x"), Box::new(c(1)))),
            Step::Stmt(Stmt::Assert(Box::new(bin(BinOp::Eq, v("x"), c(1))))),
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
    let Stmt::If(opts) = st else {
        panic!("expected if")
    };
    assert_eq!(opts.len(), 2);
    // option 1: guard then assignment
    assert_eq!(opts[0].0.len(), 2);
    // option 2 starts with else
    assert_eq!(opts[1].0[0], Step::Stmt(Stmt::Else));

    let st = s("do :: x++ :: break od");
    let Stmt::Do(opts) = st else {
        panic!("expected do")
    };
    assert_eq!(opts.len(), 2);
    assert_eq!(opts[1].0, vec![Step::Stmt(Stmt::Break)]);
}

#[test]
fn atomic_dstep_block() {
    assert!(matches!(s("atomic { x = 1 }"), Stmt::Atomic(_)));
    assert!(matches!(s("d_step { x = 1; y = 2 }"), Stmt::DStep(_)));
    let st = s("{ x = 1; y = 2 }");
    let Stmt::Block(seq) = st else {
        panic!("expected block")
    };
    assert_eq!(seq.0.len(), 2);
}

#[test]
fn nested_if_inside_do() {
    let st = s("do :: if :: a -> b :: c -> d fi :: e od");
    let Stmt::Do(opts) = st else {
        panic!("expected do")
    };
    assert_eq!(opts.len(), 2);
    // first option's single step is an `if`
    assert!(matches!(opts[0].0[0], Step::Stmt(Stmt::If(_))));
}

#[test]
fn return_and_unless() {
    assert_eq!(
        s("return x + 1"),
        Stmt::Return(Box::new(bin(BinOp::Add, v("x"), c(1))))
    );
    // unless lives at step level, so test it through a body
    let seq = parse_body("{ a unless b }").unwrap();
    assert!(matches!(seq.0[0], Step::Stmt(Stmt::Unless { .. })));
}

#[test]
fn for_loops_and_select() {
    // range for
    let st = s("for (i : 0 .. 9) { x = i }");
    let Stmt::For { var, range, body } = st else {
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
            range: ForRange::In(_),
            ..
        }
    ));
    // select
    let st = s("select (n : 1 .. 5)");
    assert!(matches!(st, Stmt::Select { .. }));
}
