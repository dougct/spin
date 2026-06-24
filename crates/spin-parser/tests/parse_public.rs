//! Parser public-API tests: expression precedence/associativity and statement
//! forms via `parse_expr`/`parse_stmt`/`parse_program`. These pin stable,
//! oracle-grammar-faithful behavior (Pratt precedence mirroring `spin.y`) using
//! only the public entry points and the `spin_ast` enums, with no dependence on
//! parser internals. (Pretty-print/sim gates check the *semantics*; these check
//! the *shape* the parser hands downstream.)

use spin_ast::{BinOp, Expr, ProbeKind, Stmt, UnOp};
use spin_parser::{parse_expr, parse_program, parse_stmt};

fn e(src: &str) -> Expr {
    parse_expr(src).unwrap_or_else(|err| panic!("parse_expr({src:?}): {err}"))
}

// ---- arithmetic precedence ------------------------------------------------

#[test]
fn mul_binds_tighter_than_add() {
    // 2+3*4 => 2 + (3*4)
    assert_eq!(
        e("2+3*4"),
        Expr::Bin(
            BinOp::Add,
            Box::new(Expr::Const(2)),
            Box::new(Expr::Bin(
                BinOp::Mul,
                Box::new(Expr::Const(3)),
                Box::new(Expr::Const(4))
            ))
        )
    );
}

#[test]
fn add_binds_tighter_than_shift() {
    // 1<<4+1 => 1 << (4+1)
    assert_eq!(
        e("1<<4+1"),
        Expr::Bin(
            BinOp::Shl,
            Box::new(Expr::Const(1)),
            Box::new(Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Const(4)),
                Box::new(Expr::Const(1))
            ))
        )
    );
}

#[test]
fn bitand_binds_tighter_than_bitor() {
    // 1|2&3 => 1 | (2&3)
    assert_eq!(
        e("1|2&3"),
        Expr::Bin(
            BinOp::BitOr,
            Box::new(Expr::Const(1)),
            Box::new(Expr::Bin(
                BinOp::BitAnd,
                Box::new(Expr::Const(2)),
                Box::new(Expr::Const(3))
            ))
        )
    );
}

#[test]
fn and_binds_tighter_than_or() {
    // a && b || c => (a && b) || c
    assert!(matches!(e("a && b || c"), Expr::Bin(BinOp::Or, _, _)));
}

#[test]
fn comparison_binds_looser_than_and() {
    // a == b && c => (a == b) && c
    assert!(matches!(e("a == b && c"), Expr::Bin(BinOp::And, lhs, _)
        if matches!(*lhs, Expr::Bin(BinOp::Eq, _, _))));
}

// ---- associativity --------------------------------------------------------

#[test]
fn subtraction_is_left_associative() {
    // 2-3-4 => (2-3)-4
    assert_eq!(
        e("2 - 3 - 4"),
        Expr::Bin(
            BinOp::Sub,
            Box::new(Expr::Bin(
                BinOp::Sub,
                Box::new(Expr::Const(2)),
                Box::new(Expr::Const(3))
            )),
            Box::new(Expr::Const(4))
        )
    );
}

#[test]
fn comparison_is_left_associative() {
    // a < b < c => (a < b) < c (C-style; no chaining)
    assert!(matches!(e("a < b < c"), Expr::Bin(BinOp::Lt, lhs, _)
        if matches!(*lhs, Expr::Bin(BinOp::Lt, _, _))));
}

// ---- unary ----------------------------------------------------------------

#[test]
fn unary_minus_binds_tighter_than_mul() {
    // -a*b => (-a)*b
    assert!(matches!(e("-a*b"), Expr::Bin(BinOp::Mul, lhs, _)
        if matches!(*lhs, Expr::Un(UnOp::Neg, _))));
}

#[test]
fn logical_not_binds_tighter_than_eq() {
    // !a == b => (!a) == b
    assert!(matches!(e("!a == b"), Expr::Bin(BinOp::Eq, lhs, _)
        if matches!(*lhs, Expr::Un(UnOp::Not, _))));
}

// ---- literals & builtins --------------------------------------------------

#[test]
fn boolean_and_char_literals_fold_to_const() {
    assert_eq!(e("true"), Expr::Const(1));
    assert_eq!(e("false"), Expr::Const(0));
    assert_eq!(e("'A'"), Expr::Const(65));
    assert_eq!(e("skip"), Expr::Const(1));
}

#[test]
fn parenthesised_conditional_expression() {
    // ( a -> b : c )
    assert!(matches!(e("(a -> b : c)"), Expr::Cond(_, _, _)));
}

#[test]
fn channel_builtins_parse() {
    assert!(matches!(e("len(q)"), Expr::Len(_)));
    assert!(matches!(e("full(c)"), Expr::Probe(ProbeKind::Full, _)));
    assert!(matches!(e("empty(c)"), Expr::Probe(ProbeKind::Empty, _)));
    assert!(matches!(e("nfull(c)"), Expr::Probe(ProbeKind::Nfull, _)));
    assert!(matches!(e("nempty(c)"), Expr::Probe(ProbeKind::Nempty, _)));
}

#[test]
fn run_expression_carries_args() {
    match e("run P(1, 2)") {
        Expr::Run { name, args, .. } => {
            assert_eq!(name, "P");
            assert_eq!(args, vec![Expr::Const(1), Expr::Const(2)]);
        }
        other => panic!("expected run, got {other:?}"),
    }
}

// ---- statement forms ------------------------------------------------------

#[test]
fn statement_forms_parse() {
    assert!(matches!(parse_stmt("x = 5").unwrap(), Stmt::Assign(_, _)));
    assert!(matches!(parse_stmt("x++").unwrap(), Stmt::Incr(_)));
    assert!(matches!(parse_stmt("x--").unwrap(), Stmt::Decr(_)));
    assert!(matches!(parse_stmt("assert(x)").unwrap(), Stmt::Assert(_)));
    assert!(matches!(
        parse_stmt("printf(\"hi\")").unwrap(),
        Stmt::Print { .. }
    ));
    assert!(matches!(
        parse_stmt("atomic { skip }").unwrap(),
        Stmt::Atomic(_, _, _)
    ));
}

#[test]
fn send_and_receive_statements() {
    match parse_stmt("c!1,2").unwrap() {
        Stmt::Send { args, sorted, .. } => {
            assert_eq!(args, vec![Expr::Const(1), Expr::Const(2)]);
            assert!(!sorted);
        }
        other => panic!("expected send, got {other:?}"),
    }
    match parse_stmt("c!!1").unwrap() {
        Stmt::Send { sorted, .. } => assert!(sorted, "c!! is a sorted send"),
        other => panic!("expected sorted send, got {other:?}"),
    }
    match parse_stmt("c?x").unwrap() {
        Stmt::Recv {
            random, poll, args, ..
        } => {
            assert!(!random);
            assert!(!poll);
            assert_eq!(args.len(), 1);
        }
        other => panic!("expected recv, got {other:?}"),
    }
}

// ---- whole-program structure ----------------------------------------------

#[test]
fn program_unit_count() {
    let prog = parse_program("byte x;\nmtype = { a, b };\nproctype P() { skip }\ninit { skip }\n")
        .unwrap();
    assert_eq!(prog.0.len(), 4); // decl, mtype, proctype, init
}

#[test]
fn empty_or_malformed_expr_is_err_not_panic() {
    assert!(parse_expr("").is_err());
    assert!(parse_expr("1 +").is_err());
    assert!(parse_expr(")(").is_err());
}
