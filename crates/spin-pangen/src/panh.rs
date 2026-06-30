//! pan.h sections H1-H4: the `gensrc()` prologue (`Src/pangen2.c:223-459`) — the
//! `PAN_H` guard, version/source/width macros, BFS_PAR/BFS boilerplate, the
//! model-specific feature `#define`s, the `#ifdef NP` block, and the `S_F_MAP`
//! typedef. Byte-for-byte against the goldens' pan.h prefix (up to and including
//! `} S_F_MAP;`).
//!
//! H5 ([`states`]): the per-proctype state inventory — `_nstatesN`/`minseqN`/
//! `maxseqN`/`_endstateN` (`putproc`, pangen2.c:996-1007) in `ready` (reverse
//! declaration) order, then the post-loop `extern src_lnN[]`/`src_fileN[]` decls
//! (pangen2.c:606-612). Stops before `T_ID`/`_T5` (which need the walker's final
//! transition count). The P-structs / state-vector / `Head*` (H6-H12) follow later.

use std::collections::HashSet;
use std::io::Write;

use spin_flow::{ElId, ElNode, FlowGraph, SeqId};

use crate::emit::{define, emit_lines};
use crate::facts::ModelFacts;
use crate::templates::PANH_BFS;

/// Fixed Spin version string (`Src/version.h:9`) — one distinct banner across all
/// 78 goldens, no `__DATE__`/timestamp (plan D5).
pub const SPIN_VERSION: &str = "Spin Version 6.5.2 -- 18 September 2025";

/// Host integer widths on 64-bit Linux (plan D6: `sizeof(long)`=8, `sizeof(int)`=4).
const G_LONG: i32 = 8;
const G_INT: i32 = 4;

/// `old_priority_rules` is off by default (`Src/main.c`), so `!old_priority_rules`
/// is always true here.
const OLD_PRIORITY_RULES: bool = false;

/// Emit pan.h sections H1-H4 into `b`.
pub fn preamble(b: &mut Vec<u8>, f: &ModelFacts, source: &str) {
    b.extend_from_slice(b"#ifndef PAN_H\n#define PAN_H\n\n");

    writeln!(b, "#define SpinVersion\t\"{SPIN_VERSION}\"").unwrap();
    b.extend_from_slice(b"#define PanSource\t\"");
    push_source(b, source);
    b.extend_from_slice(b"\"\n\n");

    writeln!(b, "#define G_long\t{G_LONG}").unwrap();
    writeln!(b, "#define G_int\t{G_INT}\n").unwrap();

    // --- fixed: ulong/ushort + WIN64 + `#ifdef BFS_PAR` opener ---
    b.extend_from_slice(
        b"#define ulong\tunsigned long\n\
          #define ushort\tunsigned short\n\
          #ifdef WIN64\n\
          \t#define ONE_L\t(1L)\n\
          /*\t#define long\tlong long */\n\
          #else\n\
          \t#define ONE_L\t(1L)\n\
          #endif\n\n\
          #ifdef BFS_PAR\n",
    );

    // NRUNS (Src/pangen2.c:250).
    writeln!(b, "\t#define NRUNS\t{}", f.runstmnts as i32).unwrap();

    // --- fixed: rest of BFS_PAR, `#if defined(BFS)`, uchar/uint (pangen2.c:251-316),
    // lifted from Src by the template tool (S1) and guard-checked against drift ---
    emit_lines(b, PANH_BFS);

    // DELTA (pangen2.c:340) — compile constant 500.
    b.extend_from_slice(b"#define DELTA\t500\n");

    // --- fixed: MA/W_XPT/NFAIR (pangen2.c:341-358) ---
    b.extend_from_slice(
        b"#ifdef MA\n\
          \t#if NCORE>1 && !defined(SEP_STATE)\n\
          \t\t#define SEP_STATE\n\
          \t#endif\n\
          \t#if MA==1\n\
          \t\t#undef MA\n\
          \t\t#define MA\t100\n\
          \t#endif\n\
          #endif\n\
          #ifdef W_XPT\n\
          \t#if W_XPT==1\n\
          \t\t#undef W_XPT\n\
          \t\t#define W_XPT 1000000\n\
          \t#endif\n\
          #endif\n\
          #ifndef NFAIR\n\
          \t#define NFAIR\t2\t/* must be >= 2 */\n\
          #endif\n",
    );

    // --- feature flags, group 1 (pangen2.c:359-384), in C order ---
    if f.n_timeouts > 0 {
        define(b, "NTIM", f.n_timeouts);
    }
    if f.e_timeouts > 0 {
        define(b, "ETIM", f.e_timeouts);
    }
    if f.has_remvar {
        b.extend_from_slice(b"#define REM_VARS\t1\n");
    }
    if f.has_remote > 0 {
        define(b, "REM_REFS", f.has_remote);
    }
    if f.has_hidden > 0 {
        define(b, "HAS_HIDDEN", f.has_hidden);
        b.extend_from_slice(
            b"#if defined(BFS_PAR) || defined(BFS)\n\
              \t#error cannot use BFS on models with variables declared hidden\n\
              #endif\n",
        );
    }
    if f.has_last > 0 {
        define(b, "HAS_LAST", f.has_last);
    }
    if f.has_priority > 0 && !OLD_PRIORITY_RULES {
        define(b, "HAS_PRIORITY", f.has_priority);
    }
    if f.has_sorted > 0 {
        define(b, "HAS_SORTED", f.has_sorted);
    }
    if f.m_loss {
        b.extend_from_slice(b"#define M_LOSS\n");
    }
    if f.has_random > 0 {
        define(b, "HAS_RANDOM", f.has_random);
    }
    if f.has_ltl {
        b.extend_from_slice(b"#define HAS_LTL\t1\n");
    }

    // HAS_CODE is always defined (pangen2.c:385), then the RANDSTORE shim.
    b.extend_from_slice(
        b"#define HAS_CODE\t1\n\
          #if defined(RANDSTORE) && !defined(RANDSTOR)\n\
          \t#define RANDSTOR\tRANDSTORE\n\
          #endif\n",
    );

    // --- feature flags, group 2 (pangen2.c:391-415), in C order ---
    if f.has_stack > 0 {
        define(b, "HAS_STACK", f.has_stack);
    }
    if f.has_enabled || (f.has_priority > 0 && !OLD_PRIORITY_RULES) {
        b.extend_from_slice(b"#define HAS_ENABLED\t1\n");
    }
    if f.has_unless > 0 {
        define(b, "HAS_UNLESS", f.has_unless);
    }
    if f.has_provided {
        // HAS_PROVIDED carries `has_provided` (a count in C); the sole corpus user
        // is pathfinder.pml with value 1.
        define(b, "HAS_PROVIDED", 1);
    }
    if f.has_pcvalue > 0 {
        define(b, "HAS_PCVALUE", f.has_pcvalue);
    }
    if f.has_badelse > 0 {
        define(b, "HAS_BADELSE", f.has_badelse);
    }
    if f.has_enabled
        || (f.has_priority > 0 && !OLD_PRIORITY_RULES)
        || f.has_pcvalue > 0
        || f.has_badelse > 0
        || f.has_last > 0
    {
        b.extend_from_slice(b"#ifndef NOREDUCE\n\t#define NOREDUCE\t1\n#endif\n");
    }
    if f.has_np > 0 {
        define(b, "HAS_NP", f.has_np);
    }
    if f.merger {
        b.extend_from_slice(b"#define MERGED\t1\n");
    }

    // --- doless: HAS_LAST/BCS + BCS/BITSTATE shims (pangen2.c:418-429) ---
    b.extend_from_slice(
        b"#if !defined(HAS_LAST) && defined(BCS)\n\
          \t#define HAS_LAST\t1 /* use it, but */\n\
          \t#ifndef STORE_LAST\n\
          \t\t#define NO_LAST\t1 /* don't store it */\n\
          \t#endif\n\
          #endif\n\
          #if defined(BCS) && defined(BITSTATE)\n\
          \t#ifndef NO_CTX\n\
          \t\t#define STORE_CTX\t1\n\
          \t#endif\n\
          #endif\n",
    );

    // --- `#ifdef NP` block (pangen2.c:431-435): HAS_NP 2 if not already set, VERI=nrRdy ---
    b.extend_from_slice(b"#ifdef NP\n");
    if f.has_np == 0 {
        b.extend_from_slice(b"\t#define HAS_NP\t2\n");
    }
    writeln!(b, "\t#define VERI\t{}\t/* np_ */", f.nr_rdy).unwrap();
    b.extend_from_slice(b"#endif\n");

    // NOCLAIM/NP shim (pangen2.c:437-439).
    b.extend_from_slice(b"#if defined(NOCLAIM) && defined(NP)\n\t#undef NOCLAIM\n#endif\n");

    // Claim block (pangen2.c:440-448): emitted whenever a never/ltl claim exists.
    // claimnr = process index of the default (last-declared) claim.
    if f.has_claim {
        b.extend_from_slice(b"#ifndef NOCLAIM\n");
        writeln!(b, "\t#define NCLAIMS\t{}", f.nclaims).unwrap();
        b.extend_from_slice(b"\t#ifndef NP\n");
        writeln!(b, "\t\t#define VERI\t{}", f.claimnr).unwrap();
        b.extend_from_slice(b"\t#endif\n#endif\n");
    }

    // NOTE: the event-trace `#define`s (`EVENT_TRACE`/`endevent`/`NEGATED_TRACE`,
    // pangen2.c:449-455) land with trace/notrace support (8.E17).

    // --- S_F_MAP typedef (pangen2.c:457-459); leading blank line ---
    b.extend_from_slice(
        b"\ntypedef struct S_F_MAP {\n\tchar *fnm;\n\tint from;\n\tint upto;\n} S_F_MAP;\n",
    );
}

/// Emit the source path into the `PanSource` string literal, doubling backslashes
/// as C does (`pangen2.c:228-234`). Linux paths carry none; this matches Windows.
fn push_source(b: &mut Vec<u8>, source: &str) {
    for &c in source.as_bytes() {
        if c == b'\\' {
            b.push(b'\\');
        }
        b.push(c);
    }
}

/// pan.h H5: the per-proctype state inventory + the post-loop `extern` source-map
/// declarations. `ready` order is reverse declaration (`g.procs` reversed), keyed by
/// the declaration index `tn` — matching the Stage-E walker. The np_ pseudo-proctype
/// is NOT in `ready`, so it gets no `_nstatesN` here (its P-struct is emitted later,
/// by `genheader`).
pub fn states(b: &mut Vec<u8>, g: &FlowGraph) {
    // putproc inventory (pangen2.c:996-1007), reverse declaration order.
    for (tn, p) in g.procs.iter().enumerate().rev() {
        let body = p.body;
        let maxel = g.seq(body).maxel;
        let mut seen = HashSet::new();
        let min = find_min(g, body, &mut seen);
        let max = find_max(g, body);
        let endstate = g.seq(body).last.map(|l| g.el(l).seqno).unwrap_or(0);
        writeln!(b, "\n#define _nstates{tn}\t{maxel}\t/* {} */", p.name).unwrap();
        writeln!(b, "#define minseq{tn}\t{min}").unwrap();
        writeln!(b, "#define maxseq{tn}\t{max}").unwrap();
        // NOTE: `#define nstates_event _nstatesN` (pangen2.c:1004-1005) only for the
        // event-trace map proctype — lands with trace support (8.E17).
        writeln!(b, "#define _endstate{tn}\t{endstate}").unwrap();
    }

    // Post-loop extern source-map decls (pangen2.c:606-612), `ready` order.
    b.push(b'\n');
    for tn in (0..g.procs.len()).rev() {
        writeln!(b, "extern short src_ln{tn}[];").unwrap();
    }
    for tn in (0..g.procs.len()).rev() {
        writeln!(b, "extern S_F_MAP src_file{tn}[];").unwrap();
    }
    b.push(b'\n');
}

/// pan.h H6a: the post-walk transition-id / word-size block — `T_ID` (gated by the
/// global element count `Unique`), the np_ demon's `_T5`/`_T2` ids (the post-walk
/// `uniq` and `uniq+1`), `WS`/`SYNC`/`ASYNC`, and the static `NCORE` block.
/// Sources: `Src/pangen2.c:637-643` (T_ID), `:167-168` (`_T5`/`_T2`), and
/// `Src/pangen1.c:85-96` (WS/SYNC/ASYNC/NCORE). Emitted only after the transition
/// walk, since `_T5`/`_T2` read its final `uniq`.
pub fn header_defs(b: &mut Vec<u8>, unique: usize, uniq: i32, u_sync: i32, u_async: i32) {
    // T_ID width: `unsigned char` if Unique < 2^8, `unsigned short` if < 2^16, else
    // `unsigned int` (pangen2.c:637-643).
    let t_id = if unique < (1 << 8) {
        "unsigned char"
    } else if unique < (1 << 16) {
        "unsigned short"
    } else {
        "unsigned int"
    };
    writeln!(b, "#define T_ID\t{t_id}").unwrap();
    // np_ demon transition ids: `_T5 = uniq++`, `_T2 = uniq++` (pangen2.c:167-168).
    writeln!(b, "#define _T5\t{uniq}").unwrap();
    writeln!(b, "#define _T2\t{}", uniq + 1).unwrap();
    // WS = sizeof(void*) on the 64-bit oracle (pangen1.c:85, plan D6); SYNC/ASYNC are
    // the rendezvous/buffered channel counts.
    b.extend_from_slice(b"#define WS\t\t8 /* word size in bytes */\n");
    writeln!(b, "#define SYNC\t{u_sync}").unwrap();
    writeln!(b, "#define ASYNC\t{u_async}").unwrap();
    b.push(b'\n');
    // Static NCORE selection block (pangen1.c:88-96).
    b.extend_from_slice(
        b"#ifndef NCORE\n\
          \t#ifdef DUAL_CORE\n\
          \t\t#define NCORE\t2\n\
          \t#elif QUAD_CORE\n\
          \t\t#define NCORE\t4\n\
          \t#else\n\
          \t\t#define NCORE\t1\n\
          \t#endif\n\
          #endif\n\n",
    );
}

/// `find_max` (guided.c:113-120): the last element's **global** `Seqno` (the Rust
/// `Element::global`, not the per-proc `seqno`).
fn find_max(g: &FlowGraph, seq: SeqId) -> i32 {
    g.seq(seq).last.map(|l| g.el(l).global).unwrap_or(0)
}

/// `find_min` (guided.c:79-111): the minimum **global** `Seqno` over the sequence,
/// recursing into atomic/`{…}`/d_step bodies (counted only, like C's `e->n->sl`) and
/// branch/`unless` sub-sequences (counted in addition to the element's own `Seqno`,
/// like C's `e->sub`). A visited set mirrors C's `status & 512`, so a `do` loop-back
/// terminates.
fn find_min(g: &FlowGraph, seq: SeqId, seen: &mut HashSet<ElId>) -> i32 {
    let mut min = i32::MAX;
    let mut cur = g.seq(seq).frst;
    while let Some(eid) = cur {
        let nxt = g.el(eid).nxt;
        if !seen.insert(eid) {
            cur = nxt;
            continue;
        }
        let node = &g.el(eid).node;
        match node {
            // ATOMIC/NON_ATOMIC/D_STEP: recurse the body (do NOT count the wrapper).
            ElNode::Seq { body, .. } => min = min.min(find_min(g, *body, seen)),
            // Any other element contributes its own global Seqno.
            _ => min = min.min(g.el(eid).global),
        }
        // `e->sub`: the branch options / unless arms (separate from a Seq body).
        match node {
            ElNode::Branch { options, .. } => {
                for &o in options {
                    min = min.min(find_min(g, o, seen));
                }
            }
            ElNode::Unless { normal, escape } => {
                min = min.min(find_min(g, *normal, seen));
                min = min.min(find_min(g, *escape, seen));
            }
            _ => {}
        }
        cur = nxt;
    }
    min
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_defs_matches_hello_golden_block() {
        // Values read from tests/golden/hello.pml/pan.h: T_ID unsigned char (small
        // graph), _T5 5 / _T2 6 (uniq=5 after the walk), SYNC 0 / ASYNC 0 (no chans).
        let mut b = Vec::new();
        header_defs(&mut b, 7, 5, 0, 0);
        assert_eq!(
            String::from_utf8(b).unwrap(),
            "#define T_ID\tunsigned char\n\
             #define _T5\t5\n\
             #define _T2\t6\n\
             #define WS\t\t8 /* word size in bytes */\n\
             #define SYNC\t0\n\
             #define ASYNC\t0\n\n\
             #ifndef NCORE\n\
             \t#ifdef DUAL_CORE\n\
             \t\t#define NCORE\t2\n\
             \t#elif QUAD_CORE\n\
             \t\t#define NCORE\t4\n\
             \t#else\n\
             \t\t#define NCORE\t1\n\
             \t#endif\n\
             #endif\n\n"
        );
    }

    #[test]
    fn header_defs_t_id_widens_with_unique() {
        let tid = |unique: usize| {
            let mut b = Vec::new();
            header_defs(&mut b, unique, 3, 0, 0);
            let s = String::from_utf8(b).unwrap();
            s.lines().next().unwrap().to_string()
        };
        assert_eq!(tid(255), "#define T_ID\tunsigned char");
        assert_eq!(tid(256), "#define T_ID\tunsigned short");
        assert_eq!(tid(65535), "#define T_ID\tunsigned short");
        assert_eq!(tid(65536), "#define T_ID\tunsigned int");
    }
}
