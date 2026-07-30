//! LTL lexer — a faithful port of `Src/tl_lex.c` (the `tl_lex`/`is_predicate`
//! scanner used by `spin -f`).
//!
//! Key subtlety ported from `is_predicate`: a parenthesised (or `{...}`)
//! expression is an *atomic predicate* unless it contains a temporal or
//! implication operator (`U V X <> <- -> []`) or an LTL keyword. So `(p && q)`
//! lexes as the single atom `"p && q"`, while `(p U q)` is a grouped subformula
//! (`(` becomes [`Tok::LParen`]). Boolean operators `&& || !` inside parens do
//! NOT break atom-ness — this matches the C exactly and is required for
//! byte-identical never-claim output.

/// LTL tokens. Mirrors the token enum in `tl.h`; the C end-of-formula marker
/// `;` is surfaced as [`Tok::Eof`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    True,
    False,
    Always,     // `[]` or `always`
    Eventually, // `<>` or `eventually`
    Until,      // `U` or `until`
    Release,    // `V`
    Next,       // `X` or `next`
    Not,        // `!` or `not`
    And,        // `&&` or `/\`
    Or,         // `||` or `\/`
    Implies,    // `->`
    Equiv,      // `<->`
    Cexpr,      // `c_expr`
    LParen,     // `(` used for grouping
    RParen,     // `)`
    /// An atomic predicate: a bare lowercase identifier, or the text inside a
    /// `(...)`/`{...}` that `is_predicate` accepts.
    Ident(String),
    /// An unrecognized character returned verbatim as a token, mirroring C's
    /// `tl_yylex` `default: Token(c)` (`tl_lex.c:237-239`): a char that is not a
    /// keyword/operator (`@`, `,`, `;`, a non-predicate `{`, …) becomes a token
    /// carrying its own code. The parser rejects it (`expected predicate` /
    /// `syntax error`), reporting `saw '<c>'` via [`super::tl::tl_explain`].
    Other(char),
    /// End of formula (the C lexer emits `;`).
    Eof,
}

/// A lexer error, carrying enough to reproduce C's `tl_non_fatal` banner
/// (`tl_main.c:254`). `saw` mirrors whether `tl_yylex` set `tl_yychar` before
/// erroring:
/// - `None`: the lexer left `tl_yychar` untouched (`unexpected '}'`,
///   `expected '<>' or '<->'`, …) so the caller uses the *previous* parser token.
/// - `Some(code)`: `tl_follow` set `tl_yychar = c` (the offending raw char, or the
///   `-1` EOF sentinel), overriding the previous token.
#[derive(Debug, Clone)]
pub(crate) struct LexErr {
    pub msg: String,
    pub saw: Option<i32>,
}

impl From<LexErr> for String {
    fn from(e: LexErr) -> String {
        e.msg
    }
}

/// Tokenise an LTL formula string. Errors carry the same intent as the C
/// `tl_yyerror` diagnostics (exact text parity is deferred to the CLI phase).
pub fn lex(input: &str) -> Result<Vec<Tok>, String> {
    let mut lx = Lexer::new(input);
    let mut out = Vec::new();
    loop {
        let t = lx.next_tok()?;
        let is_eof = t == Tok::Eof;
        out.push(t);
        if is_eof {
            return Ok(out);
        }
    }
}

/// The on-demand LTL scanner (`tl_lex.c`). Driven token-by-token by the parser
/// (`Tl::yylex`) so lexer and parser errors surface in the same char-stream order
/// as C's interleaved `tl_yylex`/`tl_parse`, and [`Lexer::cnt`] tracks C's global
/// `cnt` (the caret column in `tl_non_fatal`).
pub(crate) struct Lexer {
    chars: Vec<char>,
    pos: usize,
}

/// `isalnum_` from `spinlex.c`: alphanumeric or underscore.
fn isalnum_(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

impl Lexer {
    pub(crate) fn new(input: &str) -> Self {
        Lexer {
            chars: input.chars().collect(),
            pos: 0,
        }
    }

    /// C's `cnt` (`tl_main.c:27`): the current scan position, used as the caret
    /// column in the error banner. Because [`Self::getchar`] increments even at
    /// EOF (mirroring `tl_Getchar`), reading the end-of-formula token lands `cnt`
    /// at `hasuform + 1`, exactly as C does.
    pub(crate) fn cnt(&self) -> usize {
        self.pos
    }

    /// Consume and return the next char, or `None` at end of input. Mirrors C's
    /// `tl_Getchar` (`tl_main.c:32`), which increments `cnt` *even past the end*
    /// (`cnt++; return -1;`) — the extra increment is what puts the EOF caret at
    /// `hasuform + 1`.
    fn getchar(&mut self) -> Option<char> {
        let c = self.chars.get(self.pos).copied();
        self.pos += 1;
        c
    }

    /// C's `tl_UnGetchar` (`tl_main.c:84`): `if (cnt > 0) cnt--`.
    fn ungetchar(&mut self) {
        if self.pos > 0 {
            self.pos -= 1;
        }
    }

    /// Look ahead `off` chars from the current position without consuming.
    /// Returns `None` past the end (the C `tl_peek` sentinel `-1`).
    fn peek(&self, off: usize) -> Option<char> {
        self.chars.get(self.pos + off).copied()
    }

    pub(crate) fn next_tok(&mut self) -> Result<Tok, LexErr> {
        // Skip whitespace. C's `tl_lex` skips only ' ' (tl_lex.c:155), and
        // `tl_main`/`translate_f` pre-fold ONLY '\t' and '\n' to ' ' (tl_main.c:132-137)
        // — so the net skipped set is exactly {' ', '\t', '\n'}. Every other control
        // char ('\r', '\f', '\v', …) falls through to `default: Token(c)` below and is
        // rejected by the parser (`saw '<c>'`) — matching the oracle on CRLF-authored
        // `-F` files. (Rust's `is_ascii_whitespace()` also covers '\f'/'\r', which is
        // why it can NOT be used here.)
        let c = loop {
            match self.getchar() {
                None => return Ok(Tok::Eof),
                Some(' ') | Some('\t') | Some('\n') => continue,
                Some(c) => break c,
            }
        };

        // `(` or `{`: atomic predicate vs grouping, decided by is_predicate.
        if c == '(' || c == '{' {
            if self.is_predicate(c) {
                let text = self.read_upto_closing(c);
                return Ok(Tok::Ident(text));
            }
            // Not a predicate: `(` is a grouping token; a non-predicate `{` falls
            // through C's `tl_yylex` switch to `default: Token('{')` (`tl_lex.c:237`)
            // — returned verbatim so the parser rejects it (`saw '{'`).
            if c == '(' {
                return Ok(Tok::LParen);
            }
            return Ok(Tok::Other('{'));
        }

        if c == '}' {
            // `tl_lex.c:169`: `tl_yyerror("unexpected '}'")` — leaves tl_yychar
            // untouched, so the banner's "saw" (if any) is the previous parser token.
            return Err(LexErr {
                msg: "unexpected '}'".to_string(),
                saw: None,
            });
        }

        if c.is_ascii_lowercase() {
            let word = self.getword(c);
            return Ok(match word.as_str() {
                "true" => Tok::True,
                "false" => Tok::False,
                "always" => Tok::Always,
                "eventually" => Tok::Eventually,
                "until" => Tok::Until,
                "next" => Tok::Next,
                "c_expr" => Tok::Cexpr,
                "not" => Tok::Not,
                _ => Tok::Ident(word),
            });
        }

        // `<` → `<>` (EVENTUALLY) or `<->` (EQUIV). On failure C ungets the
        // offending char before erroring (`tl_lex.c:207-221`), so the caret lands
        // just past `<`/`<-`; neither error touches tl_yychar (`saw: None`).
        if c == '<' {
            match self.getchar() {
                Some('>') => return Ok(Tok::Eventually),
                Some('-') => match self.getchar() {
                    Some('>') => return Ok(Tok::Equiv),
                    _ => {
                        self.ungetchar();
                        return Err(LexErr {
                            msg: "expected '<->'".to_string(),
                            saw: None,
                        });
                    }
                },
                _ => {
                    self.ungetchar();
                    return Err(LexErr {
                        msg: "expected '<>' or '<->'".to_string(),
                        saw: None,
                    });
                }
            }
        }

        match c {
            '/' => self.follow('\\', Tok::And),
            '\\' => self.follow('/', Tok::Or),
            '&' => self.follow('&', Tok::And),
            '|' => self.follow('|', Tok::Or),
            '[' => self.follow(']', Tok::Always),
            '-' => self.follow('>', Tok::Implies),
            '!' => Ok(Tok::Not),
            'U' => Ok(Tok::Until),
            'V' => Ok(Tok::Release),
            'X' => Ok(Tok::Next),
            ')' => Ok(Tok::RParen),
            // C's `tl_yylex` `default: Token(c)` (`tl_lex.c:237-239`): an
            // unrecognized char becomes a token carrying its own code.
            other => Ok(Tok::Other(other)),
        }
    }

    /// Read a maximal `isalnum_` word starting with `first` (port of
    /// `tl_getword(first, isalnum_)`, `tl_lex.c:24`). C reads one char past the
    /// word (a non-`isalnum_` char *or* EOF) then unconditionally `tl_UnGetchar`s,
    /// leaving `cnt` at the word's end — so the final unget fires on both branches.
    fn getword(&mut self, first: char) -> String {
        let mut s = String::new();
        s.push(first);
        loop {
            match self.getchar() {
                Some(c) if isalnum_(c) => s.push(c),
                _ => break,
            }
        }
        self.ungetchar();
        s
    }

    /// Port of `tl_follow` (`tl_lex.c:41`): require the next char to be `tok`, else
    /// unget it and error, setting tl_yychar to the offending char (`saw`) — the
    /// EOF sentinel `-1` (from a past-the-end getchar) suppresses the banner suffix.
    fn follow(&mut self, tok: char, ifyes: Tok) -> Result<Tok, LexErr> {
        let c = self.getchar();
        if c == Some(tok) {
            return Ok(ifyes);
        }
        self.ungetchar();
        Err(LexErr {
            msg: format!("expected '{tok}'"),
            saw: Some(c.map(|ch| ch as i32).unwrap_or(-1)),
        })
    }

    /// Port of `is_predicate`: decide whether the bracketed region opened by `z`
    /// is an atomic predicate (true) or a grouped subformula (false). Pure
    /// lookahead — does not consume.
    fn is_predicate(&self, z: char) -> bool {
        let want = if z == '{' { '}' } else { ')' };
        let mut i = 0usize;
        let mut nesting = 0i32;
        let mut c_prev = z;
        let mut c = self.peek(i);
        i += 1;
        while let Some(ch) = c {
            if ch == want && nesting == 0 {
                break;
            }
            if ch.is_ascii_lowercase() || ch == '_' {
                // Read a word; if it's an LTL keyword, this is not a predicate.
                let mut word = String::new();
                word.push(ch);
                while let Some(n) = self.peek(i) {
                    if isalnum_(n) {
                        word.push(n);
                        i += 1;
                    } else {
                        break;
                    }
                }
                // Neutralise c so it can't match z/want below.
                c_prev = '\0';
                match word.as_str() {
                    "always" | "equivalent" | "eventually" | "until" | "next" | "c_expr" => {
                        return false;
                    }
                    _ => {}
                }
                c = self.peek(i);
                i += 1;
                continue;
            } else {
                let c_nxt = self.peek(i);
                let is_op = ((ch == 'U' || ch == 'V' || ch == 'X')
                    && !isalnum_(c_prev)
                    && c_nxt.map(|n| !isalnum_(n)).unwrap_or(true))
                    || (ch == '<' && c_nxt == Some('>'))
                    || (ch == '<' && c_nxt == Some('-'))
                    || (ch == '-' && c_nxt == Some('>'))
                    || (ch == '[' && c_nxt == Some(']'));
                if is_op {
                    return false;
                }
            }

            if ch == z {
                nesting += 1;
            }
            if ch == want {
                nesting -= 1;
            }
            c_prev = ch;
            c = self.peek(i);
            i += 1;
        }
        true
    }

    /// Port of `read_upto_closing`: consume chars up to (not including) the
    /// matching `want`, tracking nesting, and consume the closing `want`.
    fn read_upto_closing(&mut self, z: char) -> String {
        let want = if z == '{' { '}' } else { ')' };
        let mut s = String::new();
        let mut nesting = 0i32;
        loop {
            match self.getchar() {
                None => break,
                Some(c) => {
                    if c == want && nesting == 0 {
                        break; // consume closing and stop
                    }
                    s.push(c);
                    if c == z {
                        nesting += 1;
                    }
                    if c == want {
                        nesting -= 1;
                    }
                }
            }
        }
        s
    }
}

/// Port of `tl_main.c::tl_balanced`: a pre-parse check that parentheses balance,
/// with C's quote exception — a paren flanked by matching `"`/`'` on *both* sides
/// (`"("`, `')'`, …) is a literal inside a predicate, not a grouping paren, and is
/// skipped. Runs before lexing/parsing (as in C), so unbalanced formulas are
/// rejected the same way the oracle rejects them. The error *message text* is not
/// matched here (the oracle's `tl_spin: …^` banner is a CLI/Phase 9 concern).
pub fn balanced(uform: &str) -> Result<(), String> {
    let b = uform.as_bytes();
    let mut k: i32 = 0;
    for i in 0..b.len() {
        let c = b[i];
        if c != b'(' && c != b')' {
            continue;
        }
        // C reads `uform[i+1]` unconditionally; past the end it sees the NUL
        // terminator, so the quote exception simply never fires at the last char.
        if i > 0 {
            let prev = b[i - 1];
            let next = b.get(i + 1).copied().unwrap_or(0);
            if (prev == b'"' && next == b'"') || (prev == b'\'' && next == b'\'') {
                continue;
            }
        }
        k += if c == b'(' { 1 } else { -1 };
    }
    if k != 0 {
        Err("parentheses not balanced".into())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(s: &str) -> Tok {
        Tok::Ident(s.to_string())
    }

    #[test]
    fn balanced_accepts_balanced() {
        for f in ["p", "(p U q)", "[]<>(p && q)", "((a) || (b))", ""] {
            assert!(balanced(f).is_ok(), "should be balanced: {f:?}");
        }
    }

    #[test]
    fn balanced_rejects_unbalanced() {
        for f in ["(p", "p)", "((p)", "(p && q", "[]p)", "(((", ")"] {
            assert!(balanced(f).is_err(), "should be unbalanced: {f:?}");
        }
    }

    #[test]
    fn balanced_quote_exception() {
        // A paren flanked by matching quotes is literal predicate text and is
        // not counted (C `tl_balanced` quote exception).
        assert!(balanced("a\"(\"b").is_ok());
        assert!(balanced("a'('b").is_ok());
        assert!(balanced("a\")\"b").is_ok());
        // Mismatched/one-sided quotes do not trigger the exception.
        assert!(balanced("a\"(b").is_err());
    }

    #[test]
    fn tokenizes_until_and_globally() {
        let toks = lex("[]p U q").unwrap();
        assert_eq!(
            toks,
            vec![Tok::Always, id("p"), Tok::Until, id("q"), Tok::Eof]
        );
    }

    #[test]
    fn ascii_and_word_operators_agree() {
        assert_eq!(lex("p && q").unwrap(), lex("p /\\ q").unwrap());
        assert_eq!(lex("p || q").unwrap(), lex("p \\/ q").unwrap());
        assert_eq!(lex("[]p").unwrap(), lex("always p").unwrap());
        assert_eq!(lex("<>p").unwrap(), lex("eventually p").unwrap());
        assert_eq!(lex("p U q").unwrap(), lex("p until q").unwrap());
        assert_eq!(lex("X p").unwrap(), lex("next p").unwrap());
        assert_eq!(lex("!p").unwrap(), lex("not p").unwrap());
    }

    #[test]
    fn all_operators() {
        let toks = lex("<>p -> X q V r <-> s").unwrap();
        assert_eq!(
            toks,
            vec![
                Tok::Eventually,
                id("p"),
                Tok::Implies,
                Tok::Next,
                id("q"),
                Tok::Release,
                id("r"),
                Tok::Equiv,
                id("s"),
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn true_false_keywords() {
        assert_eq!(
            lex("true U false").unwrap(),
            vec![Tok::True, Tok::Until, Tok::False, Tok::Eof]
        );
    }

    #[test]
    fn paren_with_boolean_only_is_atom() {
        // `&& || !` inside parens do not break atom-ness (is_predicate).
        assert_eq!(lex("(p && q)").unwrap(), vec![id("p && q"), Tok::Eof]);
        assert_eq!(lex("(p && !q)").unwrap(), vec![id("p && !q"), Tok::Eof]);
        assert_eq!(lex("(q || r)").unwrap(), vec![id("q || r"), Tok::Eof]);
    }

    #[test]
    fn paren_with_temporal_op_is_group() {
        assert_eq!(
            lex("(p U q)").unwrap(),
            vec![
                Tok::LParen,
                id("p"),
                Tok::Until,
                id("q"),
                Tok::RParen,
                Tok::Eof
            ]
        );
        // Nested: outer has `->` so it's a group; `(p && !q)` is an atom.
        assert_eq!(
            lex("(p && !q) -> (p U (q || r))").unwrap(),
            vec![
                id("p && !q"),
                Tok::Implies,
                Tok::LParen,
                id("p"),
                Tok::Until,
                id("q || r"),
                Tok::RParen,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn single_paren_atom() {
        assert_eq!(lex("(p)").unwrap(), vec![id("p"), Tok::Eof]);
    }

    #[test]
    fn empty_is_just_eof() {
        assert_eq!(lex("").unwrap(), vec![Tok::Eof]);
        assert_eq!(lex("   ").unwrap(), vec![Tok::Eof]);
    }

    #[test]
    fn malformed_arrows_error() {
        assert!(lex("p - q").is_err()); // `-` not followed by `>`
        assert!(lex("p < q").is_err()); // `<` not `<>`/`<->`
    }
}
