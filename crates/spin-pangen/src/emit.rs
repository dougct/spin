//! Output buffers + the `ntimes` template emitter (port of `Src/pangen1.c:486-493`).

/// The six in-memory output files. They are filled in the *same statement order*
/// as C's `gensrc()` (plan D3) and flushed to `pan.{c,h,t,m,b,p}` at the end.
#[derive(Debug, Default)]
pub struct Buffers {
    pub tc: Vec<u8>, // pan.c — fd_tc
    pub th: Vec<u8>, // pan.h — fd_th
    pub tt: Vec<u8>, // pan.t — fd_tt
    pub tm: Vec<u8>, // pan.m — fd_tm
    pub tb: Vec<u8>, // pan.b — fd_tb
    pub tp: Vec<u8>, // pan.p — fd_tp
}

/// Emit each fixed template line followed by `\n` (no `%d`/`%%` substitution —
/// the lines are already decoded). Used for the inline-`fprintf` blocks lifted
/// from `Src/pangen2.c` into `templates.rs` (deep-review S1).
pub fn emit_lines(buf: &mut Vec<u8>, lines: &[&str]) {
    for line in lines {
        buf.extend_from_slice(line.as_bytes());
        buf.push(b'\n');
    }
}

/// `#define <name>\t<n>\n` — the common conditional-flag emit (deep-review S3).
pub fn define(buf: &mut Vec<u8>, name: &str, n: i32) {
    use std::io::Write;
    writeln!(buf, "#define {name}\t{n}").unwrap();
}

/// Port of C `ntimes(fd, n, m, c[])` (`Src/pangen1.c:486-493`):
///
/// ```c
/// for (j = 0; c[j]; j++)
///   for (i = n; i < m; i++)
///   { fprintf(fd, c[j], i, i, i, i, i, i); fprintf(fd, "\n"); }
/// ```
///
/// For each template line, for `i` in `n..m`, emit the line with every `%d`
/// replaced by `i` and `%%` by a literal `%`, then a newline. The C call passes
/// `i` as all six varargs, so every `%d` on a line takes the same `i`. Across all
/// of `Src/pangen*.h` the only specifiers are `%d` (47×) and `%%` (1346×) —
/// verified — so a full `printf` is unnecessary.
pub fn ntimes(buf: &mut Vec<u8>, n: i32, m: i32, tmpl: &[&str]) {
    for line in tmpl {
        for i in n..m {
            fmt_line(buf, line, i);
            buf.push(b'\n');
        }
    }
}

/// Expand one template line: `%d` → `i` (decimal, as C `%d` on a 32-bit `int` —
/// FOUND_DIVERGENCES D1/D2), `%%` → `%`, everything else verbatim.
fn fmt_line(buf: &mut Vec<u8>, line: &str, i: i32) {
    let bytes = line.as_bytes();
    let mut k = 0;
    while k < bytes.len() {
        if bytes[k] == b'%' && k + 1 < bytes.len() {
            match bytes[k + 1] {
                b'%' => {
                    buf.push(b'%');
                    k += 2;
                    continue;
                }
                b'd' => {
                    buf.extend_from_slice(i.to_string().as_bytes());
                    k += 2;
                    continue;
                }
                // Any other `%x` (or a trailing lone `%`) is passed through
                // verbatim. This is defensive only: across all of `Src/pangen*.h`
                // the sole specifiers are `%d` and `%%` (verified — see the module
                // doc), so this branch is unreachable for real templates, where C
                // `fprintf` with an unmatched conversion would be UB anyway.
                _ => {}
            }
        }
        buf.push(bytes[k]);
        k += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(n: i32, m: i32, tmpl: &[&str]) -> String {
        let mut buf = Vec::new();
        ntimes(&mut buf, n, m, tmpl);
        String::from_utf8(buf).unwrap()
    }

    #[test]
    fn ntimes_substitutes_counter_and_literal_percent() {
        // Plan §Stage A 8.1a anchor.
        assert_eq!(run(0, 2, &["a%d", "b%%c"]), "a0\na1\nb%c\nb%c\n");
    }

    #[test]
    fn ntimes_emit_once_is_n0_m1() {
        // The common call shape: ntimes(fd, 0, 1, X) emits each line exactly once.
        assert_eq!(run(0, 1, &["hello", "world"]), "hello\nworld\n");
    }

    #[test]
    fn ntimes_repeats_each_d_with_same_counter() {
        // All six varargs are `i`, so multiple %d on a line share the value.
        assert_eq!(run(3, 5, &["x[%d] = %d;"]), "x[3] = 3;\nx[4] = 4;\n");
    }

    #[test]
    fn ntimes_empty_range_emits_nothing() {
        assert_eq!(run(2, 2, &["never"]), "");
    }

    #[test]
    fn ntimes_negative_counter_formats_like_c() {
        assert_eq!(run(-1, 1, &["%d"]), "-1\n0\n");
    }

    #[test]
    fn ntimes_trailing_percent_is_literal() {
        // A lone trailing '%' (no following d/%) has no vararg; pass it through.
        assert_eq!(run(0, 1, &["100%"]), "100%\n");
    }
}
