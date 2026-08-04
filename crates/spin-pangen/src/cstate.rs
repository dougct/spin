//! `c_state` / `c_track` tracked-state emission (`spinlex.c`'s `c_add_*` family).
//!
//! C stores each `c_state "decl" "scope" ["ival"]` / `c_track "obj" "size"
//! ["Matched"...]` with the STRING quotes intact, then strips them to spaces
//! *in place* (`c_add_def`, spinlex.c:721-726) before the state-vector / init /
//! update emitters run. This port keeps the parsed inner text (no quotes) and
//! re-adds the two quote positions as spaces via [`stripped`], reproducing the
//! same ` int shared ` form byte-for-byte.
//!
//! Scopes: `Global` (a `now.` state-vector member), `Local <proctype>` (a member
//! of that proctype's `P` struct), `Hidden` (a bare C global outside the vector),
//! and — for `c_track` — a tracked memory region copied into `now.c_state[]` (or
//! the unmatched `c_stack[]` for `[Un]Matched`/`StackOnly`).

use std::io::Write;

use spin_ast::CState;

use crate::facts::{is_std_scope, ModelFacts};

/// C's in-place quote strip: the STRING's surrounding `"` become spaces, so the
/// inner text gains a leading and trailing space (` int shared `). Used for the obj
/// (`c_add_def`) and scope/size, whose only mangling is the outer quotes.
fn stripped(inner: &str) -> String {
    format!(" {inner} ")
}

/// `c_add_globinit`'s initializer transform (spinlex.c:505-510): over the STRING
/// (outer quotes included), each `"` becomes a space and each `\` becomes a space
/// that *skips the following char* (kept verbatim). So `"\"hi\""` → `  "hi " ` — a
/// valid C string init. (A numeric ival like `17` reduces to ` 17 `, same as the
/// plain strip, which is why the corpus never exposed the difference.)
fn globinit_ival(inner: &str) -> String {
    let cs: Vec<char> = format!("\"{inner}\"").chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        match cs[i] {
            '"' => out.push(' '),
            '\\' => {
                out.push(' ');
                i += 1;
                if let Some(&c) = cs.get(i) {
                    out.push(c); // the escaped char is kept unprocessed
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    out
}

/// `c_add_locinit`'s initializer transform (spinlex.c:541-543): like
/// [`globinit_ival`] but with NO backslash handling — only `"` → space (a `\` is
/// kept). C deliberately differs here from globinit.
fn locinit_ival(inner: &str) -> String {
    format!("\"{inner}\"").replace('"', " ")
}

/// The `c_state`/`c_track` entries whose scope is `Global`.
fn globals(f: &ModelFacts) -> impl Iterator<Item = &CState> {
    f.c_states
        .iter()
        .rev()
        .filter(|c| !c.track && c.scope == "Global")
}

/// `c_track` entries (the `c_tracked` list, reverse source order).
fn tracked(f: &ModelFacts) -> impl Iterator<Item = &CState> {
    f.c_states.iter().rev().filter(|c| c.track)
}

/// A `c_track` uses the unmatched stack iff its marker is `[Un]Matched`/`StackOnly`
/// (spinlex.c:410-418) — else `Matched`/none is the default (ival == ZS).
fn is_stack(c: &CState) -> bool {
    matches!(
        c.ival.as_deref(),
        Some("UnMatched" | "unMatched" | "StackOnly")
    )
}

/// `jump_etc` (spinlex.c:446): given a stripped C declaration (` int **q `), return
/// the variable-name-onward slice (`q `) — skipping an optional `enum`/`unsigned`
/// two-word type, the type name, and any `*` decorations. `None` on a malformed
/// decl or an unsupported array initializer. Used to build the `now.<name>` /
/// `((P*)_this)-><name>` target in globinit/locinit.
fn jump_etc(c: &CState) -> Option<String> {
    let name = jump_etc_name(c)?;
    // An array target needs a brace initializer, else c_state errors (spinlex.c:480).
    if name.contains('[') && c.ival.as_deref().is_none_or(|v| !v.contains('{')) {
        return None;
    }
    Some(name)
}

/// The `p` slice C's `jump_etc` computes BEFORE its array-init check: the declaration
/// with the type name, `enum`/`unsigned` prefix, and `*` decorations skipped (` int
/// **q ` -> `q `). `None` on a malformed decl. Shared by [`jump_etc`] and
/// [`array_init_error`] so the M7.5d diagnostic sees the exact `%s` C prints.
fn jump_etc_name(c: &CState) -> Option<String> {
    let s = stripped(&c.obj);
    let b = s.as_bytes();
    let mut p = 0usize;
    let skip_white = |b: &[u8], mut i: usize| {
        while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
            i += 1;
        }
        i
    };
    let skip_nonwhite = |b: &[u8], mut i: usize| {
        while i < b.len() && b[i] != b' ' && b[i] != b'\t' {
            i += 1;
        }
        i
    };
    p = skip_white(b, p);
    let mut q: Option<usize> = None;
    if s[p..].starts_with("enum ") {
        p = skip_white(b, p + "enum".len() + 1);
    }
    if s[p..].starts_with("unsigned ") {
        p += "unsigned".len() + 1;
        p = skip_white(b, p);
        q = Some(p);
    }
    p = skip_nonwhite(b, p); // type name
    p = skip_white(b, p);
    while p < b.len() && b[p] == b'*' {
        p += 1; // decorations
    }
    p = skip_white(b, p);
    if p >= b.len() {
        // `unsigned` with an implied `int` — the name is where `unsigned`'s
        // whitespace ended; else a malformed decl.
        p = q?;
    }
    Some(s[p..].to_string())
}

/// The `%s` C passes to `non_fatal("array initialization error, c_state (%s)")`
/// (spinlex.c:484) when this c_state declares an ARRAY target with no brace
/// initializer — the M7.5d diagnostic. `None` when it is well-formed (or not an
/// array). Mirrors [`jump_etc`]'s array check on the same name slice, so the
/// diagnostic fires exactly when `jump_etc` bails.
pub(crate) fn array_init_error(c: &CState) -> Option<String> {
    let name = jump_etc_name(c)?;
    if name.contains('[') && c.ival.as_deref().is_none_or(|v| !v.contains('{')) {
        Some(name)
    } else {
        None
    }
}

// ---- pan.h (state vector / proc struct / stack) ----------------------------

/// `c_add_sv` (spinlex.c:597): the `Global` c_state members and the tracked
/// `c_state[…]` array, appended to the `State` vector after `doglobal`. The
/// `has_track` return is precomputed in [`ModelFacts`].
pub(crate) fn add_sv(b: &mut Vec<u8>, f: &ModelFacts) {
    if f.c_states.is_empty() {
        return;
    }
    // Global members.
    for c in globals(f) {
        writeln!(b, "\t{};", stripped(&c.obj)).unwrap();
    }
    if !f.has_track {
        return;
    }
    // The tracked `c_state[...]` array: each obsolete c_state + each Matched c_track
    // contributes its size expression, joined by `+` (or `4` if none, e.g. all
    // c_tracks are unmatched → they live in `c_stack[]` instead).
    b.extend_from_slice(b"\tuchar c_state[");
    let mut cnt = 0;
    for c in f
        .c_states
        .iter()
        .rev()
        .filter(|c| !c.track && !is_std_scope(&c.scope))
    {
        write!(
            b,
            "{}sizeof({})",
            if cnt == 0 { "" } else { "+" },
            stripped(&c.obj)
        )
        .unwrap();
        cnt += 1;
    }
    for c in tracked(f).filter(|c| !is_stack(c)) {
        write!(
            b,
            "{}{}",
            if cnt == 0 { "" } else { "+" },
            stripped(&c.scope)
        )
        .unwrap();
        cnt += 1;
    }
    if cnt == 0 {
        b.extend_from_slice(b"4");
    }
    b.extend_from_slice(b"];\n");
}

/// `c_add_loc` (spinlex.c:692): the `Local <proctype>` c_state members of proctype
/// `pname`, appended to its `P` struct. Reproduces the frozen oracle's leftover
/// `/* XXX ... XXX */` debug line, emitted for every local c_state (whether or not
/// it belongs to this proctype).
pub(crate) fn add_loc(b: &mut Vec<u8>, f: &ModelFacts, pname: &str) {
    if f.c_states.is_empty() {
        return;
    }
    let buf = format!("{pname} ");
    for c in f
        .c_states
        .iter()
        .rev()
        .filter(|c| !c.track && c.scope.starts_with("Local"))
    {
        let scope = stripped(&c.scope); // ` Local P `
        let p = &scope[" Local".len()..]; // ` P `
        let obj = stripped(&c.obj);
        writeln!(
            b,
            "/* XXX p=<{p}>, s=<{pname}>, buf=<{buf}> r->s->name=<{obj}>XXX */"
        )
        .unwrap();
        let p = p.trim_start_matches([' ', '\t']); // `P `
        if p == buf || (p.starts_with("init") && buf.starts_with(":init:")) {
            writeln!(b, "\t{obj};").unwrap();
        }
    }
}

/// `c_stack_size` (spinlex.c:644): the `StackSize` define body — the sum of the
/// unmatched `c_track` sizes, or `WS` when there is no unmatched stack.
pub(crate) fn stack_size(b: &mut Vec<u8>, f: &ModelFacts) {
    let mut cnt = 0;
    for c in tracked(f).filter(|c| is_stack(c)) {
        write!(
            b,
            "{}{}",
            if cnt == 0 { "" } else { "+" },
            stripped(&c.scope)
        )
        .unwrap();
        cnt += 1;
    }
    if cnt == 0 {
        b.extend_from_slice(b"WS");
    }
}

/// `c_add_stack` (spinlex.c:660): the `uchar c_stack[StackSize];` state-vector
/// member, present only when there is an unmatched stack.
pub(crate) fn add_stack(b: &mut Vec<u8>, f: &ModelFacts) {
    if f.has_stack != 0 {
        b.extend_from_slice(b"\tuchar c_stack[StackSize];\n");
    }
}

// ---- pan.c (hidden decls / update-revert / init) ---------------------------

/// `c_add_hidden` (spinlex.c:679): the `Hidden` c_state globals, as bare C decls
/// (the opening quote skipped, the closing quote → space): `int h ;\t/* Hidden */`.
pub(crate) fn add_hidden(b: &mut Vec<u8>, f: &ModelFacts) {
    for c in f
        .c_states
        .iter()
        .rev()
        .filter(|c| !c.track && c.scope == "Hidden")
    {
        writeln!(b, "{} ;\t/* Hidden */", c.obj).unwrap();
    }
}

/// `c_add_def` (spinlex.c:716): the `c_stack`/`c_update`/`c_unstack`/`c_revert`
/// tracking routines, wrapped in `#if defined(C_States) && (HAS_TRACK==1)`. Their
/// bodies `memcpy` each tracked region to/from `p_t_r`; with no c_track the bodies
/// are empty (byte-identical to the no-embedded-C corpus form).
/// `plunk_c_fcts` under `-S2` (spinlex.c:878-882): at the point it is called `hastrack`
/// still holds its initial `1` (c_preview runs later), so `separate == 2 && hastrack` is
/// true and it emits just `c_add_def`'s early-return form — the `#if … #endif` wrapper
/// plus any `c_added` state externs (pangen `c_add_def`, spinlex.c:308-312). The corpus
/// has no embedded C, so this is the bare two-line `#if`/`#endif` (matching pan_t.c). A
/// `c_added` global c_state under `-S2` is a documented residual (the extern block, like
/// the default `add_def`, is not modeled).
pub(crate) fn add_def_sep2(b: &mut Vec<u8>) {
    b.extend_from_slice(b"#if defined(C_States) && (HAS_TRACK==1)\n#endif\n");
}

pub(crate) fn add_def(b: &mut Vec<u8>, f: &ModelFacts) {
    b.extend_from_slice(b"#if defined(C_States) && (HAS_TRACK==1)\n");
    // The extern block (obsolete tracked c_state) — unsupported; none in practice.
    let has_stack = f.has_stack != 0;
    if has_stack {
        b.extend_from_slice(b"int cpu_printf(const char *, ...);\n");
        b.extend_from_slice(b"void\nc_stack(uchar *p_t_r)\n{\n#ifdef VERBOSE\n\tcpu_printf(\"c_stack %u\\n\", p_t_r);\n#endif\n");
        for c in tracked(f).filter(|c| is_stack(c)) {
            copy_to(b, c);
        }
        b.extend_from_slice(b"}\n\n");
    }
    // c_update: copy each Matched c_track (ival == ZS) into the vector.
    b.extend_from_slice(b"void\nc_update(uchar *p_t_r)\n{\n#ifdef VERBOSE\n\tprintf(\"c_update %p\\n\", p_t_r);\n#endif\n");
    for c in tracked(f).filter(|c| !is_stack(c)) {
        copy_to(b, c);
    }
    b.extend_from_slice(b"}\n");
    if has_stack {
        b.extend_from_slice(b"void\nc_unstack(uchar *p_t_r)\n{\n#ifdef VERBOSE\n\tcpu_printf(\"c_unstack %u\\n\", p_t_r);\n#endif\n");
        for c in tracked(f).filter(|c| is_stack(c)) {
            copy_from_nomemset(b, c);
        }
        b.extend_from_slice(b"}\n");
    }
    // c_revert: copy each Matched c_track back out of the vector.
    b.extend_from_slice(b"void\nc_revert(uchar *p_t_r)\n{\n#ifdef VERBOSE\n\tprintf(\"c_revert %p\\n\", p_t_r);\n#endif\n");
    for c in tracked(f).filter(|c| !is_stack(c)) {
        copy_from(b, c);
    }
    b.extend_from_slice(b"}\n");
    b.extend_from_slice(b"#endif\n");
}

/// `if (obj) memcpy(p_t_r, obj, size); else memset(p_t_r, 0, size); p_t_r += size;`
fn copy_to(b: &mut Vec<u8>, c: &CState) {
    let (obj, sz) = (stripped(&c.obj), stripped(&c.scope));
    write!(b, "\tif({obj})\n\t\tmemcpy(p_t_r, {obj}, {sz});\n\telse\n\t\tmemset(p_t_r, 0, {sz});\n\tp_t_r += {sz};\n").unwrap();
}

/// `if (obj) memcpy(obj, p_t_r, size); p_t_r += size;` (c_revert / c_unstack).
fn copy_from(b: &mut Vec<u8>, c: &CState) {
    let (obj, sz) = (stripped(&c.obj), stripped(&c.scope));
    write!(
        b,
        "\tif({obj})\n\t\tmemcpy({obj}, p_t_r, {sz});\n\tp_t_r += {sz};\n"
    )
    .unwrap();
}

/// c_unstack uses the same body as c_revert (no memset).
fn copy_from_nomemset(b: &mut Vec<u8>, c: &CState) {
    copy_from(b, c);
}

/// The M7.5d `array initialization error, c_state (%s)` diagnostics (spinlex.c:484):
/// C's `jump_etc` fires the `non_fatal` inside `c_add_globinit` for each Global/Hidden
/// c_state that has an initializer but declares an array with no brace init. Mirror
/// that iteration EXACTLY — reverse declaration order, `ival.is_some()`, non-track,
/// scope Global or Hidden — so the diagnostic count/order matches (a no-ival array
/// c_state is skipped by the `ival.is_some()` filter, hence never warned). A LOCAL
/// c_state warns from `c_add_locinit`, but a Local c_state with a bad array init also
/// diverges in pan.* (a pre-existing embedded-C gap, OUTSIDE M7.5d's "pan.* already
/// match" premise), so it is left as a documented residual — no corpus/fuzzer hits.
pub(crate) fn array_init_diags(f: &ModelFacts) -> Vec<spin_ast::Diagnostic> {
    f.c_states
        .iter()
        .rev()
        .filter(|c| !c.track && c.ival.is_some() && (c.scope == "Global" || c.scope == "Hidden"))
        .filter_map(|c| {
            array_init_error(c).map(|p| spin_ast::Diagnostic::NonFatal {
                line: c.line,
                file: c.file.clone(),
                msg: format!("array initialization error, c_state ({p})"),
                counts: true,
            })
        })
        .collect()
}

/// `c_add_globinit` (spinlex.c:494): the `globinit()` body — `now.<name> = <ival>;`
/// for each Global c_state with an initializer, `<name> = <ival>;` (no `now.`) for
/// each Hidden one.
pub(crate) fn add_globinit(b: &mut Vec<u8>, f: &ModelFacts) {
    b.extend_from_slice(b"void\nglobinit(void)\n{\n");
    for c in f
        .c_states
        .iter()
        .rev()
        .filter(|c| !c.track && c.ival.is_some())
    {
        let ival = globinit_ival(c.ival.as_deref().unwrap());
        if c.scope == "Global" {
            if let Some(p) = jump_etc(c) {
                writeln!(b, "\tnow.{p} = {ival};").unwrap();
            }
        } else if c.scope == "Hidden" {
            if let Some(p) = jump_etc(c) {
                writeln!(b, "\t{p} = {ival};").unwrap();
            }
        }
    }
    b.extend_from_slice(b"}\n");
}

/// `c_add_locinit` (spinlex.c:531): the `locinit<tn>(int h)` body — assign each
/// `Local <pname>` c_state with an initializer into that proctype's `P` struct.
pub(crate) fn add_locinit(b: &mut Vec<u8>, f: &ModelFacts, tpnr: i32, pname: &str) {
    write!(b, "void\nlocinit{tpnr}(int h)\n{{\n").unwrap();
    let mut frst = true;
    for c in f
        .c_states
        .iter()
        .rev()
        .filter(|c| !c.track && c.ival.is_some() && c.scope.starts_with("Local"))
    {
        // The scope's proctype part (`Local <name>`) must match `pname`.
        let name = c.scope.strip_prefix("Local").map(str::trim).unwrap_or("");
        if name != pname {
            continue;
        }
        if let Some(p) = jump_etc(c) {
            if frst {
                b.extend_from_slice(b"\tuchar *_this = pptr(h);\n");
                frst = false;
            }
            let ival = locinit_ival(c.ival.as_deref().unwrap());
            writeln!(b, "\t\t((P{tpnr} *)_this)->{p} = {ival};").unwrap();
        }
    }
    b.extend_from_slice(b"}\n");
}
