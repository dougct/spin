//! Declaration parsing — `spin.y`'s `one_decl` (393) and friends. Handles the
//! `vis TYPE osubt var_list` form (built-in types) and the `vis UNAME var_list`
//! form (typedef'd type names classified via the symbol table). The `mtype =
//! {...}` value list is parsed as a top-level unit (`unit.rs`), not here.

use spin_ast::{BinOp, ChanInit, Decl, Expr, Init, TypeSpec, UnOp, VarDecl, Vis};
use spin_lexer::{Tok, MTYPE, UNSIGNED};

use crate::Parser;

/// Parse a single variable/channel declaration from source text.
pub fn parse_decl(src: &str) -> Result<Decl, String> {
    let mut p = Parser::new(src);
    let d = p.one_decl()?;
    p.finish()?;
    Ok(d)
}

impl Parser {
    /// `one_decl : vis TYPE osubt var_list | vis UNAME var_list`.
    pub(crate) fn one_decl(&mut self) -> Result<Decl, String> {
        let vis = match self.peek() {
            Tok::Hidden => {
                self.bump();
                Vis::Hidden
            }
            Tok::Show => {
                self.bump();
                Vis::Show
            }
            Tok::IsLocal => {
                self.bump();
                Vis::Local
            }
            _ => Vis::None,
        };
        // A built-in `TYPE` (with optional `: subtype`), or a typedef name
        // (`UNAME`) classified via the symbol table.
        let typ = match self.peek().clone() {
            Tok::Type(code) => {
                self.bump();
                let subtype = if *self.peek() == Tok::Char(':') {
                    self.bump();
                    Some(self.name()?)
                } else {
                    None
                };
                TypeSpec::Builtin { code, subtype }
            }
            Tok::Name(n) if self.is_kind(&n, crate::NameKind::Typedef) => {
                self.bump();
                TypeSpec::User(n)
            }
            other => return Err(format!("expected a type, found {other:?}")),
        };
        let mut vars = self.var_list()?;
        self.validate_decl_shape(&typ, &mut vars)?;
        self.finalize_dump(&typ, &vars);
        Ok(Decl { vis, typ, vars })
    }

    /// Pair each `vardcl`-captured [`crate::PendingDump`] (original name + creation-time
    /// `{scope}`) with its now-known type/initializer and append a [`spin_ast::DumpSym`]
    /// to the ordered `all_names` list (`-d`, E5-d). Drains `pending_dump` in var order.
    fn finalize_dump(&mut self, typ: &TypeSpec, vars: &[VarDecl]) {
        let pending = std::mem::take(&mut self.pending_dump);
        let mut built = Vec::with_capacity(pending.len());
        for (p, v) in pending.into_iter().zip(vars.iter()) {
            let (type_code, struct_name) = dump_type_code(typ);
            let nel = v
                .array
                .as_deref()
                .and_then(spin_ast::fold_const)
                .unwrap_or(1);
            // `eval(sp->ini)` (sym.c:545): a CHAN's value is its buffer size; a STRUCT
            // prints its typedef name (handled by `struct_name`); a scalar evaluates its
            // `= e` treating vars as 0 / mtype consts as their number (0 when uninitialized
            // — C defaults `ini` to `CONST 0`).
            let (val, chan_fields) = if type_code == spin_lexer::CHAN {
                match &v.init {
                    Some(Init::Chan(ci)) => (
                        spin_ast::fold_const(&ci.len).unwrap_or(0),
                        ci.msg.iter().map(dump_chan_field).collect(),
                    ),
                    _ => (0, Vec::new()),
                }
            } else if type_code == spin_ast::STRUCT {
                (0, Vec::new())
            } else {
                let val = match &v.init {
                    Some(Init::Scalar(e)) => spin_ast::eval_ini(e, &self.mtypes),
                    _ => 0,
                };
                (val, Vec::new())
            };
            built.push(spin_ast::DumpSym {
                type_code,
                name: p.name,
                owner: p.owner,
                context: p.context,
                nel,
                is_array: v.array.is_some(),
                val,
                struct_name,
                param_pos: p.param_pos,
                chan_fields,
                bscp: p.bscp,
                for_temp_chan: None,
            });
        }
        self.dump_syms.extend(built);
    }

    /// `setptype` validation (`sym.c:268-279`, `spin.y:244`): a `: subtype` is only
    /// legal on `mtype` (else a fatal "missing semi-colon"); width-fields are only
    /// meaningful on `unsigned`, where `0 < w < 32` (a bare `unsigned` defaults to
    /// 16). C only *warns* (non-fatal) on a width attached to a non-`unsigned`
    /// type, so we accept and leave it (it is ignored downstream).
    fn validate_decl_shape(&self, typ: &TypeSpec, vars: &mut [VarDecl]) -> Result<(), String> {
        let TypeSpec::Builtin { code, subtype } = typ else {
            return Ok(());
        };
        if let Some(name) = subtype {
            if *code != MTYPE {
                return Err(format!("missing semi-colon after '{name}'?"));
            }
        }
        for v in vars.iter_mut() {
            match v.width {
                Some(w) if *code == UNSIGNED && !(0 < w && w < 32) => {
                    return Err(format!("({}) has invalid width-field", v.name));
                }
                None if *code == UNSIGNED => v.width = Some(16), // bare unsigned -> 16
                _ => {}
            }
        }
        Ok(())
    }

    /// `var_list : ivar (',' ivar)*`.
    fn var_list(&mut self) -> Result<Vec<VarDecl>, String> {
        let mut out = vec![self.ivar()?];
        while *self.peek() == Tok::Char(',') {
            self.bump();
            out.push(self.ivar()?);
        }
        Ok(out)
    }

    /// `ivar : vardcl [ ASGN initialiser ]`.
    fn ivar(&mut self) -> Result<VarDecl, String> {
        // C's `$1->ln` / `$1->sym->name` for the warning below are the VARDCL's, so both
        // are captured at its first token — not the enclosing `one_decl`'s. They differ
        // for a var list split across lines, and the raw name is the pre-`disambiguate`
        // one a nested-scope declaration would otherwise report as `_1_a`.
        let (dline, dfile) = (self.peek_line(), self.peek_file());
        let raw_name = self.peek_at_text(0);
        // The same `$1` origin is what `vardcl`'s own array-bound warning prints
        // (spin.y:522), so it is captured once and shared rather than re-peeked.
        let mut v = self.vardcl(dline, dfile.as_deref())?;
        if *self.peek() == Tok::Asgn {
            self.bump();
            v.init = Some(self.init()?);
        }
        // `$1->sym->ini`, set by all four `ivar` alternatives — including the NULL the
        // `!initialization_ok` scalar arm below leaves behind. This call and the warning
        // that follows it are the two branches of C's ONE `if (!initialization_ok)`
        // (spin.y:474-485): array => warn, scalar => drop `ini`. See `record_sym_ini`.
        self.record_sym_ini(&v);
        // spin.y:474-479, the ARRAY arm of `ivar : vardcl ASGN expr`:
        //
        //     if (!initialization_ok)
        //     {   if ($1->sym->isarray)
        //         {   fprintf(stderr, "warning: %s:%d initialization of %s[] ",
        //                 $1->fn->name, $1->ln, $1->sym->name);
        //             fprintf(stderr, "could fail if placed here\n");
        //         } else …
        //
        // Emitted HERE, at the reduction, because that is what makes it interleave with
        // the lexer's own stderr warning (`value out of range`, spinlex.c:1584) in source
        // order — the port's lexer is streaming, so both are written as the parse walks
        // the file. Deferring it to a post-parse scan inverted that pair, and lost the
        // warning entirely when a later construct failed the parse.
        //
        // Three properties separate it from every diagnostic on `Program.2`: it goes to
        // STDERR, it is a plain `fprintf` (so `nr_errs`/the exit status is untouched),
        // and C emits no element for the array arm — the startup broadcast stands — so
        // `pan.*` is unaffected. The SCALAR arm is the inline `z = expr` element
        // `spin_flow::build_inline_decl` builds. (B34)
        //
        // The file comes from the token's cpp `#line` origin. `None` means the source
        // never went through cpp, which the shipped binary cannot produce (`main` always
        // preprocesses, and gcc -E always emits the markers — verified: an `#include`d
        // declaration reports `inc.pml`); it happens only for a direct
        // `spin_parser::parse_program` on a raw string in a library test, where C has no
        // counterpart to be faithful to. The reachable path is covered by the per-mode
        // CLI differential test in `phase2_gen.rs`.
        if !self.init_ok && v.array.is_some() && matches!(v.init, Some(Init::Scalar(_))) {
            if let Some(file) = &dfile {
                eprintln!(
                    "warning: {file}:{dline} initialization of {raw_name}[] could fail if placed here"
                );
            }
        }
        Ok(v)
    }

    /// Record C's `Symbol.ini` for this `ivar`, i.e. the `ini->val` that
    /// `vardcl : NAME '[' NAME ']'` later reads (`spin.y:526-528`). Each of C's four
    /// `ivar` alternatives assigns it, and the `Lextok.val` of the node it assigns is
    /// nonzero only where the grammar sets it:
    ///
    /// * `vardcl` alone — `ini = nn(ZN,CONST,ZN,ZN); ini->val = 0` (`spin.y:434-436`).
    /// * `vardcl ASGN '{' c_list '}'` — `ini = $4` (`spin.y:451`). `c_list : CONST`
    ///   passes the CONST through (its `val`), but `CONST ',' c_list` wraps it in
    ///   `nn(…, ',', …)` (`spin.y:431`), and `nn` never sets `val` — so a list of two or
    ///   more is 0.
    /// * `vardcl ASGN expr` — `ini = $3` (`spin.y:461`), then for a NON-array C clears it
    ///   back to NULL when the initialisation is not at the start of a proctype body
    ///   (`spin.y:483-484`, the "Patrick Trentlin" line). That is the ELSE of the same
    ///   `if (!initialization_ok)` whose THEN is 2.5's array-placement warning, which is
    ///   why both read `init_ok` and why they cannot be separated.
    /// * `vardcl ASGN ch_init` — `ini = $3` (`spin.y:487`), the `CHAN` node whose `val` is
    ///   the buffer size (`spin.y:504`, `$$->val = $2->val` over a folded `const_expr`).
    fn record_sym_ini(&mut self, v: &VarDecl) {
        let key = self.sym_key(v.name.clone());
        let val = match &v.init {
            None => Some(0),
            Some(Init::Array(vals)) => Some(if vals.len() == 1 { vals[0] } else { 0 }),
            Some(Init::Chan(ci)) => Some(spin_ast::fold_const(&ci.len).unwrap_or(0) as i64),
            Some(Init::Scalar(e)) => {
                if !self.init_ok && v.array.is_none() {
                    None // spin.y:484 `$1->sym->ini = 0;  /* Patrick Trentlin */`
                } else {
                    Some(lextok_val(e, &self.mtypes))
                }
            }
        };
        self.sym_ini.insert(key, val);
    }

    /// C's `sp->context` / `sp->owner` / `sp->name` triple for a symbol declared here
    /// (`lookup`, `sym.c:139-141`).
    fn sym_key(&self, name: String) -> crate::SymKey {
        (self.dump_ctx.clone(), self.dump_owner.clone(), name)
    }

    /// C's `lookup` (`sym.c:113-141`) for the array-bound exception's `$3->sym->ini`.
    /// Every match arm requires `samename(sp->owner, owner)`, *including* the
    /// refers-to-a-global fallback — so a name mentioned inside a `typedef` body can only
    /// ever resolve to a field of that same typedef, never to a global. Anything
    /// unmatched is a brand-new `emalloc`d `Symbol` with a NULL `ini`, i.e. `None` here.
    fn sym_ini_lookup(&self, name: &str) -> Option<i64> {
        let name = self.resolve_scoped(name);
        if let Some(v) = self.sym_ini.get(&self.sym_key(name.clone())) {
            return *v;
        }
        // `if (context)` — inside a proctype, fall back to the same-owner global.
        if self.dump_ctx.is_some() {
            if let Some(v) = self.sym_ini.get(&(None, self.dump_owner.clone(), name)) {
                return *v;
            }
        }
        None
    }

    /// `vardcl : NAME | NAME ':' CONST | NAME '[' const_expr ']' | NAME '[' NAME ']'`.
    /// `line`/`file` are the declared name's origin, captured by [`Self::ivar`] at the
    /// same token C's `$1` names.
    fn vardcl(&mut self, line: u32, file: Option<&str>) -> Result<VarDecl, String> {
        // A declaration in a nested block is renamed `<cur_scope><name>` (`disambiguate`,
        // sym.c:50); a top-level local / global keeps its name. Records the mapping so
        // in-scope references resolve (`resolve_scoped`).
        let raw = self.name()?;
        // Capture the `-d` dump facts at the NAME (C's `lookup` records `bscp` then, sym.c:
        // 129) — the `{scope}` must be read now, before a chan initializer's `{…}` bumps the
        // scope counter mid-decl. A struct field has `owner` set and context None (globals),
        // matching C's `if (context)` bscp guard; a param takes the next 1-based position.
        let owner = self.dump_owner.clone();
        let context = if owner.is_some() {
            None
        } else {
            self.dump_ctx.clone()
        };
        let param_pos = match &mut self.dump_param {
            Some(c) => {
                *c += 1;
                *c
            }
            None => 0,
        };
        let bscp = self.dump_scope();
        self.pending_dump.push(crate::PendingDump {
            name: raw.clone(),
            bscp,
            context,
            owner,
            param_pos,
        });
        let name = self.declare_scoped(raw);
        let mut width = None;
        let mut array = None;
        match self.peek() {
            Tok::Char(':') => {
                self.bump();
                width = Some(self.const_value()?);
            }
            Tok::Char('[') => {
                self.bump();
                // `vardcl : NAME '[' NAME ']'` (spin.y:520-535) — C's *"make an exception
                // for an initialized scalars"*. `const_expr` cannot derive a NAME, so the
                // two `NAME '['…` productions are distinguished by this one token, and the
                // exception then requires the `]` immediately (`byte a[k+1]` is a syntax
                // error in C too). Only a plain `NAME` qualifies: `check_name` hands back
                // `UNAME`/`PNAME`/`INAME` for a typedef/proctype/inline name
                // (spinlex.c:1893-1899) and `CONST` for an mtype value (:1837), and none of
                // those match the production.
                let bound = match self.peek().clone() {
                    Tok::Name(n)
                        if *self.peek_at(1) == Tok::Char(']')
                            && !self.is_kind(&n, crate::NameKind::Mtype)
                            && !self.is_kind(&n, crate::NameKind::Typedef)
                            && !self.is_kind(&n, crate::NameKind::Proctype)
                            && !self.is_kind(&n, crate::NameKind::Inline) =>
                    {
                        Some(n)
                    }
                    _ => None,
                };
                let len = match bound {
                    Some(n) => {
                        self.bump();
                        Expr::Const(self.array_name_bound(&n, line, file))
                    }
                    // spin.y:519: NAME '[' const_expr ']'
                    None => self.const_expr()?,
                };
                self.expect_char(']')?;
                array = Some(Box::new(len));
            }
            _ => {}
        }
        Ok(VarDecl {
            name,
            width,
            array,
            init: None,
        })
    }

    /// The `vardcl : NAME '[' NAME ']'` exception's body (`spin.y:521-534`), verbatim:
    ///
    /// ```c
    /// fprintf(stderr, "spin: %s:%d, warning: '%s' in array bound ",
    ///         $1->fn->name, $1->ln, $3->sym->name);
    /// if ($3->sym->ini && $3->sym->ini->val > 0)
    /// {   fprintf(stderr, "evaluated as %d\n", $3->sym->ini->val);
    ///     $$->val = $3->sym->ini->val;
    /// } else
    /// {   fprintf(stderr, "evaluated as 1 by default (to avoid zero)\n");
    ///     $$->val = 1;
    /// }
    /// ```
    ///
    /// Note what C reads: the bound symbol's `ini->val` *as it stands right now*, not a
    /// folded evaluation of its initialiser. A forward reference, an uninitialised name, a
    /// `= 0`, a non-constant `= 2+2` and a scalar initialised anywhere but the head of a
    /// proctype body all leave `ini` NULL or zero and take the default-1 arm. The `%s:%d`
    /// is the ARRAY's origin, not the bound's. Straight to stderr as the rule reduces, like
    /// the lexer's `value out of range` (`spinlex.c:1583`) and 2.5's sibling warning in
    /// [`Self::ivar`] — this is not one of the `printf`-based diagnostics that 1.3 routes
    /// to stdout.
    fn array_name_bound(&mut self, bound: &str, line: u32, file: Option<&str>) -> i64 {
        let ini = self.sym_ini_lookup(bound);
        // C's `Fname` for a token with no cpp `# <n> "file"` marker upstream of it; the CLI
        // always preprocesses, so this only shows up in a direct-string parse.
        let file = file.unwrap_or("-");
        let prefix = format!("spin: {file}:{line}, warning: '{bound}' in array bound ");
        match ini {
            Some(v) if v > 0 => {
                eprintln!("{prefix}evaluated as {v}");
                v
            }
            _ => {
                eprintln!("{prefix}evaluated as 1 by default (to avoid zero)");
                1
            }
        }
    }

    /// The right-hand side of an initialiser: `{ c_list }`, `[..] of {..}`, or a
    /// scalar `expr`.
    fn init(&mut self) -> Result<Init, String> {
        match self.peek() {
            Tok::Char('[') => Ok(Init::Chan(self.ch_init()?)),
            Tok::Char('{') => {
                self.bump();
                let vals = self.c_list()?;
                self.expect_char('}')?;
                Ok(Init::Array(vals))
            }
            _ => Ok(Init::Scalar(Box::new(self.expr(0)?))),
        }
    }

    /// `ch_init : '[' const_expr ']' OF '{' typ_list '}'`.
    fn ch_init(&mut self) -> Result<ChanInit, String> {
        self.expect_char('[')?;
        let len = self.const_expr()?; // spin.y:495: '[' const_expr ']' OF ...
        self.expect_char(']')?;
        if *self.peek() != Tok::Of {
            return Err(format!("expected 'of', found {:?}", self.peek()));
        }
        self.bump();
        self.expect_char('{')?;
        let msg = self.typ_list()?;
        self.expect_char('}')?;
        Ok(ChanInit {
            len: Box::new(len),
            msg,
        })
    }

    /// `typ_list : basetype (',' basetype)*`.
    fn typ_list(&mut self) -> Result<Vec<TypeSpec>, String> {
        let mut out = vec![self.basetype()?];
        while *self.peek() == Tok::Char(',') {
            self.bump();
            out.push(self.basetype()?);
        }
        Ok(out)
    }

    /// `basetype : TYPE oname | UNAME` (`spin.y:931-939`). A bare name is a
    /// (deferred — see the type checker) typedef message type. `unsigned` cannot
    /// be a message type, and a `: subtype` is only legal on `mtype`.
    fn basetype(&mut self) -> Result<TypeSpec, String> {
        match self.bump() {
            Tok::Type(code) => {
                if code == UNSIGNED {
                    return Err("unsigned cannot be used as mesg type".to_string());
                }
                let subtype = if *self.peek() == Tok::Char(':') {
                    self.bump();
                    let name = self.name()?;
                    if code != MTYPE {
                        return Err(format!("unexpected type: '{name}'"));
                    }
                    Some(name)
                } else {
                    None
                };
                Ok(TypeSpec::Builtin { code, subtype })
            }
            Tok::Name(s) => Ok(TypeSpec::User(s)),
            other => Err(format!("expected a message type, found {other:?}")),
        }
    }

    /// `const_expr` (`spin.y:782-800`): only `CONST`, unary `-`, parentheses, and
    /// `+ - * / %`. Used for array bounds and channel lengths, so a runtime form
    /// like `a[i+1]` or `[len(x)]` is a syntax error (matching the oracle). Kept as
    /// an `Expr` (folded later by `fold_const`); cpp has already turned `#define`d
    /// bounds into `CONST`/`CONST op CONST`.
    fn const_expr(&mut self) -> Result<Expr, String> {
        let mut lhs = self.const_term()?;
        while let Some(op) = match self.peek() {
            Tok::Char('+') => Some(BinOp::Add),
            Tok::Char('-') => Some(BinOp::Sub),
            _ => None,
        } {
            self.bump();
            let rhs = self.const_term()?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn const_term(&mut self) -> Result<Expr, String> {
        let mut lhs = self.const_factor()?;
        while let Some(op) = match self.peek() {
            Tok::Char('*') => Some(BinOp::Mul),
            Tok::Char('/') => Some(BinOp::Div),
            Tok::Char('%') => Some(BinOp::Mod),
            _ => None,
        } {
            self.bump();
            let rhs = self.const_factor()?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn const_factor(&mut self) -> Result<Expr, String> {
        match self.peek().clone() {
            Tok::Char('-') => {
                self.bump();
                Ok(Expr::Un(UnOp::Neg, Box::new(self.const_factor()?)))
            }
            Tok::Char('(') => {
                self.bump();
                let e = self.const_expr()?;
                self.expect_char(')')?;
                Ok(e)
            }
            Tok::Const(v) => {
                self.bump();
                Ok(Expr::Const(v))
            }
            // An mtype value IS a `CONST` token in C — `check_name` sets
            // `yylval->val = ismtype(s)` and returns `CONST` (spinlex.c:1837-1842) — so it
            // satisfies `const_expr` wherever a literal does: `byte a[green]`,
            // `chan c = [green] of {byte}`, `active [green] proctype …`. This crate defers
            // the general NAME->CONST reclassification to the symbol table (`Expr::Mtype`,
            // expr.rs:221/:463 do the same lookup at their own sites), but a `const_expr`
            // admits only a CONST, so the value has to be resolved here. It also has to
            // happen BEFORE `vardcl`'s `NAME '[' NAME ']'` arm, which in C never sees an
            // mtype name at all and would otherwise emit a warning the oracle does not.
            Tok::Name(n) if self.is_kind(&n, crate::NameKind::Mtype) => {
                self.bump();
                Ok(Expr::Const(
                    self.mtypes.value_of(&n).unwrap_or_default() as i64
                ))
            }
            other => Err(format!("expected a constant expression, found {other:?}")),
        }
    }

    /// `c_list : CONST (',' CONST)*` — array-initialiser constants.
    fn c_list(&mut self) -> Result<Vec<i64>, String> {
        let mut out = vec![self.const_value()?];
        while *self.peek() == Tok::Char(',') {
            self.bump();
            out.push(self.const_value()?);
        }
        Ok(out)
    }

    /// Consume a `NAME`, returning its text.
    pub(crate) fn name(&mut self) -> Result<String, String> {
        match self.bump() {
            Tok::Name(s) => Ok(s),
            other => Err(format!("expected a name, found {other:?}")),
        }
    }

    /// Consume a `CONST`, returning its value.
    fn const_value(&mut self) -> Result<i64, String> {
        match self.bump() {
            Tok::Const(v) => Ok(v),
            other => Err(format!("expected a constant, found {other:?}")),
        }
    }

    /// The `-d` block scope of a symbol/label: C's `set_cur_scope` `if (context)` guard
    /// (spinlex.c:1326). `_` when C's `context` is unset (a global / struct field / mtype,
    /// and a source `never`/claim/trace body whose brace was lexed before `context` was
    /// set); otherwise the `_<seq>_` path (which is itself `_` at scope_level 0, so a
    /// parameter — declared in `(…)` before the body `{` — also gets `_`).
    pub(crate) fn dump_scope(&self) -> String {
        if self.dump_ctx_active {
            self.cur_scope()
        } else {
            "_".to_string()
        }
    }
}

/// The `Lextok.val` C would leave on the top node of an *initialiser* expression
/// (`ivar : vardcl ASGN expr`, `spin.y:460`). `nn()` (`main.c:1338`) `emalloc`s its node
/// and never assigns `val`, so it is 0 for every operator; the `expr` productions that do
/// set it are `CONST` (`spin.y:854-858`, passing the token's own `val` through — which for
/// an mtype name is `ismtype(s)`, `spinlex.c:1837`) and the random receive poll
/// `varref R_RCV '[' rargs ']'` (`spin.y:848-850`, `$$->val = has_random = 1`). `RUN`
/// also sets it (`spin.y:837`) but cannot appear here: `any_oper($3, RUN)` fatals first
/// (`spin.y:470`).
fn lextok_val(e: &Expr, mtypes: &spin_ast::MtypeTable) -> i64 {
    match e {
        Expr::Const(v) => *v,
        Expr::Mtype(name) => mtypes.value_of(name).unwrap_or(0) as i64,
        Expr::Recv { random: true, .. } => 1,
        _ => 0,
    }
}

/// A [`TypeSpec`]'s dump type code + (for a typedef) its name (`sym->Snm`).
fn dump_type_code(typ: &TypeSpec) -> (i32, Option<String>) {
    match typ {
        TypeSpec::Builtin { code, .. } => (*code, None),
        TypeSpec::User(name) => (spin_ast::STRUCT, Some(name.clone())),
    }
}

/// One channel message-field type for a [`spin_ast::ChanField`].
fn dump_chan_field(ts: &TypeSpec) -> spin_ast::ChanField {
    let (type_code, struct_name) = dump_type_code(ts);
    spin_ast::ChanField {
        type_code,
        struct_name,
    }
}
