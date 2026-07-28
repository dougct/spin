//! User-defined structures (`typedef`) — ports the layout side of `structs.c`.
//!
//! A `typedef NAME { fields }` defines a record type. A variable declared with
//! that type gets `type_code == STRUCT` and a link to its `StructDef`; a field
//! reference `a.b.c` walks the field lists recursively. We only need the *static
//! layout* here (names → types/widths/array lengths); flattening a struct
//! instance into runtime value slots is the simulator's job (Stage C).

use spin_ast::Decl;

use crate::lower_var;

/// One field of a struct, with the same type facts as a [`crate::Symbol`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub type_code: i32,
    pub nbits: i32,
    pub nel: i32,
    pub is_array: bool,
    /// For a `STRUCT` field, the name of its typedef (for nested `a.b.c`).
    pub user_type: Option<String>,
    /// For an `MTYPE` field, its mtype list.
    pub mtype_name: Option<String>,
    /// `Nid` (sym.c:296) of a channel-typed field, assigned in source order when its
    /// `typedef` body is parsed (0 for a non-channel). `getNid` (pangen2.c:1098)
    /// descends a `foo.c` ref to this field's `nid` for the settr `tpe`. Set by
    /// [`crate::build`]'s Nid pass, so `lower_fields` leaves it 0.
    pub nid: i32,
    /// The `= [len] of {types}` initializer of a *channel* field (C's `Symbol.ini`,
    /// mirrored per-instance by `cpnn` at `ini_struct` time, structs.c:342). `Some`
    /// only for an initialized chan field (`chan c = [N] of {…}`); a bare `chan c;`
    /// field is `None` and defaults to `0` (no queue). Drives the per-instance queue
    /// (`qmake`/`addqueue`) for a struct-field channel (§3.6).
    pub chan_init: Option<spin_ast::ChanInit>,
    /// The scalar/array default `= expr` / `= {list}` of a NON-channel field (C's
    /// `Symbol.ini`, copied per instance at `ini_struct` time). `Some` only for a
    /// field with a const-expr default (`typedef T { byte x = 3 }`); the startup init
    /// emits `foo.x = <expr>` (a scalar) or a per-element/broadcast loop (an array)
    /// via `do_var_iniv`. `None` (default `0`) for a bare field or a chan field.
    pub scalar_init: Option<spin_ast::Init>,
    /// The field's visibility prefix (`hidden`/`show`/`local`). C registers each
    /// typedef field in `all_names` with `owner` set (sym.c:128), so `dohidden`
    /// (pangen1.c:868) fatals `cannot hide non-globals` on a `hidden` field — the port
    /// mirrors that via `pang::check_fatals` (M7.5c). Almost always `Vis::None`.
    pub vis: spin_ast::Vis,
    /// Index of the comma-separated declaration this field came from (`chan a, b;` →
    /// both fields share a group; `chan a; chan b;` → distinct groups). Needed because
    /// C's per-instance `cpnn` (structs.c:335-342) assigns channel `Nid`s in POST-order
    /// over the cloned field list, which REVERSES the fields WITHIN one comma group (a
    /// `var_list` `->rgt` chain) while keeping separate declarations (`->lft`) forward.
    /// `struct_field_chan_nids` reads this to reverse chan Nids within each group.
    pub group: u32,
}

/// A typedef's field layout, in declaration order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructDef {
    pub name: String,
    pub fields: Vec<Field>,
}

/// Lower a typedef's declarations into a flat field list. An `mtype` field
/// records its list from the type's `:name` subtype (default `_unnamed_`).
pub fn lower_fields(decls: &[Decl]) -> Vec<Field> {
    let mut fields = Vec::new();
    for (group, d) in decls.iter().enumerate() {
        for v in &d.vars {
            // Same lowering as top-level symbols, so fields and symbols can't
            // drift (B1 `unsigned` width default + B2 array-bound folding).
            let f = lower_var(&d.typ, v);
            // A chan field's `= [N] of {…}` init survives as `chan_init`; a NON-chan
            // field's scalar/array default (`= 3` / `= {1,2}`) survives as
            // `scalar_init` — C copies the field's `Symbol.ini` into each instance at
            // `ini_struct` time (structs.c), so the startup init emits `foo.x = 3`.
            let chan_init = match (f.type_code, &v.init) {
                (crate::CHAN, Some(spin_ast::Init::Chan(ci))) => Some(ci.clone()),
                _ => None,
            };
            let scalar_init = match (f.type_code, &v.init) {
                (crate::CHAN, _) => None,
                (_, Some(init @ (spin_ast::Init::Scalar(_) | spin_ast::Init::Array(_)))) => {
                    Some(init.clone())
                }
                _ => None,
            };
            fields.push(Field {
                name: v.name.clone(),
                type_code: f.type_code,
                nbits: f.nbits,
                nel: f.nel,
                is_array: f.is_array,
                user_type: f.user_type,
                mtype_name: f.mtype_name,
                nid: 0, // assigned by `build`'s source-order Nid pass
                chan_init,
                scalar_init,
                vis: d.vis,
                group: group as u32,
            });
        }
    }
    fields
}
