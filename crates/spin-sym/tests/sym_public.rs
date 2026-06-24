//! Unit tests for `spin-sym`'s PUBLIC API (`cast_val`, the type-code helpers,
//! `MtypeTable`, and `build`/`SymbolTable`/`resolve`). These complement the
//! in-crate `#[cfg(test)]` cases by hitting width-masking edges and scope/
//! resolution shapes through the stable public surface only. All numeric facts
//! mirror `vars.c::cast_val` and `sym.c`/`structs.c` (C `int` is 32-bit).

use spin_parser::parse_program;
use spin_sym::{
    build, cast_val, type_name, MtypeTable, BIT, BYTE, CHAN, INT, MTYPE, SHORT, STRUCT, UNSIGNED,
};

// ---- cast_val width masking edges -----------------------------------------

#[test]
fn cast_val_byte_wrap_edges() {
    assert_eq!(cast_val(BYTE, 256, 0), (0, true)); // exactly one above max
    assert_eq!(cast_val(BYTE, 257, 0), (1, true));
    assert_eq!(cast_val(BYTE, 0, 0), (0, false));
    assert_eq!(cast_val(BYTE, 128, 0), (128, false)); // high bit, still in range
    assert_eq!(cast_val(BYTE, -256, 0), (0, true));
}

#[test]
fn cast_val_bit_keeps_only_low_bit() {
    assert_eq!(cast_val(BIT, 0, 0), (0, false));
    assert_eq!(cast_val(BIT, 1, 0), (1, false));
    assert_eq!(cast_val(BIT, 4, 0), (0, true));
    assert_eq!(cast_val(BIT, -1, 0), (1, true)); // -1 & 1 == 1
}

#[test]
fn cast_val_short_signed_wrap() {
    assert_eq!(cast_val(SHORT, -32768, 0), (-32768, false)); // min, in range
    assert_eq!(cast_val(SHORT, -32769, 0), (32767, true)); // wraps to max
    assert_eq!(cast_val(SHORT, 65535, 0), (-1, true)); // 0xFFFF -> -1
    assert_eq!(cast_val(SHORT, 65536, 0), (0, true));
}

#[test]
fn cast_val_int_and_chan_never_truncate() {
    assert_eq!(cast_val(INT, i32::MIN, 0), (i32::MIN, false));
    assert_eq!(cast_val(INT, i32::MAX, 0), (i32::MAX, false));
    assert_eq!(cast_val(INT, -1, 0), (-1, false));
    assert_eq!(cast_val(CHAN, 12345, 0), (12345, false));
}

#[test]
fn cast_val_unsigned_widths() {
    // 1-bit unsigned behaves like a bit.
    assert_eq!(cast_val(UNSIGNED, 3, 1), (1, true));
    assert_eq!(cast_val(UNSIGNED, 2, 1), (0, true));
    // 8-bit unsigned behaves like a byte mask.
    assert_eq!(cast_val(UNSIGNED, 256, 8), (0, true));
    assert_eq!(cast_val(UNSIGNED, 255, 8), (255, false));
    // 16-bit unsigned keeps low 16 bits, unsigned (0xFFFF stays positive).
    assert_eq!(cast_val(UNSIGNED, 0x1FFFF, 16), (0xFFFF, true));
    assert_eq!(cast_val(UNSIGNED, 0xFFFF, 16), (0xFFFF, false));
}

// ---- type_name ------------------------------------------------------------

#[test]
fn type_name_covers_all_codes() {
    assert_eq!(type_name(BIT), "bit");
    assert_eq!(type_name(BYTE), "byte");
    assert_eq!(type_name(SHORT), "short");
    assert_eq!(type_name(INT), "int");
    assert_eq!(type_name(UNSIGNED), "unsigned");
    assert_eq!(type_name(CHAN), "chan");
    assert_eq!(type_name(MTYPE), "mtype");
    assert_eq!(type_name(STRUCT), "struct");
    assert_eq!(type_name(-999), "value"); // fallback
}

// ---- MtypeTable name/value round-trips ------------------------------------

#[test]
fn mtype_name_of_out_of_range_is_none() {
    let mut mt = MtypeTable::default();
    mt.add(None, &["a".into(), "b".into(), "c".into()]);
    // members reversed: c=1,b=2,a=3
    assert_eq!(mt.name_of("_unnamed_", 1), Some("c"));
    assert_eq!(mt.name_of("_unnamed_", 3), Some("a"));
    assert_eq!(mt.name_of("_unnamed_", 4), None);
    assert_eq!(mt.name_of("_unnamed_", 0), None);
    assert_eq!(mt.name_of("missing_list", 1), None);
}

#[test]
fn mtype_value_searches_all_lists() {
    let mut mt = MtypeTable::default();
    mt.add(Some("colors"), &["red".into(), "blue".into()]);
    mt.add(Some("dirs"), &["up".into(), "down".into()]);
    // Each list numbers from 1 independently.
    assert_eq!(mt.value_of("blue"), Some(1));
    assert_eq!(mt.value_of("red"), Some(2));
    assert_eq!(mt.value_of("down"), Some(1));
    assert_eq!(mt.value_of("up"), Some(2));
    assert_eq!(mt.list_of("red"), Some("colors"));
    assert_eq!(mt.list_of("down"), Some("dirs"));
    assert_eq!(mt.list_of("nope"), None);
}

// ---- build(): scope, globals filter, struct resolution --------------------

#[test]
fn build_separates_local_and_global_scopes() {
    let t =
        build(&parse_program("byte x = 1;\nproctype P() { byte x = 2 }\ninit { skip }\n").unwrap());
    // The global x has no context; P's x is scoped to P.
    let g = t.lookup(None, "x").unwrap();
    assert_eq!(g.context, None);
    assert_eq!(g.type_code, BYTE);
    let local = t.lookup(Some("P"), "x").unwrap();
    assert_eq!(local.context.as_deref(), Some("P"));
}

#[test]
fn build_globals_excludes_mtype_consts_and_proctypes() {
    let t = build(
        &parse_program(
            "mtype = { red, green };\nbyte g;\nproctype Worker() { skip }\ninit { skip }\n",
        )
        .unwrap(),
    );
    let names: Vec<&str> = t.globals().map(|s| s.name.as_str()).collect();
    // Only the real data global `g` is dumped; mtype consts and the proctype name
    // are filtered out.
    assert_eq!(names, vec!["g"]);
}

#[test]
fn build_resolves_struct_field_chain() {
    let t = build(
        &parse_program(
            "typedef Inner { byte y };\ntypedef Outer { Inner b };\nOuter a;\ninit { skip }\n",
        )
        .unwrap(),
    );
    // a.b.y resolves to a byte leaf.
    let vr = spin_ast::VarRef {
        name: "a".into(),
        index: None,
        field: Some(Box::new(spin_ast::VarRef {
            name: "b".into(),
            index: None,
            field: Some(Box::new(spin_ast::VarRef {
                name: "y".into(),
                index: None,
                field: None,
            })),
        })),
    };
    let info = t.resolve(None, &vr).expect("resolve a.b.y");
    assert_eq!(info.type_code, BYTE);
    // A non-existent field does not resolve.
    let bad = spin_ast::VarRef {
        name: "a".into(),
        index: None,
        field: Some(Box::new(spin_ast::VarRef {
            name: "nope".into(),
            index: None,
            field: None,
        })),
    };
    assert!(t.resolve(None, &bad).is_none());
}

#[test]
fn build_array_length_is_folded() {
    let t = build(&parse_program("byte a[5];\ninit { skip }\n").unwrap());
    let a = t.lookup(None, "a").unwrap();
    assert!(a.is_array);
    assert_eq!(a.nel, 5);
}
