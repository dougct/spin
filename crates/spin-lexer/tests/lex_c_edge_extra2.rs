//! Public lexer edge tests for small `spinlex.c` behaviors that do not need the
//! simulator oracle: integer narrowing, char escape handling, string escape
//! preservation, `$...$` strings, and stray comment terminators.

use spin_lexer::{lex, Tok};

fn toks(src: &str) -> Vec<Tok> {
    let mut v: Vec<Tok> = lex(src).expect("lex").into_iter().map(|t| t.tok).collect();
    assert_eq!(v.pop(), Some(Tok::Eof), "stream must end in Eof");
    v
}

#[test]
fn decimal_literals_are_narrowed_to_c_int_width() {
    assert_eq!(toks("2147483647"), vec![Tok::Const(2_147_483_647)]);
    assert_eq!(toks("2147483648"), vec![Tok::Const(-2_147_483_648)]);
    assert_eq!(toks("4294967295"), vec![Tok::Const(-1)]);
}

#[test]
fn char_escape_set_matches_spinlex() {
    assert_eq!(toks("'\\r'"), vec![Tok::Const(13)]);
    assert_eq!(toks("'\\t'"), vec![Tok::Const(9)]);
    assert_eq!(toks("'\\f'"), vec![Tok::Const(12)]);
    assert_eq!(toks("'\\x'"), vec![Tok::Const('x' as i64)]);
}

#[test]
fn string_escapes_are_preserved_until_printf_interprets_them() {
    assert_eq!(toks("\"a\\nb\\tc\""), vec![Tok::Str("a\\nb\\tc".into())]);
    assert_eq!(toks("$ltl body$"), vec![Tok::Str("ltl body".into())]);
}

#[test]
fn stray_block_comment_terminator_is_swallowed() {
    assert_eq!(
        toks("a */ b"),
        vec![Tok::Name("a".into()), Tok::Name("b".into())]
    );
}
