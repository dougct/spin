//! ProMeLa type/width codes and value masking — ports the relevant bits of
//! `spin.h` (the `#define`d type codes) and `vars.c::cast_val`.
//!
//! A `Symbol`'s `type` field holds one of these codes. For the integer types the
//! numeric value *is* the bit width (`BIT`=1, `BYTE`=8, `SHORT`=16, `INT`=32),
//! a convenient C trick; the others (`CHAN`, `MTYPE`, `STRUCT`, …) are opaque
//! tags. We reuse the lexer's constants so there is a single source of truth.

pub use spin_lexer::{BIT, BYTE, CHAN, INT, MTYPE, SHORT, UNSIGNED};

/// User-defined structure (`typedef`) — `spin.h:250`.
pub const STRUCT: i32 = 128;
/// A proctype name — `y.tab.h` token id, reused as the symbol type tag.
pub const PROCTYPE: i32 = 300;
/// A label name — `y.tab.h:21`.
pub const LABEL: i32 = 277;
/// Predefined name (`_pid`, `_last`, …) — `spin.h:242`.
pub const PREDEF: i32 = 3;

/// Human-readable type name for diagnostics. This is intentionally *not* C's
/// padded `sputtype` output (`sym.c:498`, e.g. `"bit   "`); do not use it for
/// byte-for-byte oracle formatting.
pub fn type_name(code: i32) -> &'static str {
    match code {
        UNSIGNED => "unsigned",
        BIT => "bit",
        BYTE => "byte",
        CHAN => "chan",
        SHORT => "short",
        INT => "int",
        MTYPE => "mtype",
        STRUCT => "struct",
        PROCTYPE => "proctype",
        LABEL => "label",
        _ => "value",
    }
}

/// Mask a value to a type's storage width, exactly as `vars.c::cast_val` does
/// (C `int` is 32-bit, so we mirror that with `i32`).
///
/// Returns `(masked, truncated)`; `truncated` is true when the stored value
/// differs from the input — the oracle emits a "value truncated in assignment"
/// warning in that case. `nbits` is only consulted for `UNSIGNED`.
pub fn cast_val(code: i32, v: i32, nbits: i32) -> (i32, bool) {
    let masked = match code {
        // PREDEF / INT / CHAN keep the full 32-bit value.
        PREDEF | INT | CHAN => v,
        SHORT => v as i16 as i32,
        // BYTE and MTYPE are stored as an unsigned byte.
        BYTE | MTYPE => (v as u8) as i32,
        BIT => v & 1,
        UNSIGNED => {
            // C: `v & (~0u >> (32 - w))` — the low `w` bits, unsigned. `setptype`
            // and `norm_nbits` guarantee `1 <= w <= 32`, so the shift is
            // well-defined (`w == 32` → `>> 0`). C's `cast_val(UNSIGNED, _, 0)` is
            // `fatal("cannot happen")`; we never reach it because the width is
            // normalized to 16 before any symbol is built.
            debug_assert!((1..=32).contains(&nbits), "cast_val unsigned w={nbits}");
            let w = nbits as u32;
            (v as u32 & (u32::MAX >> (32 - w))) as i32
        }
        // Anything else (e.g. STRUCT handled elsewhere) is left as-is.
        _ => v,
    };
    (masked, masked != v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_wraps_mod_256() {
        assert_eq!(cast_val(BYTE, 300, 0), (44, true));
        assert_eq!(cast_val(BYTE, 255, 0), (255, false));
        assert_eq!(cast_val(BYTE, -1, 0), (255, true));
    }

    #[test]
    fn bit_is_low_bit() {
        assert_eq!(cast_val(BIT, 1, 0), (1, false));
        assert_eq!(cast_val(BIT, 2, 0), (0, true));
        assert_eq!(cast_val(BIT, 3, 0), (1, true));
    }

    #[test]
    fn short_is_16bit_signed() {
        assert_eq!(cast_val(SHORT, 32767, 0), (32767, false));
        assert_eq!(cast_val(SHORT, 32768, 0), (-32768, true));
    }

    #[test]
    fn int_and_chan_keep_full_width() {
        assert_eq!(cast_val(INT, 1 << 30, 0), (1 << 30, false));
        assert_eq!(cast_val(CHAN, -5, 0), (-5, false));
    }

    #[test]
    fn unsigned_keeps_low_w_bits() {
        // 3-bit unsigned: keep low 3 bits.
        assert_eq!(cast_val(UNSIGNED, 0b1010, 3), (0b010, true));
        assert_eq!(cast_val(UNSIGNED, 0b101, 3), (0b101, false));
        // 31-bit unsigned width edge.
        assert_eq!(cast_val(UNSIGNED, i32::MAX, 31), (i32::MAX, false));
        // 16-bit unsigned (the bare-`unsigned` default): oracle `70000 & 0xFFFF`.
        assert_eq!(cast_val(UNSIGNED, 70000, 16), (4464, true));
        // 32-bit unsigned (`>> 0`) keeps the full value.
        assert_eq!(cast_val(UNSIGNED, -1, 32), (-1, false));
    }
}
