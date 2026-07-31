//! Symbol-table dump model for `spin -d` (dumptab).
//!
//! C's `symdump` (`sym.c:586`) walks `all_names` (the `Ordered` insertion-order
//! list built in `lookup`, `sym.c:135`) calling `symvar` on each. That order —
//! globals, mtype constants, struct FIELDS (with `owner` set), proctype NAMES,
//! params, body locals, and `for (x in chan)` counters, interleaved by source
//! position — is captured at PARSE time here (the port's post-parse symbol table
//! has already mangled nested-block locals via `disambiguate`, which `-d` does NOT
//! run, so it is the wrong source: `-d` shows the ORIGINAL name with a
//! distinguishing `{scope <bscp>}`). This side-table lives on [`crate::Program`]'s
//! `.5` field; the renderer in `spin-pangen` turns it into `symvar` lines.

/// Type-code constants spin-ast needs to classify a dump symbol. The built-in
/// widths (`BYTE`, `CHAN`, …) live in `spin-lexer` and reach here via the parser;
/// these two opaque codes mirror `spin_sym`/`spin.h` so the renderer's `sputtype`
/// agrees regardless of which crate produced the [`DumpSym`].
pub const STRUCT: i32 = 128;
pub const PROCTYPE: i32 = 300;

/// One message field of a channel's `[N] of { … }` initializer, for the trailing
/// field block `symvar` prints for a `CHAN` (`sym.c:564-576`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChanField {
    /// The field's type code (`BYTE`/`MTYPE`/…), or [`STRUCT`] for a `struct T` field.
    pub type_code: i32,
    /// For a `STRUCT` field, the typedef name printed as `struct <name>`.
    pub struct_name: Option<String>,
}

/// One entry of C's `all_names`, carrying exactly what `symvar` (`sym.c:528`) needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DumpSym {
    /// Type/width code driving `puttype` (`sym.c:518`). A code `puttype` cannot name
    /// (a bare typedef NAME's type-0, `LABEL`) is never recorded — such symbols
    /// produce no `symvar` line.
    pub type_code: i32,
    /// The ORIGINAL (pre-`disambiguate`) name, as `-d` prints it.
    pub name: String,
    /// A struct FIELD's owning typedef (`sp->owner`, `sym.c:536`), else `None`.
    pub owner: Option<String>,
    /// Owning process (`sp->context`): `None` for a global / struct field, else the
    /// proctype / `:init:` / `:never:` / claim name.
    pub context: Option<String>,
    /// Element count (`sp->nel`): 1 for a scalar, the array bound otherwise.
    pub nel: i32,
    /// An explicit `[N]` was given (`sp->isarray`) — drives the `[nel]` suffix and
    /// the `<array>` kind even when `nel == 1`.
    pub is_array: bool,
    /// `eval(sp->ini)` (`sym.c:545`): the scalar initializer value, or a `CHAN`'s
    /// buffer size. For an `MTYPE` symbol the renderer overrides this with the
    /// constant's number (`mtype` variables keep `0`). Unused for a `STRUCT`.
    pub val: i32,
    /// For a `STRUCT` symbol, the typedef name printed in the value column
    /// (`sp->Snm`, `sym.c:542`).
    pub struct_name: Option<String>,
    /// 1-based formal-parameter position (C's `formdump` overloads `Nid = -pos`,
    /// `sched.c:181`, printed as `<parameter pos>`). `0` for a non-parameter.
    pub param_pos: i32,
    /// For a `CHAN`, the `[N] of { … }` message field types (empty for a bare or
    /// parameter channel — `symvar` still prints the `\t0\t` count block).
    pub chan_fields: Vec<ChanField>,
    /// Block scope (`sp->bscp`): `_` for a global / struct field / param, else the
    /// `_<seq>_` path (C's `set_cur_scope` `if (context)` guard, `spinlex.c:1326`).
    pub bscp: String,
    /// `Some(channel-name)` marks a `for (x in <chan>)` counter (`_f0r_t3mp`): the
    /// renderer sizes it `BYTE`/`SHORT` off that channel's buffer (`flow.c:1002`).
    pub for_temp_chan: Option<String>,
}

/// One `labtab` entry for `dumplabels` (`spin -d`, flow.c:1141), captured at PARSE time
/// in creation order (C's `set_lab` prepends, so `dumplabels` walks newest-first — the
/// renderer reverses this list). The element `seqno` is joined in from the flow graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DumpLabel {
    /// The label name (`l->s->name`); a `:`-prefixed internal name is not recorded.
    pub name: String,
    /// The owning process (`l->c->name`): proctype / `:init:` / `:never:` / claim.
    pub ctx: String,
    /// Block scope (`l->s->bscp`, [`DumpSym::bscp`]).
    pub scope: String,
    /// Inline-instance id (`l->uiid`, spinlex.c:353): 0 outside any inline, printed as
    /// `<ctx i<uiid>>` when nonzero.
    pub uiid: u32,
}
