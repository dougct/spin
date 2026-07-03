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
    for d in decls {
        for v in &d.vars {
            // Same lowering as top-level symbols, so fields and symbols can't
            // drift (B1 `unsigned` width default + B2 array-bound folding).
            let f = lower_var(&d.typ, v);
            fields.push(Field {
                name: v.name.clone(),
                type_code: f.type_code,
                nbits: f.nbits,
                nel: f.nel,
                is_array: f.is_array,
                user_type: f.user_type,
                mtype_name: f.mtype_name,
                nid: 0, // assigned by `build`'s source-order Nid pass
            });
        }
    }
    fields
}
