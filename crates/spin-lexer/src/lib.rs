//! ProMeLa lexer — a port of the portable scanning core of `Src/spinlex.c`'s
//! `lex()`.
//!
//! # Scope (read this first)
//!
//! Spin's lexer is *mutually recursive* with the parser and symbol table. The
//! parts that depend on that coupling are intentionally **not** implemented here
//! and are deferred to later phases:
//!
//! * **Identifier classification.** `check_name` (`spinlex.c:1815`) turns a name
//!   into `NAME`/`UNAME`/`PNAME`/`INAME`, or an `mtype` value into `CONST`, using
//!   the symbol table built during parsing. This scanner emits every non-keyword
//!   identifier as [`Tok::Name`]; a later symbol-resolution pass refines it.
//! * **Automatic semicolon insertion.** `lex()` synthesises `SEMI` at some
//!   newlines based on parser state (`in_seq`/`last_token`/`par_cnt`). Newlines
//!   here only advance the line counter.
//! * **`inline` expansion** — parser/inline-state driven (the call-site body
//!   splice happens in Phase 4).
//! * **Embedded-C blocks** (`c_code`/`c_decl`/`c_expr`/`c_state`/`c_track`). For
//!   `c_code`/`c_decl`/`c_expr` the scanner raw-captures the `[prec]? { body }`
//!   right after the keyword (C's `prep_inline`, `spinlex.c:1183`) and carries it
//!   on the token ([`Tok::CCode`]`(`[`CBody`]`)` etc.), so the C body never reaches
//!   the Promela tokenizer. `c_state`/`c_track` are bare keywords (their arguments
//!   are ordinary string literals). The raw capture is skipped in `pp_mode` (the
//!   pretty-printer re-tokenizes the body the way C's `reprosrc` does).
//! * **Preprocessing.** Spin shells out to `cpp` (`gcc -E`) for `#define`/
//!   `#include`/`#if` (`main.c:606`). [`preprocess`] runs that exact command;
//!   this scanner then *skips* the residual `#` lines and honours `# <n> "file"`
//!   line markers in the cpp output.
//!
//! Implemented here as lexer-time rewrites (they are pure scanner behavior in
//! `spinlex.c`): `select (v : lo .. hi)` expansion, the `timeout`→`( timeout )`
//! rewrite (suppressed right after a `(`), the `'c'`→char-code rewrite, and
//! deferring an `ltl { ... }` block's body to the parser (`DEFER_LTL`).
//!
//! Because the oracle has no token dump, the lexer is validated *transitively*:
//! `preprocess` + [`lex`] over the whole corpus (see `tests/corpus_lex.rs`), and
//! end-to-end via the Phase-6 pretty-print differential. The unit tests here pin
//! each token class directly.

pub mod preprocess;
pub mod token;
pub use preprocess::{preprocess, preprocess_with};
pub use token::*;

/// Character class a [`Lexer::scan_field`] field must satisfy. `Alnum` is C's
/// `isalnum` (NOT `isalnum_`): the `select` *variable* deliberately rejects `_`,
/// matching `spinlex.c` (`select(a_b:..)` does not expand) — do not add `_`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ScanClass {
    /// Any character (used to skip fixed delimiters like `(` and `..`).
    Any,
    /// `isalnum` — ASCII letters/digits, excluding `_`.
    Alnum,
    /// ASCII digits only (the numeric range bounds).
    Digit,
}

/// Tokenise a ProMeLa fragment (non-LTL mode). Convenience wrapper over
/// [`Lexer`]; see the module docs for what is and isn't handled.
pub fn lex(input: &str) -> Result<Vec<Token>, String> {
    Lexer::new(input).run()
}

/// The scanner. `ltl_mode` and `in_for` mirror the C globals the parser flips;
/// they default off and can be set by an embedding parser later.
/// A saved outer input source, pushed when the lexer redirects into an inline body
/// (C's `Inliner[]`/`Inline_stub[]`/`Inlining` stack, spinlex.c:60-64). On the body's
/// EOF the top frame is popped and these fields are restored, resuming the outer source
/// at the call site with its line/file — exactly C's `getinline` body-end path
/// (spinlex.c:327-339). Kept as a stack of *saved* flat buffers so every existing
/// `chars`/`pos` access keeps operating on the live (top) source unchanged.
struct SavedSource {
    chars: Vec<char>,
    pos: usize,
    line: u32,
    file: Option<String>,
    inline_subst: Vec<(String, String)>,
    inline_name: String,
    redirect_until: usize,
}

pub struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: u32,
    file: Option<String>,
    /// Stack of saved outer sources (C's inline-body cursor stack). Empty on the main
    /// lexer until an inline call redirects into a body ([`Self::push_inline_source`]);
    /// popped on the body's EOF by [`Self::getchar`]. Nested calls stack in LIFO.
    sources: Vec<SavedSource>,
    /// `ltl_mode` (spinlex.c): intercept `[] <> -> <-> /\ \/` as LTL operators.
    pub ltl_mode: bool,
    /// `in_for` (spinlex.c): only then is the keyword `in` the `IN` token.
    pub in_for: bool,
    /// `pp_mode` (spinlex.c): for `spin -pp`, return `#` directive lines as a
    /// [`Tok::Preproc`] token (preserved verbatim) instead of skipping them.
    pub pp_mode: bool,
    /// The last token produced (for the `timeout`→`( timeout )` rewrite, which
    /// only fires when `timeout` is not already preceded by `(`).
    last_tok: Tok,
    /// Tokens queued ahead of the input (the `timeout` rewrite's `( .. )`).
    pending: std::collections::VecDeque<Token>,
    /// DEFER_LTL: `ltl {...}` blocks captured from their original positions, to be
    /// replayed (re-lexed) at end of input.
    deferred: String,
    /// True while replaying the deferred ltl blocks (so they are not re-deferred).
    replaying: bool,
    /// Brace depth inside an `inline` body (0 = not in one). C's `prep_inline`
    /// (spinlex.c:1183) raw-captures an inline body and STRIPS every cpp `# <n>
    /// "file"` line marker from it (spinlex.c:1274 `p--; do_directive`), so when the
    /// body is re-lexed at a call site the markers are gone and `lineno` counts the
    /// body's lines continuously — never resyncing across a `#if`-elided region. The
    /// port lexes each inline body once (structural expansion later), so it must
    /// likewise NOT resync on a marker while `inline_depth > 0`.
    inline_depth: u32,
    /// Set when the `inline` keyword has been seen; the next `{` opens the body.
    pending_inline: bool,
    /// The accumulated SIGNED distance `self.line` has been resynced across `#`-markers
    /// since the current inline body opened (reset to 0 at each body's `{`). Positive
    /// for a forward jump (`#if`-elided region), negative for a backward one (entering
    /// an `#include`d fragment that restarts at line 1). Applied by [`Self::cur_line`]
    /// to compact a body's token lines, matching C's marker strip.
    marker_jump: i64,
    /// The source file at the current inline body's opening `{` (its `#line …
    /// "Fname"`, spinlex.c:1239). C strips every marker inside the body, so a
    /// file-changing marker there (e.g. an `#include` inside an inline) is NOT seen
    /// at re-lex — the whole body keeps the inline's file. A token inside a body
    /// carries this, not the resynced `self.file` (see [`Self::cur_file`]).
    inline_file: Option<String>,
    /// Formal→actual-text substitution map for a call-site inline re-lex (C's
    /// `Inline_stub` `params`/`anms`, spinlex.c:1851). Set only on the dedicated
    /// lexer that re-parses one inline body ([`Self::set_inline_subst`]); empty on
    /// the main lexer, where the substitution path in [`Self::pull`] is inert.
    inline_subst: Vec<(String, String)>,
    /// The inline being re-lexed (C's `Inline_stub[Inlining]->nm->name`), for the
    /// `formal par of <name> …` fatals raised while substituting.
    inline_name: String,
    /// End char-index of the actual-arg text most recently spliced in for a formal
    /// (C's `ReDiRect` window). A NAME token starting *before* this bound lies inside
    /// a just-spliced actual and is NOT itself re-substituted (C's `!ReDiRect`
    /// guard); at/beyond it we are back in the body and formals substitute again.
    redirect_until: usize,
    /// Set while a port-only whole-input batch scan is running ([`Lexer::run`]), to mute
    /// the scan-time diagnostics C's `lex()` prints as a side effect (currently just the
    /// `strtol` out-of-range warning, spinlex.c:1583). See [`Lexer::run`].
    batch_scan: bool,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Lexer {
            chars: input.chars().collect(),
            pos: 0,
            line: 1,
            file: None,
            sources: Vec::new(),
            ltl_mode: false,
            in_for: false,
            pp_mode: false,
            last_tok: Tok::Eof,
            pending: std::collections::VecDeque::new(),
            deferred: String::new(),
            replaying: false,
            inline_depth: 0,
            pending_inline: false,
            marker_jump: 0,
            inline_file: None,
            inline_subst: Vec::new(),
            inline_name: String::new(),
            redirect_until: 0,
            batch_scan: false,
        }
    }

    /// Install the formal→actual-argument text map (and the inline's name) for a
    /// call-site inline re-lex (C's `pickup_inline`, spinlex.c:1076). On the dedicated
    /// body-reparse lexer, each formal NAME encountered in the body is then replaced by
    /// its actual text (see the substitution block in [`Self::pull`]).
    pub fn set_inline_subst(&mut self, name: String, subst: Vec<(String, String)>) {
        self.inline_name = name;
        self.inline_subst = subst;
        self.redirect_until = 0;
    }

    /// Redirect the lexer into an inline body (C's `pickup_inline` + `getinline`,
    /// spinlex.c:1076/313): save the current input source on the stack, then make
    /// `body` the live source with the formal→actual `subst` installed, at the
    /// definition's line/file (`dln`/`dfn`). On the body's EOF [`Self::getchar`] pops
    /// back to the saved source, restoring its line/file — C's `getinline` body-end.
    /// Nested calls stack in LIFO, each with its own `subst` (C's per-`Inline_stub`
    /// `anms`). The parser drives this at an inline-call reduce (`Parser::inline_call`).
    pub fn push_inline_source(
        &mut self,
        body: Vec<char>,
        subst: Vec<(String, String)>,
        name: String,
        dln: u32,
        dfn: Option<String>,
    ) {
        self.sources.push(SavedSource {
            chars: std::mem::replace(&mut self.chars, body),
            pos: std::mem::replace(&mut self.pos, 0),
            line: std::mem::replace(&mut self.line, dln),
            file: std::mem::replace(&mut self.file, dfn),
            inline_subst: std::mem::replace(&mut self.inline_subst, subst),
            inline_name: std::mem::replace(&mut self.inline_name, name),
            redirect_until: std::mem::replace(&mut self.redirect_until, 0),
        });
    }

    /// The actual-argument text to splice for a formal `w`, or `Ok(None)` if `w` is
    /// not a formal (or its actual is textually identical — C's `strcmp(s, anms[i])
    /// != 0` guard against self-substitution, spinlex.c:1856). Returns `Err` for the
    /// two substitution fatals C raises before splicing (spinlex.c:1865-1888):
    ///   * the actual text equals ANY formal's name — "would be cyclic" (1865);
    ///   * the formal's name occurs in the actual adjacent to a `.`, i.e. used as a
    ///     struct field/base (1878).
    fn inline_actual_for(&self, w: &str) -> Result<Option<String>, String> {
        for (formal, actual) in &self.inline_subst {
            if formal == w {
                if actual == w {
                    return Ok(None);
                }
                // (1865) cyclic: the replacement text is itself a formal name.
                if self.inline_subst.iter().any(|(f, _)| f == actual) {
                    return Err(format!(
                        "spin: replacement value: {actual}\nformal par of {} contains replacement value",
                        self.inline_name
                    ));
                }
                // (1878) the formal name appears in the actual next to a `.`.
                if formal_used_as_field(actual, w) {
                    return Err(format!(
                        "formal par of {} used in structure name",
                        self.inline_name
                    ));
                }
                return Ok(Some(actual.clone()));
            }
        }
        Ok(None)
    }

    /// Like [`Lexer::new`] but with an explicit starting line and source file —
    /// mirroring C's `lineno = N; Fname = lookup(file)` before re-reading a file
    /// (`Src/main.c:1171-1172` sets `lineno = 0` / `_spin_nvr.tmp` for the never-claim
    /// re-read, so its first physical line is line 0). The line increments per `\n` as
    /// usual.
    pub fn with_origin(input: &str, line: u32, file: Option<String>) -> Self {
        let mut lx = Self::new(input);
        lx.line = line;
        lx.file = file;
        lx
    }

    /// The current 1-based line number (for error reporting).
    pub fn line(&self) -> u32 {
        self.line
    }

    /// How many inline bodies are currently open (C's `Inlining` depth). The parser's
    /// inline-call reduce checks this against `MAXINL` (spinlex.c:1081).
    pub fn inline_stack_depth(&self) -> usize {
        self.sources.len()
    }

    /// Whether an inline named `name` is currently being expanded — its body is on the
    /// source stack (the live top, or a saved frame). C's `pickup_inline` cyclic check
    /// (spinlex.c:1107-1110): re-entering the same inline is a `cyclic inline attempt`.
    pub fn inline_stack_active(&self, name: &str) -> bool {
        self.inline_name == name || self.sources.iter().any(|s| s.inline_name == name)
    }

    /// Mute the scan-time diagnostics C's `lex()` prints as a side effect (currently
    /// just the `strtol` out-of-range warning, spinlex.c:1583) — the same switch
    /// [`Self::run`] flips, exposed for the port's other auxiliary scans over text the
    /// real scan already covers. `spin_parser::ltl_body_reject` uses it: C scans an
    /// `ltl {…}` body exactly once, so the port's extra locating pass over that same
    /// text must not warn a second time.
    pub fn mute_scan_warnings(&mut self) {
        self.batch_scan = true;
    }

    /// Run to EOF, returning all tokens (the trailing [`Tok::Eof`] included).
    ///
    /// This is a **batch scan**, which C has no counterpart for: `lex()` there is only
    /// ever pumped one token at a time by the parser. So the whole batch runs with
    /// scan-time diagnostics muted ([`Self::batch_scan`]) — the port's auxiliary
    /// whole-input scans (the parser's inline-name prescan, `spin_lexer::lex`, the
    /// `lexall` example) pass over source that the real, [`Self::pull`]-driven scan
    /// will cover again, and C emits each diagnostic exactly once.
    pub fn run(&mut self) -> Result<Vec<Token>, String> {
        let outer = std::mem::replace(&mut self.batch_scan, true);
        let mut out = Vec::new();
        let r = loop {
            match self.next_tok() {
                Err(e) => break Err(e),
                Ok(t) => {
                    let eof = t.tok == Tok::Eof;
                    out.push(t);
                    if eof {
                        break Ok(out);
                    }
                }
            }
        };
        self.batch_scan = outer;
        r
    }

    // ---- low-level char access (Getchar/Ungetch/peek) ----
    fn getchar(&mut self) -> Option<char> {
        // C `Getchar()` loops while `c == 0` ("ignore null chars", spinlex.c:112).
        loop {
            match self.chars.get(self.pos).copied() {
                Some('\0') => {
                    self.pos += 1; // ignore null char
                }
                Some(c) => {
                    self.pos += 1;
                    return Some(c);
                }
                None => {
                    // End of the current source. Inside an inline body, pop back to the
                    // saved outer source and resume, restoring its line/file — C's
                    // `getinline` body-end (spinlex.c:327-339, `lineno`/`Fname` restore
                    // + `Inlining--`). Only when the stack is empty is this true EOF.
                    match self.sources.pop() {
                        Some(s) => {
                            self.chars = s.chars;
                            self.pos = s.pos;
                            self.line = s.line;
                            self.file = s.file;
                            self.inline_subst = s.inline_subst;
                            self.inline_name = s.inline_name;
                            self.redirect_until = s.redirect_until;
                        }
                        None => return None,
                    }
                }
            }
        }
    }
    fn peek(&self, off: usize) -> Option<char> {
        self.chars.get(self.pos + off).copied()
    }
    /// `follow`: consume one char iff it equals `ch`.
    fn eat(&mut self, ch: char) -> bool {
        if self.peek(0) == Some(ch) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    /// Produce the next token, skipping whitespace, comments, and `#` lines.
    fn next_tok(&mut self) -> Result<Token, String> {
        Ok(self.pull()?.0)
    }

    /// Finalize a freshly-scanned token: build the [`Token`] (carrying the current
    /// `file`) and record it as `last_tok`. C `lex()` sets `last_token` on every
    /// return *except* the raw `EOF`, and the `timeout`-after-`(` rewrite keys off
    /// it — so every fresh-token return in [`Self::pull`] goes through here
    /// (notably the `pp_mode` `#` path, which previously skipped the update). `nl`
    /// (a preceding-newline was seen) is threaded through unchanged.
    fn emit(&mut self, tok: Tok, line: u32, nl: bool) -> (Token, bool) {
        // The token's source location uses the PRE-mutation depth: the opening `{` is
        // still at the true call-site file/line; the first body token (after the match
        // sets depth) uses the compacted body location.
        let file = self.cur_file();
        // Track inline-body brace depth so `#`-line markers inside a body are stripped
        // (not resynced), matching C's `prep_inline` (spinlex.c:1274). `inline` defs
        // are top-level, so an `inline` keyword never appears inside another body.
        match &tok {
            Tok::Inline => self.pending_inline = true,
            Tok::Char('{') => {
                if self.pending_inline && self.inline_depth == 0 {
                    self.inline_depth = 1;
                    self.pending_inline = false;
                    // Body opens at the true `{` line (dln) and file; compaction and the
                    // fixed body file start fresh.
                    self.marker_jump = 0;
                    self.inline_file = self.file.clone();
                } else if self.inline_depth > 0 {
                    self.inline_depth += 1;
                }
            }
            Tok::Char('}') if self.inline_depth > 0 => {
                self.inline_depth -= 1;
            }
            _ => {}
        }
        self.last_tok = tok.clone();
        // `text` (C's `yytext`) is filled by the caller in `pull` from the token's raw
        // source span; a token built directly here (never happens — all paths go through
        // `pull`) would carry an empty spelling.
        (
            Token {
                tok,
                line,
                file,
                text: String::new(),
            },
            nl,
        )
    }

    /// Like [`Self::next_tok`] but also reports whether at least one newline was
    /// skipped before the token. The parser uses that flag to drive automatic
    /// semicolon insertion (a newline between statements becomes a `SEMI`).
    pub fn pull(&mut self) -> Result<(Token, bool), String> {
        // drain any tokens queued by a rewrite (e.g. `timeout` -> `( .. )`)
        if let Some(t) = self.pending.pop_front() {
            self.last_tok = t.tok.clone();
            return Ok((t, false));
        }
        let mut nl = false;
        // Outer loop so a deferred `ltl` block (DEFER_LTL) can be skipped here and
        // replayed at end of input without returning a token.
        loop {
            let c = loop {
                match self.getchar() {
                    None => {
                        // DEFER_LTL: at end of input, replay the ltl blocks that
                        // were moved here from their original positions.
                        if !self.replaying && !self.deferred.is_empty() {
                            self.replaying = true;
                            self.chars = std::mem::take(&mut self.deferred).chars().collect();
                            self.pos = 0;
                            continue;
                        }
                        return Ok((
                            Token {
                                tok: Tok::Eof,
                                line: self.line,
                                file: self.file.clone(),
                                text: String::new(),
                            },
                            nl,
                        ));
                    }
                    Some('\n') => {
                        self.line += 1;
                        nl = true;
                    }
                    Some(' ') | Some('\t') | Some('\x0c') | Some('\r') => {}
                    // `/*  */` block comment (Spin has no `//` line comments).
                    Some('/') if self.peek(0) == Some('*') => {
                        self.pos += 1; // consume '*'
                        nl |= self.skip_block_comment()?;
                    }
                    // A stray `*/` outside a comment is silently swallowed: C
                    // `case '*': if (follow('/')) { in_comment = 0; goto again; }`
                    // (spinlex.c:1693). A lone `*` (multiplication) is unaffected —
                    // it falls through to `Char('*')` below.
                    Some('*') if self.peek(0) == Some('/') => {
                        self.pos += 1; // consume '/'
                    }
                    // `#` preprocessor line. In pp_mode, return it verbatim as a
                    // Preproc token; otherwise skip it (honouring gcc line markers).
                    Some('#') => {
                        if self.pp_mode {
                            let line = self.line;
                            let text = self.read_hash_line_text();
                            // Via `emit` so `last_tok` becomes `Preproc` (C sets
                            // `last_token = PREPROC`). Previously this bypassed the
                            // update, so a `#` line between `(` and `timeout` left
                            // `last_tok == '('` and wrongly suppressed the
                            // `timeout`->`( timeout )` rewrite (B1).
                            return Ok(self.emit(Tok::Preproc(text), line, nl));
                        }
                        nl |= self.skip_hash_line();
                    }
                    Some(c) => break c,
                }
            };
            let line = self.cur_line();
            // The formal's first char (for the `!ReDiRect` window test below); `c`
            // was just consumed by `getchar`, so it sat at `self.pos - 1`.
            let tok_start = self.pos - 1;
            let mut tok = self.classify(c)?;
            // C's `yytext` — the token's RAW source spelling — captured HERE, right after
            // `classify` scanned the token proper and BEFORE the rewrites below advance
            // `pos` (embedded-C `capture_c_body`, the `timeout`/`select` expansions). For a
            // `c_code`/`c_decl`/`c_expr` token this keeps just the keyword (C captures the
            // body separately), matching `yytext` in a ` near '<yytext>'` diagnostic.
            let raw_text: String = self
                .chars
                .get(tok_start..self.pos)
                .map(|s| s.iter().collect())
                .unwrap_or_default();
            // ...and then TRUNCATED the way C's `lex` leaves it. `lex` opens with
            // `yytext[0] = (char) c; yytext[1] = '\0';` (spinlex.c:1489-1490) and only
            // three of its arms overwrite that single character: `case '\"'` (getword
            // over the string, :1547-1551), `isdigit_` (:1580) and `isalpha_ || '_'`
            // (:1591) — the last of which covers every keyword, since they all arrive
            // through `check_name`. A token assembled by `follow()` — `::`, `->`, `++`,
            // `--`, `==`, `!=`, `<=`, `>=`, `<<`, `>>`, `&&`, `||`, `??`, `!!` — never
            // touches `yytext`, so C's `yytext` for it is its FIRST CHARACTER, one byte
            // long, and `non_fatal`'s `if (strlen(yytext) > 1)` (main.c:1253) therefore
            // prints no ` near '…'` clause for it at all. Measured: an `if…fi` followed
            // by `::` gives the oracle `, statement separator` where the port gave
            // `, statement separator near '::'`.
            //
            // Keying on the FIRST character is not a heuristic; it is C's own switch
            // dispatch. (A `'c'` character literal likewise keeps only its opening quote,
            // C never rewriting `yytext` in that arm either, :1560-1573. The `$…$` LTL
            // form is the one arm not reproduced: C rewrites it to a `"`-quoted string.)
            let raw_text = match raw_text.chars().next() {
                Some(c0)
                    if c0 == '"' || c0.is_ascii_digit() || c0.is_alphanumeric() || c0 == '_' =>
                {
                    raw_text
                }
                Some(c0) => c0.to_string(),
                None => raw_text,
            };
            // Inline call-site param substitution (spinlex.c:1851): while re-lexing an
            // inline body, a formal-parameter NAME is replaced by its actual-argument
            // text, which is then lexed in its place. Skipped inside a just-spliced
            // actual (`tok_start < redirect_until` — C's `!ReDiRect`) so the actual is
            // not itself re-substituted. Inert on the main lexer (`inline_subst` empty).
            if !self.inline_subst.is_empty() && tok_start >= self.redirect_until {
                if let Tok::Name(w) = &tok {
                    if let Some(actual) = self.inline_actual_for(w)? {
                        self.push_back_str(&actual);
                        self.redirect_until = self.pos + actual.chars().count();
                        continue;
                    }
                }
            }
            // Embedded-C block (`prep_inline`, spinlex.c:1183): raw-capture the
            // `[prec]? { body }` right after the keyword so the C body never
            // reaches the Promela tokenizer. Not in `pp_mode` — the pretty-printer
            // re-tokenizes the block body as the C lexer's `reprosrc` does.
            if !self.pp_mode {
                match &tok {
                    Tok::CCode(_) | Tok::CDecl(_) | Tok::CExpr(_) => {
                        let cb = self.capture_c_body()?;
                        tok = match tok {
                            Tok::CCode(_) => Tok::CCode(cb),
                            Tok::CDecl(_) => Tok::CDecl(cb),
                            _ => Tok::CExpr(cb),
                        };
                    }
                    _ => {}
                }
            }
            // DEFER_LTL: capture an `ltl {...}` block and re-emit it at EOF.
            if tok == Tok::Ltl && !self.replaying {
                self.capture_ltl_block();
                continue;
            }
            // EXPAND_SELECT: `select (v:a..b)` with integer bounds expands inline.
            if tok == Tok::Select && self.try_select_expand() {
                continue;
            }
            // `timeout` not already after `(` becomes `( timeout )` (spinlex.c).
            if tok == Tok::Timeout && self.last_tok != Tok::Char('(') {
                self.pending.push_back(Token {
                    tok: Tok::Timeout,
                    line,
                    file: self.file.clone(),
                    text: "timeout".to_string(),
                });
                self.pending.push_back(Token {
                    tok: Tok::Char(')'),
                    line,
                    file: self.file.clone(),
                    text: ")".to_string(),
                });
                // C sets `last_token = '('` here (the returned `(`), not `timeout`.
                return Ok(self.emit(Tok::Char('('), line, nl));
            }
            // Carry C's `yytext` (captured as `raw_text` above, before the embedded-C /
            // timeout / select rewrites advanced `pos`).
            let (mut t, nl_out) = self.emit(tok, line, nl);
            t.text = raw_text;
            return Ok((t, nl_out));
        }
    }

    /// DEFER_LTL (`put_deferred`): the `ltl` keyword has just been read; capture
    /// the rest of the block (`[name] { body }`) raw and append `ltl ...}` to the
    /// deferred buffer, to be replayed at end of input.
    fn capture_ltl_block(&mut self) {
        let mut s = String::from("ltl ");
        let mut cnt = 0i32;
        while let Some(c) = self.getchar() {
            if c == '{' {
                cnt += 1;
            }
            if c == '}' {
                cnt -= 1;
                if cnt == 0 {
                    break;
                }
            }
            s.push(c);
        }
        s.push_str("}\n");
        self.deferred.push_str(&s);
    }

    /// `push_back`: re-inject text into the input at the current position.
    fn push_back_str(&mut self, s: &str) {
        let ins: Vec<char> = s.chars().collect();
        self.chars.splice(self.pos..self.pos, ins);
    }

    /// Part of select-expansion (`scan_to`): read raw chars up to `stop`,
    /// collecting an alnum/digit token into `out` (`tst`: 0=any, 1=alnum,
    /// 2=digit). Returns false on a disallowed char or EOF before `stop`. Every
    /// consumed char is appended to `eaten` so the caller can restore on failure.
    fn scan_field(
        &mut self,
        stop: char,
        tst: ScanClass,
        mut out: Option<&mut String>,
        eaten: &mut String,
    ) -> bool {
        loop {
            let c = match self.getchar() {
                Some(c) => c,
                None => return false,
            };
            eaten.push(c);
            if c == '\n' {
                self.line += 1;
                continue;
            }
            if c == stop {
                return true;
            }
            if c == ' ' || c == '\t' {
                continue;
            }
            let ok = match tst {
                ScanClass::Alnum => c.is_ascii_alphanumeric(),
                ScanClass::Digit => c.is_ascii_digit(),
                ScanClass::Any => true,
            };
            if !ok {
                return false;
            }
            if let Some(o) = out.as_deref_mut() {
                o.push(c);
            }
        }
    }

    /// EXPAND_SELECT: `select (v : a .. b)` with integer bounds becomes inline
    /// `if :: v=a ... :: v=b fi` (range <= 32) or a counting do-loop, pushed back
    /// for re-lexing. Returns false (restoring the consumed text) if the header is
    /// not of that exact form, so `select` then lexes as an ordinary token.
    fn try_select_expand(&mut self) -> bool {
        if self.replaying {
            return false;
        }
        let mut eaten = String::new();
        let mut name = String::new();
        let mut from = String::new();
        let mut upto = String::new();
        let ok = self.scan_field('(', ScanClass::Any, None, &mut eaten)
            && self.scan_field(':', ScanClass::Alnum, Some(&mut name), &mut eaten)
            && self.scan_field('.', ScanClass::Digit, Some(&mut from), &mut eaten)
            && self.scan_field('.', ScanClass::Any, None, &mut eaten)
            && self.scan_field(')', ScanClass::Digit, Some(&mut upto), &mut eaten);
        if !ok {
            self.push_back_str(&eaten);
            return false;
        }
        let a: i64 = from.parse().unwrap_or(0);
        let b: i64 = upto.parse().unwrap_or(0);
        if a > b {
            return true; // bad range: drop it (C: non_fatal + skip)
        }
        let mut exp = String::new();
        if b - a <= 32 {
            exp.push_str("if ");
            for i in a..=b {
                exp.push_str(&format!(":: {name} = {i} "));
            }
            exp.push_str("fi ");
        } else {
            exp.push_str(&format!("{name} = {a}; do "));
            exp.push_str(&format!(":: ({name} < {b}) -> {name}++ "));
            exp.push_str(":: break od; ");
        }
        self.push_back_str(&exp);
        true
    }

    /// Capture raw text from the current position up to the matching `}` (the
    /// opening `{` having already been consumed as a token), tracking `{}`
    /// nesting, and consume the closing `}`. Used to grab an `ltl { ... }` body
    /// verbatim so its predicate spacing is preserved for the LTL translator.
    pub fn scan_braced_body(&mut self) -> Result<String, String> {
        let mut depth = 0i32;
        let mut s = String::new();
        loop {
            match self.getchar() {
                None => return Err("unterminated '{' body".to_string()),
                Some('}') if depth == 0 => return Ok(s),
                Some(c) => {
                    match c {
                        '{' => depth += 1,
                        '}' => depth -= 1,
                        '\n' => self.line += 1,
                        _ => {}
                    }
                    s.push(c);
                }
            }
        }
    }

    /// The lexer's current source file (after any `#`-marker resync). Used to stamp
    /// an inline definition's closing-`}` file once its body has been raw-captured.
    pub fn file_now(&self) -> Option<String> {
        self.file.clone()
    }

    /// Raw-capture a full `inline` body, mirroring C's `prep_inline` (spinlex.c:1207-
    /// 1316). Called with the lexer positioned right after the `)` of the parameter
    /// list. Skips whitespace/newlines to the opening `{` (recording the definition
    /// line/file — C's `dln`/`Fname`), then reads the brace-balanced body text up to —
    /// but not including — the matching `}` (consumed), STRIPPING every cpp `#` line
    /// marker (C's `do_directive`, spinlex.c:1274) so the stored body re-lexes counting
    /// lines continuously from `dln`. The braces are consumed via `getchar`, never
    /// tokenized, so block-scope counting (`scope_seq`) and `inline_depth` are left
    /// untouched — C likewise counts an inline body's braces only when it is re-lexed
    /// at a call site, not at the definition. Returns
    /// `(body_text, dln, dfn, line_of_closing_brace, file_of_closing_brace, was_empty)`
    /// where `was_empty` is C's `firstchar` (the body held only whitespace/markers —
    /// the "empty inline definition" warning, spinlex.c:1267).
    #[allow(clippy::type_complexity)]
    pub fn capture_inline_def_body(
        &mut self,
    ) -> Result<(String, u32, Option<String>, u32, Option<String>, bool), String> {
        // The `{` is consumed raw here, so the `inline` keyword's pending flag (which
        // would otherwise arm inline-body mode at the next tokenized `{`) is cleared.
        self.pending_inline = false;
        // Skip whitespace/newlines to the opening `{` (C prep_inline:1209-1229).
        loop {
            match self.getchar() {
                None => return Err("bad inline: unterminated".to_string()),
                Some('{') => break,
                Some('\n') => self.line += 1,
                Some(' ') | Some('\t') | Some('\x0c') | Some('\r') => {}
                Some(c) => return Err(format!("spin: saw char '{c}'\nbad inline")),
            }
        }
        let dln = self.line;
        let dfn = self.file.clone();
        let mut body = String::new();
        let mut nest = 1i32;
        let mut cnr = 1i32; // C: "not zero" — `#` is a directive only at column 0 (cnr==0)
        let mut firstchar = true;
        loop {
            let c = match self.getchar() {
                Some(c) => c,
                None => return Err("inline text not terminated".to_string()),
            };
            match c {
                '\n' => {
                    self.line += 1;
                    cnr = 0;
                    body.push(c);
                }
                '{' => {
                    cnr += 1;
                    nest += 1;
                    body.push(c);
                }
                '}' => {
                    nest -= 1;
                    if nest <= 0 {
                        return Ok((body, dln, dfn, self.line, self.file.clone(), firstchar));
                    }
                    cnr += 1;
                    body.push(c);
                }
                // A cpp line marker at column 0: strip it (do_directive resyncs
                // `self.line`/`self.file`), leaving the stored body marker-free.
                '#' if cnr == 0 => {
                    self.skip_hash_line();
                }
                '#' => {
                    firstchar = false;
                    cnr += 1;
                    body.push(c);
                }
                '\t' | ' ' | '\x0c' | '\r' => {
                    cnr += 1;
                    body.push(c);
                }
                // A string literal runs to its unescaped closing `"` (spinlex.c:1288);
                // a `{`/`}` inside is text, not structure. Does not clear `firstchar`.
                '"' => {
                    body.push(c);
                    loop {
                        match self.getchar() {
                            None => return Err("inline text not terminated".to_string()),
                            Some('\\') => {
                                body.push('\\');
                                if let Some(e) = self.getchar() {
                                    body.push(e);
                                }
                            }
                            Some('"') => {
                                body.push('"');
                                break;
                            }
                            Some(ch) => {
                                if ch == '\n' {
                                    self.line += 1;
                                }
                                body.push(ch);
                            }
                        }
                    }
                }
                // A char literal: the char (and a `\`-escape), then the closing `'`.
                '\'' => {
                    body.push(c);
                    if let Some(ch) = self.getchar() {
                        body.push(ch);
                        if ch == '\\' {
                            if let Some(e) = self.getchar() {
                                body.push(e);
                            }
                        }
                    }
                    if let Some(q) = self.getchar() {
                        body.push(q);
                    }
                }
                _ => {
                    firstchar = false;
                    cnr += 1;
                    body.push(c);
                }
            }
        }
    }

    /// `prep_inline` (spinlex.c:1183): the `c_code`/`c_decl`/`c_expr` keyword has
    /// just been read; raw-capture its `[precondition]? { body }`. Skips leading
    /// whitespace/newlines and an optional `[prec]` (bracket-balanced,
    /// `precondition`, spinlex.c:1156), then reads the brace-balanced body — the
    /// text strictly between the outer `{` and its matching `}` (C strips the
    /// trailing `}` for a `CODE_FRAG`, which all three block kinds are during the
    /// scan). String and char literals are consumed so a `{`/`}`/`[`/`]` inside
    /// them is text, not structure (spinlex.c:1288-1310).
    fn capture_c_body(&mut self) -> Result<CBody, String> {
        let mut prec: Option<String> = None;
        // Skip whitespace and pick up an optional `[precondition]`, then the `{`.
        loop {
            match self.getchar() {
                None => return Err("bad inline: unterminated embedded C".to_string()),
                Some('[') => {
                    prec = Some(self.scan_precondition()?);
                }
                Some('{') => break,
                Some('\n') => self.line += 1,
                Some(' ') | Some('\t') | Some('\x0c') | Some('\r') => {}
                Some(c) => return Err(format!("spin: saw char '{c}'\nbad inline")),
            }
        }
        // `dln = lineno` (spinlex.c:1230) — recorded AFTER the `{`, before the body.
        let dln = self.line;
        // Read the brace-balanced body (the opening `{` already consumed).
        let mut nest = 1i32;
        let mut body = String::new();
        loop {
            let c = match self.getchar() {
                Some(c) => c,
                None => return Err("inline text not terminated".to_string()),
            };
            match c {
                '\n' => self.line += 1,
                '{' => nest += 1,
                '}' => {
                    nest -= 1;
                    if nest <= 0 {
                        return Ok(CBody { body, prec, dln });
                    }
                }
                '"' => {
                    // A string runs to its unescaped closing `"`.
                    body.push(c);
                    loop {
                        match self.getchar() {
                            None => return Err("inline text not terminated".to_string()),
                            Some('\\') => {
                                body.push('\\');
                                if let Some(e) = self.getchar() {
                                    body.push(e);
                                }
                            }
                            Some('"') => {
                                body.push('"');
                                break;
                            }
                            Some(ch) => {
                                if ch == '\n' {
                                    self.line += 1;
                                }
                                body.push(ch);
                            }
                        }
                    }
                    continue;
                }
                '\'' => {
                    // A char literal: body char (and a `\`-escape's char), then the
                    // closing `'`.
                    body.push(c);
                    if let Some(ch) = self.getchar() {
                        body.push(ch);
                        if ch == '\\' {
                            if let Some(e) = self.getchar() {
                                body.push(e);
                            }
                        }
                    }
                    if let Some(q) = self.getchar() {
                        body.push(q);
                    }
                    continue;
                }
                _ => {}
            }
            body.push(c);
        }
    }

    /// `precondition` (spinlex.c:1156): read a `[ ... ]` bracket-balanced clause
    /// (the opening `[` already consumed), returning the inner text without the
    /// brackets.
    fn scan_precondition(&mut self) -> Result<String, String> {
        let mut nest = 1i32;
        let mut s = String::new();
        loop {
            match self.getchar() {
                None => return Err("unterminated '[' precondition".to_string()),
                Some('\n') => {
                    self.line += 1;
                    s.push('\n');
                }
                Some('[') => {
                    nest += 1;
                    s.push('[');
                }
                Some(']') => {
                    nest -= 1;
                    if nest <= 0 {
                        return Ok(s);
                    }
                    s.push(']');
                }
                Some(c) => s.push(c),
            }
        }
    }

    /// Skip up to and including the closing `*/` (counting newlines). Returns
    /// whether a newline was crossed.
    ///
    /// C has no dedicated comment scanner: `/*` sets `in_comment` and `lex()` keeps
    /// tokenizing, discarding the tokens (`ValToken`/`SymToken` `goto again`) until
    /// a standalone `*` `/` clears it (spinlex.c:68-80,1547-1572,1689-1695). So the
    /// string (`"`), ltl-string (`$`), and char-literal (`'`) consumers all still
    /// run inside a comment and can swallow a `*/` or fatal — we mirror that by
    /// running the same consumers and dropping their results. The one twist is the
    /// char literal's `!in_comment` exception (spinlex.c:1570): a missing close
    /// quote does NOT fatal inside a comment.
    fn skip_block_comment(&mut self) -> Result<bool, String> {
        let mut nl = false;
        while let Some(c) = self.getchar() {
            match c {
                '\n' => {
                    self.line += 1;
                    nl = true;
                }
                '*' if self.eat('/') => return Ok(nl),
                // A string runs to its closing `"` (a `*/` inside it is text); an
                // unterminated string fatals just as it does outside a comment.
                '"' => {
                    self.read_string('"')?;
                }
                '$' => {
                    // ltl-string: read up to the closing `$` (notdollar stops at
                    // `$` or newline); a newline/EOF before `$` is an error.
                    let mut yytext = String::from("\"");
                    loop {
                        match self.getchar() {
                            Some('$') => break,
                            Some('\n') | None => {
                                return Err(format!(
                                    "ltl definition not terminated near '{yytext}'"
                                ));
                            }
                            Some(ch) => yytext.push(ch),
                        }
                    }
                }
                // Char literal, with C's `!in_comment` exception: consume the body
                // char (and a `\`-escape's char), then one more char for the close
                // position WITHOUT fataling if it is not `'` — so e.g. `'*/` eats
                // the `*/` and the comment continues past it.
                '\'' => {
                    if self.getchar() == Some('\\') {
                        self.getchar();
                    }
                    self.getchar();
                }
                // A digit run is `getword(c, isdigit_)`-consumed and handed to `strtol`
                // even inside a comment (spinlex.c:1578-1587 is *not* `in_comment`-guarded;
                // only the resulting CONST is dropped, by `ValToken`'s `goto again`), so
                // an out-of-range value still warns from inside a comment. Reachable only
                // via `spin -pp`, which reads its input WITHOUT cpp — every other entry
                // point preprocesses with `gcc -E` first, which strips comments.
                c if c.is_ascii_digit() => {
                    self.read_number(c);
                }
                _ => {}
            }
        }
        Ok(nl)
    }

    /// Read a `#` directive line verbatim (the leading `#` already consumed),
    /// returning `#` + the rest of the line. The trailing newline is consumed but
    /// NOT counted — matching C's `pre_proc`, so error line numbers align.
    fn read_hash_line_text(&mut self) -> String {
        let mut s = String::from("#");
        while let Some(c) = self.getchar() {
            if c == '\n' {
                break;
            }
            s.push(c);
        }
        s
    }

    /// Consume a `#` directive line. A gcc line marker `# <n> "file"` resets the
    /// line counter; anything else (a leftover `#define`/`#pragma` when no cpp
    /// ran) is simply dropped — full macro handling is the cpp integration's job.
    /// Returns whether a newline was crossed (the directive's own line end).
    fn skip_hash_line(&mut self) -> bool {
        // `self.line` ALWAYS tracks the true (cpp-resynced) source line — like C's
        // main-lexer `lineno`, which resyncs at every `# <n>` marker (do_directive).
        // Inside an inline body we ALSO accumulate `marker_jump`: C's `prep_inline`
        // strips each marker line from the raw-captured body (spinlex.c:1274), so the
        // body's own line numbers count continuously across a `#if`-elided region.
        // The token line inside a body is `self.line - marker_jump` (see `cur_line`);
        // outside a body `marker_jump` is unused, so post-body lines stay true.
        let before = self.line;
        let mut rest = String::new();
        let mut nl = false;
        while let Some(c) = self.getchar() {
            if c == '\n' {
                self.line += 1;
                nl = true;
                break;
            }
            rest.push(c);
        }
        // `# 12 "foo.pml"` => the next line is line 12.
        let mut parts = rest.split_whitespace();
        if let Some(n) = parts.next() {
            if let Ok(num) = n.parse::<u32>() {
                self.line = num;
                if let Some(file) = parts.next() {
                    // VERBATIM, as C's `pre_proc` reads it into `Fname` — no
                    // canonicalization. The oracle echoes whatever path it was invoked
                    // with, so `spin -a foo.pml` writes `foo.pml` into pan.c's `S_F_MAP`,
                    // pan.m's `// STATE` comments, every diagnostic and every simulator
                    // `file:line (state N)`. Absolutizing here matched the harness (which
                    // passes absolute paths) while diverging on every relative invocation.
                    self.file = Some(file.trim_matches('"').to_string());
                }
            }
        }
        if self.inline_depth > 0 {
            self.marker_jump += self.line as i64 - before as i64;
        }
        nl
    }

    /// The line number a token STARTING now should carry. Outside an inline body it
    /// is the true source line; inside one it is compacted by `marker_jump` — the
    /// total distance `self.line` has been resynced across `#`-markers within the
    /// current body, which C's re-lexed (marker-stripped) body never sees.
    fn cur_line(&self) -> u32 {
        if self.inline_depth == 0 {
            return self.line;
        }
        // A body token's line is the inline's opening line (`dln`) plus the content
        // newlines seen since — marker lines are stripped, exactly as C's re-lexed
        // body — so it is ALWAYS >= dln >= 1 and never underflows for well-formed cpp
        // output (C's re-lex `lineno` is likewise never clamped). `marker_jump` is
        // signed only because entering an `#include`d fragment resyncs backward (to
        // the fragment's line 1), a negative jump. The assert surfaces a genuine
        // miscount in tests instead of silently masking it.
        let compacted = self.line as i64 - self.marker_jump;
        debug_assert!(
            compacted >= 1,
            "inline-body line underflow (line={}, marker_jump={})",
            self.line,
            self.marker_jump
        );
        compacted as u32
    }

    /// The source file a token STARTING now should carry. Inside an inline body it is
    /// the body's opening file (C strips file-changing markers from the captured
    /// body); outside, the resynced `self.file`.
    fn cur_file(&self) -> Option<String> {
        if self.inline_depth > 0 {
            self.inline_file.clone()
        } else {
            self.file.clone()
        }
    }

    /// Classify a non-whitespace lead char `c` into a token.
    fn classify(&mut self, c: char) -> Result<Tok, String> {
        // string / ltl-string / char literals
        match c {
            '"' => return Ok(Tok::Str(self.read_string('"')?)),
            '$' => return Ok(Tok::Str(self.read_string('$')?)),
            '\'' => return self.read_char_const(),
            _ => {}
        }

        if c.is_ascii_digit() {
            return Ok(self.read_number(c));
        }

        if c.is_ascii_alphabetic() || c == '_' {
            let word = self.read_word(c);
            return Ok(self.classify_word(word));
        }

        if self.ltl_mode {
            if let Some(t) = self.ltl_operator(c) {
                return Ok(t);
            }
        }
        Ok(self.operator(c))
    }

    /// `getword(first, isalnum_)`: a maximal identifier.
    fn read_word(&mut self, first: char) -> String {
        let mut s = String::from(first);
        while let Some(c) = self.peek(0) {
            if c == '\0' {
                // C `getword` consumes via `Getchar`, which skips NUL chars, so a
                // NUL inside an identifier is invisible (`a\0b` -> `ab`).
                self.pos += 1;
                continue;
            }
            if c.is_ascii_alphanumeric() || c == '_' {
                s.push(c);
                self.pos += 1;
            } else {
                break;
            }
        }
        s
    }

    /// Decimal integer (`getword(c, isdigit_)` + `strtol`). Spin does not lex hex
    /// or octal — scanning stops at the first non-digit.
    fn read_number(&mut self, first: char) -> Tok {
        let mut s = String::from(first);
        while let Some(c) = self.peek(0) {
            if c.is_ascii_digit() {
                s.push(c);
                self.pos += 1;
            } else {
                break;
            }
        }
        // C: `errno = 0; nr = strtol(yytext, NULL, 10);` (spinlex.c:1581-1582).
        // `long` is 64-bit on this platform, so `strtol` clamps an out-of-range
        // decimal to LONG_MAX and sets `errno` to ERANGE. `s` here is a non-empty
        // run of ASCII digits, so `parse` can only fail with `PosOverflow` — the
        // exact ERANGE case (LONG_MIN underflow is unreachable: a leading `-` is a
        // separate unary-minus token, never part of `yytext`).
        let nr = s.parse::<i64>().unwrap_or_else(|_| {
            // spinlex.c:1583-1586 — warn on stderr and carry on with the clamp.
            if !self.batch_scan {
                eprintln!("{}", out_of_range_warning(&s, i64::MAX));
            }
            i64::MAX
        });
        // C stores `(int) nr` (spinlex.c:1587 `ValToken((int)nr, CONST)`), so a
        // literal in 2^31..2^63 wraps (2147483648 -> -2147483648) and the clamped
        // LONG_MAX reads as -1.
        Tok::Const(nr as i32 as i64)
    }

    /// Read a `"..."` / `$...$` body up to `term` (`notquote`: a literal newline
    /// terminates with an error), keeping `\x` escapes verbatim. Both forms yield
    /// the same string token (the C normalises `$...$` to `"..."`).
    fn read_string(&mut self, term: char) -> Result<String, String> {
        let mut s = String::new();
        loop {
            match self.getchar() {
                None | Some('\n') => {
                    // C `lex()` fatals here (spinlex.c:1547-1557): `"..."` →
                    // `fatal("string not terminated", yytext)`, `$...$` →
                    // `fatal("ltl definition not terminated", yytext)`. In BOTH,
                    // `yytext` starts with `"` (the `$` form calls
                    // `getword('\"', notdollar)`), so it is `"` + the body read so
                    // far. `non_fatal` (main.c) then appends ` near '<yytext>'` when
                    // `strlen(yytext) > 1`. We reproduce that body verbatim so the
                    // `-pp` (and generate) error text is byte-exact, not a bespoke
                    // "at line N" string.
                    let msg = if term == '$' {
                        "ltl definition not terminated"
                    } else {
                        "string not terminated"
                    };
                    let yytext = format!("\"{s}");
                    return Err(if yytext.len() > 1 {
                        format!("{msg} near '{yytext}'")
                    } else {
                        msg.to_string()
                    });
                }
                Some(c) if c == term => return Ok(s),
                Some('\\') => {
                    s.push('\\');
                    if let Some(n) = self.getchar() {
                        s.push(n); // escaped char kept without interpretation
                    }
                }
                Some(c) => s.push(c),
            }
        }
    }

    /// `'c'` character constant → `CONST` of the char's code. Handles the
    /// `\n \r \t \f` escapes the C lexer recognises.
    fn read_char_const(&mut self) -> Result<Tok, String> {
        // The error text matches the oracle's `character quote missing: %s`
        // (yytext is the opening quote, i.e. `'`).
        let mut c = self
            .getchar()
            .ok_or_else(|| "character quote missing: '".to_string())?;
        if c == '\\' {
            c = match self.getchar() {
                Some('n') => '\n',
                Some('r') => '\r',
                Some('t') => '\t',
                Some('f') => '\x0c',
                Some(other) => other,
                None => return Err("character quote missing: '".to_string()),
            };
        }
        if !self.eat('\'') {
            return Err("character quote missing: '".to_string());
        }
        Ok(Tok::Const(c as i64))
    }

    /// Recognise keywords (`Names[]`/`LTL_syms[]`); otherwise [`Tok::Name`].
    fn classify_word(&mut self, w: String) -> Tok {
        if self.ltl_mode {
            if let Some(t) = ltl_keyword(&w) {
                return t;
            }
        }
        // `in` is the IN token only inside a `for (.. in ..)` header.
        if w == "in" {
            return if self.in_for { Tok::In } else { Tok::Name(w) };
        }
        keyword(&w).unwrap_or(Tok::Name(w))
    }

    /// LTL-mode operator interceptions (`spinlex.c` ltl_mode switch). Returns
    /// `None` to fall through to the general [`Self::operator`] handling.
    fn ltl_operator(&mut self, c: char) -> Option<Tok> {
        match c {
            '-' if self.eat('>') => Some(Tok::Implies), // else fall through to '-'
            '[' => Some(if self.eat(']') {
                Tok::Always
            } else {
                Tok::Char('[')
            }),
            '/' if self.eat('\\') => Some(Tok::And), // else fall through ('/' op)
            '\\' => Some(if self.eat('/') {
                Tok::Or
            } else {
                Tok::Char('\\')
            }),
            '<' => {
                if self.eat('>') {
                    Some(Tok::Eventually)
                } else if self.peek(0) == Some('-') && self.peek(1) == Some('>') {
                    self.pos += 2;
                    Some(Tok::Equiv)
                } else {
                    None // fall through to general '<' (LSHIFT/LE/LT)
                }
            }
            _ => None,
        }
    }

    /// General operator/punctuation handling — the `follow()` chains and the raw
    /// single chars the C lexer returns via `ValToken(0, c)`.
    fn operator(&mut self, c: char) -> Tok {
        match c {
            ':' => {
                if self.eat(':') {
                    Tok::Sep
                } else {
                    Tok::Char(':')
                }
            }
            '-' => {
                if self.eat('>') {
                    Tok::Arrow
                } else if self.eat('-') {
                    Tok::Decr
                } else {
                    Tok::Char('-')
                }
            }
            '+' => {
                if self.eat('+') {
                    Tok::Incr
                } else {
                    Tok::Char('+')
                }
            }
            '<' => {
                if self.eat('<') {
                    Tok::Lshift
                } else if self.eat('=') {
                    Tok::Le
                } else {
                    Tok::Lt
                }
            }
            '>' => {
                if self.eat('>') {
                    Tok::Rshift
                } else if self.eat('=') {
                    Tok::Ge
                } else {
                    Tok::Gt
                }
            }
            '=' => {
                if self.eat('=') {
                    Tok::Eq
                } else {
                    Tok::Asgn
                }
            }
            '!' => {
                if self.eat('=') {
                    Tok::Ne
                } else if self.eat('!') {
                    Tok::OSnd
                } else {
                    Tok::Snd
                }
            }
            '?' => {
                if self.eat('?') {
                    Tok::RRcv
                } else {
                    Tok::Rcv
                }
            }
            '&' => {
                if self.eat('&') {
                    Tok::And
                } else {
                    Tok::Char('&')
                }
            }
            '|' => {
                if self.eat('|') {
                    Tok::Or
                } else {
                    Tok::Char('|')
                }
            }
            ';' => Tok::Semi,
            '.' => {
                if self.eat('.') {
                    Tok::DotDot
                } else {
                    Tok::Char('.')
                }
            }
            // everything else returned raw (parens, braces, brackets, comma,
            // ~ ^ @ * / % \ etc.).
            other => Tok::Char(other),
        }
    }
}

/// The `strtol` out-of-range diagnostic, verbatim from C:
/// `fprintf(stderr, "spin: value out of range: '%s' read as '%d'\n", yytext, (int) nr)`
/// (spinlex.c:1583-1585). It carries the raw `yytext` digits (leading zeros and all)
/// and the `int` truncation of the clamped `strtol` result — and, unlike the parser's
/// `stdout` diagnostics, it has no `file:line` prefix and goes to *stderr*, emitted
/// right where the token is scanned (so an inline body re-lexed at N call sites warns
/// N times, matching the oracle).
///
/// RESIDUAL — an out-of-range literal *inside an `ltl {...}` formula* over-warns. C
/// scans the ltl body once, from `lex()`, and warns once. The port instead raw-captures
/// the body text (`Parser::ltl_unit` -> `scan_braced_body`, so the main parse warns zero
/// times) and re-parses that text on demand at every downstream use
/// (`spin_parser::parse_ltl_seeded`, called from `hidden_globals` x4, `facts`,
/// `render_formula`, `emit_tables`, `ltl_echo_prefix`, ...) — currently 8 re-parses for
/// `spin -a`, hence 8 identical warnings. The message and the CONST value are right; only
/// the repeat count is wrong. Suppressing it in `ltl_mode` would trade 8-instead-of-1 for
/// the *silent* 0-instead-of-1, so it is deliberately left loud. The fix belongs where the
/// re-parse does: memoize the parsed formula in `spin-pangen`/`spin-ast` (out of this
/// crate's lane).
fn out_of_range_warning(yytext: &str, nr: i64) -> String {
    format!(
        "spin: value out of range: '{yytext}' read as '{}'",
        nr as i32
    )
}

/// C's struct-field substitution guard (spinlex.c:1878-1888): does the formal name
/// `s` occur in the actual text adjacent to a `.` (as `.s` or `s.`), i.e. is the
/// formal used as a struct field/base within its own actual? C `strstr`-scans the
/// actual for `s` and fatals on any occurrence with a `.` immediately before or after.
fn formal_used_as_field(actual: &str, s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    let ab = actual.as_bytes();
    let n = s.len();
    let mut from = 0;
    while let Some(off) = actual[from..].find(s) {
        let p = from + off;
        let before_dot = p > 0 && ab[p - 1] == b'.';
        // C reads `*(ptr+strlen(s))`; past the end that is the NUL terminator (never
        // a `.`), so an occurrence at the very end does not trigger.
        let after_dot = p + n < ab.len() && ab[p + n] == b'.';
        if before_dot || after_dot {
            return true;
        }
        from = p + 1;
    }
    false
}

/// `Names[]` (spinlex.c): fixed ProMeLa keywords. `in` is handled by the caller
/// (it is context-sensitive). Returns `None` for ordinary identifiers.
fn keyword(s: &str) -> Option<Tok> {
    Some(match s {
        "active" => Tok::Active,
        "assert" => Tok::Assert,
        "atomic" => Tok::Atomic,
        "bit" | "bool" => Tok::Type(BIT),
        "break" => Tok::Break,
        "byte" | "pid" => Tok::Type(BYTE),
        // The `{ body }` (and optional `[prec]`) is raw-captured by the caller
        // (`pull`) — the keyword table only reports the class here.
        "c_code" => Tok::CCode(CBody::default()),
        "c_decl" => Tok::CDecl(CBody::default()),
        "c_expr" => Tok::CExpr(CBody::default()),
        "c_state" => Tok::CState,
        "c_track" => Tok::CTrack,
        "D_proctype" => Tok::DProctype,
        "do" => Tok::Do,
        "chan" => Tok::Type(CHAN),
        "else" => Tok::Else,
        "empty" => Tok::Empty,
        "enabled" => Tok::Enabled,
        "eval" => Tok::Eval,
        "false" => Tok::Const(0),
        "fi" => Tok::Fi,
        "for" => Tok::For,
        "full" => Tok::Full,
        "get_priority" => Tok::GetP,
        "goto" => Tok::Goto,
        "hidden" => Tok::Hidden,
        "if" => Tok::If,
        "init" => Tok::Init,
        "inline" => Tok::Inline,
        "int" => Tok::Type(INT),
        "len" => Tok::Len,
        "local" => Tok::IsLocal,
        "ltl" => Tok::Ltl,
        "mtype" => Tok::Type(MTYPE),
        "nempty" => Tok::Nempty,
        "never" => Tok::Claim,
        "nfull" => Tok::Nfull,
        "notrace" => Tok::Notrace,
        "np_" => Tok::Nonprogress,
        "od" => Tok::Od,
        "of" => Tok::Of,
        "pc_value" => Tok::PcVal,
        "printf" => Tok::Print,
        "printm" => Tok::Printm,
        "priority" => Tok::Priority,
        "proctype" => Tok::Proctype,
        "provided" => Tok::Provided,
        "return" => Tok::Return,
        "run" => Tok::Run,
        "d_step" => Tok::DStep,
        "select" => Tok::Select,
        "set_priority" => Tok::SetP,
        "short" => Tok::Type(SHORT),
        "skip" => Tok::Const(1),
        "timeout" => Tok::Timeout,
        "trace" => Tok::Trace,
        "true" => Tok::Const(1),
        "show" => Tok::Show,
        "typedef" => Tok::Typedef,
        "unless" => Tok::Unless,
        "unsigned" => Tok::Type(UNSIGNED),
        "xr" => Tok::Xu(XR),
        "xs" => Tok::Xu(XS),
        _ => return None,
    })
}

/// `LTL_syms[]` (spinlex.c): word forms of LTL operators, recognised only in
/// `ltl_mode` and checked before [`keyword`].
fn ltl_keyword(s: &str) -> Option<Tok> {
    Some(match s {
        "U" | "until" | "stronguntil" => Tok::Until,
        "V" | "release" => Tok::Release,
        "W" | "weakuntil" => Tok::WeakUntil,
        "X" | "next" => Tok::Next,
        "always" => Tok::Always,
        "eventually" => Tok::Eventually,
        "implies" => Tok::Implies,
        "equivalent" => Tok::Equiv,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
