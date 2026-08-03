//! Unit tests for the ProMeLa scanner. Because there is no oracle token dump,
//! these pin each token class directly (the end-to-end oracle gate is Phase 6).

use super::*;

/// Lex `src` (non-LTL) and drop the trailing `Eof`, panicking on a lex error.
fn toks(src: &str) -> Vec<Tok> {
    let mut v: Vec<Tok> = lex(src).unwrap().into_iter().map(|t| t.tok).collect();
    assert_eq!(v.pop(), Some(Tok::Eof), "stream must end with Eof");
    v
}

fn name(s: &str) -> Tok {
    Tok::Name(s.to_string())
}

/// Lex `src` in `pp_mode` (the `spin -pp` path), dropping the trailing `Eof`.
fn pp_toks(src: &str) -> Vec<Tok> {
    let mut lx = Lexer::new(src);
    lx.pp_mode = true;
    let mut out = Vec::new();
    loop {
        let (t, _) = lx.pull().unwrap();
        if t.tok == Tok::Eof {
            break;
        }
        out.push(t.tok);
    }
    out
}

#[test]
fn timeout_wraps_after_preproc_line_in_pp_mode() {
    // A `#` line between `(` and `timeout` must NOT suppress the
    // `timeout` -> `( timeout )` rewrite: after the directive `last_tok` is
    // `Preproc`, not `(` (C sets `last_token = PREPROC`), so the oracle (and now
    // the port) wraps it as `( timeout )`.
    let t = pp_toks("init { (\n#define X 1\ntimeout ) }\n");
    let i = t.iter().position(|x| matches!(x, Tok::Preproc(_))).unwrap();
    assert_eq!(
        &t[i + 1..i + 4],
        &[Tok::Char('('), Tok::Timeout, Tok::Char(')')]
    );
}

#[test]
fn keywords_and_types() {
    assert_eq!(toks("proctype"), [Tok::Proctype]);
    assert_eq!(
        toks("active proctype init never"),
        [Tok::Active, Tok::Proctype, Tok::Init, Tok::Claim]
    );
    assert_eq!(toks("if fi do od"), [Tok::If, Tok::Fi, Tok::Do, Tok::Od]);
    // type keywords carry their width/kind code
    assert_eq!(
        toks("bit bool byte pid short int unsigned chan mtype"),
        [
            Tok::Type(BIT),
            Tok::Type(BIT),
            Tok::Type(BYTE),
            Tok::Type(BYTE),
            Tok::Type(SHORT),
            Tok::Type(INT),
            Tok::Type(UNSIGNED),
            Tok::Type(CHAN),
            Tok::Type(MTYPE),
        ]
    );
    // CONST-valued keywords
    assert_eq!(
        toks("true false skip"),
        [Tok::Const(1), Tok::Const(0), Tok::Const(1)]
    );
    // xr/xs
    assert_eq!(toks("xr xs"), [Tok::Xu(XR), Tok::Xu(XS)]);
    // c_* family: c_code/c_decl/c_expr raw-capture their `{ body }` (the braces
    // stripped, verbatim inner text); c_state/c_track are bare keywords.
    assert_eq!(
        toks("c_code { x++; } c_decl { int y; } c_expr { now.x } c_state c_track"),
        [
            Tok::CCode(CBody {
                body: " x++; ".into(),
                prec: None,
                dln: 1
            }),
            Tok::CDecl(CBody {
                body: " int y; ".into(),
                prec: None,
                dln: 1
            }),
            Tok::CExpr(CBody {
                body: " now.x ".into(),
                prec: None,
                dln: 1
            }),
            Tok::CState,
            Tok::CTrack
        ]
    );
    // A `c_code [prec] { body }` precondition is captured separately.
    assert_eq!(
        toks("c_code [p>0] { r = p; }"),
        [Tok::CCode(CBody {
            body: " r = p; ".into(),
            prec: Some("p>0".into()),
            dln: 1
        })]
    );
}

#[test]
fn identifiers_are_name_tokens() {
    // Non-keywords (including would-be mtype/typedef/proctype names) are plain
    // Name here; classification is deferred to symbol resolution.
    assert_eq!(
        toks("x foo _bar a1"),
        [name("x"), name("foo"), name("_bar"), name("a1")]
    );
    // `in` is a Name unless inside a for-header (in_for).
    assert_eq!(toks("in"), [name("in")]);
    let mut lx = Lexer::new("in");
    lx.in_for = true;
    assert_eq!(lx.run().unwrap()[0].tok, Tok::In);
}

#[test]
fn multi_char_operators() {
    assert_eq!(
        toks(":: -> .. ++ -- << >> <= >= == != && || !! ??"),
        [
            Tok::Sep,
            Tok::Arrow,
            Tok::DotDot,
            Tok::Incr,
            Tok::Decr,
            Tok::Lshift,
            Tok::Rshift,
            Tok::Le,
            Tok::Ge,
            Tok::Eq,
            Tok::Ne,
            Tok::And,
            Tok::Or,
            Tok::OSnd,
            Tok::RRcv,
        ]
    );
}

#[test]
fn single_char_operators_and_punctuation() {
    assert_eq!(
        toks("= ! ? < > ; + - * / % & | ^ ~ ( ) { } [ ] , : ."),
        [
            Tok::Asgn,
            Tok::Snd,
            Tok::Rcv,
            Tok::Lt,
            Tok::Gt,
            Tok::Semi,
            Tok::Char('+'),
            Tok::Char('-'),
            Tok::Char('*'),
            Tok::Char('/'),
            Tok::Char('%'),
            Tok::Char('&'),
            Tok::Char('|'),
            Tok::Char('^'),
            Tok::Char('~'),
            Tok::Char('('),
            Tok::Char(')'),
            Tok::Char('{'),
            Tok::Char('}'),
            Tok::Char('['),
            Tok::Char(']'),
            Tok::Char(','),
            Tok::Char(':'),
            Tok::Char('.'),
        ]
    );
}

#[test]
fn send_receive_forms() {
    // ! / !! and ? / ?? around a channel op.
    assert_eq!(toks("c!x"), [name("c"), Tok::Snd, name("x")]);
    assert_eq!(toks("c!!x"), [name("c"), Tok::OSnd, name("x")]);
    assert_eq!(toks("c?x"), [name("c"), Tok::Rcv, name("x")]);
    assert_eq!(toks("c??x"), [name("c"), Tok::RRcv, name("x")]);
}

#[test]
fn numbers_are_decimal_only() {
    assert_eq!(
        toks("0 42 1000"),
        [Tok::Const(0), Tok::Const(42), Tok::Const(1000)]
    );
    // No hex: scanning stops at the first non-digit (matches strtol base 10).
    assert_eq!(toks("0x1f"), [Tok::Const(0), name("x1f")]);
}

#[test]
fn strings_and_char_constants() {
    assert_eq!(
        toks("\"hello world\""),
        [Tok::Str("hello world".to_string())]
    );
    // `$...$` ltl-string normalises to the same string token.
    assert_eq!(toks("$abc$"), [Tok::Str("abc".to_string())]);
    // escaped quote stays inside the string
    assert_eq!(toks("\"a\\\"b\""), [Tok::Str("a\\\"b".to_string())]);
    // char constants -> CONST of the code point; escapes recognised
    assert_eq!(toks("'a'"), [Tok::Const('a' as i64)]);
    assert_eq!(toks("'\\n'"), [Tok::Const(10)]);
    // unterminated string is an error, not a panic
    assert!(lex("\"oops").is_err());
}

#[test]
fn comments_and_whitespace_are_skipped() {
    assert_eq!(toks("a /* comment */ b"), [name("a"), name("b")]);
    assert_eq!(toks("a/* x */b"), [name("a"), name("b")]);
    // Spin has no `//` line comments: `//` is two raw slashes.
    assert_eq!(
        toks("a // b"),
        [name("a"), Tok::Char('/'), Tok::Char('/'), name("b")]
    );
}

#[test]
fn line_numbers_track_newlines_and_comments() {
    let ts = lex("a\nb\n\nc").unwrap();
    let lines: Vec<u32> = ts
        .iter()
        .filter(|t| t.tok != Tok::Eof)
        .map(|t| t.line)
        .collect();
    assert_eq!(lines, [1, 2, 4]);
    // newlines inside a block comment still advance the counter
    let ts = lex("a /* x\n y\n */ b").unwrap();
    let b = ts.iter().find(|t| t.tok == Tok::Name("b".into())).unwrap();
    assert_eq!(b.line, 3);
}

#[test]
fn hash_line_marker_resets_line() {
    // gcc emits `# <n> "file"`: the following line becomes line n.
    let ts = lex("a\n# 100 \"f.pml\"\nb").unwrap();
    let b = ts.iter().find(|t| t.tok == Tok::Name("b".into())).unwrap();
    assert_eq!(b.line, 100);
    // a non-marker `#` line (e.g. an un-expanded #define) is just dropped
    assert_eq!(toks("#define MAX 5\nx"), [name("x")]);
}

#[test]
fn ltl_mode_intercepts_operators() {
    let run = |s: &str| {
        let mut lx = Lexer::new(s);
        lx.ltl_mode = true;
        lx.run()
            .unwrap()
            .into_iter()
            .map(|t| t.tok)
            .filter(|t| *t != Tok::Eof)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        run("[] <> -> <-> /\\ \\/"),
        [
            Tok::Always,
            Tok::Eventually,
            Tok::Implies,
            Tok::Equiv,
            Tok::And,
            Tok::Or,
        ]
    );
    // word forms
    assert_eq!(
        run("always eventually until release next implies equivalent"),
        [
            Tok::Always,
            Tok::Eventually,
            Tok::Until,
            Tok::Release,
            Tok::Next,
            Tok::Implies,
            Tok::Equiv,
        ]
    );
    assert_eq!(
        run("U V W X"),
        [Tok::Until, Tok::Release, Tok::WeakUntil, Tok::Next]
    );
    // `<` that is not `<>`/`<->` still lexes as comparison
    assert_eq!(run("a < b"), [name("a"), Tok::Lt, name("b")]);
    // outside ltl_mode, `[]` and `->` are NOT temporal operators
    assert_eq!(toks("[]"), [Tok::Char('['), Tok::Char(']')]);
    assert_eq!(toks("->"), [Tok::Arrow]);
}

#[test]
fn small_program_token_stream() {
    let src =
        "proctype p() {\n  byte x = 1;\n  do\n  :: x < 10 -> x++\n  :: else -> break\n  od\n}";
    assert_eq!(
        toks(src),
        [
            Tok::Proctype,
            name("p"),
            Tok::Char('('),
            Tok::Char(')'),
            Tok::Char('{'),
            Tok::Type(BYTE),
            name("x"),
            Tok::Asgn,
            Tok::Const(1),
            Tok::Semi,
            Tok::Do,
            Tok::Sep,
            name("x"),
            Tok::Lt,
            Tok::Const(10),
            Tok::Arrow,
            name("x"),
            Tok::Incr,
            Tok::Sep,
            Tok::Else,
            Tok::Arrow,
            Tok::Break,
            Tok::Od,
            Tok::Char('}'),
        ]
    );
}

#[test]
fn select_expands_only_with_isalnum_name() {
    // `select (v : lo .. hi)` expands to an `if` when the variable name is
    // `isalnum` (C `isalnum`, excluding `_`); a name containing `_` does NOT
    // expand — matching the oracle, which leaves it as a raw `select` token.
    assert_eq!(toks("select(ab : 1 .. 3)")[0], Tok::If);
    assert_eq!(toks("select(a_b : 1 .. 3)")[0], Tok::Select);
}

#[test]
fn getchar_skips_nul_bytes() {
    // C `Getchar()` ignores NUL chars, so `a\0b` tokenizes as `ab` (spinlex.c:112).
    assert_eq!(toks("a\0b"), [name("ab")]);
}

#[test]
fn integer_literal_truncates_to_i32() {
    // C stores `(int) strtol(...)`, so 2^31 wraps negative (oracle: 2147483648
    // pretty-prints as -2147483648).
    assert_eq!(toks("2147483648"), [Tok::Const(-2147483648)]);
    assert_eq!(toks("255"), [Tok::Const(255)]); // ordinary values unchanged
}

#[test]
fn integer_literal_out_of_range_saturates_like_strtol() {
    // C: `errno = 0; nr = strtol(yytext, NULL, 10); ... ValToken((int)nr, CONST)`
    // (spinlex.c:1581-1587). `long` is 64-bit here, so an out-of-range decimal
    // saturates to LONG_MAX and `(int) LONG_MAX` is -1.
    // Oracle (`spin -a`, `x = 99999999999999999999`): pan.m holds `x = -1`.
    assert_eq!(toks("99999999999999999999"), [Tok::Const(-1)]);
    // LONG_MAX itself is in range (no ERANGE), and also truncates to -1.
    assert_eq!(toks("9223372036854775807"), [Tok::Const(-1)]);
    // LONG_MAX+1 is the first out-of-range value.
    assert_eq!(toks("9223372036854775808"), [Tok::Const(-1)]);
    // strtol skips leading zeros; the overflow verdict is on the value, not the
    // digit count (oracle: `0000000000000099999999999999999999` -> -1 + warning).
    assert_eq!(toks("0000000000000000000000005"), [Tok::Const(5)]);
    assert_eq!(toks("0000000000000099999999999999999999"), [Tok::Const(-1)]);
    // In-range-for-`long`, out-of-range-for-`int` values keep the plain
    // truncation and must NOT warn (oracle prints nothing for these).
    assert_eq!(toks("3000000000"), [Tok::Const(-1294967296)]);
    assert_eq!(toks("4294967296"), [Tok::Const(0)]);
}

#[test]
fn out_of_range_warning_text_matches_c() {
    // C: `fprintf(stderr, "spin: value out of range: '%s' read as '%d'\n",
    //               yytext, (int) nr);` (spinlex.c:1583-1585) — stderr, `yytext`
    // verbatim (leading zeros included), no `file:line` prefix.
    // Oracle transcript: `spin: value out of range: '99999999999999999999' read as '-1'`
    assert_eq!(
        out_of_range_warning("99999999999999999999", i64::MAX),
        "spin: value out of range: '99999999999999999999' read as '-1'"
    );
    assert_eq!(
        out_of_range_warning("0000000000000099999999999999999999", i64::MAX),
        "spin: value out of range: '0000000000000099999999999999999999' read as '-1'"
    );
    // The `(int)` cast is a plain low-32-bit truncation of the saturation value.
    assert_eq!(
        out_of_range_warning("x", i64::MIN),
        "spin: value out of range: 'x' read as '0'"
    );
}

#[test]
fn stray_close_comment_is_swallowed() {
    // A `*/` with no open comment is silently consumed (spinlex.c:1693): the
    // oracle pretty-prints `init { */ skip }` as just `init { 1 }`.
    assert_eq!(
        toks("init { */ skip }"),
        [Tok::Init, Tok::Char('{'), Tok::Const(1), Tok::Char('}')]
    );
    // A lone `*` (multiplication) is unaffected.
    assert_eq!(toks("a * b"), [name("a"), Tok::Char('*'), name("b")]);
}

#[test]
fn comment_runs_string_dollar_and_char_consumers() {
    // C keeps tokenizing inside a comment (in_comment), so the string/$/char
    // consumers still run there. Each case is oracle-anchored (`spin -pp`):
    // 1) an unterminated `"` in a comment is an error, not silently skipped.
    assert!(lex("init { /* \"unterminated\n */ skip }").is_err());
    // 2) a `*/` inside a quoted string is string text; the comment continues to
    //    the real `*/` (oracle accepts -> `1`).
    assert_eq!(
        toks("init { /* \"a*/b\" */ skip }"),
        [Tok::Init, Tok::Char('{'), Tok::Const(1), Tok::Char('}')]
    );
    // 3) a `'` consumes the body char + the close-position char (no fatal inside a
    //    comment), so `'*/` eats the `*/` and the comment runs to EOF, swallowing
    //    `skip }` (oracle emits only `init {`).
    assert_eq!(toks("init { /* x '*/ skip }"), [Tok::Init, Tok::Char('{')]);
    // 4) an unterminated `$...` ltl-string in a comment is an error
    //    (reproduces the mobile1/mobile2 `$ spin -a ...`-in-comment goldens).
    assert!(lex("init { /* $ spin -a x\n */ skip }").is_err());
}

// ---- M1: the inline-source stack (C's pickup_inline/getinline) --------------------

#[test]
fn inline_source_stack_redirects_and_pops() {
    // Consume an outer token, redirect into a body (with a formal->actual subst), read
    // the body at ITS line/file, then resume the OUTER source with line/file restored —
    // C's getinline body-end (spinlex.c:327-339).
    let mut lx = Lexer::with_origin("a b", 10, Some("outer.pml".into()));
    let t0 = lx.pull().unwrap().0;
    assert_eq!(t0.tok, name("a"));
    assert_eq!(t0.line, 10);

    lx.push_inline_source(
        "p q".chars().collect(),
        vec![("p".to_string(), "z".to_string())], // formal p -> actual "z"
        "f".to_string(),
        3,
        Some("body.pml".into()),
    );
    let b0 = lx.pull().unwrap().0;
    assert_eq!(b0.tok, name("z"), "formal p substituted by its actual text");
    assert_eq!(b0.line, 3);
    assert_eq!(b0.file.as_deref(), Some("body.pml"));
    assert_eq!(lx.pull().unwrap().0.tok, name("q"));

    // Body exhausted -> pop -> resume outer at "b" with outer line/file restored.
    let t1 = lx.pull().unwrap().0;
    assert_eq!(t1.tok, name("b"));
    assert_eq!(t1.line, 10);
    assert_eq!(t1.file.as_deref(), Some("outer.pml"));
    assert_eq!(lx.pull().unwrap().0.tok, Tok::Eof);
}

#[test]
fn inline_source_stack_nests_lifo() {
    // A body pushed over a body pops in LIFO order (nested inline calls).
    let mut lx = Lexer::new("outer");
    lx.push_inline_source("A B".chars().collect(), vec![], "f".into(), 1, None);
    assert_eq!(lx.pull().unwrap().0.tok, name("A"));
    lx.push_inline_source("X".chars().collect(), vec![], "g".into(), 2, None);
    assert_eq!(lx.pull().unwrap().0.tok, name("X")); // inner body
    assert_eq!(lx.pull().unwrap().0.tok, name("B")); // resume first body
    assert_eq!(lx.pull().unwrap().0.tok, name("outer")); // resume outer
    assert_eq!(lx.pull().unwrap().0.tok, Tok::Eof);
}
