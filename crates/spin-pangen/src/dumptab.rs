//! `spin -d` (dumptab) — C's `formdump`/`symdump`/`dumplabels` (sched.c:630).
//!
//! `symdump` (sym.c:586) walks `all_names` calling `symvar` (sym.c:528); the ordered
//! list is captured at PARSE time on [`spin_ast::Program`]'s `.5` (see
//! [`spin_ast::DumpSym`]). `formdump` (sched.c:169) only overloads a formal's `Nid`
//! to its 1-based position — already recorded as `param_pos`. `dumplabels` (flow.c:
//! 1141) is rendered from the flow graph's per-proctype label→seqno map joined with
//! the parse-time label scopes ([`labels`]). The whole dump is preceded by the same
//! `ltl <name>: <formula>` echoes `spin -a` writes to `gen.txt` (main.c:1207 routes
//! the `ltl` claims through `dumptab` too), reused verbatim from [`crate::gentxt`].

use std::collections::HashMap;

use spin_ast::{DumpLabel, DumpSym, Program};
use spin_sym::{BIT, BYTE, CHAN, INT, MTYPE, PROCTYPE, SHORT, STRUCT, UNSIGNED};

use crate::Error;

/// C's `sputtype` (sym.c:498): the fixed type spelling `symvar` prints, or `None`
/// for a code `puttype` cannot name (a bare typedef NAME's type-0, `LABEL`, or a
/// plain value) — such a symbol produces no line and is never recorded in `.5`.
fn sputtype(code: i32) -> Option<&'static str> {
    Some(match code {
        UNSIGNED => "unsigned ",
        BIT => "bit   ",
        BYTE => "byte  ",
        CHAN => "chan  ",
        SHORT => "short ",
        INT => "int   ",
        MTYPE => "mtype ",
        STRUCT => "struct",
        PROCTYPE => "proctype",
        _ => return None,
    })
}

/// Render one `all_names` entry — C's `symvar` (sym.c:528). `mtypes` resolves an
/// mtype constant's value (a mtype *variable* keeps `val`); appends nothing for a
/// type `sputtype` cannot name.
fn symvar(out: &mut String, s: &DumpSym, mtypes: &spin_ast::MtypeTable) {
    let Some(tstr) = sputtype(s.type_code) else {
        return; // puttype == 0 -> symvar returns early
    };
    out.push_str(tstr);
    out.push('\t');
    if let Some(owner) = &s.owner {
        out.push_str(owner);
        out.push('.');
    }
    out.push_str(&s.name);
    if s.nel > 1 || s.is_array {
        out.push_str(&format!("[{}]", s.nel));
    }

    // Value column (sym.c:540-545): a CHAN prints its buffer size, a STRUCT its
    // typedef name (`Snm`), everything else `eval(ini)` (an mtype constant's number
    // comes from the table; a mtype variable's name is absent -> keeps `val`).
    if s.type_code == CHAN {
        out.push_str(&format!("\t{}", s.val));
    } else if s.type_code == STRUCT {
        out.push_str(&format!("\t{}", s.struct_name.as_deref().unwrap_or("")));
    } else {
        let v = if s.type_code == MTYPE {
            mtypes.value_of(&s.name).unwrap_or(s.val)
        } else {
            s.val
        };
        out.push_str(&format!("\t{v}"));
    }

    // Scope-context column (sym.c:547-553).
    if s.owner.is_some() {
        out.push_str("\t<:struct-field:>");
    } else if let Some(ctx) = &s.context {
        out.push_str(&format!("\t<{ctx}>"));
    } else {
        out.push_str("\t<:global:>");
    }

    // Kind column (sym.c:555-562).
    if s.param_pos > 0 {
        out.push_str(&format!("\t<parameter {}>", s.param_pos));
    } else if s.type_code == MTYPE {
        out.push_str("\t<constant>");
    } else if s.is_array {
        out.push_str("\t<array>");
    } else {
        out.push_str("\t<variable>");
    }

    // Channel message-field block (sym.c:564-576): EVERY chan (`sp->ini` is always
    // set) prints `\t<count>\t` then the field types, tab-separated.
    if s.type_code == CHAN {
        out.push_str(&format!("\t{}\t", s.chan_fields.len()));
        for (i, f) in s.chan_fields.iter().enumerate() {
            if let Some(sn) = &f.struct_name {
                out.push_str(&format!("struct {sn}"));
            } else {
                out.push_str(sputtype(f.type_code).unwrap_or(""));
            }
            if i + 1 < s.chan_fields.len() {
                out.push('\t');
            }
        }
    }

    // Trailing `{scope <bscp>}` (sym.c:578, `!old_scope_rules`).
    out.push_str(&format!("\t{{scope {}}}\n", s.bscp));
}

/// The raw (pre-`disambiguate`) counter name inside a `forsel` temp Symbol, which mangles
/// a nested temp to `<scope>_f0r_t3mp<scope>` (forsel.rs:207); `-d` shows the raw suffix.
fn raw_temp_name(name: &str) -> String {
    match name.find("_f0r_t3mp") {
        Some(i) => name[i..].to_string(),
        None => name.to_string(),
    }
}

/// The `symdump` half of `spin -d`: the `ltl` echoes (same as `gen.txt`) followed by
/// every `all_names` entry via [`symvar`]. Labels are appended by the caller.
pub(crate) fn symdump(
    program: &Program,
    model_path: &str,
    flow_diags: &[spin_ast::Diagnostic],
) -> String {
    // The parse-time diagnostics + `ltl <name>: <formula>` echoes precede the dump (main.c
    // routes `ltl` claims through dumptab too), but NOT the `multi_claims` block (that is on
    // the analyze/gensrc path, not dumptab) — so use the shared prefix, not `build_gen_txt`.
    let (gen, _names) = crate::gentxt::ltl_echo_prefix(program, model_path, flow_diags);
    let mut out = String::from_utf8_lossy(&gen).into_owned();
    let mtypes = spin_ast::MtypeTable::from_program(program);

    // The parser proposes a `_f0r_t3mp` for EVERY `for (x in …)`; only for-in-CHANNEL
    // actually creates a counter in `all_names` (a for-in-array/range does not), and two
    // sibling loops at one scope share it (C's `lookup` reuse). `forsel` makes that exact
    // determination (it resolves chan-vs-array + dedups) and also sizes the counter
    // BYTE/SHORT off the buffer — so use it as the authoritative set, keyed by (context,
    // raw name), mapping to the counter's type code.
    let sym_table = spin_sym::build(program);
    let (_lowered, temps) = crate::forsel::lower(program.clone(), &sym_table);
    let real_temps: std::collections::HashMap<(Option<String>, String), i32> = temps
        .iter()
        .map(|t| ((t.context.clone(), raw_temp_name(&t.name)), t.type_code))
        .collect();
    let mut seen_temp: std::collections::HashSet<(Option<String>, String)> =
        std::collections::HashSet::new();

    // `eval(sym->ini)` for a PROCTYPE name. C's `proc` action puts TWO different nodes
    // there, and `symvar` prints whichever survives:
    //   * `context->ini = $2;` (spin.y:134) — the `proctype:` node, whose `val` is 0 for
    //     `proctype` and 1 for `D_proctype` (spin.y:166-167);
    //   * `if (dumptab) $3->sym->ini = $1;` (spin.y:152) overwrites it with the `inst`
    //     node — the ACTIVE INSTANCE COUNT — but only inside the
    //     `if ($1 != ZN && $1->val > 0)` branch (spin.y:145).
    // So a positive active count wins, and everything else — passive, or `active [0]`,
    // or `active [n]` with `n == 0` — falls back to the D_proctype flag. The count comes
    // from the same `spin_ast::active_count` the `-a` path uses (spin.y:171-188), so
    // `active [NAME]` resolves through NAME's global const initializer instead of being
    // dropped to 0 by a plain `fold_const`. (PD-E)
    let proc_ini: std::collections::HashMap<&str, i32> = program
        .0
        .iter()
        .filter_map(|u| {
            let spin_ast::Unit::Proc(p) = u else {
                return None;
            };
            let n = p
                .active
                .as_deref()
                .map_or(0, |e| spin_ast::active_count(e, program));
            Some((
                p.name.as_str(),
                if n > 0 { n } else { i32::from(p.deterministic) },
            ))
        })
        .collect();

    for s in &program.5 {
        if s.for_temp_chan.is_some() {
            let key = (s.context.clone(), s.name.clone());
            match real_temps.get(&key) {
                // A for-in-array/range proposal that `forsel` did not realize -> drop it.
                None => continue,
                // A real counter: emit once at its first source position (dedup), sized as
                // `forsel` sized it (BYTE, or SHORT for a buffer > 255).
                Some(&type_code) => {
                    if !seen_temp.insert(key) {
                        continue;
                    }
                    let mut s = s.clone();
                    s.type_code = type_code;
                    symvar(&mut out, &s, &mtypes);
                    continue;
                }
            }
        }
        if s.type_code == PROCTYPE {
            if let Some(&v) = proc_ini.get(s.name.as_str()) {
                let mut s = s.clone();
                s.val = v;
                symvar(&mut out, &s, &mtypes);
                continue;
            }
        }
        symvar(&mut out, s, &mtypes);
    }
    out
}

/// One rendered `dumplabels` line (flow.c:1147): `label\t<name>\t<seqno>\t<ctx>\t{scope
/// <bscp>}`, with `<ctx>` shown as `<ctx i<uiid>>` for an inline-instance label.
fn label_line(out: &mut String, l: &DumpLabel, seqno: i32) {
    out.push_str(&format!("label\t{}\t{seqno}\t", l.name));
    if l.uiid == 0 {
        out.push_str(&format!("<{}>", l.ctx));
    } else {
        out.push_str(&format!("<{} i{}>", l.ctx, l.uiid));
    }
    out.push_str(&format!("\t{{scope {}}}\n", l.scope));
}

/// `dumplabels` (flow.c:1141): every `labtab` entry with a nonzero element and a
/// non-`:`-internal name, in NEWEST-first order (C prepends in `set_lab`, so the parse
/// creation-order [`DumpLabel`] list is reversed). Each label's element state number comes
/// from the flow graph, joined by (context, name). The `ltl`-generated claim labels — not
/// present in the source parse's `.6` — come from `lower_ltl`'s claim re-parse (also `.6`
/// of the lowered program), which C interns AFTER the source labels (the `_spin_nvr.tmp`
/// re-read), so they sort newest-first ahead of the source ones.
pub(crate) fn dumplabels(
    program: &Program,
    model_path: &str,
) -> Result<(String, Vec<spin_ast::Diagnostic>, Option<String>), Error> {
    // Build the flow graph exactly as `generate` does (so state numbers match pan.t), but
    // stop at the flow — no codegen. `-d` needs the claims flowed (their labels are dumped).
    // `dumptab` is inside `ltl_list`'s `s_trail || analyze || dumptab` guard
    // (main.c:1205-1207), so the claims really are translated on this path.
    let crate::claims::LoweredClaims {
        program: lowered,
        nvr,
    } = match crate::claims::lower_ltl(program, true) {
        Ok(l) => l,
        Err(e) => return Err(crate::lower_failed_error(program, model_path, &e)),
    };
    // `.6` (the ltl-generated claim labels) is dropped by the lowering passes below, which
    // rebuild the program — capture it first.
    let claim_labels = lowered.6.clone();
    let lowered = crate::remote::decompose(lowered);
    let syms = spin_sym::build(&lowered);
    let (lowered, _temps) = crate::forsel::lower(lowered, &syms);
    let lowered = crate::structexp::expand(lowered, &syms);
    let flow = spin_flow::build(&lowered);
    // An invalid-input flow fatal (undefined-label goto, misplaced label): reject with no
    // output, exactly as the oracle does before reaching dumptab (M7.5c / B6 / W18).
    let prefix = crate::parse_diag_prefix(program, &flow.parse_diags, model_path);
    if let Some(e) = crate::flow_error(&flow, model_path) {
        return Err(crate::with_parse_prefix(&prefix, e));
    }

    // (context, label name) -> element state number.
    let mut seqno: HashMap<(String, String), i32> = HashMap::new();
    for p in &flow.procs {
        for (name, &elid) in &p.labels {
            seqno.insert((p.name.clone(), name.clone()), flow.el(elid).seqno);
        }
    }

    // Source labels (`.6` of the original program) followed by claim labels (from
    // `lower_ltl`'s re-parse) — that is C's `labtab` creation order (source labels during the
    // main parse, then claims on the `_spin_nvr.tmp` re-read); reverse it (C prepends).
    let mut all: Vec<&DumpLabel> = program.6.iter().collect();
    all.extend(claim_labels.iter());
    let mut out = String::new();
    for l in all.iter().rev() {
        if l.name.starts_with(':') {
            continue; // C skips `l->s->name[0] == ':'` (internal labels)
        }
        // C only dumps a label whose element exists (`l->c != 0`); a name absent from the
        // flow (e.g. optimized away) is skipped rather than printed with a bogus seqno.
        if let Some(&sq) = seqno.get(&(l.ctx.clone(), l.name.clone())) {
            label_line(&mut out, l, sq);
        }
    }
    // The flow build is where C's `close_seq(6)` label-on-option warnings are decided;
    // hand them back so `dumptab` can print them in the parse-time prefix, ahead of the
    // symbol dump.
    Ok((out, flow.parse_diags, nvr))
}
