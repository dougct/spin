//! User-defined structures (`typedef`) — ports the layout side of `structs.c`.
//!
//! A `typedef NAME { fields }` defines a record type. A variable declared with
//! that type gets `type_code == STRUCT` and a link to its `StructDef`; a field
//! reference `a.b.c` walks the field lists recursively. We only need the *static
//! layout* here (names → types/widths/array lengths); flattening a struct
//! instance into runtime value slots is the simulator's job (Stage C).

use spin_ast::Decl;

use crate::{type_code_of, STRUCT};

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
        let (code, user_type) = type_code_of(&d.typ);
        for v in &d.vars {
            let mut nel = 1;
            let is_array = v.array.is_some();
            if let Some(arr) = &v.array {
                if let spin_ast::Expr::Const(n) = arr.as_ref() {
                    nel = *n as i32;
                }
            }
            let mtype_name = if code == crate::MTYPE {
                // A bare `mtype` field belongs to the default list; a typed
                // `mtype:foo` field carries its list as the type's subtype.
                Some(mtype_subtype(&d.typ).unwrap_or("_unnamed_").to_string())
            } else {
                None
            };
            fields.push(Field {
                name: v.name.clone(),
                type_code: code,
                nbits: v.width.unwrap_or(0) as i32,
                nel,
                is_array,
                user_type: if code == STRUCT {
                    user_type.clone()
                } else {
                    None
                },
                mtype_name,
            });
        }
    }
    fields
}

/// The `:name` subtype of an `mtype` type spec, if any.
fn mtype_subtype(ts: &spin_ast::TypeSpec) -> Option<&str> {
    match ts {
        spin_ast::TypeSpec::Builtin { subtype, .. } => subtype.as_deref(),
        spin_ast::TypeSpec::User(_) => None,
    }
}
