//! Symbol table & types (`spin-sym`) — ports the runtime-relevant parts of
//! `sym.c`, `vars.c`, and `structs.c`: typed/sized/scoped symbols, the `mtype`
//! numbering, and value masking ([`types::cast_val`]).
//!
//! This is the static declaration model the simulator and the verifier generator
//! both build on. The simulator keeps a separate *runtime* value store (Stage C
//! of the Phase 7 sub-plan); this crate owns the immutable facts: each name's
//! type, width, array length, owning proctype, and mtype value.
//!
//! Scope model (matching C's `lookup`, `sym.c:85`): a name declared inside a
//! proctype has that proctype as its `context`; globals have `context == None`.
//! A reference resolves to a same-context symbol first, then falls back to a
//! global of the same name. C's `lookup` also keys on `owner`/block scope
//! (`bscp`); that finer block-level scoping is not yet modeled (no corpus model
//! needs it — see `collect_locals`).

mod structs;
mod types;
pub use structs::*;
pub use types::*;

use spin_ast::{
    ChanInit, Decl, Expr, Program, Sequence, StepKind, Stmt, TypeSpec, Unit, VarDecl, VarRef, Vis,
};

/// A symbol-table entry — a faithful subset of C's `Symbol` (`spin.h:53`).
///
/// Runtime values (`val[]` in C) live in the simulator's store, not here; this
/// struct is the static shape of a declared name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Symbol {
    pub name: String,
    /// Type/width code: `BIT`/`BYTE`/`SHORT`/`INT`/`UNSIGNED`/`CHAN`/`MTYPE`/
    /// `STRUCT`/`PROCTYPE`/`LABEL` (see [`types`]).
    pub type_code: i32,
    /// Width in bits for `UNSIGNED` (a `name : N` bit-field), else 0.
    pub nbits: i32,
    /// Element count: 1 for a scalar, the bound for an array.
    pub nel: i32,
    /// True when the declaration gave an explicit `[N]` (affects index display
    /// even when `nel == 1`).
    pub is_array: bool,
    /// Owning proctype name, or `None` for a global.
    pub context: Option<String>,
    /// For `STRUCT` symbols, the typedef name; otherwise `None`.
    pub user_type: Option<String>,
    /// For `MTYPE` symbols, the name of the mtype list they belong to.
    pub mtype_name: Option<String>,
    /// Visibility prefix (`hidden`/`show`/`local`).
    pub vis: Vis,
    /// Channel id (`sym->Nid`, sym.c:296): 1-based, assigned in declaration order to
    /// every `CHAN` symbol (0 for non-channels). Drives `getNid` in the settr `tpe`.
    pub nid: i32,
    /// C's `sp->ini == NULL`: this symbol has NO initializer at all, so `put_pinit`
    /// (INIV) emits nothing for it (`do_var`: `if (!sp->ini && dowhat != LOGV) break`).
    /// True only for the synthetic `for (x in chan)` counter, which `for_index` creates
    /// via `lookup` (not the declaration rule, which defaults a scalar's `ini` to
    /// `CONST 0`) — so unlike a source `byte b;`, it gets no `= 0` in `put_pinit`.
    pub no_init: bool,
}

impl Symbol {
    pub fn new(name: impl Into<String>, type_code: i32) -> Self {
        Symbol {
            name: name.into(),
            type_code,
            nbits: 0,
            nel: 1,
            is_array: false,
            context: None,
            user_type: None,
            mtype_name: None,
            vis: Vis::None,
            nid: 0,
            no_init: false,
        }
    }
}

// The mtype numbering (`MtypeList`/`MtypeTable`) lives in `spin-ast` so the parser's
// inline expander shares the exact same value assignment (single source of truth).
pub use spin_ast::{MtypeList, MtypeTable};

/// The symbol table: all declared names in declaration order (C's `all_names`
/// `Ordered` list), which is the order `dumpglobals` walks.
#[derive(Debug, Clone, Default)]
pub struct SymbolTable {
    /// Declaration order preserved (drives the globals dump).
    pub syms: Vec<Symbol>,
    pub mtypes: MtypeTable,
    /// User struct (`typedef`) layouts, by name.
    pub structs: Vec<StructDef>,
}

/// The resolved type facts of a (possibly dotted/indexed) variable reference —
/// the leaf type after walking `a.b.c`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefInfo {
    pub type_code: i32,
    pub nbits: i32,
    pub mtype_name: Option<String>,
    /// For a `STRUCT`-typed leaf (a whole-struct ref like `foo` or a nested struct
    /// field `foo.inner`), the typedef name — so a caller can count its leaves. `None`
    /// for a scalar leaf. This is the *leaf's* type after the full `a.b.c` walk, unlike
    /// `lookup(name).user_type` which only sees the base.
    pub user_type: Option<String>,
    /// The `= [N] of {…}` initializer of the leaf, when it is an initialized `chan`
    /// *field* (`foo.c`). `None` for a plain variable, a bare `chan c;` field, or a
    /// top-level chan (whose init the sim tracks at cell creation). Lets the simulator
    /// lazily `qmake` a per-instance struct-field channel (§3.6).
    pub chan_init: Option<ChanInit>,
    /// The scalar/array default `= expr` / `= {list}` of a NON-chan struct FIELD leaf
    /// (`typedef T { byte x = 3 }`). `None` for a plain variable, a bare field, or a
    /// chan field. Lets the simulator initialize a struct-field cell to its default
    /// (C's `ini_struct` copies the field template), finding 019.
    pub scalar_init: Option<spin_ast::Init>,
}

/// The type facts of one node in a varref chain — a [`Symbol`] at the base or a
/// [`Field`] after each `.field` step. Lets `resolve` walk `a.b.c` carrying one
/// borrow instead of four parallel scalar args (S3).
struct TypeFacts<'a> {
    type_code: i32,
    nbits: i32,
    user_type: Option<&'a str>,
    mtype_name: Option<&'a str>,
    chan_init: Option<&'a ChanInit>,
    scalar_init: Option<&'a spin_ast::Init>,
}

impl<'a> From<&'a Symbol> for TypeFacts<'a> {
    fn from(s: &'a Symbol) -> Self {
        TypeFacts {
            type_code: s.type_code,
            nbits: s.nbits,
            user_type: s.user_type.as_deref(),
            mtype_name: s.mtype_name.as_deref(),
            chan_init: None,   // a top-level chan's init is tracked at cell creation
            scalar_init: None, // a base symbol has no field-level default
        }
    }
}

impl<'a> From<&'a Field> for TypeFacts<'a> {
    fn from(f: &'a Field) -> Self {
        TypeFacts {
            type_code: f.type_code,
            nbits: f.nbits,
            user_type: f.user_type.as_deref(),
            mtype_name: f.mtype_name.as_deref(),
            chan_init: f.chan_init.as_ref(),
            scalar_init: f.scalar_init.as_ref(),
        }
    }
}

impl SymbolTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert a symbol, returning its index. Does not deduplicate — callers
    /// (the AST builder) are responsible for redeclaration checks.
    pub fn insert(&mut self, sym: Symbol) -> usize {
        self.syms.push(sym);
        self.syms.len() - 1
    }

    /// Resolve `name` as seen from `context` (a proctype, or `None` for global
    /// scope): same-context match first, then a global fallback — `lookup`'s two
    /// passes (`sym.c:85`).
    pub fn lookup(&self, context: Option<&str>, name: &str) -> Option<&Symbol> {
        if let Some(ctx) = context {
            if let Some(s) = self
                .syms
                .iter()
                .find(|s| s.name == name && s.context.as_deref() == Some(ctx))
            {
                return Some(s);
            }
        }
        self.syms
            .iter()
            .find(|s| s.name == name && s.context.is_none())
    }

    /// The layout of struct type `name`, if defined.
    pub fn struct_def(&self, name: &str) -> Option<&StructDef> {
        self.structs.iter().find(|s| s.name == name)
    }

    /// Resolve the leaf type of a variable reference `vr` as seen from
    /// `context`, walking `.field` chains through struct definitions (`a.b.c`).
    /// `None` if the base name is undeclared or a field does not exist.
    pub fn resolve(&self, context: Option<&str>, vr: &VarRef) -> Option<RefInfo> {
        let mut cur: TypeFacts = self.lookup(context, &vr.name)?.into();
        let mut field = vr.field.as_deref();
        while let Some(f) = field {
            // To take a `.field`, the current node must be a struct.
            let sd = self.struct_def(cur.user_type?)?;
            cur = sd.fields.iter().find(|x| x.name == f.name)?.into();
            field = f.field.as_deref();
        }
        Some(RefInfo {
            type_code: cur.type_code,
            nbits: cur.nbits,
            mtype_name: cur.mtype_name.map(str::to_string),
            user_type: cur.user_type.map(str::to_string),
            chan_init: cur.chan_init.cloned(),
            scalar_init: cur.scalar_init.cloned(),
        })
    }

    /// All globals in declaration order, excluding mtype constants, proctype
    /// names, and `typedef` *definitions* — the set `dumpglobals` prints. An mtype
    /// *variable* (`mtype x;`) is kept; only mtype *constants* are excluded (C:
    /// `type == MTYPE && ismtype`, `vars.c:255`). A `typedef` registers a STRUCT
    /// symbol whose name is the type name (`struct_def(name)` exists); that is a
    /// type, not a variable instance, so it is filtered out too.
    pub fn globals(&self) -> impl Iterator<Item = &Symbol> {
        // Precompute the constant-name set once (was O(symbols × mtype members)).
        let mtype_consts: std::collections::HashSet<&str> = self
            .mtypes
            .lists
            .iter()
            .flat_map(|l| l.members.iter().map(String::as_str))
            .collect();
        self.syms.iter().filter(move |s| {
            s.context.is_none()
                && s.type_code != PROCTYPE
                && s.type_code != PREDEF
                && !mtype_consts.contains(s.name.as_str())
                && self.struct_def(&s.name).is_none()
        })
    }
}

/// Width/kind code for a parsed [`TypeSpec`]. `User` types are `STRUCT`.
pub(crate) fn type_code_of(ts: &TypeSpec) -> (i32, Option<String>) {
    match ts {
        TypeSpec::Builtin { code, .. } => (*code, None),
        TypeSpec::User(name) => (STRUCT, Some(name.clone())),
    }
}

/// The `mtype` list name carried by a *declaration* type spec: `mtype:foo` → `foo`,
/// but a **bare `mtype`** → `None` (C `sym->mtype_name = 0` at declaration, sym.c:261).
/// A bare-mtype variable only acquires a list name when an mtype *constant* is later
/// assigned to it (the back-fill in [`build`], mesg.c:806-818) — NOT at declaration.
/// Shared by both symbol and struct-field lowering.
pub(crate) fn mtype_list_of(ts: &TypeSpec) -> Option<String> {
    match ts {
        TypeSpec::Builtin {
            code,
            subtype: Some(s),
        } if *code == MTYPE => Some(s.clone()),
        _ => None,
    }
}

/// The static type facts of one declared variable or struct field. Derived once
/// by [`lower_var`] so the symbol path (`add_decl`) and the field path
/// (`lower_fields`) cannot drift — this is the single home of the `UNSIGNED`
/// width default (B1) and array-bound folding (B2).
pub(crate) struct VarFacts {
    pub type_code: i32,
    pub user_type: Option<String>,
    pub mtype_name: Option<String>,
    pub nbits: i32,
    pub nel: i32,
    pub is_array: bool,
}

/// Normalize a declaration's bit-width. A bare `unsigned` (no `:N`, or `:0`)
/// defaults to 16 bits, matching C `setptype` (`sym.c:269-275`); every other type
/// keeps its declared width (0 when unspecified — only `UNSIGNED` consults it).
/// The parser already rewrites a bare `unsigned` to 16 (`validate_decl_shape`),
/// so this is a self-sufficient backstop: spin-sym never yields a 0-width unsigned
/// regardless of how a `VarDecl` was built. C *fatals* on an out-of-range unsigned
/// width; emitting that diagnostic is out of spin-sym's scope (and unexercised).
fn norm_nbits(type_code: i32, width: Option<i64>) -> i32 {
    match width {
        Some(w) if w != 0 => w as i32,
        _ if type_code == UNSIGNED => 16,
        _ => 0,
    }
}

/// Lower one declared variable/field to its [`VarFacts`] — the single source of
/// truth shared by symbol and struct-field lowering.
pub(crate) fn lower_var(ts: &TypeSpec, v: &VarDecl) -> VarFacts {
    let (type_code, user_type) = type_code_of(ts);
    // Array bound is a constant expression, folded via `spin_ast::fold_const` (so
    // `N*N`-style bounds work after cpp substitution); a non-foldable bound leaves
    // `nel = 1` until runtime sizing exists.
    let nel = v
        .array
        .as_deref()
        .and_then(spin_ast::fold_const)
        .unwrap_or(1);
    VarFacts {
        type_code,
        user_type, // `Some` only for a `User`/STRUCT type (see `type_code_of`)
        mtype_name: mtype_list_of(ts),
        nbits: norm_nbits(type_code, v.width),
        nel,
        is_array: v.array.is_some(),
    }
}

/// Lower one `Decl` into symbols under `context`, appending them to `out`.
fn add_decl(out: &mut Vec<Symbol>, context: Option<&str>, d: &Decl) {
    for v in &d.vars {
        let f = lower_var(&d.typ, v);
        let mut sym = Symbol::new(v.name.clone(), f.type_code);
        sym.context = context.map(str::to_string);
        sym.user_type = f.user_type;
        sym.mtype_name = f.mtype_name;
        sym.vis = d.vis;
        sym.nbits = f.nbits;
        sym.nel = f.nel;
        sym.is_array = f.is_array;
        out.push(sym);
    }
}

/// Collect declarations nested anywhere in a `Sequence` as locals of `context`,
/// recursing through control-flow statements. C registers a proctype's locals
/// regardless of block nesting; block-level shadowing (`disambiguate`/`bscp`,
/// `sym.c:50-145`) is now handled UPSTREAM in the parser, which renames a
/// nested-block declaration to its `_seq_..._name` mangled form (and resolves
/// in-scope references to it) BEFORE this symbol table is built — so by the time we
/// see them, two same-named locals in disjoint blocks already carry distinct names.
/// This collector therefore just registers whatever (already-disambiguated) names
/// the AST carries.
fn collect_locals(out: &mut Vec<Symbol>, context: &str, seq: &Sequence) {
    for step in &seq.0 {
        match &step.kind {
            StepKind::Decl(d) => add_decl(out, Some(context), d),
            StepKind::Stmt(s) => collect_stmt_locals(out, context, s),
            StepKind::Xu { .. } => {}
        }
    }
}

/// Recurse into a statement's nested sequences looking for declarations.
fn collect_stmt_locals(out: &mut Vec<Symbol>, context: &str, s: &Stmt) {
    match s {
        Stmt::If(opts, _, _) | Stmt::Do(opts, _, _) => {
            for o in opts {
                collect_locals(out, context, o);
            }
        }
        Stmt::Atomic(b, _, _)
        | Stmt::DStep(b, _, _)
        | Stmt::Block(b, _, _)
        | Stmt::For { body: b, .. } => {
            collect_locals(out, context, b);
        }
        Stmt::Unless { body, escape } => {
            collect_stmt_locals(out, context, body);
            collect_stmt_locals(out, context, escape);
        }
        Stmt::Label {
            body: Some(inner), ..
        } => collect_stmt_locals(out, context, inner),
        _ => {}
    }
}

/// Build the symbol table from a parsed program: mtype lists, struct (`typedef`)
/// layouts, globals, proctype/typedef names, per-proctype parameters, and all
/// statement-nested locals (including `init`'s `:init:` and `never`'s `:never:`
/// contexts — the names the C lexer gives those processes).
pub fn build(prog: &Program) -> SymbolTable {
    let mut table = SymbolTable::new();

    // Pass 1: mtype lists (so later decls can classify mtype constants/fields).
    // Built from the shared spin-ast numbering (same source the inline expander uses).
    table.mtypes = MtypeTable::from_program(prog);

    // Pass 2: struct layouts from typedefs (fields may be mtype-typed, hence
    // after pass 1).
    for unit in &prog.0 {
        if let Unit::Typedef(t) = unit {
            table.structs.push(StructDef {
                name: t.name.clone(),
                fields: lower_fields(&t.fields),
            });
        }
    }

    // Pass 3: declarations, proctype/typedef names, and every process's locals.
    // mtype constants are registered here at their `mtype = {…}` source position,
    // NOT eagerly up front: C interns them into `all_names` as it parses the
    // declaration (front-to-back, so `all_names` — hence `c_globals` — lists them
    // source-order = descending value), interleaved with the surrounding global
    // decls. A model that declares globals before `mtype = {…}` (e.g. leader.pml)
    // depends on this interleaving; registering all constants first would sort them
    // ahead of those globals. `m.names` is source order; duplicates across lists
    // share the first Symbol (`sym.c:436`), so skip names already registered.
    let mut mtype_seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut syms = Vec::new();
    for unit in &prog.0 {
        match unit {
            Unit::Mtype(m) => {
                let list_name = m.name.as_deref().unwrap_or(MtypeTable::UNNAMED);
                for member in &m.names {
                    if !mtype_seen.insert(member.clone()) {
                        continue;
                    }
                    let mut sym = Symbol::new(member.clone(), MTYPE);
                    sym.mtype_name = Some(list_name.to_string());
                    syms.push(sym);
                }
            }
            Unit::Decl(d) => add_decl(&mut syms, None, d),
            Unit::Proc(p) => {
                syms.push(Symbol::new(p.name.clone(), PROCTYPE));
                for d in &p.params {
                    add_decl(&mut syms, Some(&p.name), d);
                }
                collect_locals(&mut syms, &p.name, &p.body);
            }
            Unit::Init(i) => collect_locals(&mut syms, ":init:", &i.body),
            Unit::Never(n) => {
                collect_locals(&mut syms, &n.name, &n.body);
            }
            Unit::Typedef(t) => {
                let mut tsym = Symbol::new(t.name.clone(), STRUCT);
                tsym.user_type = Some(t.name.clone());
                syms.push(tsym);
            }
            _ => {}
        }
    }
    // `Nid` (sym.c:296): number every channel symbol 1.. in declaration order
    // (the order `syms` was built — globals, then each process's params + locals).
    // `Nid` (sym.c:296): number channel symbols 1.. in source order. `setptype` runs on
    // `typedef` FIELDS too, so a channel-typed struct field consumes a Nid when its
    // `typedef` body is parsed — BEFORE any later channel declaration. Only DIRECT chan
    // fields of a typedef are numbered (a nested-struct field's channels were already
    // numbered at the nested typedef's own declaration; structs.c:127 sets a struct
    // field's own Nid to 0). `syms` is in unit/source order and carries each `typedef`'s
    // NAME symbol at its declaration position (a STRUCT whose name is a `struct_def`), so
    // numbering its direct chan fields there inserts them in the right place. Each field's
    // `nid` is stored so `getNid` can descend a `foo.c` ref (pangen2.c:1098). Zero effect
    // on structs without chan fields, so the corpus Nid is unchanged.
    let mut nid = 0;
    for s in &mut syms {
        if s.type_code == STRUCT {
            if let Some(sd) = table.structs.iter_mut().find(|d| d.name == s.name) {
                for f in &mut sd.fields {
                    if f.user_type.is_none() && f.type_code == CHAN {
                        nid += 1;
                        f.nid = nid;
                    }
                }
            }
        } else if s.type_code == CHAN {
            nid += 1;
            s.nid = nid;
        }
    }

    // mtype back-fill (mesg.c:806-818): a bare `mtype x` starts with `mtype_name=None`;
    // assigning it an mtype CONSTANT gives it the constant's list (`which_mtype`). Only
    // an `x = <const>` assignment back-fills — run args / recv stores do NOT (C gates on
    // the rhs `ismtyp`). First assignment wins (C only sets when `!mtype_name`).
    let mut backfill: Vec<(String, String, String)> = Vec::new(); // (context, var, list)
    for unit in &prog.0 {
        match unit {
            Unit::Proc(p) => collect_mtype_asgn(&mut backfill, &p.name, &p.body, &table.mtypes),
            Unit::Init(i) => collect_mtype_asgn(&mut backfill, ":init:", &i.body, &table.mtypes),
            Unit::Never(n) => collect_mtype_asgn(&mut backfill, &n.name, &n.body, &table.mtypes),
            _ => {}
        }
    }
    for (ctx, var, list) in backfill {
        // Resolve like `lookup`: a local (context == ctx) shadows a global (None).
        let idx = syms
            .iter()
            .position(|s| {
                s.type_code == MTYPE && s.name == var && s.context.as_deref() == Some(&*ctx)
            })
            .or_else(|| {
                syms.iter()
                    .position(|s| s.type_code == MTYPE && s.name == var && s.context.is_none())
            });
        if let Some(i) = idx {
            if syms[i].mtype_name.is_none() {
                syms[i].mtype_name = Some(list);
            }
        }
    }

    for s in syms {
        table.insert(s);
    }

    table
}

/// Collect `x = <mtype-constant>` assignments (mesg.c:806) as `(context, var, list)` —
/// the mtype back-fill inputs. Recurses into nested sequences like [`collect_locals`].
fn collect_mtype_asgn(
    out: &mut Vec<(String, String, String)>,
    context: &str,
    seq: &Sequence,
    mtypes: &MtypeTable,
) {
    for step in &seq.0 {
        if let StepKind::Stmt(s) = &step.kind {
            stmt_mtype_asgn(out, context, s, mtypes);
        }
    }
}

fn stmt_mtype_asgn(
    out: &mut Vec<(String, String, String)>,
    context: &str,
    s: &Stmt,
    mtypes: &MtypeTable,
) {
    match s {
        Stmt::Assign(lhs, rhs) => {
            if let Expr::Mtype(c) = rhs.as_ref() {
                if let Some(list) = mtypes.list_of(c) {
                    out.push((context.to_string(), lhs.name.clone(), list.to_string()));
                }
            }
        }
        Stmt::If(opts, _, _) | Stmt::Do(opts, _, _) => {
            for o in opts {
                collect_mtype_asgn(out, context, o, mtypes);
            }
        }
        Stmt::Atomic(b, _, _)
        | Stmt::DStep(b, _, _)
        | Stmt::Block(b, _, _)
        | Stmt::For { body: b, .. } => collect_mtype_asgn(out, context, b, mtypes),
        Stmt::Unless { body, escape } => {
            stmt_mtype_asgn(out, context, body, mtypes);
            stmt_mtype_asgn(out, context, escape, mtypes);
        }
        Stmt::Label {
            body: Some(inner), ..
        } => stmt_mtype_asgn(out, context, inner, mtypes),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use spin_ast::{TypeSpec, VarDecl};
    use spin_parser::parse_program;

    fn table_for(src: &str) -> SymbolTable {
        let prog = parse_program(src).expect("parse");
        build(&prog)
    }

    #[test]
    fn mtype_numbering_reverse_1based() {
        let mt = table_for("mtype = { red, green, blue }\ninit { skip }\n").mtypes;
        assert_eq!(mt.value_of("red"), Some(3));
        assert_eq!(mt.value_of("green"), Some(2));
        assert_eq!(mt.value_of("blue"), Some(1));
        assert_eq!(mt.value_of("nope"), None);
        assert_eq!(mt.name_of("_unnamed_", 2), Some("green"));
    }

    #[test]
    fn mtype_declarations_concatenate() {
        let mut mt = MtypeTable::default();
        mt.add(None, &["a".into(), "b".into()]);
        mt.add(None, &["c".into()]);
        assert_eq!(mt.value_of("a"), Some(2));
        assert_eq!(mt.value_of("b"), Some(1));
        assert_eq!(mt.value_of("c"), Some(3));
    }

    #[test]
    fn named_mtype_lists_are_independent() {
        let mut mt = MtypeTable::default();
        mt.add(Some("colors"), &["red".into(), "green".into()]);
        mt.add(Some("dirs"), &["north".into()]);
        assert_eq!(mt.value_of("red"), Some(2));
        assert_eq!(mt.value_of("north"), Some(1));
        assert_eq!(mt.list_of("green"), Some("colors"));
        assert_eq!(mt.list_of("north"), Some("dirs"));
    }

    #[test]
    fn globals_get_type_and_width() {
        let t = table_for("byte x = 1; short y; int z; bit b;\ninit { skip }\n");
        assert_eq!(t.lookup(None, "x").unwrap().type_code, BYTE);
        assert_eq!(t.lookup(None, "y").unwrap().type_code, SHORT);
        assert_eq!(t.lookup(None, "z").unwrap().type_code, INT);
        assert_eq!(t.lookup(None, "b").unwrap().type_code, BIT);
    }

    #[test]
    fn array_length_recorded() {
        let t = table_for("byte a[4];\ninit { skip }\n");
        let a = t.lookup(None, "a").unwrap();
        assert_eq!(a.nel, 4);
        assert!(a.is_array);
    }

    #[test]
    fn local_resolves_over_global_then_falls_back() {
        let t =
            table_for("byte g; byte shared;\nproctype P(byte shared) { skip }\ninit { skip }\n");
        // `shared` exists both globally and as P's param: in P, the param wins.
        let in_p = t.lookup(Some("P"), "shared").unwrap();
        assert_eq!(in_p.context.as_deref(), Some("P"));
        // `g` is only global: resolves via the fallback even from inside P.
        assert_eq!(t.lookup(Some("P"), "g").unwrap().context, None);
    }

    #[test]
    fn proctype_name_registered() {
        let t = table_for("proctype P() { skip }\ninit { run P() }\n");
        assert_eq!(t.lookup(None, "P").unwrap().type_code, PROCTYPE);
    }

    #[test]
    fn typedef_fields_laid_out() {
        let t = table_for("typedef m { bool b; int i; chan c; }\nm foo;\ninit { skip }\n");
        let sd = t.struct_def("m").expect("struct m");
        let names: Vec<_> = sd.fields.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["b", "i", "c"]);
        assert_eq!(sd.fields[1].type_code, INT);
        assert_eq!(sd.fields[2].type_code, CHAN);
        // `foo` is a STRUCT variable linked to typedef `m`.
        let foo = t.lookup(None, "foo").unwrap();
        assert_eq!(foo.type_code, STRUCT);
        assert_eq!(foo.user_type.as_deref(), Some("m"));
    }

    #[test]
    fn dotted_field_reference_resolves() {
        let t = table_for("typedef m { bool b; int i; }\nm foo;\ninit { skip }\n");
        // foo.i is an int; foo.b is a bit (bool == bit).
        let i_ref = VarRef {
            name: "foo".into(),
            index: None,
            field: Some(Box::new(VarRef::scalar("i"))),
        };
        assert_eq!(t.resolve(None, &i_ref).unwrap().type_code, INT);
        // foo by itself is a struct.
        assert_eq!(
            t.resolve(None, &VarRef::scalar("foo")).unwrap().type_code,
            STRUCT
        );
        // a nonexistent field does not resolve.
        let bad = VarRef {
            name: "foo".into(),
            index: None,
            field: Some(Box::new(VarRef::scalar("nope"))),
        };
        assert!(t.resolve(None, &bad).is_none());
    }

    #[test]
    fn nested_block_locals_collected() {
        // a local declared inside an `if` option is still a proctype local.
        let t = table_for(
            "proctype P() {\n  if\n  :: int deep = 3; deep > 0 -> skip\n  :: else -> skip\n  fi\n}\ninit { skip }\n",
        );
        let d = t.lookup(Some("P"), "deep").unwrap();
        assert_eq!(d.type_code, INT);
        assert_eq!(d.context.as_deref(), Some("P"));
    }

    #[test]
    fn init_locals_use_init_context() {
        let t = table_for("init {\n  byte loc = 7;\n  printf(\"%d\", loc)\n}\n");
        let loc = t.lookup(Some(":init:"), "loc").unwrap();
        assert_eq!(loc.type_code, BYTE);
        assert_eq!(loc.context.as_deref(), Some(":init:"));
    }

    #[test]
    fn bare_unsigned_normalizes_to_width_16() {
        // B1: a bare `unsigned` defaults to 16 bits (C `setptype`) — end to end
        // (parser pre-normalizes) for both a top-level symbol and a struct field.
        let t = table_for("unsigned y;\ntypedef U { unsigned u; }\nU v;\ninit { skip }\n");
        assert_eq!(t.lookup(None, "y").unwrap().nbits, 16);
        assert_eq!(t.struct_def("U").unwrap().fields[0].nbits, 16);
        // An explicit width is preserved.
        let t2 = table_for("unsigned w:3;\ninit { skip }\n");
        assert_eq!(t2.lookup(None, "w").unwrap().nbits, 3);
        // Backstop: lowering a width-None UNSIGNED directly (bypassing the parser)
        // still yields 16, so spin-sym never produces a 0-width unsigned.
        let v = VarDecl {
            name: "x".into(),
            width: None,
            array: None,
            init: None,
        };
        let f = lower_var(
            &TypeSpec::Builtin {
                code: UNSIGNED,
                subtype: None,
            },
            &v,
        );
        assert_eq!(f.nbits, 16);
    }

    #[test]
    fn typedef_field_array_size_folds() {
        // B2: struct-field array bounds fold like top-level arrays (`2*3 == 6`),
        // not just literal constants (mirrors `array_length_recorded`).
        let t = table_for("typedef T { byte a[2*3]; }\nT v;\ninit { skip }\n");
        let f = &t.struct_def("T").unwrap().fields[0];
        assert_eq!(f.nel, 6);
        assert!(f.is_array);
    }

    #[test]
    fn overlapping_named_mtype_lists_pick_newest() {
        // B6: on a name shared by two lists, C searches newest-first.
        let mut mt = MtypeTable::default();
        mt.add(Some("a"), &["x".into()]); // older
        mt.add(Some("b"), &["x".into()]); // newer
        assert_eq!(mt.list_of("x"), Some("b"));
        assert_eq!(mt.value_of("x"), Some(1)); // x is the sole member of each
    }

    #[test]
    fn duplicate_mtype_name_dedups_to_one_slot() {
        // B4: a duplicate name must not occupy a second value slot, so name_of
        // never maps two values back to the same name.
        let mut mt = MtypeTable::default();
        mt.add(None, &["a".into(), "b".into(), "a".into()]);
        assert_eq!(mt.lists[0].members.len(), 2); // [a, b] after dedup
        let v = mt.value_of("a").unwrap();
        assert_eq!(mt.name_of("_unnamed_", v), Some("a"));
        let slots_for_a = (1..=mt.lists[0].members.len() as i32)
            .filter(|&i| mt.name_of("_unnamed_", i) == Some("a"))
            .count();
        assert_eq!(slots_for_a, 1);
    }

    #[test]
    fn if_option_locals_share_proctype_scope() {
        // `if`/`do` options have NO `{}`, so their local decls sit at the proctype's
        // own scope (no `bscp` prefix) and two same-named option locals collapse to one
        // context — this matches C (only `{}`/atomic/d_step open a new block scope, which
        // the parser now disambiguates via `disambiguate`/`bscp`, sym.c:50-145). Pins the
        // if-option behavior.
        let t = table_for(
            "proctype P() {\n  if\n  :: byte v = 1; v > 0 -> skip\n  :: byte v = 2; v > 0 -> skip\n  fi\n}\ninit { skip }\n",
        );
        let v = t.lookup(Some("P"), "v").unwrap();
        assert_eq!(v.type_code, BYTE);
        assert_eq!(v.context.as_deref(), Some("P"));
    }

    #[test]
    fn nested_struct_field_resolves_three_deep() {
        // S3: the iterative resolve walks `a.b.c` through nested typedefs.
        let t = table_for(
            "typedef Inner { int n; }\ntypedef Outer { Inner mid; }\nOuter a;\ninit { skip }\n",
        );
        let abc = VarRef {
            name: "a".into(),
            index: None,
            field: Some(Box::new(VarRef {
                name: "mid".into(),
                index: None,
                field: Some(Box::new(VarRef::scalar("n"))),
            })),
        };
        assert_eq!(t.resolve(None, &abc).unwrap().type_code, INT);
    }

    #[test]
    fn bare_mtype_var_none_until_const_assigned() {
        // C sym.c:261: a bare `mtype x` has mtype_name NULL at declaration; only an
        // `x = <mtype-const>` assignment back-fills it (mesg.c:806-818).
        // Never assigned -> None.
        let t = table_for("mtype = { a, b }\nmtype x;\ninit { skip }\n");
        let x = t.lookup(None, "x").unwrap();
        assert_eq!(x.type_code, MTYPE);
        assert_eq!(x.mtype_name, None);
        // Assigned an mtype constant -> the constant's list (the unnamed default here).
        let t = table_for("mtype = { a, b }\nmtype x;\ninit { x = a }\n");
        assert_eq!(
            t.lookup(None, "x").unwrap().mtype_name.as_deref(),
            Some("_unnamed_")
        );
    }

    #[test]
    fn named_mtype_var_records_its_list_at_declaration() {
        let t = table_for("mtype:foo = { a, b }\nmtype:foo y;\ninit { skip }\n");
        assert_eq!(
            t.lookup(None, "y").unwrap().mtype_name.as_deref(),
            Some("foo")
        );
    }

    #[test]
    fn name_of_rejects_nonpositive_values() {
        // N2: a valid mtype value is >= 1; non-positive must be None (not an
        // accidental `None` from a huge wrapped index).
        let mt = table_for("mtype = { a, b }\ninit { skip }\n").mtypes;
        assert_eq!(mt.name_of("_unnamed_", 1), Some("b")); // reverse: b=1, a=2
        assert_eq!(mt.name_of("_unnamed_", 0), None);
        assert_eq!(mt.name_of("_unnamed_", -1), None);
        assert_eq!(mt.name_of("_unnamed_", 99), None); // out of range
    }

    #[test]
    fn globals_include_mtype_variable_but_not_constant() {
        // N3: an mtype *variable* (`mtype x;`) is a printable global; mtype
        // *constants* (`a`, `b`) are excluded from the globals dump.
        let t = table_for("mtype = { a, b }\nmtype x;\nbyte g;\ninit { skip }\n");
        let names: Vec<_> = t.globals().map(|s| s.name.as_str()).collect();
        assert!(names.contains(&"x"), "mtype variable x should be a global");
        assert!(names.contains(&"g"));
        assert!(!names.contains(&"a"), "mtype constant a must be excluded");
        assert!(!names.contains(&"b"), "mtype constant b must be excluded");
    }
}
