//! Lexer public-API tests (`spin_lexer::lex` + `Tok`). These pin tokenization
//! edge cases that faithfully reproduce `spinlex.c`'s `lex()` quirks — several of
//! which are deliberately *un*-C-like (no hex/octal numeric scanning, no `//`
//! line comments, the `timeout` rewrite). They complement the in-crate
//! `#[cfg(test)]` token-class tests and the corpus `lex` gate, using only the
//! public `lex`/`Tok`/type-code surface.

use spin_lexer::{lex, Tok, BYTE, CHAN, INT};

/// Token kinds for `src` (dropping the trailing `Eof`).
fn toks(src: &str) -> Vec<Tok> {
    let mut v: Vec<Tok> = lex(src).expect("lex").into_iter().map(|t| t.tok).collect();
    assert_eq!(v.pop(), Some(Tok::Eof), "stream must end in Eof");
    v
}

// ---- numeric literals: Spin reads decimal only ----------------------------

#[test]
fn hex_literal_is_not_recognized() {
    // `0x1F` scans as Const(0) then the name `x1F` — Spin's lexer uses C
    // `%d`-style scanning, so `0x...` is NOT a hex literal. This is intentional
    // parity with the oracle, not a bug.
    assert_eq!(toks("0x1F"), vec![Tok::Const(0), Tok::Name("x1F".into())]);
}

#[test]
fn leading_zero_is_decimal_not_octal() {
    // `010` is decimal 10, not octal 8.
    assert_eq!(toks("010"), vec![Tok::Const(10)]);
}

#[test]
fn plain_decimal_literals() {
    assert_eq!(
        toks("0 7 42 1000"),
        vec![
            Tok::Const(0),
            Tok::Const(7),
            Tok::Const(42),
            Tok::Const(1000),
        ]
    );
}

// ---- char literals --------------------------------------------------------

#[test]
fn char_literals_become_their_code() {
    assert_eq!(toks("'a'"), vec![Tok::Const(97)]);
    assert_eq!(toks("'A'"), vec![Tok::Const(65)]);
    assert_eq!(toks("'\\n'"), vec![Tok::Const(10)]);
    assert_eq!(toks("'0'"), vec![Tok::Const(48)]);
}

// ---- multi-character operators --------------------------------------------

#[test]
fn compound_operators() {
    assert_eq!(
        toks("== != >= <= << >>"),
        vec![Tok::Eq, Tok::Ne, Tok::Ge, Tok::Le, Tok::Lshift, Tok::Rshift,]
    );
    assert_eq!(toks("++ -- ->"), vec![Tok::Incr, Tok::Decr, Tok::Arrow]);
    assert_eq!(toks(":: .."), vec![Tok::Sep, Tok::DotDot]);
}

#[test]
fn sorted_send_and_random_receive() {
    assert_eq!(
        toks("c!!x"),
        vec![Tok::Name("c".into()), Tok::OSnd, Tok::Name("x".into())]
    );
    assert_eq!(
        toks("c??y"),
        vec![Tok::Name("c".into()), Tok::RRcv, Tok::Name("y".into())]
    );
}

#[test]
fn single_bang_is_send_or_negation() {
    assert_eq!(
        toks("c!1"),
        vec![Tok::Name("c".into()), Tok::Snd, Tok::Const(1)]
    );
}

#[test]
fn equiv_arrow_is_lt_then_arrow_outside_ltl() {
    // In non-LTL mode `<->` is `<` `->` (Equiv is only produced in ltl_mode).
    assert_eq!(toks("<->"), vec![Tok::Lt, Tok::Arrow]);
}

// ---- comments -------------------------------------------------------------

#[test]
fn block_comment_spans_lines_and_is_dropped() {
    assert_eq!(
        toks("a /* multi\nline\ncomment */ b"),
        vec![Tok::Name("a".into()), Tok::Name("b".into())]
    );
}

#[test]
fn double_slash_is_not_a_line_comment() {
    // Spin has no `//` comments: `//` lexes as two `/` chars.
    assert_eq!(
        toks("a // b"),
        vec![
            Tok::Name("a".into()),
            Tok::Char('/'),
            Tok::Char('/'),
            Tok::Name("b".into())
        ]
    );
}

// ---- the timeout rewrite --------------------------------------------------

#[test]
fn bare_timeout_is_wrapped_in_parens() {
    // `timeout` → `( timeout )`, but a `timeout` right after `(` is not re-wrapped.
    assert_eq!(
        toks("timeout"),
        vec![Tok::Char('('), Tok::Timeout, Tok::Char(')')]
    );
    assert_eq!(
        toks("(timeout)"),
        vec![Tok::Char('('), Tok::Timeout, Tok::Char(')')]
    );
}

// ---- keywords vs names & type codes ---------------------------------------

#[test]
fn type_keywords_carry_width_codes() {
    assert_eq!(
        toks("byte int chan"),
        vec![Tok::Type(BYTE), Tok::Type(INT), Tok::Type(CHAN)]
    );
}

#[test]
fn control_keywords_and_constants() {
    assert_eq!(
        toks("do od if fi"),
        vec![Tok::Do, Tok::Od, Tok::If, Tok::Fi]
    );
    // skip/true/false fold to constants at lex time.
    assert_eq!(
        toks("skip true false"),
        vec![Tok::Const(1), Tok::Const(1), Tok::Const(0),]
    );
}

#[test]
fn underscore_prefixed_names_are_names() {
    assert_eq!(toks("_pid"), vec![Tok::Name("_pid".into())]);
}

#[test]
fn string_literal_keeps_inner_text() {
    assert_eq!(
        toks("\"hello world\""),
        vec![Tok::Str("hello world".into())]
    );
}

// ---- line tracking --------------------------------------------------------

#[test]
fn line_numbers_track_newlines() {
    let lines: Vec<u32> = lex("a\nb\nc")
        .unwrap()
        .into_iter()
        .map(|t| t.line)
        .collect();
    // a@1, b@2, c@3, Eof@3.
    assert_eq!(lines, vec![1, 2, 3, 3]);
}

// ---- C-edge lexer cases (formerly lex_c_edge_extra2.rs) --------------------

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
