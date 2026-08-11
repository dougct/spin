//! ProMeLa token set — mirrors the `%token` declarations in `Src/spin.y` and the
//! single-character operators that the C `yylex()` returns as raw char codes
//! (the final `ValToken(0, c)` in `spinlex.c`).
//!
//! # What the scanner emits vs. what it defers
//!
//! Spin's lexer is *mutually recursive* with the parser and symbol table (the
//! classic "lexer hack"). A bare identifier becomes `NAME`, `UNAME`
//! (user-typedef), `PNAME` (proctype), `INAME` (inline), or even `CONST` (an
//! `mtype` value) depending on the **symbol table**, which is populated while
//! parsing earlier declarations (`check_name` in `spinlex.c:1815`). That
//! classification, the automatic-semicolon insertion (which depends on parser
//! state `in_seq`/`last_token`/`par_cnt`), `inline`/`select` expansion, and
//! preprocessing (`#` directives — handled by the shelled-out `cpp`) are **not**
//! the scanner's job and are deferred to later phases.
//!
//! Therefore this scanner emits every identifier that is not a fixed keyword as
//! [`Tok::Name`]; a later symbol-resolution pass refines it. Keyword tokens,
//! literals, operators, and punctuation are produced faithfully.

/// Type width/kind codes (`spin.h`) carried by a `TYPE` keyword token.
pub const BIT: i32 = 1;
pub const UNSIGNED: i32 = 5;
pub const BYTE: i32 = 8;
pub const SHORT: i32 = 16;
pub const INT: i32 = 32;
pub const CHAN: i32 = 64;
pub const MTYPE: i32 = 274;

/// `xr`/`xs` channel-assertion codes (`spin.h`) carried by an `XU` token.
pub const XR: i32 = 1;
pub const XS: i32 = 2;

/// The captured body (and optional `[precondition]`) of an embedded-C block —
/// `c_code`/`c_decl`/`c_expr`. C's `prep_inline` (`spinlex.c:1183`) raw-scans the
/// brace-balanced text at parse time; this scanner does the same and attaches it
/// to the keyword token. Both fields are empty in `pp_mode` (the pretty-printer
/// re-tokenizes the block body instead of capturing it — see [`crate::Lexer`]).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CBody {
    /// Raw C text strictly between the outer `{` and its matching `}` (the braces
    /// stripped, exactly as C's `cn` — the char after `{` up to but excluding the
    /// matching `}`).
    pub body: String,
    /// The optional `[precondition]` text (without the surrounding `[ ]`), used by
    /// `c_code`/`c_expr` guard preconditions (`spinlex.c:1156` `precondition`).
    pub prec: Option<String>,
    /// C's `IType.dln` — the "def linenr" `prep_inline` records as `dln = lineno`
    /// immediately AFTER consuming the body's opening `{` (spinlex.c:1230), so for a
    /// `c_code [prec]` split over lines it is the `{`'s line, not the keyword's.
    /// `plunk_inline`'s precondition-failure `uerror("c_code line %d …")` prints it
    /// (spinlex.c:1002), which `spin -I` reproduces verbatim.
    pub dln: u32,
}

/// A ProMeLa token. Named variants mirror `spin.y`'s `%token`s; [`Tok::Char`]
/// carries the single-character operators/punctuation the C lexer returns as
/// raw char codes (`( ) { } [ ] , : . ~ ^ & | + - * / % @`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    // ---- literals & names (carry a value) ----
    /// `CONST`: integer literal, char constant `'c'`, or `true`/`false`/`skip`.
    Const(i64),
    /// `TYPE`: `bit`/`bool`/`byte`/`pid`/`short`/`int`/`unsigned`/`chan`/`mtype`.
    /// The payload is the width/kind code (`BIT`, `BYTE`, ... above).
    Type(i32),
    /// `XU`: `xr` (=[`XR`]) or `xs` (=[`XS`]).
    Xu(i32),
    /// `NAME`: an identifier. `UNAME`/`PNAME`/`INAME`/mtype-`CONST` refinement is
    /// deferred to symbol resolution (see module docs).
    Name(String),
    /// `STRING`: a `"..."` (or `$...$` ltl) literal. Stores the raw inner text.
    Str(String),

    // ---- statement / declaration keywords (Names[] in spinlex.c) ----
    Active,
    Assert,
    Atomic,
    Break,
    /// `c_code [prec] { body }` — the body/precondition are raw-captured ([`CBody`]).
    CCode(CBody),
    /// `c_decl [prec] { body }`.
    CDecl(CBody),
    /// `c_expr [prec] { body }`.
    CExpr(CBody),
    CState, // c_state
    CTrack, // c_track
    Claim,  // never
    DProctype,
    DStep, // d_step
    Do,
    Else,
    Empty,
    Enabled,
    Eval,
    Fi,
    For,
    Full,
    GetP, // get_priority
    Goto,
    Hidden,
    If,
    In,
    Init,
    Inline,
    IsLocal, // local
    Len,
    Ltl,
    Nempty,
    Nfull,
    Nonprogress, // np_
    Od,
    Of,
    PcVal, // pc_value
    Print, // printf
    Printm,
    Priority,
    Proctype,
    Provided,
    Return,
    Run,
    Select,
    SetP, // set_priority
    Show,
    Timeout,
    /// `trace` (C uses one `TRACE` token + a `:trace:` sym; we split for clarity).
    Trace,
    /// `notrace` (C: `TRACE` token + `:notrace:` sym).
    Notrace,
    Typedef,
    Unless,

    // ---- multi-character operators (named %token) ----
    Asgn,   // =
    Arrow,  // ->
    Sep,    // ::
    DotDot, // ..
    Incr,   // ++
    Decr,   // --
    Eq,     // ==
    Ne,     // !=
    Gt,     // >
    Lt,     // <
    Ge,     // >=
    Le,     // <=
    Lshift, // <<
    Rshift, // >>
    And,    // && (and ltl /\)
    Or,     // || (and ltl \/)
    Snd,    // !  (send / boolean negation)
    OSnd,   // !!  (sorted send)
    Rcv,    // ?
    RRcv,   // ??
    Semi,   // ;

    // ---- LTL operators (only produced in ltl_mode) ----
    Always,     // [] / always
    Eventually, // <> / eventually
    Until,      // U / until / stronguntil
    WeakUntil,  // W / weakuntil
    Release,    // V / release
    Next,       // X / next
    Implies,    // -> / implies
    Equiv,      // <-> / equivalent

    /// A single-character operator/punctuation returned raw by the C lexer:
    /// `( ) { } [ ] , : . ~ ^ & | + - * / % @`.
    Char(char),

    /// A `#` preprocessor line, captured verbatim — only produced in the lexer's
    /// `pp_mode` (for `spin -pp`, which preserves directives rather than running
    /// cpp). The string includes the leading `#`.
    Preproc(String),

    /// End of input (the C lexer returns `EOF`).
    Eof,
}

/// A token plus the LEXER STATE that goes with it: C's `lineno`, `Fname` and `yytext`
/// at the moment the token is handed to the parser.
///
/// For a token straight out of `lex()` that is the state the token itself was scanned
/// with. It is NOT, for a separator that `yylex` delivers while holding the token after
/// it — C has already scanned that one, and keeps only one `lineno`/`yytext`. The parser
/// stamps those (`spin_parser::Parser::delivered_sep`), so every consumer can read all
/// three fields off the one token bison has in `yychar`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub tok: Tok,
    pub line: u32,
    pub file: Option<String>,
    /// The RAW source spelling — C's `yytext` (main.c's `extern char yytext[]`). A
    /// diagnostic's ` near '<yytext>'` clause (`non_fatal`, main.c:1253) prints this
    /// verbatim, so a keyword-CONST keeps its word form (`skip`/`true`/`false` — not the
    /// folded `1`/`0`), and `strlen(yytext) > 1` is what decides whether the clause
    /// appears at all. Empty for a token the lexer synthesizes outright (the rewritten
    /// `( timeout )`, `Eof`). Ignored by everything except the diagnostic renderer, so it
    /// has no effect on pan.* output.
    pub text: String,
}
