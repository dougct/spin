//! Statement & sequence parsing — `spin.y`'s `stmnt`/`Stmnt`/`Special` and
//! `sequence`/`step`/`body`. This batch handles linear statements; control flow
//! is the next batch.
//!
//! Sequences here use *explicit* separators (`;` or `->`); automatic semicolon
//! insertion (a lexer/parser-state feedback, needed to parse real source) is
//! wired in a later batch — until then unit tests separate steps explicitly.

use spin_ast::{Expr, Sequence, Step, Stmt, VarRef};
use spin_lexer::Tok;

use crate::Parser;

/// Parse a single statement from source text.
pub fn parse_stmt(src: &str) -> Result<Stmt, String> {
    let toks = spin_lexer::lex(src)?;
    let mut p = Parser::new(toks);
    let s = p.stmt()?;
    p.expect_eof()?;
    Ok(s)
}

/// Parse a `{ ... }` body (a brace-delimited sequence) from source text.
pub fn parse_body(src: &str) -> Result<Sequence, String> {
    let toks = spin_lexer::lex(src)?;
    let mut p = Parser::new(toks);
    let seq = p.body()?;
    p.expect_eof()?;
    Ok(seq)
}

impl Parser {
    /// `body : '{' sequence OS '}'`.
    pub(crate) fn body(&mut self) -> Result<Sequence, String> {
        self.expect_char('{')?;
        let seq = self.sequence()?;
        self.expect_char('}')?;
        Ok(seq)
    }

    /// `sequence : step (MS step)*` with an optional trailing separator (`OS`).
    /// `MS`/`OS` are `;` or `->`.
    pub(crate) fn sequence(&mut self) -> Result<Sequence, String> {
        let mut steps = Vec::new();
        loop {
            // allow leading/closing separators and stop at the block end
            if matches!(self.peek(), Tok::Char('}') | Tok::Eof) {
                break;
            }
            steps.push(self.step()?);
            // consume separators (one or more `;`/`->`)
            if matches!(self.peek(), Tok::Semi | Tok::Arrow) {
                while matches!(self.peek(), Tok::Semi | Tok::Arrow) {
                    self.bump();
                }
            } else {
                break;
            }
        }
        Ok(Sequence(steps))
    }

    /// `step : one_decl | stmnt` (xr/xs claims and `unless` are a later batch).
    fn step(&mut self) -> Result<Step, String> {
        if self.starts_decl() {
            Ok(Step::Decl(self.one_decl()?))
        } else {
            Ok(Step::Stmt(self.stmt()?))
        }
    }

    /// A declaration begins with a visibility keyword or a `TYPE` token.
    fn starts_decl(&self) -> bool {
        matches!(
            self.peek(),
            Tok::Hidden | Tok::Show | Tok::IsLocal | Tok::Type(_)
        )
    }

    /// `stmnt` — dispatch on the leading token.
    pub(crate) fn stmt(&mut self) -> Result<Stmt, String> {
        // label : NAME ':' [stmt]
        if matches!(self.peek(), Tok::Name(_)) && *self.peek_at(1) == Tok::Char(':') {
            let name = self.name()?;
            self.bump(); // ':'
                         // a bare `label:` is allowed (guards skip); else a statement follows
            let body = if matches!(
                self.peek(),
                Tok::Char('}') | Tok::Semi | Tok::Arrow | Tok::Eof
            ) {
                None
            } else {
                Some(Box::new(self.stmt()?))
            };
            return Ok(Stmt::Label(name, body));
        }

        match self.peek().clone() {
            Tok::Assert => {
                self.bump();
                Ok(Stmt::Assert(Box::new(self.expr(0)?)))
            }
            Tok::Print => self.print_stmt(),
            Tok::Printm => {
                self.bump();
                self.expect_char('(')?;
                let e = self.expr(0)?;
                self.expect_char(')')?;
                Ok(Stmt::Printm(Box::new(e)))
            }
            Tok::SetP => {
                self.bump();
                self.expect_char('(')?;
                let pid = self.expr(0)?;
                self.expect_char(',')?;
                let val = self.expr(0)?;
                self.expect_char(')')?;
                Ok(Stmt::SetPriority(Box::new(pid), Box::new(val)))
            }
            Tok::Else => {
                self.bump();
                Ok(Stmt::Else)
            }
            Tok::Break => {
                self.bump();
                Ok(Stmt::Break)
            }
            Tok::Goto => {
                self.bump();
                Ok(Stmt::Goto(self.name()?))
            }
            Tok::Name(_) => self.varref_led_stmt(),
            // run / constants / probes / (expr) / !expr ... used as a guard
            _ => Ok(Stmt::Expr(Box::new(self.expr(0)?))),
        }
    }

    /// `PRINT l_par STRING prargs r_par` — `printf("fmt", args)`.
    fn print_stmt(&mut self) -> Result<Stmt, String> {
        self.bump(); // printf
        self.expect_char('(')?;
        let fmt = match self.bump() {
            Tok::Str(s) => s,
            other => return Err(format!("expected a format string, found {other:?}")),
        };
        let mut args = Vec::new();
        while *self.peek() == Tok::Char(',') {
            self.bump();
            args.push(self.expr(0)?);
        }
        self.expect_char(')')?;
        Ok(Stmt::Print { fmt, args })
    }

    /// A statement that begins with a `varref`: assignment, incr/decr, send,
    /// receive, or (falling through) a guard expression.
    fn varref_led_stmt(&mut self) -> Result<Stmt, String> {
        let vr = self.cmpnd()?;
        match self.peek().clone() {
            Tok::Asgn => {
                self.bump();
                Ok(Stmt::Assign(vr, Box::new(self.expr(0)?)))
            }
            Tok::Incr => {
                self.bump();
                Ok(Stmt::Incr(vr))
            }
            Tok::Decr => {
                self.bump();
                Ok(Stmt::Decr(vr))
            }
            Tok::Snd => self.send_stmt(vr, false),
            Tok::OSnd => self.send_stmt(vr, true),
            Tok::Rcv => self.recv_stmt(vr, false),
            Tok::RRcv => self.recv_stmt(vr, true),
            // otherwise it is the start of a guard expression
            _ => {
                let e = self.led_loop(Expr::Var(vr), 0)?;
                Ok(Stmt::Expr(Box::new(e)))
            }
        }
    }

    /// `varref (SND|O_SND) margs` — send statement.
    fn send_stmt(&mut self, chan: VarRef, sorted: bool) -> Result<Stmt, String> {
        self.bump(); // ! or !!
        let mut args = vec![self.expr(0)?];
        while *self.peek() == Tok::Char(',') {
            self.bump();
            args.push(self.expr(0)?);
        }
        Ok(Stmt::Send { chan, args, sorted })
    }

    /// `varref (RCV|R_RCV) [ '<' ] rargs [ '>' ]` — receive statement. The
    /// `ch?[..]` bracketed form is a *poll expression* handled in `varref_led`'s
    /// fallthrough (it is parsed as a guard), not here.
    fn recv_stmt(&mut self, chan: VarRef, random: bool) -> Result<Stmt, String> {
        // a bracketed `?[` is the poll *expression* — treat the whole thing as a
        // guard rather than a receive statement.
        if *self.peek_at(1) == Tok::Char('[') {
            let e = self.expr_from_varref(chan)?;
            return Ok(Stmt::Expr(Box::new(e)));
        }
        self.bump(); // ? or ??
        let poll = *self.peek() == Tok::Lt; // ch?<rargs> non-destructive poll
        if poll {
            self.bump();
        }
        let args = self.recv_args()?;
        if poll && *self.peek() == Tok::Gt {
            self.bump();
        }
        Ok(Stmt::Recv {
            chan,
            args,
            random,
            poll,
        })
    }
}

impl Parser {
    /// Resume expression parsing from an already-consumed `varref` that turned out
    /// to begin a receive-poll expression (`ch?[..]`).
    fn expr_from_varref(&mut self, chan: VarRef) -> Result<Expr, String> {
        let random = *self.peek() == Tok::RRcv;
        self.bump(); // ? or ??
        self.expect_char('[')?;
        let args = self.recv_args()?;
        self.expect_char(']')?;
        let poll = Expr::Recv { chan, args, random };
        self.led_loop(poll, 0)
    }
}
