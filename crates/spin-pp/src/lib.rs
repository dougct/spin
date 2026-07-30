//! ProMeLa pretty-printer (`spin -pp`) — a port of `reprosrc.c`'s
//! `pretty_print`/`blip`/`purge`.
//!
//! `-pp` is a **token-level reformatter**, not an AST walk (see
//! `plans/archive/spin-rust-migration.md` Phase 6): it re-lexes the source in `pp_mode`
//! (so `#` directives are preserved, not preprocessed) and re-emits text using
//! token-adjacency spacing rules and a 3-space indent. It therefore uses only the
//! [`spin_lexer`], not the parser or symbol table. Validated byte-for-byte
//! against the oracle over the corpus (`tests/corpus_pp.rs`).

use spin_lexer::{Lexer, Tok};
use spin_lexer::{BIT, BYTE, CHAN, INT, MTYPE, SHORT, UNSIGNED, XR, XS};

/// yacc token ids that `blip` has no spelling case for, so the oracle prints
/// `<id?>` (`Src/y.tab.h:33,36`). A non-expanding `select(i:a..b)` and a bare
/// `1 .. 2` both reach `blip`'s default arm and print these.
const C_SELECT_TOKEN_ID: i32 = 289;
const C_DOTDOT_TOKEN_ID: i32 = 292;

/// Reformat ProMeLa source the way `spin -pp` does. Lexer errors are emitted as
/// part of the returned oracle text (the C path prints them to stdout/stderr), so
/// there is no error case to surface to the caller.
pub fn pretty_print(src: &str) -> String {
    pretty_print_status(src).0
}

/// As [`pretty_print`], but also reports whether a lex error fired. C's
/// `pretty_print()` ends in `alldone(0)`, but a fatal during lexing routes through
/// `fatal()`→`alldone(1)`; the drop-in `spin -pp` uses this flag for its exit code.
pub fn pretty_print_status(src: &str) -> (String, bool) {
    let mut pp = Pp::default();
    let out = pp.run(src);
    (out, pp.had_error)
}

#[derive(Default)]
struct Pp {
    out: String,
    buf: String,
    indent: i32,
    /// `in_decl` (reprosrc.c): raised inside `(...)` and after `chan`, so a
    /// `TYPE` token there does not start a new line. Reset by `purge`.
    in_decl: i32,
    /// A lex error fired (C's `fatal`), so the caller should exit non-zero.
    had_error: bool,
}

impl Pp {
    fn run(&mut self, src: &str) -> String {
        let mut lx = Lexer::new(src);
        lx.pp_mode = true;
        let mut last = Tok::Eof;
        loop {
            // On a lex error the oracle prints the partial output already flushed,
            // then `spin: nofilename:<line>, Error: <msg>` (stdout+stderr merged).
            let (t, _) = match lx.pull() {
                Ok(x) => x,
                Err(msg) => {
                    self.out
                        .push_str(&format!("spin: nofilename:{}, Error: {msg}\n", lx.line()));
                    self.had_error = true;
                    return std::mem::take(&mut self.out);
                }
            };
            let c = t.tok;
            if c == Tok::Eof {
                break;
            }

            // `if`/`do` optimistically raise indent (below); if the very next
            // token is not `::` (an option separator), this was a c_code-style
            // guard with no options, so undo the raise (mirrors reprosrc.c:322).
            // A `#` line does not reset `last` (the Preproc branch `continue`s
            // without updating it), so the rollback still sees the pre-`#`
            // `if`/`do`.
            if (last == Tok::If || last == Tok::Do) && c != Tok::Sep {
                self.indent -= 1;
            }

            // tokens that always begin a fresh line (reprosrc.c:325-330)
            if matches!(
                c,
                Tok::CDecl(_) | Tok::CState | Tok::CTrack | Tok::Sep | Tok::Do | Tok::If
            ) || (matches!(c, Tok::Type(_)) && self.in_decl == 0)
            {
                self.purge();
            }

            // `{` begins a line unless it follows a construct that keeps it
            // inline (reprosrc.c:332-337)
            if c == Tok::Char('{')
                && !matches!(
                    last,
                    Tok::Of
                        | Tok::In
                        | Tok::Atomic
                        | Tok::DStep
                        | Tok::CCode(_)
                        | Tok::CDecl(_)
                        | Tok::CExpr(_)
                )
            {
                self.purge();
            }

            // `#` directive line: flush, print verbatim at column 0, continue
            // (reprosrc.c:339-348)
            if let Tok::Preproc(s) = &c {
                let oi = self.indent;
                self.purge();
                self.buf.push_str(s);
                self.indent = 0;
                self.purge();
                self.indent = oi;
                // Do NOT set `last = c` here (mirrors reprosrc.c:347's `continue`,
                // which bypasses `lastc = c`): the first real token after the `#`
                // line(s) must still see the pre-`#` `if`/`do` for the rollback
                // (B1).
                continue;
            }

            // inter-token spacing (reprosrc.c:350-368)
            if !self.buf.is_empty() && space_between(&last, &c) {
                self.buf.push(' ');
            }

            // close a block: flush the line, then outdent (reprosrc.c:370-373)
            if matches!(c, Tok::Char('}') | Tok::Od | Tok::Fi) {
                self.purge();
                self.indent -= 1;
            }

            self.blip(&c); // emit the token's text (reprosrc.c:374)

            // open a block: flush, then indent (reprosrc.c:376-379)
            if matches!(c, Tok::Char('{') | Tok::Do | Tok::If) {
                self.purge();
                self.indent += 1;
            }

            // end-of-line tokens: flush the line (reprosrc.c:381-384)
            if matches!(c, Tok::Char('}') | Tok::Break | Tok::Semi | Tok::Else)
                || (c == Tok::Char(':') && matches!(last, Tok::Name(_)))
            {
                self.purge();
            }
            last = c;
        }
        self.purge();
        std::mem::take(&mut self.out)
    }

    /// Emit `n` indent levels (3 spaces each) — `doindent`.
    fn indent_n(&mut self, n: i32) {
        for _ in 0..n {
            self.out.push_str("   ");
        }
    }

    /// Flush the current line buffer (`purge`): indent (labels stay at column 0,
    /// `::` option lines outdent by one), print, and reset `in_decl`.
    fn purge(&mut self) {
        if self.buf.is_empty() {
            return;
        }
        if !self.buf.ends_with(':') {
            // `::` option lines outdent by one. C `purge` does
            // `indent--; doindent(); indent++` — net-zero to `indent` — so compute
            // the effective level instead of mutating `self.indent` (S1; the C
            // net-zero equivalence: do not "simplify" this back to a mutation).
            let n = if self.buf.starts_with("::") {
                self.indent - 1
            } else {
                self.indent
            };
            self.indent_n(n);
        }
        let line = std::mem::take(&mut self.buf);
        self.out.push_str(&line);
        self.out.push('\n');
        self.in_decl = 0;
    }

    /// Append a token's text (`blip`), applying its `in_decl` side effects.
    fn blip(&mut self, t: &Tok) {
        match t {
            Tok::Char('(') => self.in_decl += 1,
            Tok::Char(')') => self.in_decl -= 1,
            Tok::Type(c) if *c == CHAN => self.in_decl += 1,
            _ => {}
        }
        self.buf.push_str(&tok_text(t));
    }
}

/// True when a space should separate `last` and `c` — the `pretty_print`
/// adjacency rules (`reprosrc.c:350-368`); the empty-buffer guard is applied by
/// the caller. `Snd`/`Rcv` are C's `SND`/`RCV` (so `Snd` covers both send `!` and
/// boolean `!`, `Rcv` both receive `?` and the conditional `?`). C's raw
/// `'!'`/`'#'`/`'?'` clauses are intentionally absent here: the lexer never emits
/// those bare chars to the formatter (see the module-level scope notes).
fn space_between(last: &Tok, c: &Tok) -> bool {
    use Tok::*;
    // no space *before* these
    if matches!(
        c,
        Char(':') | Semi | Char(',') | Char('(') | Arrow | Snd | Rcv | OSnd | RRcv
    ) {
        return false;
    }
    // no space *after* these
    if matches!(last, Arrow | Snd | Rcv | OSnd | RRcv) {
        return false;
    }
    if matches!(c, Char('.')) || matches!(last, Char('.')) {
        return false;
    }
    if matches!(c, Char('@')) || matches!(last, Char('@')) {
        return false;
    }
    if *c == Char(']') && *last == Char('[') {
        return false;
    }
    if *c == Gt && *last == Lt {
        return false;
    }
    if *last == Char('(') && *c == Char(')') {
        return false;
    }
    if *last == Char('/') && *c == Char('/') {
        return false;
    }
    if matches!(c, Do | Od | If | Fi | Sep) {
        return false;
    }
    true
}

/// A token's emitted text (`blip`'s `mtxt`).
fn tok_text(t: &Tok) -> String {
    use Tok::*;
    let s: &str = match t {
        Char(c) => return c.to_string(),
        Const(v) => return v.to_string(),
        Name(n) | Preproc(n) => return n.clone(),
        Str(n) => return format!("\"{n}\""),
        Type(c) => match *c {
            BIT => "bit",
            BYTE => "byte",
            CHAN => "chan",
            INT => "int",
            MTYPE => "mtype",
            SHORT => "short",
            UNSIGNED => "unsigned",
            _ => "<unknown type>",
        },
        Xu(c) => {
            if *c == XR {
                "xr"
            } else if *c == XS {
                "xs"
            } else {
                "<?>"
            }
        }
        Active => "active",
        Assert => "assert",
        Atomic => "atomic",
        Break => "break",
        CCode(_) => "c_code",
        CDecl(_) => "c_decl",
        CExpr(_) => "c_expr",
        CState => "c_state",
        CTrack => "c_track",
        Claim => "never",
        DProctype => "d_proctype",
        DStep => "d_step",
        Do => "do",
        Else => "else",
        Empty => "empty",
        Enabled => "enabled",
        Eval => "eval",
        Fi => "fi",
        For => "for",
        Full => "full",
        GetP => "get_priority",
        Goto => "goto",
        Hidden => "hidden",
        If => "if",
        In => "in",
        Init => "init",
        Inline => "inline",
        IsLocal => "local",
        Len => "len",
        Ltl => "ltl",
        Nempty => "nempty",
        Nfull => "nfull",
        Nonprogress => "np_",
        Od => "od",
        Of => "of",
        PcVal => "pc_value",
        Print => "printf",
        Printm => "printm",
        Priority => "priority",
        Proctype => "proctype",
        Provided => "provided",
        Return => "return",
        Run => "run",
        SetP => "set_priority",
        Show => "show",
        Timeout => "(timeout)",
        // C maps both trace/notrace to the single TRACE token -> "trace"
        // (reprosrc.c:278, case TRACE); do not "fix" this to print "notrace".
        Trace | Notrace => "trace",
        Typedef => "typedef",
        Unless => "unless",
        // operators
        Asgn => "=",
        Arrow => "->",
        Sep => "::",
        // `blip` has no case for these, so the oracle prints `<token-id?>` (the
        // yacc token id). `select` reaches here only when not expanded.
        DotDot => return format!("<{C_DOTDOT_TOKEN_ID}?>"),
        Select => return format!("<{C_SELECT_TOKEN_ID}?>"),
        Incr => "++",
        Decr => "--",
        Eq => "==",
        Ne => "!=",
        Gt => ">",
        Lt => "<",
        Ge => ">=",
        Le => "<=",
        Lshift => "<<",
        Rshift => ">>",
        And => "&&",
        Or => "||",
        Snd => "!",
        OSnd => "!!",
        Rcv => "?",
        RRcv => "??",
        Semi => ";",
        // LTL operator spellings (only reachable if ltl_mode were on; pp keeps it
        // off, so an ltl body lexes as ordinary tokens — mapped here for safety)
        Always => "[]",
        Eventually => "<>",
        Until => "U",
        WeakUntil => "W",
        Release => "V",
        Next => "X",
        Implies => "->",
        Equiv => "<->",
        Eof => "",
    };
    s.to_string()
}

#[cfg(test)]
mod tests {
    use super::pretty_print;

    #[test]
    fn hello() {
        let src = "init {\n\tprintf(\"passed first test!\\n\")\n}\n";
        assert_eq!(
            pretty_print(src),
            "init\n{\n   printf( \"passed first test!\\n\" ) \n}\n"
        );
    }

    #[test]
    fn timeout_wraps_after_preproc_line() {
        // A `#` line between `(` and `timeout` must not suppress the
        // `timeout` -> `( timeout )` rewrite (lexer B1). Byte-for-byte oracle
        // capture of `spin -pp` on this input.
        let src = "init { (\n#define X 1\ntimeout ) }\n";
        assert_eq!(
            pretty_print(src),
            "init\n{\n   (\n#define X 1\n   ( (timeout) ) ) \n}\n"
        );
    }

    #[test]
    fn proctype_if_with_indent_and_spacing() {
        let src = "byte x = 1;\nproctype P(byte a) {\n  if\n  :: x > 0 -> x++\n  :: else -> x = 0\n  fi\n}\ninit { run P(2) }\n";
        let expected = "\
byte x = 1;
proctype P( byte a )
{
   if
   :: x > 0->x ++
   :: else
      ->x = 0
   fi 
}
init
{
   run P( 2 ) 
}
";
        assert_eq!(pretty_print(src), expected);
    }

    #[test]
    fn preproc_lines_and_char_consts_preserved() {
        // `#` lines kept verbatim at column 0; char consts become their code.
        let src = "#define N 3\nbyte c = 'a';\n";
        assert_eq!(pretty_print(src), "#define N 3\nbyte c = 97;\n");
    }

    #[test]
    fn timeout_is_parenthesised() {
        // a bare `timeout` is rewritten to `( (timeout) )` (no space after `::`);
        // exact oracle bytes (note the trailing space after `od`).
        let src = "init { do\n:: timeout -> break\nod }\n";
        assert_eq!(
            pretty_print(src),
            "init\n{\n   do\n   ::( (timeout) )->break\n   od \n}\n"
        );
    }

    #[test]
    fn preproc_after_if_rolls_back_indent() {
        // B1: a `#` line between `if` and the next non-`::` token must not reset
        // `last`, so the c_code-style rollback still fires and `x = 1` lands at
        // column 0 (exact oracle bytes; note the trailing space after `fi`).
        let src = "init {\n  if\n#define X 1\n  x = 1\n  fi\n}\n";
        assert_eq!(
            pretty_print(src),
            "init\n{\n   if\n#define X 1\nx = 1\nfi \n}\n"
        );
    }

    #[test]
    fn unterminated_string_error_matches_non_fatal() {
        // C `lex()` fatals `string not terminated` (spinlex.c:1550); `non_fatal`
        // appends ` near '<yytext>'` when strlen>1, where yytext is `"` + body.
        // Exact `spin -pp` oracle bytes (the streamed prefix comes first).
        assert_eq!(
            pretty_print("printf(\"oops\n"),
            "spin: nofilename:1, Error: string not terminated near '\"oops'\n"
        );
        // Empty body: yytext is just `"` (len 1), so no ` near` clause.
        assert_eq!(
            pretty_print("byte x;printf(\"\n"),
            "byte x;\nspin: nofilename:1, Error: string not terminated\n"
        );
    }

    #[test]
    fn unterminated_ltl_string_error_is_distinct() {
        // A top-level `$...` (ltl string) uses C's distinct message
        // `ltl definition not terminated` (spinlex.c:1556); yytext still starts with
        // `"` (getword('\"', notdollar)). Regression for the E5-pp review finding that
        // routed `$` through the plain-string message.
        assert_eq!(
            pretty_print("init { x = $ y }\n"),
            "init\n{\nspin: nofilename:1, Error: ltl definition not terminated near '\" y }'\n"
        );
    }

    #[test]
    fn preproc_after_if_then_sep_no_rollback() {
        // Guard against over-correcting: when the token after the `#` line IS
        // `::`, the rollback must not fire (exact oracle bytes).
        let src = "init {\n  if\n#define X 1\n  :: x = 1\n  fi\n}\n";
        assert_eq!(
            pretty_print(src),
            "init\n{\n   if\n#define X 1\n:: x = 1\nfi \n}\n"
        );
    }
}
