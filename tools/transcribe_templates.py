#!/usr/bin/env python3
"""Transcribe Spin's pangen template arrays into a Rust source file.

The `Src/pangen1.h .. pangen7.h` files are not headers: each holds one or more
`static const char *NAME[] = { "...", "...", };` arrays whose entries are C
source-text lines fed verbatim to `ntimes()` (`Src/pangen1.c:486-493`), which
`fprintf`s each as a format string. Porting Phase 8 means reproducing those
arrays byte-for-byte in Rust.

This tool extracts each registered array, decodes the C string escapes the C
compiler would apply (`\\"`, `\\\\`, `\\t`, `\\n`, `\\'`) -- but **not** `%%`,
which is left for `ntimes` to fold to `%` at emit time -- and writes them as Rust
string literals into `crates/spin-pangen/src/templates.rs`.

It is comment- and `#if 0`-aware: a quoted entry that the C compiler would drop
(inside `/* ... */`, after `//`, or within a `#if 0 ... #endif` block) is **not**
transcribed, matching what `cc` actually compiles into the array.

Usage:
  tools/transcribe_templates.py            # (re)generate templates.rs
  tools/transcribe_templates.py --check    # fail (exit 1) if it would change
  tools/transcribe_templates.py --selftest # extract EVERY array; fail loudly

The plan transcribes templates incrementally (plan §2), so `REGISTRY` grows one
array at a time as each Phase-8 step needs it.
"""

import argparse
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "crates", "spin-pangen", "src", "templates.rs")

# (rust_const_name, header_file_relative_to_Src, c_array_name)
REGISTRY = [
    ("PAN_PAR", "pangen7.h", "pan_par"),
    # pan.c head (Stage D / 8.6).
    ("PRE0", "pangen2.h", "Pre0"),
    ("PREAMBLE", "pangen2.h", "Preamble"),
    ("SEPARATE", "pangen2.h", "Separate"),
    # pan.t Tail (Stage E / 8.E0).
    ("TAIL", "pangen2.h", "Tail"),
    # pan.h H8-H9 state-vector: Trans/queue macros, _Stack/Svtack, State head
    # (genheader, pangen1.c:194-208 / 8.5).
    ("HEAD0", "pangen3.h", "Head0"),
    ("HEADER", "pangen3.h", "Header"),
    ("HEADER0", "pangen3.h", "Header0"),
    ("HEAD1", "pangen3.h", "Head1"),
    # pan.h H10-H12 tail: ACCEPT_LAB/MEMCNT (Code1), PROG_LAB (Code3), and the
    # function-prototype / H_el / Trail / BFS_State block (Proto) (genother +
    # genaddqueue / 8.H1).
    ("CODE1", "pangen3.h", "Code1"),
    ("CODE3", "pangen3.h", "Code3"),
    ("PROTO", "pangen3.h", "Proto"),
    # Stage G — pan.c runtime engine (gen* sections, 8.G1-8.G13).
    # genaddproc (pangen1.c:253-336): addproc()/Addproc reverse-forward.
    ("ADDP0", "pangen3.h", "Addp0"),
    ("ADDP1", "pangen3.h", "Addp1"),
    # genother (pangen1.c:337-427): the run-time search engine + reach/iniglobals.
    ("CODE0", "pangen3.h", "Code0"),
    ("R0", "pangen3.h", "R0"),
    ("R00", "pangen3.h", "R00"),
    ("R0A", "pangen3.h", "R0a"),
    ("R2", "pangen3.h", "R2"),
    ("R3", "pangen3.h", "R3"),
    ("R4", "pangen3.h", "R4"),
    ("R5", "pangen3.h", "R5"),
    ("R6", "pangen3.h", "R6"),
    ("R7A", "pangen3.h", "R7a"),
    ("R7B", "pangen3.h", "R7b"),
    ("R8A", "pangen3.h", "R8a"),
    ("R8B", "pangen3.h", "R8b"),
    ("CODE2A", "pangen1.h", "Code2a"),
    ("CODE2E", "pangen6.h", "Code2e"),
    ("CODE2C", "pangen6.h", "Code2c"),
    ("CODE2D", "pangen1.h", "Code2d"),
    # gensvmap (pangen1.c:428-485): the state-vector map printer.
    ("SVMAP", "pangen3.h", "SvMap"),
    # genaddqueue (pangen1.c:1365-1604): queue add/send/recv machinery.
    ("ADDQ0", "pangen3.h", "Addq0"),
    ("ADDQ1", "pangen3.h", "Addq1"),
    ("ADDQ11", "pangen3.h", "Addq11"),
    ("ADDQ2", "pangen3.h", "Addq2"),
    ("ADDQ3", "pangen3.h", "Addq3"),
    ("ADDQ4", "pangen3.h", "Addq4"),
    ("ADDQ5", "pangen3.h", "Addq5"),
    ("R12", "pangen3.h", "R12"),
    ("R13_", "pangen3.h", "R13_"),
    ("R14_", "pangen3.h", "R14_"),
    ("R15_", "pangen3.h", "R15_"),
    # Dfa (pangen4.h): the MA/minimized-DFA storage engine.
    ("DFA", "pangen4.h", "Dfa"),
    # Xpt (pangen5.h): the crash-recovery / checkpoint engine.
    ("XPT", "pangen5.h", "Xpt"),
]

# (rust_const_name, c_file, start_line, end_line) — a run of consecutive
# *unconditional, no-arg* `fprintf(fd_X, "literal")` calls lifted into a Rust
# slice (deep-review S1), so every literal byte in panh/panc/pant is checked
# against Src/ by `--check`/`--selftest`. Lines in the range that are not such an
# fprintf (blanks, comments) are skipped; a conversion spec other than `%%` is a
# hard error (that line carries a substitution and must stay Rust code).
FPRINTF_RUNS = [
    ("PANH_BFS", "pangen2.c", 251, 316),
]

# Note: no end-anchor — several source lines carry a trailing `/* ... */` comment
# after the `);` (e.g. pangen2.c:274,277,282). The greedy `(.*)` still stops at the
# real closing `");` because these comments contain no `");`.
FPRINTF = re.compile(r'^\s*fprintf\(fd_\w+,\s*"(.*)"\);')

# Most template arrays are `static const char *NAME[]`, but a few (R13_/R14_/R15_
# in pangen3.h) omit the `static` storage class, so it is optional here.
ARRAY_DECL = re.compile(r"(?:static\s+)?const\s+char\s*\*\s*(\w+)\s*\[\s*\]")
# Bare preprocessor directives inside an array select which entries the C compiler
# actually puts in the array. Across all pangen*.h the conditionals are only
# `#if 0`, `#if 1`, `#ifdef SOLARIS`, `#ifndef PRINTF` (+ `#else`/`#endif`).
COND = re.compile(r"^#\s*(ifndef|ifdef|if|else|endif)\b(.*)$")
# Macros defined in the oracle's spin build that gate template arrays. Empty:
# SOLARIS and PRINTF (the only bare #ifdef/#ifndef names) are both *undefined* in
# the standard Linux build, so `#ifdef SOLARIS` is false and `#ifndef PRINTF` is
# true (verified against the goldens).
DEFINED = frozenset()


def eval_cond(kind, rest, where):
    """Evaluate a bare `#if/#ifdef/#ifndef` condition under `DEFINED`."""
    rest = rest.strip()
    if kind == "if":
        if rest == "0":
            return False
        if rest == "1":
            return True
        raise ValueError(f"{where}: unsupported bare #if condition {rest!r}")
    name = rest.split()[0] if rest.split() else ""
    if kind == "ifdef":
        return name in DEFINED
    return name not in DEFINED  # ifndef


def decode_c_string(body, where):
    """Decode the content of a C string literal (without surrounding quotes).

    Applies exactly the escapes the C compiler resolves for these templates.
    `%%` is intentionally left intact (ntimes resolves it). Any unexpected
    escape is a hard error so a surprise in the source surfaces loudly.
    """
    out = []
    i = 0
    n = len(body)
    while i < n:
        ch = body[i]
        if ch == "\\":
            if i + 1 >= n:
                raise ValueError(f"{where}: dangling backslash")
            nxt = body[i + 1]
            if nxt == '"':
                out.append('"')
            elif nxt == "\\":
                out.append("\\")
            elif nxt == "t":
                out.append("\t")
            elif nxt == "n":
                out.append("\n")
            elif nxt == "'":
                out.append("'")  # legal (redundant) C escape; cc decodes to '
            else:
                raise ValueError(f"{where}: unsupported escape \\{nxt}")
            i += 2
        else:
            out.append(ch)
            i += 1
    return "".join(out)


def scan_line_tokens(line, in_block, where):
    """Tokenize a line's array content, honoring C comment state.

    Scans left to right tracking `/* */` (possibly multi-line, via `in_block`)
    and `//` comments. Returns `(tokens, new_in_block)` where each token is
    either `("s", raw_literal_body)` for a string literal (undecoded) or
    `("comma",)` for a top-level `,`. Any other character (whitespace, the `0`
    sentinel, `}`, `;`) is ignored — the array terminator is detected by the
    caller. This drives C string-literal concatenation: adjacent `"a" "b"` with
    no comma between are two `("s", ...)` tokens the caller joins into one entry.
    """
    tokens = []
    i = 0
    n = len(line)
    while i < n:
        if in_block:
            idx = line.find("*/", i)
            if idx < 0:
                return tokens, True  # rest of line is still inside the comment
            i = idx + 2
            in_block = False
            continue
        c = line[i]
        if c == "/" and i + 1 < n and line[i + 1] == "*":
            in_block = True
            i += 2
            continue
        if c == "/" and i + 1 < n and line[i + 1] == "/":
            return tokens, False  # line comment: nothing after it counts
        if c == '"':
            j = i + 1
            buf = []
            while j < n:
                if line[j] == "\\":
                    buf.append(line[j : j + 2])
                    j += 2
                    continue
                if line[j] == '"':
                    break
                buf.append(line[j])
                j += 1
            else:
                raise ValueError(f"{where}: unterminated string literal")
            tokens.append(("s", "".join(buf)))
            i = j + 1
            continue
        if c == ",":
            tokens.append(("comma",))
            i += 1
            continue
        i += 1
    return tokens, in_block


def extract_array(path, array_name):
    """Return the list of decoded entries of `static const char *NAME[]`,
    skipping anything the C compiler would drop (comments, `#if 0` blocks)."""
    with open(path, "r", encoding="ascii") as f:
        lines = f.readlines()

    start = None
    for idx, line in enumerate(lines):
        m = ARRAY_DECL.search(line)
        if m and m.group(1) == array_name:
            start = idx
            break
    if start is None:
        raise ValueError(f"{path}: array {array_name} not found")

    entries = []
    # The in-progress array element: adjacent C string literals with no comma
    # between them concatenate (`"a" "b"` == `"ab"`), possibly across lines, so we
    # accumulate literal text here and flush it as one entry on the next top-level
    # comma. `None` = between elements.
    current = None
    # Constant-condition `#if` stack: each frame is [cond_bool, in_else_bool].
    # A line is included only when every frame's active branch is selected.
    cond_stack = []
    in_block = False  # inside a `/* ... */` comment spanning lines

    def active():
        return all((not e) == c for c, e in cond_stack)

    for idx in range(start + 1, len(lines)):
        line = lines[idx]
        where = f"{path}:{idx+1}"
        stripped = line.strip()

        # Bare preprocessor directives are never array entries; they drive the
        # `#if` selection so dropped branches match what the C compiler builds.
        if not in_block:
            m = COND.match(stripped)
            if m:
                kind, rest = m.group(1), m.group(2)
                if kind in ("if", "ifdef", "ifndef"):
                    cond_stack.append([eval_cond(kind, rest, where), False])
                elif kind == "else":
                    if not cond_stack:
                        raise ValueError(f"{where}: #else without #if")
                    cond_stack[-1][1] = True
                else:  # endif
                    if not cond_stack:
                        raise ValueError(f"{where}: #endif without #if")
                    cond_stack.pop()
                continue
        if not active():
            continue
        # Array terminator (only at top level, outside comments). C allows a final
        # element with no trailing comma (`{ "a", "b" };`), so flush any pending
        # accumulated element before returning.
        if not in_block and stripped.startswith("};"):
            if current is not None:
                entries.append(current)
            return entries

        tokens, in_block = scan_line_tokens(line, in_block, where)
        for tok in tokens:
            if tok[0] == "s":
                dec = decode_c_string(tok[1], where)
                current = dec if current is None else current + dec
            else:  # ("comma",) — end of the current concatenated element
                if current is not None:
                    entries.append(current)
                    current = None
    raise ValueError(f"{path}: array {array_name} not closed")


def decode_fprintf(fmt, where):
    """Decode a C `fprintf` format string (no varargs): `\\n`->newline,
    `\\t`->tab, `\\"`->quote, `\\\\`->backslash, `%%`->`%`. A bare `%x` (a real
    conversion) is an error -- such a line is a substitution, not fixed text."""
    out = []
    i = 0
    n = len(fmt)
    while i < n:
        c = fmt[i]
        if c == "\\":
            nxt = fmt[i + 1]
            dec = {"n": "\n", "t": "\t", '"': '"', "\\": "\\"}.get(nxt)
            if dec is None:
                raise ValueError(f"{where}: unsupported escape \\{nxt}")
            out.append(dec)
            i += 2
        elif c == "%":
            if i + 1 < n and fmt[i + 1] == "%":
                out.append("%")
                i += 2
            else:
                raise ValueError(f"{where}: conversion spec in a fixed fprintf run")
        else:
            out.append(c)
            i += 1
    return "".join(out)


def extract_fprintf_run(path, start, end):
    """Lift a run of unconditional no-arg `fprintf(fd_X, "...")` (lines
    start..end inclusive, 1-based) into output lines. Each fprintf's decoded text
    is split on newlines (every call ends in `\\n`, so the trailing empty drops)."""
    with open(path, "r", encoding="ascii") as f:
        lines = f.readlines()
    entries = []
    for idx in range(start - 1, end):
        m = FPRINTF.match(lines[idx])
        if not m:
            continue  # blank / comment / non-fprintf line
        decoded = decode_fprintf(m.group(1), f"{path}:{idx+1}")
        parts = decoded.split("\n")
        if parts and parts[-1] == "":
            parts.pop()
        entries.extend(parts)
    if not entries:
        raise ValueError(f"{path}:{start}-{end}: no fprintf lines found")
    return entries


def discover_arrays(path):
    """All `(name, line_no)` array declarations in a header."""
    out = []
    with open(path, "r", encoding="ascii") as f:
        for idx, line in enumerate(f):
            m = ARRAY_DECL.search(line)
            if m:
                out.append((m.group(1), idx + 1))
    return out


def rust_escape(s):
    """Encode a Rust string-literal body. `%` is not special in Rust."""
    out = []
    for ch in s:
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append('\\"')
        elif ch == "\t":
            out.append("\\t")
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif 0x20 <= ord(ch) < 0x7F:
            out.append(ch)
        else:
            raise ValueError(f"non-ASCII/control char {ch!r} in template")
    return "".join(out)


def render():
    parts = [
        "//! Pangen template arrays, transcribed from `Src/pangen*.h`.\n",
        "//!\n",
        "//! GENERATED by `tools/transcribe_templates.py` -- do not edit by hand.\n",
        "//! Each entry is a `ntimes` format line (`%d`/`%%`/literal); the\n",
        "//! `--check` mode of that tool guards this file against source drift.\n",
        "\n",
        # A complete verbatim mirror of the C template arrays; not every array is
        # consumed by every code path yet (some wire up as later Stage-G steps
        # land), so silence the unused-const lint for the whole module.
        "#![allow(dead_code)]\n",
        "\n",
    ]
    for const_name, header, array_name in REGISTRY:
        path = os.path.join(ROOT, "Src", header)
        entries = extract_array(path, array_name)
        parts.append(
            f"/// `{array_name}[]` from `Src/{header}` " f"({len(entries)} lines).\n"
        )
        # rustfmt would collapse a single-element array onto one line (and otherwise
        # reflow the verbatim entries); skip it so the on-disk form matches `--check`.
        parts.append("#[rustfmt::skip]\n")
        parts.append(f"pub const {const_name}: &[&str] = &[\n")
        for e in entries:
            parts.append(f'    "{rust_escape(e)}",\n')
        parts.append("];\n")
    for const_name, cfile, start, end in FPRINTF_RUNS:
        path = os.path.join(ROOT, "Src", cfile)
        entries = extract_fprintf_run(path, start, end)
        parts.append(
            f"\n/// `fprintf` run from `Src/{cfile}:{start}-{end}` "
            f"({len(entries)} lines).\n"
        )
        parts.append("#[rustfmt::skip]\n")
        parts.append(f"pub const {const_name}: &[&str] = &[\n")
        for e in entries:
            parts.append(f'    "{rust_escape(e)}",\n')
        parts.append("];\n")
    return "".join(parts)


def selftest():
    """Extract EVERY array in every pangen header; fail loudly on any error.

    This makes R1 (escape) / unterminated-string surprises break at commit time
    as the registry grows. Targeted checks below pin the comment / `#if 0`
    awareness (R2) against the exact cases the review cited.
    """
    rc = 0
    headers = [f"pangen{i}.h" for i in range(1, 8)]
    total_arrays = 0
    for h in headers:
        path = os.path.join(ROOT, "Src", h)
        for name, line in discover_arrays(path):
            total_arrays += 1
            try:
                n = extract_array(path, name)
                if not n:
                    sys.stderr.write(f"FAIL {h}:{line} {name}: 0 entries\n")
                    rc = 1
            except Exception as e:  # noqa: BLE001 -- report and continue
                sys.stderr.write(f"FAIL {h}:{line} {name}: {e}\n")
                rc = 1

    # S1: every registered fprintf run must extract cleanly.
    for const_name, cfile, start, end in FPRINTF_RUNS:
        path = os.path.join(ROOT, "Src", cfile)
        try:
            n = extract_fprintf_run(path, start, end)
            if not n:
                sys.stderr.write(f"FAIL {cfile}:{start}-{end} {const_name}: 0 lines\n")
                rc = 1
        except Exception as e:  # noqa: BLE001
            sys.stderr.write(f"FAIL {cfile}:{start}-{end} {const_name}: {e}\n")
            rc = 1

    # R2 targeted: a `/* ... */`-commented entry must NOT be transcribed.
    head0 = extract_array(os.path.join(ROOT, "Src", "pangen3.h"), "Head0")
    if any("Pptr(x)" in e for e in head0):
        sys.stderr.write("FAIL pangen3.h Head0: commented-out Pptr entry leaked\n")
        rc = 1

    # R2 targeted: entries inside a `#if 0 ... #endif` block must be dropped.
    dfa = extract_array(os.path.join(ROOT, "Src", "pangen4.h"), "Dfa")
    if any(e == "#include <stdio.h>" for e in dfa):
        sys.stderr.write("FAIL pangen4.h Dfa: #if 0 entry leaked\n")
        rc = 1
    if "#ifdef MA" not in dfa or "#define TWIDTH\t\t256" not in dfa:
        sys.stderr.write("FAIL pangen4.h Dfa: live entries around #if 0 missing\n")
        rc = 1

    sys.stderr.write(
        f"selftest: extracted {total_arrays} arrays, "
        f"{'OK' if rc == 0 else 'FAILURES'}\n"
    )
    return rc


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument(
        "--check",
        action="store_true",
        help="exit 1 if templates.rs is stale instead of regenerating",
    )
    ap.add_argument(
        "--selftest",
        action="store_true",
        help="extract every array in Src/pangen*.h and run the R2 checks",
    )
    args = ap.parse_args()

    if args.selftest:
        return selftest()

    new = render()
    if args.check:
        try:
            with open(OUT, "r", encoding="ascii") as f:
                cur = f.read()
        except FileNotFoundError:
            cur = None
        if cur != new:
            sys.stderr.write(
                "templates.rs is out of sync with Src/pangen*.h; "
                "run tools/transcribe_templates.py\n"
            )
            return 1
        return 0

    with open(OUT, "w", encoding="ascii") as f:
        f.write(new)
    sys.stderr.write(f"wrote {OUT}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
