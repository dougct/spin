//! `translate_f` (the standalone `spin -f`/`-F` driver, `tl_main`) exact-output
//! pins — the never-claim success path AND the `tl_non_fatal` error banner
//! (`tl_main.c:254`). These lock the byte-for-byte contract the CLI relies on; the
//! full live-oracle sweep over many formulas is in `run-tests.sh`'s `-f` lane.

use spin_ltl::translate_f;

/// A valid formula: the never claim to stdout, exit 0.
#[test]
fn success_path() {
    let r = translate_f("[]p");
    assert_eq!(r.errs, 0);
    assert_eq!(
        r.text,
        "never  {    /* []p */\n\
         accept_init:\n\
         T0_init:\n\
         \tdo\n\
         \t:: ((p)) -> goto T0_init\n\
         \tod;\n\
         }\n"
    );
}

/// `expected predicate, saw '<tok>'` with the caret at `cnt` (the offending
/// token's end column). `9` fixed dashes + `cnt` dashes + `^` (`tl_main.c:272`).
#[test]
fn expected_predicate_banner() {
    let r = translate_f("&&&");
    assert_eq!(r.errs, 1);
    assert_eq!(
        r.text,
        "tl_spin: expected predicate, saw '&&'\n\
         tl_spin: &&&\n\
         -----------^\n"
    );
}

/// End-of-formula token → `saw 'end of formula'`, caret at `hasuform + 1`.
#[test]
fn eof_lookahead_banner() {
    let r = translate_f("p U");
    assert_eq!(r.errs, 1);
    assert_eq!(
        r.text,
        "tl_spin: expected predicate, saw 'end of formula'\n\
         tl_spin: p U\n\
         -------------^\n"
    );
}

/// `tl_balanced` runs before the parser: `cnt == 0`, no "saw" suffix.
#[test]
fn unbalanced_parens_banner() {
    let r = translate_f("(p U q");
    assert_eq!(r.errs, 1);
    assert_eq!(
        r.text,
        "tl_spin: parentheses not balanced\n\
         tl_spin: (p U q\n\
         ---------^\n"
    );
}

/// A mid-formula lexer error (`unexpected '}'`) reports the PREVIOUS parser token
/// as `saw` (C leaves `tl_yychar` untouched), caret just past the `}`.
#[test]
fn lexer_error_carries_previous_token() {
    let r = translate_f("p }");
    assert_eq!(r.errs, 1);
    assert_eq!(
        r.text,
        "tl_spin: unexpected '}', saw 'predicate'\n\
         tl_spin: p }\n\
         ------------^\n"
    );
}

/// `tl_follow` sets `tl_yychar` to the offending raw char (`saw ' '`); at EOF the
/// `-1` sentinel suppresses the suffix (`p /`).
#[test]
fn follow_error_saw_is_raw_char() {
    let space = translate_f("p & q");
    assert_eq!(space.errs, 1);
    assert_eq!(
        space.text,
        "tl_spin: expected '&', saw ' '\n\
         tl_spin: p & q\n\
         ------------^\n"
    );
    let eof = translate_f("p /");
    assert_eq!(
        eof.text,
        "tl_spin: expected '\\'\n\
         tl_spin: p /\n\
         ------------^\n"
    );
}

/// The trailing-junk end-check (`tl_Getchar() != -1`) reports `syntax error` with
/// the caret one past the consumed lookahead (the check's own `tl_Getchar`).
#[test]
fn trailing_junk_syntax_error() {
    let r = translate_f("p q r");
    assert_eq!(r.errs, 1);
    assert_eq!(
        r.text,
        "tl_spin: syntax error, saw 'predicate'\n\
         tl_spin: p q r\n\
         -------------^\n"
    );
}

/// `\r` (and `\f`, `\v`) are NOT whitespace to C's `tl_lex` — only ' ', '\t', '\n'
/// are folded/skipped. A `\r` (e.g. from a CRLF-authored `-F` file) is a token
/// (`saw '<CR>'`), so the formula is rejected, not silently accepted. Regression for
/// the E5-a review's blocking finding.
#[test]
fn carriage_return_is_not_whitespace() {
    let r = translate_f("p\rU q");
    assert_eq!(r.errs, 1);
    assert_eq!(
        r.text,
        "tl_spin: syntax error, saw '\r'\n\
         tl_spin: p\rU q\n\
         ------------^\n"
    );
    // '\t' and '\n' ARE folded to spaces (tl_main.c:132) — these still translate.
    assert_eq!(translate_f("[]\tp").errs, 0);
    assert_eq!(translate_f("a &&\nb").errs, 0);
}

/// An empty formula prints the `-f` usage (`hasuform == 0`, `tl_main.c:156`), exit 1.
#[test]
fn empty_formula_usage() {
    let r = translate_f("");
    assert_eq!(r.errs, 1);
    assert_eq!(
        r.text,
        "usage:\tspin [-v] [-n] -f formula\n\
         \t-v verbose translation\n\
         \t-n normalize tl formula and exit\n"
    );
}
