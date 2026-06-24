//! ProMeLa pretty-printer (`spin -pp`) — a port of `reprosrc.c`'s
//! `pretty_print`/`blip`/`purge`.
//!
//! `-pp` is a **token-level reformatter**, not an AST walk (see
//! `plans/spin-rust-migration.md` Phase 6): it re-lexes the source in `pp_mode`
//! (so `#` directives are preserved, not preprocessed) and re-emits text using
//! token-adjacency spacing rules and a 3-space indent. It therefore uses only the
//! [`spin_lexer`], not the parser or symbol table. Validated byte-for-byte
//! against the oracle over the corpus (`tests/corpus_pp.rs`).

#![allow(dead_code)]

use spin_lexer::{Lexer, Tok};
use spin_lexer::{BIT, BYTE, CHAN, INT, MTYPE, SHORT, UNSIGNED, XR, XS};

/// Reformat ProMeLa source the way `spin -pp` does.
pub fn pretty_print(src: &str) -> Result<String, String> {
    Pp::default().run(src)
}

#[derive(Default)]
struct Pp {
    out: String,
    buf: String,
    indent: i32,
    /// `in_decl` (reprosrc.c): raised inside `(...)` and after `chan`, so a
    /// `TYPE` token there does not start a new line. Reset by `purge`.
    in_decl: i32,
}

impl Pp {
    fn run(&mut self, src: &str) -> Result<String, String> {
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
                    return Ok(std::mem::take(&mut self.out));
                }
            };
            let c = t.tok;
            if c == Tok::Eof {
                break;
            }

            // `if`/`do` raise indent below; a non-`::` token right after means a
            // c_code-style `if` with no options — undo the raise.
            if (last == Tok::If || last == Tok::Do) && c != Tok::Sep {
                self.indent -= 1;
            }

            // tokens that always begin a fresh line
            if matches!(
                c,
                Tok::CDecl | Tok::CState | Tok::CTrack | Tok::Sep | Tok::Do | Tok::If
            ) || (matches!(c, Tok::Type(_)) && self.in_decl == 0)
            {
                self.purge();
            }

            // `{` begins a line unless it follows a construct that keeps it inline
            if c == Tok::Char('{')
                && !matches!(
                    last,
                    Tok::Of
                        | Tok::In
                        | Tok::Atomic
                        | Tok::DStep
                        | Tok::CCode
                        | Tok::CDecl
                        | Tok::CExpr
                )
            {
                self.purge();
            }

            // `#` directive line: flush, print verbatim at column 0, continue
            if let Tok::Preproc(s) = &c {
                let oi = self.indent;
                self.purge();
                self.buf.push_str(s);
                self.indent = 0;
                self.purge();
                self.indent = oi;
                last = c;
                continue;
            }

            if !self.buf.is_empty() && space_between(&last, &c) {
                self.buf.push(' ');
            }

            if matches!(c, Tok::Char('}') | Tok::Od | Tok::Fi) {
                self.purge();
                self.indent -= 1;
            }

            self.blip(&c);

            if matches!(c, Tok::Char('{') | Tok::Do | Tok::If) {
                self.purge();
                self.indent += 1;
            }

            if matches!(c, Tok::Char('}') | Tok::Break | Tok::Semi | Tok::Else)
                || (c == Tok::Char(':') && matches!(last, Tok::Name(_)))
            {
                self.purge();
            }
            last = c;
        }
        self.purge();
        Ok(std::mem::take(&mut self.out))
    }

    /// 3 spaces per indent level (`doindent`).
    fn indent(&mut self) {
        for _ in 0..self.indent {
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
            if self.buf.starts_with("::") {
                self.indent -= 1;
                self.indent();
                self.indent += 1;
            } else {
                self.indent();
            }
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

/// True when a space should separate `last` and `c` (the `pretty_print`
/// adjacency rules; the empty-buffer guard is applied by the caller).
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
        CCode => "c_code",
        CDecl => "c_decl",
        CExpr => "c_expr",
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
        // C maps both trace/notrace to the TRACE token -> "trace".
        Trace | Notrace => "trace",
        Typedef => "typedef",
        Unless => "unless",
        // operators
        Asgn => "=",
        Arrow => "->",
        Sep => "::",
        // `blip` has no case for these, so the oracle prints `<token-number?>`
        // (the yacc token id). `select` reaches here only when not expanded.
        DotDot => "<292?>",
        Select => "<289?>",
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
            pretty_print(src).unwrap(),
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
            pretty_print(src).unwrap(),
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
        assert_eq!(pretty_print(src).unwrap(), expected);
    }

    #[test]
    fn preproc_lines_and_char_consts_preserved() {
        // `#` lines kept verbatim at column 0; char consts become their code.
        let src = "#define N 3\nbyte c = 'a';\n";
        assert_eq!(pretty_print(src).unwrap(), "#define N 3\nbyte c = 97;\n");
    }

    #[test]
    fn timeout_is_parenthesised() {
        // a bare `timeout` is rewritten to `( (timeout) )` (no space after `::`)
        let src = "init { do\n:: timeout -> break\nod }\n";
        assert!(pretty_print(src)
            .unwrap()
            .contains("::( (timeout) )->break"));
    }
}
