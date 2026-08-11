//! Diagnostic-message helpers — a port of C's `explain()` (`main.c:1469`) and the
//! `yychar`/`yytext` suffix `non_fatal` appends (`main.c:1244-1255`). A parse-time
//! `non_fatal` message ends with a suffix derived from the parser LOOKAHEAD at the
//! reduction point: ` statement separator` when the lookahead is `;` (SEMI), else
//! `\tsaw '<explain>'`, then ` near '<yytext>'` when the lookahead text is longer
//! than one character. The port's recursive-descent lookahead (`peek`) equals C's
//! yacc `yychar` for the common statement-follower tokens (`}`, `;`, `od`/`fi`, and
//! `::` via ASI), which is what the M7.5d `else`+i/o diagnostic needs.

use spin_lexer::Tok;

/// C's `explain(int n)` (`main.c:1469`): the human-readable name of a token. Keyword/
/// operator/function tokens carry the `keyword: `/`operator: `/`function-name: `
/// prefixes (`main.c:74-76`); a single-char punctuation token renders as `'<c>' = <n>`
/// (its ASCII value), matching the `default` arm.
pub(crate) fn explain(tok: &Tok) -> String {
    use Tok::*;
    let s = match tok {
        // keyword: <kw>
        Active => "keyword: active",
        Atomic => "keyword: atomic",
        Break => "keyword: break",
        CCode(_) => "keyword: c_code",
        CDecl(_) => "keyword: c_decl",
        CExpr(_) => "keyword: c_expr",
        CState => "keyword: c_state",
        CTrack => "keyword: c_track",
        Claim => "keyword: never",
        DStep => "keyword: d_step",
        DProctype => "keyword: d_proctype",
        Do => "keyword: do",
        Else => "keyword: else",
        Fi => "keyword: fi",
        Goto => "keyword: goto",
        Hidden => "keyword: hidden",
        If => "keyword: if",
        In => "keyword: in",
        Init => "keyword: init",
        Inline => "keyword: inline",
        IsLocal => "keyword: local",
        Od => "keyword: od",
        Of => "keyword: of",
        Priority => "keyword: priority",
        Proctype => "keyword: proctype",
        Provided => "keyword: provided",
        Show => "keyword: show",
        Timeout => "keyword: timeout",
        Trace => "keyword: trace",
        Typedef => "keyword: typedef",
        Unless => "keyword: unless",
        Xu(_) => "keyword: x[rs]",
        // operator: <op>
        And => "operator: &&",
        Asgn => "operator: =",
        Decr => "operator: --",
        Eq => "operator: ==",
        Ge => "operator: >=",
        Gt => "operator: >",
        Incr => "operator: ++",
        Le => "operator: <=",
        Lshift => "operator: <<",
        Lt => "operator: <",
        Ne => "operator: !=",
        Or => "operator: ||",
        OSnd => "operator: !!",
        Rcv => "operator: ?",
        RRcv => "operator: ??",
        Rshift => "operator: >>",
        Run => "operator: run",
        Snd => "operator: !",
        // function-name: <fn>
        Assert => "function-name: assert",
        Empty => "function-name: empty",
        Enabled => "function-name: enabled",
        Eval => "function-name: eval",
        Full => "function-name: full",
        GetP => "function-name: get_priority",
        Len => "function-name: len",
        Nempty => "function-name: nempty",
        Nfull => "function-name: nfull",
        Nonprogress => "function-name: np_",
        PcVal => "function-name: pc_value",
        Print => "function-name: printf",
        Printm => "function-name: printm",
        SetP => "function-name: set_priority",
        // punctuation / literals with explicit cases
        Sep => "token: ::",
        Semi => ";",
        Arrow => "->",
        Const(_) => "a constant",
        Type(_) => "data typename",
        Name(_) => "an identifier",
        Str(_) => "a string",
        // The temporal operators (`main.c:1488-1494`, inside the `#if 1`). C spells
        // them bare, with no `operator: `/`keyword: ` prefix. `->` is `IMPLIES` in
        // ltl_mode and `ARROW` elsewhere; both explain to `->`. RELEASE has NO case in
        // C's switch, so it falls through to the `default` arm and prints its raw bison
        // token number ([`spin_ast::LtlBin::token`] = 336) — reproduced here rather than
        // given a name, because the oracle really does print `saw '336'`.
        Next => "X",
        Always => "[]",
        Eventually => "<>",
        Implies => "->",
        Equiv => "<->",
        Until => "U",
        WeakUntil => "W",
        Release => return spin_ast::LtlBin::Release.token().to_string(),
        // default arm: a single-char token renders as `'<c>' = <n>`.
        Char(c) => return explain_char(*c),
        // Anything else (DotDot, Preproc, Eof, Return, Select, For, Notrace) is not a
        // `non_fatal` lookahead in the ported diagnostics; fall back to the numeric
        // default C would print for an out-of-range token number.
        _ => "",
    };
    s.to_string()
}

/// C's `explain` `default` arm for a single character: escape codes for the control
/// chars, `@` verbatim, otherwise `'<c>' = <n>` for `0 < n < 256`.
fn explain_char(c: char) -> String {
    match c {
        '\u{8}' => "\\b".to_string(),
        '\t' => "\\t".to_string(),
        '\u{c}' => "\\f".to_string(),
        '\n' => "\\n".to_string(),
        '\r' => "\\r".to_string(),
        '@' => "@".to_string(),
        _ => {
            let n = c as u32;
            if n > 0 && n < 256 {
                format!("'{c}' = {n}")
            } else {
                n.to_string()
            }
        }
    }
}

/// C's `side_scan` (spinlex.c:1013): `pat` occurs in `t` not immediately preceded by
/// a `"` or `'` (so it is not inside a string/char literal). `t` has already had its
/// leading spaces skipped, so a match at index 0 has a (skipped) space before it.
fn side_scan(t: &str, pat: &str) -> bool {
    let b = t.as_bytes();
    let mut from = 0;
    while let Some(rel) = t[from..].find(pat) {
        let i = from + rel;
        let before = if i == 0 { b' ' } else { b[i - 1] };
        if before != b'"' && before != b'\'' {
            return true;
        }
        from = i + 1;
    }
    false
}

/// C's `no_side_effects` (spinlex.c:1026): does a `c_expr` body contain a side effect
/// — a function call, `;`, `++`, `--`, or a plain assignment `=`? Best-effort exactly
/// as C (its own comment notes hidden side effects in fct calls can still slip
/// through). Operates on the raw body text `spin_lexer` captured for the fragment.
pub(crate) fn c_expr_has_side_effects(body: &str) -> bool {
    let t = body.trim_start_matches(' '); // C: `while (t && *t == ' ') t++;`
    let b = t.as_bytes();
    // A function call: the first `(` is preceded by an alnum and the body does not
    // start with the whitelisted `spin_mutex_free(`.
    if let Some(z) = t.find('(') {
        if z > 0 && b[z - 1].is_ascii_alphanumeric() && !t.starts_with("spin_mutex_free(") {
            return true;
        }
    }
    if side_scan(t, ";") || side_scan(t, "++") || side_scan(t, "--") {
        return true;
    }
    // A plain assignment `=`: not part of `!= >= <= ==` and not inside a string/char.
    let mut i = 0;
    while let Some(rel) = t[i..].find('=') {
        let j = i + rel;
        let before = if j == 0 { b' ' } else { b[j - 1] };
        if matches!(before, b'!' | b'>' | b'<' | b'"' | b'\'') {
            i = j + 2; // `!=`/`>=`/`<=` or a quoted `=`: skip past it
            continue;
        }
        // C: `t++; if (*t != '=') goto bad; t++;` — a lone `=` (not `==`) is an assign.
        if t.as_bytes().get(j + 1) != Some(&b'=') {
            return true;
        }
        i = j + 2; // `==`: skip both
    }
    false
}

/// The suffix C's `non_fatal` appends: a `yychar` part (` statement separator` for
/// SEMI, `\tsaw '<explain(yychar)>'` otherwise, nothing for `Eof`/`yychar <= 0`) and
/// a `yytext` part (` near '<text>'` when the token text is longer than one char).
///
/// C's `yychar` is the parser LOOKAHEAD (a [`Tok`]); `yytext` is the RAW source spelling
/// the LEXER last scanned (C's `yytext` buffer, carried on [`spin_lexer::Token::text`]).
/// When a statement separator sits between the reduced construct and the next statement,
/// `yychar` is the SEMI but `yytext` comes from the token AFTER it (the lexer read ahead
/// to reduce) — so callers pass the lookahead token and the raw `yytext` separately. Using
/// the raw spelling (not a [`Tok`] re-render) keeps a keyword-CONST's word form, e.g. a
/// following `skip`/`true`/`false` prints ` near 'skip'`, not the folded `1`/`0`.
pub(crate) fn nn_suffix(yychar: &Tok, yytext: &str) -> String {
    let mut s = String::new();
    match yychar {
        Tok::Eof => {}
        Tok::Semi => s.push_str(" statement separator"),
        _ => {
            s.push_str("\tsaw '");
            s.push_str(&explain(yychar));
            s.push('\'');
        }
    }
    if yytext.chars().count() > 1 {
        s.push_str(" near '");
        s.push_str(yytext);
        s.push('\'');
    }
    s
}
