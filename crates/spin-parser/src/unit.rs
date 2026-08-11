//! Unit & program parsing — `spin.y`'s `program`/`unit` and `proc`/`init`/
//! `claim`/`utype`, plus `mtype`, `inline`, `ltl`, `trace`/`notrace`, and global
//! embedded-C fragments (`c_code`/`c_decl`). With automatic semicolon insertion
//! wired up (see `lib.rs`), whole real-source models parse directly; only the
//! `c_state`/`c_track` tracked-state units remain unmodelled (Stage K.5e).

use spin_ast::{
    CFrag, CFragKind, Decl, InitProc, InlineDef, LtlProp, Mtype, Never, Proctype, Program,
    TraceDecl, Typedef, Unit,
};
use spin_lexer::{CBody, Tok};

use crate::{NameKind, Parser};

/// Pre-scan the token stream for every `inline <NAME>` definition name. C stores
/// inline BODIES as raw text and re-lexes them only at CALL sites, by which time
/// every inline is defined — so an inline may forward-reference another (the futexes
/// condvars: `cv_wait` calls `mutex_unlock`, defined in a LATER `#include`). The port
/// parses bodies eagerly, so a call to a not-yet-declared inline mis-parses (`NAME(`
/// -> "expected '}', found '('"). Pre-declaring all inline names first mirrors C's
/// call-time visibility. A NAME immediately after the `inline` keyword is a
/// definition; a `NAME(` inside a body has no preceding `inline`, so it is not caught
/// here (finding 014).
fn prescan_inline_names(src: &str) -> Vec<String> {
    let Ok(toks) = spin_lexer::lex(src) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    let mut after_inline = false;
    for t in toks {
        if after_inline {
            if let Tok::Name(n) = &t.tok {
                names.push(n.clone());
            }
            after_inline = false;
        } else if t.tok == Tok::Inline {
            after_inline = true;
        }
    }
    names
}

/// Parse a whole program (a sequence of units).
pub fn parse_program(src: &str) -> Result<Program, String> {
    let mut p = Parser::new(src);
    for name in prescan_inline_names(src) {
        p.declare(&name, NameKind::Inline);
    }
    let mut prog = p.program()?;
    p.finish()?;
    // Inline calls are expanded AT PARSE TIME in `inline_call` (M3), not by a post-parse
    // pass. Carry the parse-time side outputs onto the program: `Program.1` = vars read in
    // inline actuals (finding-017, not auto-hidden); `Program.3` = the call-site actuals,
    // context-tagged, for W20 feature accounting.
    prog.1 = std::mem::take(&mut p.inline_reads);
    prog.3 = std::mem::take(&mut p.inline_actuals);
    prog.4 = std::mem::take(&mut p.return_inline_ctxs);
    Ok(prog)
}

/// Parse a whole program whose lexer starts at an explicit line/file — for
/// re-parsing a generated file the way C does (e.g. the never-claim `_spin_nvr.tmp`
/// re-read, `Src/main.c:1171-1172`: `lineno = 0; Fname = "_spin_nvr.tmp"`).
pub fn parse_program_with_origin(
    src: &str,
    line: u32,
    file: Option<String>,
) -> Result<Program, String> {
    parse_program_with_origin_seeded(src, line, file, &[], &[])
}

/// As [`parse_program_with_origin`], but pre-declaring `mtypes` as mtype value names
/// and `proctypes` as proctype names before parsing. Used to re-parse a generated never
/// claim (`_spin_nvr.tmp`) with the originating program's symbol table in scope — C keeps
/// it across the re-read (`main.c:1171`): an mtype-named recv/poll arg classifies as a
/// `Const(Mtype)` *match*, and a remote var `P[i]:v` classifies as a `RemoteVar` (§3.3)
/// rather than a ternary else-branch. Seeding does not add source lines, so the claim's
/// `line`-relative numbering is preserved.
pub fn parse_program_with_origin_seeded(
    src: &str,
    line: u32,
    file: Option<String>,
    mtypes: &[String],
    proctypes: &[String],
) -> Result<Program, String> {
    let mut p = Parser::with_origin(src, line, file);
    for name in prescan_inline_names(src) {
        p.declare(&name, NameKind::Inline);
    }
    for m in mtypes {
        p.declare(m, NameKind::Mtype);
    }
    for pt in proctypes {
        p.declare(pt, NameKind::Proctype);
    }
    let mut prog = p.program()?;
    p.finish()?;
    // Parse-time inline expansion (M3); see `parse_program`. (A re-parsed never claim
    // has no inline definitions, so these are empty here.)
    prog.1 = std::mem::take(&mut p.inline_reads);
    prog.3 = std::mem::take(&mut p.inline_actuals);
    prog.4 = std::mem::take(&mut p.return_inline_ctxs);
    Ok(prog)
}

/// Re-parse `lower_ltl`'s concatenated `_spin_nvr.tmp` claim text for `spin -d`'s label
/// dump: like [`parse_program_with_origin_seeded`], but (1) marks it as the ltl-claim
/// re-read so the claim body brace has `context` set (its labels get `_<seq>_`, unlike a
/// SOURCE never), and (2) CONTINUES the main model's block-scope counter via `scope0`,
/// reproducing C's global `scope_seq` across the re-read. Only the `-d` side-tables
/// (`.5`/`.6`) and (unused, since a generated claim has no nested-block local decls) any
/// `disambiguate` mangling depend on `scope0` — the claim AST is otherwise identical, so
/// `generate`'s pan.* is unaffected.
pub fn parse_claim_reparse(
    src: &str,
    line: u32,
    file: Option<String>,
    mtypes: &[String],
    proctypes: &[String],
    scope0: i32,
) -> Result<Program, String> {
    let mut p = Parser::with_origin(src, line, file);
    p.claim_reparse = true;
    p.scope_seq = vec![scope0];
    for m in mtypes {
        p.declare(m, NameKind::Mtype);
    }
    for pt in proctypes {
        p.declare(pt, NameKind::Proctype);
    }
    let mut prog = p.program()?;
    p.finish()?;
    prog.1 = std::mem::take(&mut p.inline_reads);
    prog.3 = std::mem::take(&mut p.inline_actuals);
    prog.4 = std::mem::take(&mut p.return_inline_ctxs);
    Ok(prog)
}

/// Parse a single top-level unit.
pub fn parse_unit(src: &str) -> Result<Unit, String> {
    let mut p = Parser::new(src);
    let u = p.unit()?;
    p.finish()?;
    Ok(u)
}

impl Parser {
    fn program(&mut self) -> Result<Program, String> {
        let mut units = Vec::new();
        loop {
            // skip optional `;`/`->` unit separators
            while matches!(self.peek(), Tok::Semi | Tok::Arrow) {
                self.bump();
            }
            if *self.peek() == Tok::Eof {
                break;
            }
            units.push(self.unit()?);
        }
        // `.1` (inline-actual reads) and `.3` (inline call-site actuals) are filled by
        // `parse_program` from the parse-time inline expansion. `.2` carries the parse-time
        // diagnostics recorded as each construct reduced, in source order (M7.5d);
        // `spin_pangen::generate` renders them to gen.txt.
        let dump_labels = self
            .label_decls
            .iter()
            .map(|l| spin_ast::DumpLabel {
                name: l.name.clone(),
                ctx: l.ctx.clone(),
                scope: l.scope.clone(),
                uiid: l.uiid,
            })
            .collect();
        let scope0 = self.scope_seq.first().copied().unwrap_or(0);
        Ok(Program(
            units,
            Default::default(),
            std::mem::take(&mut self.diags),
            Vec::new(),
            Default::default(),
            std::mem::take(&mut self.dump_syms),
            dump_labels,
            scope0,
        ))
    }

    /// `unit` — dispatch on the leading token.
    pub(crate) fn unit(&mut self) -> Result<Unit, String> {
        match self.peek().clone() {
            Tok::Active | Tok::Proctype | Tok::DProctype => Ok(Unit::Proc(self.proctype_unit()?)),
            Tok::Init => Ok(Unit::Init(self.init_unit()?)),
            Tok::Claim => Ok(Unit::Never(self.never_unit()?)),
            Tok::Typedef => Ok(Unit::Typedef(self.typedef_unit()?)),
            // `mtype = {...}` value decl is distinguished from an `mtype` variable
            // declaration (`mtype x`) by a following `{`/`=` (or `: name =`).
            Tok::Type(_) if self.is_mtype_value_decl() => {
                let m = self.mtype_decl()?;
                // Track values incrementally so a later inline-call reduce can render an
                // mtype actual by its number (the IArg capture, `Parser::bump`). Earlier
                // members keep their values as later groups append, so this matches the
                // whole-program `MtypeTable::from_program` for any actual declared before
                // its call.
                self.mtypes.add(m.name.as_deref(), &m.names);
                Ok(Unit::Mtype(m))
            }
            Tok::Hidden | Tok::Show | Tok::IsLocal | Tok::Type(_) => {
                Ok(Unit::Decl(self.one_decl()?))
            }
            Tok::Inline => Ok(Unit::Inline(self.inline_def()?)),
            Tok::Ltl => Ok(Unit::Ltl(self.ltl_unit()?)),
            Tok::Trace => Ok(Unit::Trace(self.trace_unit(false)?)),
            Tok::Notrace => Ok(Unit::Trace(self.trace_unit(true)?)),
            // a typedef'd type name introduces a `UNAME var_list` declaration
            Tok::Name(n) if self.is_kind(&n, NameKind::Typedef) => Ok(Unit::Decl(self.one_decl()?)),
            // Global embedded-C fragments: `c_code { ... }` / `c_decl { ... }`.
            Tok::CCode(_) | Tok::CDecl(_) => Ok(Unit::CFrag(self.c_frag_unit()?)),
            // `c_state "decl" "scope" ["init"]` / `c_track "obj" "size" ["Matched"...]`.
            Tok::CState | Tok::CTrack => Ok(Unit::CState(self.c_state_unit()?)),
            other => Err(format!("expected a top-level unit, found {other:?}")),
        }
    }

    /// A global embedded-C fragment (`spin.y`'s `ccode`): `c_code { ... }` or
    /// `c_decl { ... }`. The lexer already captured the raw body ([`CBody`]); here
    /// we assign the running `c_code<N>` name (C's `prep_inline`, in parse order)
    /// and record the block's source line/file.
    fn c_frag_unit(&mut self) -> Result<CFrag, String> {
        let line = self.peek_line();
        let file = self.peek_file();
        let (kind, cb) = match self.bump() {
            Tok::CCode(cb) => (CFragKind::Code, cb),
            Tok::CDecl(cb) => (CFragKind::Decl, cb),
            other => return Err(format!("expected c_code/c_decl, found {other:?}")),
        };
        let CBody { body, prec, .. } = cb;
        let name = self.next_c_code_name();
        Ok(CFrag {
            kind,
            name,
            body,
            prec,
            line,
            file,
        })
    }

    /// `cstate` (`spin.y:294`): `c_state STRING STRING [STRING]` or `c_track …`.
    /// The strings are stored verbatim (inner text; the generator re-adds the
    /// quote positions as spaces, matching C's in-place strip).
    fn c_state_unit(&mut self) -> Result<spin_ast::CState, String> {
        let line = self.peek_line();
        let file = self.peek_file();
        let track = matches!(self.bump(), Tok::CTrack);
        let obj = self.string_arg()?;
        let scope = self.string_arg()?;
        let ival = if matches!(self.peek(), Tok::Str(_)) {
            Some(self.string_arg()?)
        } else {
            None
        };
        Ok(spin_ast::CState {
            track,
            obj,
            scope,
            ival,
            line,
            file,
        })
    }

    /// Consume a `STRING` token, returning its inner text.
    fn string_arg(&mut self) -> Result<String, String> {
        match self.bump() {
            Tok::Str(s) => Ok(s),
            other => Err(format!("expected a string, found {other:?}")),
        }
    }

    /// `events : (TRACE | notrace) body` — an event-sequence assertion.
    fn trace_unit(&mut self, notrace: bool) -> Result<TraceDecl, String> {
        self.bump(); // trace / notrace
        let ctx = if notrace { ":notrace:" } else { ":trace:" }.to_string();
        self.cur_ctx = Some(ctx.clone());
        self.dump_ctx = Some(ctx);
        // `events : TRACE { context = $1->sym; } body` (spin.y:244) sets `context` in an
        // immediate mid-rule action BEFORE the body brace (there is no `optname`, unlike a
        // claim), so a trace/notrace body local/label gets the `_<seq>_` path — like a
        // proctype/init, NOT like a source never (F1).
        self.dump_ctx_active = true;
        // C's `open_seq(1)` for a `body` (flow.c:44) then `close_seq(0)` (spin.y:354),
        // the only pair that sets `initialization_ok` back to 1. (B34)
        self.top_body_pending = true;
        let (body, end_line, end_file) = self.body_end_loc()?;
        self.init_ok = true;
        self.cur_ctx = None;
        self.dump_ctx = None;
        self.dump_ctx_active = false;
        Ok(TraceDecl {
            notrace,
            body,
            end_line,
            end_file,
        })
    }

    /// `ltl : LTL optname2 '{' full_expr OS '}'`. The body is captured as raw
    /// text (the `spin-ltl` translator parses formula strings). Because the body
    /// is grabbed at the character level, the lookahead buffer must be empty after
    /// the `{` — which holds since this path never looks two tokens ahead.
    fn ltl_unit(&mut self) -> Result<LtlProp, String> {
        self.bump(); // ltl
        let name = if matches!(self.peek(), Tok::Name(_)) {
            Some(self.name()?)
        } else {
            None
        };
        self.expect_char('{')?;
        debug_assert!(
            self.buf.is_empty(),
            "ltl body capture needs empty lookahead"
        );
        // The lexer sits immediately after the `{`, so this is the line C's `lineno`
        // holds when it starts tokenizing `full_expr` — see `crate::ltl_body_reject`.
        let body_line = self.lx.line();
        let body_file = self.lx.file_now();
        let raw = self.lx.scan_braced_body()?;
        // `scan_braced_body` consumed the matching `}` straight from the lexer (bypassing
        // `bump`), so mirror C's lexer decrementing `scope_level` for that `}` (spinlex.c:
        // 1713) — the opening `{` was already counted by `expect_char`. Without this the
        // level stays elevated and a later `ltl`'s `{` bumps the wrong `scope_seq` level,
        // undercounting the top-level brace total (`Program.7`, the `-d` claim-scope seed).
        self.scope_level = self.scope_level.saturating_sub(1);
        self.scope_frames.pop();
        // `ltl_body`'s own parse (spin.y:207), with the closing `}` the raw capture
        // swallowed put back on so a truncated formula errors on it exactly as C does.
        // Every proctype is already declared here: the lexer defers `ltl` blocks to end
        // of input, so this unit reduces after the whole model — which is also why C
        // parses formulas against the full symbol table.
        let proctypes: Vec<String> = self
            .syms
            .iter()
            .filter(|(_, k)| **k == NameKind::Proctype)
            .map(|(n, _)| n.clone())
            .collect();
        let reject = crate::ltl_body_reject(&format!("{raw}}}"), body_line, body_file, &proctypes);
        // strip surrounding whitespace and an optional trailing `;` (the OS).
        let formula = raw.trim().trim_end_matches(';').trim().to_string();
        Ok(LtlProp {
            name,
            formula,
            reject,
        })
    }

    /// `ns : INLINE nm l_par params r_par` followed by a `{ body }`. The C
    /// raw-scans the body for textual expansion; we parse it as a sequence.
    fn inline_def(&mut self) -> Result<InlineDef, String> {
        self.bump(); // inline
        let name = self.name()?;
        self.declare(&name, NameKind::Inline); // before body, for recursion
        self.expect_char('(')?;
        let mut params = Vec::new();
        if *self.peek() != Tok::Char(')') {
            loop {
                params.push(self.name()?);
                if *self.peek() == Tok::Char(',') {
                    self.bump();
                } else {
                    break;
                }
            }
        }
        self.expect_char(')')?;
        // C raw-captures the body (`prep_inline`) and never parses it at the
        // definition — it is re-lexed with the actual arguments textually spliced in
        // for the formals at each call site (see `Parser::inline_call`). So grab the raw
        // text here. The char-level capture reads straight from the lexer, so the token
        // lookahead must be drained first.
        debug_assert!(
            self.buf.is_empty(),
            "inline body capture needs empty lookahead"
        );
        let (raw_body, start_line, start_file, end_line, end_file, empty) =
            self.lx.capture_inline_def_body()?;
        // The braces were consumed raw (never tokenized); leave `last` as the old
        // structural `}`-consume did so the next top-level token's ASI is unchanged.
        self.last = Tok::Char('}');
        if empty {
            // C's `printf("%3d: %s, warning: empty inline definition (%s)\n", dln, ...)`
            // (spinlex.c:1267): `dln` is the definition line — the inline body's `{`.
            self.diags.push(spin_ast::Diagnostic::EmptyInline {
                line: start_line,
                file: start_file.clone(),
                name: name.clone(),
            });
        }
        // C's `store_inline` assigns each inline definition a unique 1-based id
        // (`uiid`, spinlex.c:231), in declaration order. Recorded here (kept once per
        // name, matching C's in-place update on a redefinition) so `inline_call` can set
        // `cur_uiid` while re-lexing the body — the label-redeclare key (W23).
        let next_uiid = self.inline_uiids.len() as u32 + 1;
        self.inline_uiids.entry(name.clone()).or_insert(next_uiid);
        let def = InlineDef {
            name,
            params,
            raw_body,
            empty,
            start_line,
            start_file,
            end_line,
            end_file,
        };
        // Register for the parse-time inline-call reduce (C `find_inline`). Declaration
        // order: a call only sees inlines defined before it (a forward call finds none).
        self.inline_defs.insert(def.name.clone(), def.clone());
        Ok(def)
    }

    /// `proc : inst proctype NAME l_par decl r_par Opt_priority Opt_enabler body`.
    fn proctype_unit(&mut self) -> Result<Proctype, String> {
        // inst : /* empty */ | ACTIVE | ACTIVE '[' const_expr ']'
        let mut active_line = 0;
        let active = if *self.peek() == Tok::Active {
            active_line = self.peek_line(); // the `active` keyword's line (C's `lineno`, C5)
            self.bump();
            if *self.peek() == Tok::Char('[') {
                self.bump();
                let n = self.expr(0)?;
                self.expect_char(']')?;
                Some(Box::new(n))
            } else {
                Some(Box::new(spin_ast::Expr::Const(1)))
            }
        } else {
            None
        };
        let deterministic = match self.bump() {
            Tok::Proctype => false,
            Tok::DProctype => true,
            other => return Err(format!("expected 'proctype', found {other:?}")),
        };
        let name = self.name()?;
        self.declare(&name, NameKind::Proctype); // before body, for remote refs
                                                 // -d: the proctype NAME enters `all_names` (PROCTYPE, context None, bscp `_`) with
                                                 // `eval(ini)` = its active-instance count; `dump_ctx` (set here, before the params,
                                                 // unlike `cur_ctx`) makes params + body locals record under this context.
        let active_count = active
            .as_deref()
            .and_then(spin_ast::fold_const)
            .unwrap_or(0);
        self.record_proc_name(&name, active_count);
        self.dump_ctx = Some(name.clone());
        // C sets `context` in the proctype mid-action BEFORE the body brace, so body locals
        // and labels get the `_<seq>_` path (params, at scope_level 0, still fold to `_`).
        self.dump_ctx_active = true;
        self.expect_char('(')?;
        let params = if *self.peek() == Tok::Char(')') {
            Vec::new()
        } else {
            self.dump_param = Some(0); // formdump numbers formals 1.. (Nid = -pos)
            let p = self.decl_lst();
            self.dump_param = None;
            p?
        };
        self.expect_char(')')?;
        // spin.y:138: `if (has_ini) fatal("initializer in parameter list")`.
        if params
            .iter()
            .any(|d| d.vars.iter().any(|v| v.init.is_some()))
        {
            return Err("initializer in parameter list".to_string());
        }
        let priority = self.opt_priority()?;
        let provided = self.opt_enabler()?;
        // Tag inline-call actuals in this body with their caller (W20 per-caller remote
        // effects, `Program.3`).
        self.cur_ctx = Some(name.clone());
        // C's `open_seq(1)` for a `body` (flow.c:44) then `close_seq(0)` (spin.y:354),
        // the only pair that sets `initialization_ok` back to 1. (B34)
        self.top_body_pending = true;
        let (body, end_line, end_file) = self.body_end_loc()?;
        self.init_ok = true;
        self.cur_ctx = None;
        self.dump_ctx = None;
        self.dump_ctx_active = false;
        Ok(Proctype {
            active,
            active_line,
            deterministic,
            name,
            params,
            priority,
            provided,
            body,
            end_line,
            end_file,
        })
    }

    /// `init : INIT Opt_priority body`.
    fn init_unit(&mut self) -> Result<InitProc, String> {
        self.bump(); // init
        let priority = self.opt_priority()?;
        self.cur_ctx = Some(":init:".to_string());
        self.dump_ctx = Some(":init:".to_string());
        // `init` (like a proctype) sets `context` before its body brace (no `optname`), so
        // its locals/labels get `_<seq>_`.
        self.dump_ctx_active = true;
        // C's `open_seq(1)` for a `body` (flow.c:44) then `close_seq(0)` (spin.y:354),
        // the only pair that sets `initialization_ok` back to 1. (B34)
        self.top_body_pending = true;
        let (body, end_line, end_file) = self.body_end_loc()?;
        self.init_ok = true;
        self.cur_ctx = None;
        self.dump_ctx = None;
        self.dump_ctx_active = false;
        Ok(InitProc {
            priority,
            body,
            end_line,
            end_file,
        })
    }

    /// `claim : CLAIM optname body` — a `never` claim.
    ///
    /// An anonymous claim is named `never_<nclaims>` exactly as `spin.y`'s
    /// `optname` empty production does (`sprintf(tb, "never_%d", nclaims)`),
    /// reading `nclaims` *before* the `claim` rule's `nclaims++`. Every claim,
    /// named or not, advances the counter — so a model's second claim is
    /// `never_1` whether or not the first was named.
    fn never_unit(&mut self) -> Result<Never, String> {
        self.bump(); // never
        let name = if matches!(self.peek(), Tok::Name(_)) {
            self.name()?
        } else {
            format!("never_{}", self.nclaims)
        };
        self.nclaims += 1;
        self.cur_ctx = Some(name.clone());
        self.dump_ctx = Some(name.clone());
        // A SOURCE `never` has `context` NULL at its body brace (the `optname` lookahead lexed
        // it first), so its top-level names/labels get `_`. The ltl-generated claim re-read
        // (`claim_reparse`) DOES have `context` set there, so it flips this on.
        self.dump_ctx_active = self.claim_reparse;
        // C's `open_seq(1)` for a `body` (flow.c:44) then `close_seq(0)` (spin.y:354),
        // the only pair that sets `initialization_ok` back to 1. (B34)
        self.top_body_pending = true;
        let (body, end_line, end_file) = self.body_end_loc()?;
        self.init_ok = true;
        self.cur_ctx = None;
        self.dump_ctx = None;
        self.dump_ctx_active = false;
        Ok(Never {
            name,
            body,
            end_line,
            end_file,
        })
    }

    /// Is the upcoming declaration an `mtype` *value* decl (`mtype [: n] [=] {`)
    /// rather than an `mtype` *variable* decl (`mtype x`)? Pure lookahead.
    fn is_mtype_value_decl(&mut self) -> bool {
        if *self.peek() != Tok::Type(spin_lexer::MTYPE) {
            return false;
        }
        match self.peek_at(1).clone() {
            // mtype = {...}  or  mtype {...}
            Tok::Asgn | Tok::Char('{') => true,
            // mtype : name = {...}
            Tok::Char(':') => {
                matches!(self.peek_at(2), Tok::Name(_)) && *self.peek_at(3) == Tok::Asgn
            }
            _ => false,
        }
    }

    /// `vis TYPE asgn '{' nlst '}'` (the `mtype` value declaration).
    fn mtype_decl(&mut self) -> Result<Mtype, String> {
        self.bump(); // mtype
        let name = if *self.peek() == Tok::Char(':') {
            self.bump();
            Some(self.name()?)
        } else {
            None
        };
        if *self.peek() == Tok::Asgn {
            self.bump(); // optional `=`
        }
        self.expect_char('{')?;
        let line = self.peek_line(); // the first name's line (C's `m->ln`, B12)
        let names = self.nlst()?;
        self.expect_char('}')?;
        for n in &names {
            self.declare(n, NameKind::Mtype);
            // -d: each NEW mtype constant enters `all_names` (MTYPE, context None, bscp `_`);
            // a name repeated across lists reuses the first symbol (sym.c:436) — skip it.
            // `val` is filled by the renderer from the mtype value table (handles the
            // reverse/concatenated numbering canonically); a mtype VARIABLE (`mtype x`, via
            // `one_decl`, name absent from the table) keeps `val 0` there.
            if !self.dump_syms.iter().any(|s| {
                s.type_code == spin_lexer::MTYPE
                    && s.owner.is_none()
                    && s.context.is_none()
                    && s.name == *n
            }) {
                self.record_dump_scalar(spin_lexer::MTYPE, n);
            }
        }
        Ok(Mtype { name, names, line })
    }

    /// `nlst : NAME (','? NAME)*` — the mtype name list (commas optional). At
    /// least one name is required (`spin.y:1014`: base production is `nlst : NAME`),
    /// so `mtype = { }` is a syntax error.
    fn nlst(&mut self) -> Result<Vec<String>, String> {
        let mut names = vec![self.name()?];
        loop {
            if *self.peek() == Tok::Char(',') {
                self.bump();
            }
            if !matches!(self.peek(), Tok::Name(_)) {
                break;
            }
            names.push(self.name()?);
        }
        Ok(names)
    }

    /// `utype : TYPEDEF NAME '{' decl_lst '}'`. The typedef body sets `in_seq`
    /// in C, so newlines between fields are ASI step separators here too.
    fn typedef_unit(&mut self) -> Result<Typedef, String> {
        self.bump(); // typedef
        let name = self.name()?;
        self.expect_char('{')?;
        self.in_seq += 1;
        // -d: fields declared here record `<:struct-field:>` with this typedef as `owner`
        // (structs.c:21); the typedef NAME itself is a type-0 symbol `symvar` skips, so it
        // is not recorded.
        self.dump_owner = Some(name.clone());
        let fields = self.decl_lst();
        self.dump_owner = None;
        self.in_seq -= 1;
        let fields = fields?;
        self.expect_char('}')?;
        // The type name becomes a `UNAME` only in the CLOSING action of `utype`
        // (`spin.y:268` calls `setuname($5)`, which is what appends to `Unames`,
        // `structs.c:31-49`; `check_name`'s `isutype(s)` -> `UNAME` reads that same list,
        // `spinlex.c:1894` / `structs.c:72-79`). So a `typedef`'s own name is a plain
        // `NAME` throughout its own body, and `typedef T { T a }` is a syntax error in C:
        // `one_decl` admits only `TYPE` or `UNAME` as the type, never a bare `NAME`.
        // Declaring it BEFORE the body — as this did — accepted a self-referential
        // struct, whose field graph is then cyclic; the later per-field walks follow
        // `user_type` unguarded and the process died of a stack overflow (1.4). No depth
        // guard is added, and C has none either: with the name registered here the cycle
        // is unconstructible, because a typedef body can only name typedefs already closed.
        self.declare(&name, NameKind::Typedef);
        Ok(Typedef { name, fields })
    }

    /// `decl_lst : one_decl (SEMI one_decl)*` — used for params and typedef bodies.
    pub(crate) fn decl_lst(&mut self) -> Result<Vec<Decl>, String> {
        let mut out = vec![self.one_decl()?];
        while *self.peek() == Tok::Semi {
            self.bump();
            // tolerate a trailing `;` before the closing `)`/`}`
            if matches!(self.peek(), Tok::Char(')') | Tok::Char('}')) {
                break;
            }
            out.push(self.one_decl()?);
        }
        Ok(out)
    }

    /// Record a proctype NAME in the `-d` dump (PROCTYPE, context None, bscp `_`), with
    /// `eval(ini)` = its active-instance count.
    fn record_proc_name(&mut self, name: &str, active_count: i32) {
        self.dump_syms.push(spin_ast::DumpSym {
            type_code: spin_ast::PROCTYPE,
            name: name.to_string(),
            owner: None,
            context: None,
            nel: 1,
            is_array: false,
            val: active_count,
            struct_name: None,
            param_pos: 0,
            chan_fields: Vec::new(),
            bscp: "_".to_string(),
            for_temp_chan: None,
        });
    }

    /// Record a bare global scalar (an mtype constant) in the `-d` dump: context None,
    /// bscp `_`, no array/init/chan fields.
    fn record_dump_scalar(&mut self, type_code: i32, name: &str) {
        self.dump_syms.push(spin_ast::DumpSym {
            type_code,
            name: name.to_string(),
            owner: None,
            context: None,
            nel: 1,
            is_array: false,
            val: 0,
            struct_name: None,
            param_pos: 0,
            chan_fields: Vec::new(),
            bscp: "_".to_string(),
            for_temp_chan: None,
        });
    }

    /// `Opt_priority : /* none */ { $$ = ZN; } | PRIORITY CONST { $$ = $2; ... }`
    /// (spin.y:875-876). C returns a NULL Lextok for the empty production, which every
    /// consumer tests (`$9?$9->val:1`, `($7)?$7->val:0`) — so absence is modelled as
    /// `None`, not as the value 0. (B4)
    fn opt_priority(&mut self) -> Result<Option<i64>, String> {
        if *self.peek() == Tok::Priority {
            self.bump();
            match self.bump() {
                Tok::Const(v) => Ok(Some(v)),
                other => Err(format!("expected a priority constant, found {other:?}")),
            }
        } else {
            Ok(None)
        }
    }

    /// `Opt_enabler : /* none */ | PROVIDED l_par full_expr r_par`.
    fn opt_enabler(&mut self) -> Result<Option<Box<spin_ast::Expr>>, String> {
        if *self.peek() == Tok::Provided {
            self.bump();
            self.expect_char('(')?;
            // `Opt_enabler : PROVIDED l_par full_expr r_par` (spin.y:915).
            let e = self.full_expr()?;
            self.expect_char(')')?;
            Ok(Some(Box::new(e)))
        } else {
            Ok(None)
        }
    }
}
