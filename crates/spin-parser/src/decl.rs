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
        let mut v = self.vardcl()?;
        if *self.peek() == Tok::Asgn {
            self.bump();
            v.init = Some(self.init()?);
        }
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

    /// `vardcl : NAME | NAME ':' CONST | NAME '[' const_expr ']'`.
    fn vardcl(&mut self) -> Result<VarDecl, String> {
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
                let len = self.const_expr()?; // spin.y:519: NAME '[' const_expr ']'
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
