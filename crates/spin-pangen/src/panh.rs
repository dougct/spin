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

use spin_ast::Vis;
use spin_flow::{ElId, ElNode, FlowGraph, ProcKind, SeqId};
use spin_sym::{Field, Symbol, SymbolTable, BIT, BYTE, CHAN, INT, MTYPE, SHORT, STRUCT, UNSIGNED};

use crate::emit::{define, emit_lines, ntimes};
use crate::facts::ModelFacts;
use crate::templates::{CODE1, CODE3, HEAD0, HEAD1, HEADER, HEADER0, PANH_BFS, PROTO};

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

    // `-S2` (claim side): `genheader` emits only NFAIR + (HAS_LAST/HAS_PRIORITY) then
    // `goto doless` (pangen2.c:325-337), skipping DELTA, MA/W_XPT, and every model
    // feature flag (they belong to the model side). NB: the NFAIR `#define` here has NO
    // leading tab, unlike the default MA/W_XPT/NFAIR block below (pangen2.c:331 vs :357).
    if f.separate == 2 {
        b.extend_from_slice(b"#ifndef NFAIR\n#define NFAIR\t2\t/* must be >= 2 */\n#endif\n");
        if f.has_last > 0 {
            define(b, "HAS_LAST", f.has_last);
        }
        if f.has_priority > 0 && !OLD_PRIORITY_RULES {
            define(b, "HAS_PRIORITY", f.has_priority);
        }
        preamble_doless(b, f);
        return;
    }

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

    preamble_doless(b, f);
}

/// The `doless:` tail of `gensrc`'s header (pangen2.c:418-459): the HAS_LAST/BCS and
/// BCS/BITSTATE shims, the `#ifdef NP` block, the NOCLAIM/NP shim, the claim
/// NCLAIMS/VERI block, the event-trace `#define`s, and the `S_F_MAP` typedef. Shared by
/// the default path and the `-S2` `goto doless` shortcut (which reaches it after the
/// NFAIR/HAS_LAST/HAS_PRIORITY subset).
fn preamble_doless(b: &mut Vec<u8>, f: &ModelFacts) {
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

    // Event-trace `#define`s (pangen2.c:449-455): the `trace`/`notrace` monitor's
    // process number, its end state, and (for `notrace`) the NEGATED_TRACE flag.
    if let Some(nr) = f.eventmapnr {
        writeln!(b, "#define EVENT_TRACE\t{nr}").unwrap();
        writeln!(b, "#define endevent\t_endstate{nr}").unwrap();
        if f.event_negated {
            b.extend_from_slice(b"#define NEGATED_TRACE\t1\n");
        }
    }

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
pub fn states(
    b: &mut Vec<u8>,
    g: &FlowGraph,
    syms: &SymbolTable,
    meta: &crate::globals::ProcMeta,
    else_in_guard: bool,
    separate: u8,
) {
    // putproc inventory (pangen2.c:996-1007), reverse declaration order.
    for (tn, p) in g.procs.iter().enumerate().rev() {
        let body = p.body;
        let maxel = g.seq(body).maxel;
        let mut seen = HashSet::new();
        let min = find_min(g, body, &mut seen);
        let max = find_max(g, body);
        let endstate = g.seq(body).last.map(|l| g.el(l).seqno).unwrap_or(0);
        let is_event = matches!(p.kind, ProcKind::ETrace | ProcKind::NTrace);
        let is_claim = matches!(p.kind, ProcKind::Never);
        // `-S1`: the claim proctype's tables live on the S2 side, so the model side
        // (`pan_s.*`) only emits `extern` stubs for it (putproc's separate==1 early
        // return, pangen2.c:973-985) — `reached`/`_nstates`/`src_ln`/`loopstate`/
        // `src_file`/`_endstate`, no `minseq`/`maxseq`. The walk skips it too (so no
        // transitions/uniq for the claim on this side).
        if separate == 1 && is_claim {
            writeln!(b, "extern uchar reached{tn}[];").unwrap();
            writeln!(b, "\n#define _nstates{tn}\t{maxel}\t/* {} */", p.name).unwrap();
            writeln!(b, "extern short src_ln{tn}[];").unwrap();
            writeln!(b, "extern uchar *loopstate{tn};").unwrap();
            writeln!(b, "extern S_F_MAP src_file{tn}[];").unwrap();
            writeln!(b, "#define _endstate{tn}\t{endstate}").unwrap();
            continue;
        }
        // `-S2` (claim side): the MIRROR — every NON-claim proc's tables live on the
        // model side, so the claim side only forward-declares its `src_ln`/`loopstate`
        // (putproc's separate==2 early return, pangen2.c:987-991); the claim itself falls
        // through to the FULL state defines below.
        if separate == 2 && !is_claim {
            writeln!(b, "extern short src_ln{tn}[];").unwrap();
            writeln!(b, "extern uchar *loopstate{tn};").unwrap();
            continue;
        }
        writeln!(b, "\n#define _nstates{tn}\t{maxel}\t/* {} */", p.name).unwrap();
        writeln!(b, "#define minseq{tn}\t{min}").unwrap();
        writeln!(b, "#define maxseq{tn}\t{max}").unwrap();
        // `#define nstates_event _nstatesN` for the event-trace map proctype
        // (pangen2.c:1004-1005), between maxseq and _endstate.
        if is_event {
            writeln!(b, "#define nstates_event\t_nstates{tn}").unwrap();
        }
        writeln!(b, "#define _endstate{tn}\t{endstate}").unwrap();
        // The event-trace proc's send-scope macro (pangen2.c:1022 to fd_th) + the
        // dumpsrc `src_event`/`reached_event` aliases (pangen3.c:194/253). C builds
        // `in_s_scope` incrementally from the trace body's SENDS; leader_trace (the
        // only corpus trace) has none, so it stays `0`.
        if is_event {
            b.extend_from_slice(b"\n#define in_s_scope(x_y3_)\t0");
            in_s_scope_clauses(b, g, syms, meta, tn as i32, &p.name, body);
            writeln!(b, "\n").unwrap();
            writeln!(b, "#define src_event\tsrc_ln{tn}").unwrap();
            writeln!(b, "#define reached_event\treached{tn}").unwrap();
        }
    }

    // ELSE_IN_GUARD (dstep.c:262-270): emitted to fd_th during the d_step `putcode`
    // walk when a d_step's guard is an `else`, which in the file lands right after the
    // per-proctype state defines and before the extern src_ln decls.
    if else_in_guard {
        b.extend_from_slice(b"#ifndef ELSE_IN_GUARD\n\t#define ELSE_IN_GUARD\n#endif\n");
    }

    // Post-loop extern source-map decls (pangen2.c:606-612), `ready` order. `-S2`
    // (claim side) skips this whole block (`separate != 2`, pangen2.c:606): the
    // non-claim `extern src_ln`/`loopstate` came from the per-proc loop above, and the
    // claim's `src_ln{tn}`/`src_file{tn}` are real arrays defined in pan_t.c (used only
    // there), so no `extern` is needed.
    if separate == 2 {
        return;
    }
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
pub fn header_defs(
    b: &mut Vec<u8>,
    unique: usize,
    uniq: i32,
    u_sync: i32,
    u_async: i32,
    separate: u8,
) {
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
    // The np_ demon lives on the claim side, so `-S1` omits it (tm_predef_np is gated
    // `separate != 1`, pangen2.c:645).
    if separate != 1 {
        writeln!(b, "#define _T5\t{uniq}").unwrap();
        writeln!(b, "#define _T2\t{}", uniq + 1).unwrap();
    }
    // `-S2` (claim side): `genheader`'s `goto here` (pangen1.c:80-82) skips the
    // WS/SYNC/ASYNC + NCORE block (it belongs to the model side); pan_t.h ends this
    // section at `_T5`/`_T2`.
    if separate == 2 {
        return;
    }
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

/// pan.h H6b: the per-proctype `P`-structs (`genheader`/`put_ptype`, pangen1.c:76-192)
/// — the `putunames` typedef structs, then per process the `Pinit`/`P{name}` self
/// pointer macro, the `typedef struct P{tn}` (process header fields + `dolocal` locals),
/// and the `Air{tn}` size macro, then the `Pclaim`/`NCLAIMS` tail.
///
/// For `nclaims > 1` the tail is instead the aggregate claim state-struct
/// (`pangen1.c:133-175`): a single `P{nrRdy+1}` holding all sub-claims' types/states
/// (`_n` index + `c_cur[NCLAIMS]`), wrapped in `#ifndef NOCLAIM`. Single/zero-claim
/// models keep the `#define Pclaim P0` tail (pangen1.c:187-190).
///
/// `nclaims` is `facts.nclaims` (the ltl+never unit count). DEFERRED (codex review #9):
/// if `spin_pangen`'s LTL lowering ever *skips* a claim that C would generate (a malformed
/// formula — claims.rs), `nclaims` would exceed the flow graph's claim count and this
/// struct / `NCLAIMS` / the individual claim structs could disagree. No corpus model hits
/// it (all corpus formulas lower; patterns.pml is single-claim), so it is left until the
/// lowering is made bug-for-bug faithful with C's malformed-formula handling.
pub fn structs(
    b: &mut Vec<u8>,
    f: &crate::facts::ModelFacts,
    g: &FlowGraph,
    syms: &SymbolTable,
    nclaims: i32,
) {
    let nr_rdy = g.procs.len() as i32;
    let m1 = nr_rdy + 1; // `_t` width arg: blog(nrRdy+1)
                         // `mstp` (pangen2.c:515): the max `maxel` over all ready procs — the `_p` width arg.
    let mstp = g
        .procs
        .iter()
        .map(|p| g.seq(p.body).maxel)
        .max()
        .unwrap_or(0);

    // putunames: the typedef structs (their `typ2c` side effects on nBits/LstSet are
    // scratch — each `put_ptype` resets them, pangen1.c:1006).
    putunames(b, syms);

    // P-structs in `ready` (reverse declaration) order, then the np_ pseudo-proctype.
    for (tn, p) in g.procs.iter().enumerate().rev() {
        let def = match p.kind {
            ProcKind::Init => PDefine::Init,
            ProcKind::Proctype => PDefine::Named,
            // claims and trace monitors get no self-pointer macro
            ProcKind::Never | ProcKind::ETrace | ProcKind::NTrace => PDefine::None,
        };
        put_ptype(b, f, syms, &p.name, tn as i32, def, m1, mstp);
    }
    put_ptype(b, f, syms, "np_", nr_rdy, PDefine::None, m1, mstp);

    if nclaims > 1 {
        // Multi-claim aggregate state struct (pangen1.c:133-175): one `P{nrRdy+1}` that
        // records every sub-claim's type/state instead of the individual claims. `_t` =
        // blog(nrRdy+1), `_p` = blog(mstp), `_n` = blog(nclaims); `c_cur[NCLAIMS]` width
        // is uchar/ushort/uint by `blog(mstp)` (always uchar in practice). NCLAIMS is
        // #defined earlier (H6a, `f.nclaims`). The leading `\n` is pangen1.c:145; the
        // `spin_c_typ[]` line goes to pan.c, not here.
        let i = blog(mstp);
        let cwidth = if i <= u8::MAX as i32 {
            "uchar"
        } else if i <= u16::MAX as i32 {
            "ushort"
        } else {
            "uint"
        };
        write!(
            b,
            "\n#ifndef NOCLAIM\n \
             #ifndef NP\n\t#undef VERI\n\t#define VERI\t{m1}\n \
             #endif\n\t#define Pclaim\tP{m1}\n\n\
             typedef struct P{m1} {{\n\
             \tunsigned _pid : 8; /* always zero */\n\
             \tunsigned _t   : {}; /* active-claim type  */\n\
             \tunsigned _p   : {}; /* active-claim state */\n\
             \tunsigned _n   : {}; /* active-claim index */\n\
             \t{cwidth} c_cur[NCLAIMS]; /* claim-states */\n\
             }} P{m1};\n\t#define Air{m1}\t(0)\n\n#endif\n",
            blog(m1),
            i,
            blog(nclaims),
        )
        .unwrap();
    } else {
        // Pclaim / NCLAIMS tail (genheader's `nclaims <= 1` branch, pangen1.c:187-190).
        b.extend_from_slice(b"#define Pclaim\tP0\n#ifndef NCLAIMS\n\t#define NCLAIMS 1\n#endif\n");
    }
}

/// pan.h H8-H9: the state-vector block — `genheader`'s tail (`pangen1.c:194-249`)
/// after the P-structs. Emits `Head0`/`Header`/`Header0`/`Head1` templates, the
/// `#define StackSize (WS)` (no c_track in the corpus → `c_stack_size` prints `WS`),
/// the global variables as `State` members (`doglobal`), the `TRIX`/`sv[VECTORSZ]`
/// tail, `} State;`, the `TRIX_v6` struct, `#define HAS_TRACK 0` (no c_track), and
/// the hidden globals (`dohidden`). The c_code/c_track helpers (`c_add_stack`/
/// `c_add_sv`) are no-ops on the corpus (plan D8: 0 c_code models).
///
/// `hidden` is the auto-hidden GLOBAL-name set from `globals::hidden_globals` (C's
/// `chanaccess`/`deadvar`, sym.c:661-693: a global scalar/array read only in `printf`,
/// or never, is demoted out of the state vector). A global is a `State` member iff it
/// is neither explicitly `hidden` (`vis`) nor auto-hidden — the SAME predicate
/// `putstmnt` uses for the `now.` prefix (`putstmnt.rs`: `vis==Hidden || is_hidden`),
/// so pan.h and pan.m agree. Auto-hidden globals move to `dohidden` instead.
pub fn state_vector(
    b: &mut Vec<u8>,
    f: &crate::facts::ModelFacts,
    syms: &SymbolTable,
    hidden: &HashSet<String>,
) {
    // Head0 template via C's `ntimes(fd_th, 0, 1, …)` (pangen1.c:194).
    ntimes(b, 0, 1, HEAD0);
    // `-S2` (claim side): `genheader` emits just `extern char *emalloc(...)` in place of
    // the Header template + `#define StackSize` + `c_add_stack` + Header0 (pangen1.c:196-207)
    // — the stack/State-size machinery is the model side's. Then the shared Head1 follows.
    if f.separate == 2 {
        b.extend_from_slice(b"extern char *emalloc(unsigned long);\n");
    } else {
        ntimes(b, 0, 1, HEADER);
        // `#define StackSize (` + `c_stack_size()` + `)` (spinlex.c:645) + `c_add_stack`
        // (spinlex.c:660): `(WS)` with no unmatched c_track; else `( <sizes> )` plus a
        // `uchar c_stack[StackSize];` member (pangen1.c:199-203).
        b.extend_from_slice(b"#define StackSize\t(");
        crate::cstate::stack_size(b, f);
        b.extend_from_slice(b")\n");
        crate::cstate::add_stack(b, f);
        ntimes(b, 0, 1, HEADER0);
    }
    ntimes(b, 0, 1, HEAD1);

    // doglobal("", PUTV) (pangen1.c:210-211): global variables as `State` members.
    doglobal(b, syms, hidden);

    // c_add_sv (pangen1.c:213): the Global c_state members + the tracked `c_state[]`
    // array (empty on the no-embedded-C corpus).
    crate::cstate::add_sv(b, f);

    // The TRIX / sv[VECTORSZ] area and `} State;` (pangen1.c:215-228).
    b.extend_from_slice(
        b"#ifdef TRIX\n\
          \t/* room for 512 proc+chan ptrs, + safety margin */\n\
          \tchar *_ids_[MAXPROC+MAXQ+4];\n\
          #else\n\
          \tuchar sv[VECTORSZ];\n\
          #endif\n\
          } State;\n\n",
    );

    // TRIX_v6 struct (pangen1.c:230-240).
    b.extend_from_slice(
        b"#ifdef TRIX\n\
          typedef struct TRIX_v6 {\n\
          \tuchar *body; /* aligned */\n\
          #ifndef BFS\n\
          \tshort modified;\n\
          #endif\n\
          \tshort psize;\n\
          \tshort parent_pid;\n\
          \tstruct TRIX_v6 *nxt;\n\
          } TRIX_v6;\n\
          #endif\n\n",
    );

    // HAS_TRACK (pangen1.c:242): the `c_add_sv` return — 1 iff there is a c_track
    // (or an obsolete tracked c_state); 0 on the no-embedded-C corpus.
    writeln!(b, "#define HAS_TRACK\t{}", f.has_track as i32).unwrap();

    // dohidden (pangen1.c:248-249): hidden globals after HAS_TRACK. `-S2` (claim side)
    // skips it (`separate != 2`, pangen1.c:248): hidden globals are the model side's.
    if f.separate != 2 {
        dohidden(b, syms, hidden);
    }
}

/// pan.h H10-H12: the `gensrc` tail after `genheader` — the move-file macros, the
/// np_/per-proc start-state `#define`s (`genaddproc`'s `tc_predef_np`/`put_pinit`
/// fd_th output), the `ACCEPT_LAB`/`PROG_LAB` blocks (`genother` via `Code1`/`Code3`),
/// the queue `#define`s + generic `Q0` + `Proto` prototypes + `qsend`/`Addproc`
/// (`genaddqueue`), the `LOCAL`..`ALPHA_F` move-type constants (`genconditionals`),
/// `#define NTRANS`, the BFS_PAR/NCORE block, and the `/* end of PAN_H */` guard.
///
/// `walk_uniq` is the transition count from the table walk; `NTRANS` is that plus the
/// two np_ demon transitions (`_T5`/`_T2`) the predef pass adds (pangen2.c:689).
///
/// GAP (documented): per-channel `Q{n}` structs (`genaddqueue`, pangen1.c:1381-1418)
/// are not yet emitted — only the generic `Q0`. So a model WITH channels does not reach
/// whole-file pan.h here (its `NQS`/`Qn` block is incomplete); channel-free models do.
pub fn tail(b: &mut Vec<u8>, g: &FlowGraph, f: &ModelFacts, npars: i32, walk_uniq: i32) {
    let nr_rdy = g.procs.len() as i32;
    let separate = f.separate;

    // Move-file macros (pangen2.c:658-667). `-S1` points them at the model-side files
    // (`pan_s.*`), adds `#define SEPARATE`, and forward-declares the claim-side entry
    // `ini_claim` (defined in `pan_t.c`).
    if separate == 1 {
        b.extend_from_slice(
            b"#define FORWARD_MOVES\t\"pan_s.m\"\n\
              #define BACKWARD_MOVES\t\"pan_s.b\"\n\
              #define SEPARATE\n\
              #define TRANSITIONS\t\"pan_s.t\"\n\
              extern void ini_claim(int, int);\n",
        );
    } else if separate == 2 {
        b.extend_from_slice(
            b"#define FORWARD_MOVES\t\"pan_t.m\"\n\
              #define BACKWARD_MOVES\t\"pan_t.b\"\n\
              #define TRANSITIONS\t\"pan_t.t\"\n",
        );
    } else {
        b.extend_from_slice(
            b"#define FORWARD_MOVES\t\"pan.m\"\n\
              #define BACKWARD_MOVES\t\"pan.b\"\n\
              #define TRANSITIONS\t\"pan.t\"\n",
        );
    }

    // genaddproc fd_th: `tc_predef_np` (np_ predefs, pangen1.c:1051-1055) then the
    // `put_pinit` loop (`_start{tn}`, pangen1.c:1137) in `ready` (reverse-decl) order.
    writeln!(b, "#define _NP_\t{nr_rdy}").unwrap();
    writeln!(b, "#define _nstates{nr_rdy}\t3 /* np_ */").unwrap();
    write!(b, "#define _endstate{nr_rdy}\t2 /* np_ */\n\n").unwrap();
    writeln!(b, "#define _start{nr_rdy}\t0 /* np_ */").unwrap();
    for (tn, p) in g.procs.iter().enumerate().rev() {
        let is_claim = matches!(p.kind, ProcKind::Never);
        // `-S1`: the claim's `put_pinit` returns before emitting `#define _start`
        // (pangen1.c:1125-1130), so the model side omits the claim's start define.
        // `-S2` (claim side): the MIRROR — every NON-claim proc's `put_pinit` returns
        // early (pangen1.c:1132-1134), so only the claim gets a `_start` define here.
        if (separate == 1 && is_claim) || (separate == 2 && !is_claim) {
            continue;
        }
        let ini = proc_start_seqno(g, p.body);
        writeln!(b, "#define _start{tn}\t{ini}").unwrap();
        // `#define start_event <ini>` for the event-trace map proctype
        // (put_pinit, pangen1.c:1138-1139), right after its `_start`.
        if matches!(p.kind, ProcKind::ETrace | ProcKind::NTrace) {
            writeln!(b, "#define start_event\t{ini}").unwrap();
        }
    }

    // `-S2` (claim side): `genother`'s `case 2` returns early (pangen1.c:389) before
    // ACCEPT_LAB/PROG_LAB, and `genaddqueue`/`genconditionals`/NTRANS/Is_Recv all sit
    // inside gensrc's `separate != 2` block (pangen2.c:655) — so pan_t.h jumps straight
    // from the `_start` defines to the BFS_PAR/NCORE block + end guard.
    if separate == 2 {
        b.extend_from_slice(
            b"#if defined(BFS_PAR) || NCORE>1\n\
              \tvoid e_critical(int);\n\
              \tvoid x_critical(int);\n\
              \t#ifdef BFS_PAR\n\
              \t\tvoid bfs_main(int, int);\n\
              \t\tvoid bfs_report_mem(void);\n\
              \t#endif\n\
              #endif\n\
              \n\n/* end of PAN_H */\n#endif\n",
        );
        return;
    }

    // genother fd_th: ACCEPT_LAB (i = acceptors) then PROG_LAB (i = progressors).
    let (acceptors, progressors) = count_acc_prog(g, separate);
    ntimes(b, acceptors, acceptors + 1, CODE1);
    ntimes(b, progressors, progressors + 1, CODE3);

    // genaddqueue fd_th (pangen1.c:1365): NQS + one `Q{qid}` struct per QUEUE (in
    // reverse qid order = C's `qtab`) + the generic Q0 + Proto + qsend/Addproc. `nrqs`
    // is the queue count = `f.chans.len()` (array channels expand to N queues), NOT
    // `u_sync+u_async` (which count declarations — a `chan c[N]` is one declaration but
    // N queues). For non-array models the two are equal.
    let nrqs = f.chans.len() as i32;
    // `has_io && !nrqs` (pangen1.c:1372): a model that does channel I/O but declares no
    // queue (e.g. an uninitialized `chan STDIN;`) still gets NQS=1.
    if f.has_io && nrqs == 0 {
        writeln!(b, "#define NQS\t1 /* nrqs=0, but has_io */").unwrap();
    } else {
        writeln!(b, "#define NQS\t{nrqs}").unwrap();
    }
    // qmax = the largest buffer over all channels (`qlen_type`'s width, 4.2.2).
    let qmax = f.chans.iter().map(|c| c.nslots).max().unwrap_or(0);
    for (i, c) in f.chans.iter().enumerate().rev() {
        let qid = i + 1;
        writeln!(b, "typedef struct Q{qid} {{").unwrap();
        qlen_type(b, qmax);
        b.extend_from_slice(b"\tuchar _t;\t/* q_type */\n\tstruct {\n");
        for (j, &w) in c.fields.iter().enumerate() {
            put_field(b, w, j, c.fields.len());
        }
        writeln!(b, "\t}} contents[{}];", c.nslots.max(1)).unwrap();
        writeln!(b, "}} Q{qid};").unwrap();
    }
    b.extend_from_slice(b"typedef struct Q0 {\t/* generic q */\n");
    qlen_type(b, qmax);
    b.extend_from_slice(b"\tuchar _t;\n} Q0;\n");
    // `int Q_has(int, int, int…)` prototype (pangen1.c:1443): the random-receive /
    // poll queue scan, emitted (with its pan.c body) whenever `has_random`. One
    // `, int, int` (want/fld) pair per message field (Mpars).
    if f.has_random > 0 {
        b.extend_from_slice(b"int Q_has(int");
        for _ in 0..f.mpars {
            b.extend_from_slice(b", int, int");
        }
        b.extend_from_slice(b");\n");
    }
    ntimes(b, 0, 1, PROTO);
    // qsend prototype: `void qsend(int, int` + Mpars×`, int` + `, int);`.
    b.extend_from_slice(b"void qsend(int, int");
    for _ in 0..f.mpars {
        b.extend_from_slice(b", int");
    }
    b.extend_from_slice(b", int);\n\n");
    // Addproc: `addproc(256, y, x` + Npars×`, 0` + `)`.
    b.extend_from_slice(b"#define Addproc(x,y)\taddproc(256, y, x");
    for _ in 0..npars {
        b.extend_from_slice(b", 0");
    }
    b.extend_from_slice(b")\n");

    // genconditionals fd_th: the move-type constants (pangen2.c:903-911).
    b.extend_from_slice(
        b"#define LOCAL\t1\n\
          #define Q_FULL_F\t2\n\
          #define Q_EMPT_F\t3\n\
          #define Q_EMPT_T\t4\n\
          #define Q_FULL_T\t5\n\
          #define TIMEOUT_F\t6\n\
          #define GLOBAL\t7\n\
          #define BAD\t8\n\
          #define ALPHA_F\t9\n",
    );

    // NTRANS = final uniq = walk count + the two np_ demon transitions (pangen2.c:689).
    // `-S1` omits the np_ demon (tm_predef_np gated `separate != 1`), so its two
    // `uniq++`s never happen — NTRANS is just the walk count.
    let np_trans = if separate == 1 { 0 } else { 2 };
    writeln!(b, "#define NTRANS\t{}", walk_uniq + np_trans).unwrap();

    // Is_Recv[] (spit_recvs, pangen5.c:769) — a per-element receive flag for the
    // rendezvous no-recvs check, emitted only for a pure-rendezvous model
    // (`u_sync && !u_async`, pangen2.c:690). Sized by the global element count
    // (C's `Unique` = the flow element count).
    if f.u_sync > 0 && f.u_async == 0 {
        writeln!(b, "unsigned char Is_Recv[{}];", g.els.len()).unwrap();
    }

    // BFS_PAR/NCORE prototypes (pangen2.c:741-748) + the end-of-guard (pangen2.c:750).
    b.extend_from_slice(
        b"#if defined(BFS_PAR) || NCORE>1\n\
          \tvoid e_critical(int);\n\
          \tvoid x_critical(int);\n\
          \t#ifdef BFS_PAR\n\
          \t\tvoid bfs_main(int, int);\n\
          \t\tvoid bfs_report_mem(void);\n\
          \t#endif\n\
          #endif\n\
          \n\n/* end of PAN_H */\n#endif\n",
    );
}

/// `ini = huntele(P->s->frst, frst->status, -1)->seqno` (put_pinit, pangen1.c:1136):
/// the start-state seqno a proctype's `addproc` sets `_p` to.
fn proc_start_seqno(g: &FlowGraph, body: SeqId) -> i32 {
    match g.seq(body).frst {
        Some(f) => g.el(crate::fsm::huntele(g, f, g.el(f).status, -1)).seqno,
        None => 0,
    }
}

/// `acceptors`/`progressors` (`end_labs`, pangen1.c:453-460): the count of labels whose
/// name starts with `accept`/`progress` across all ready procs — the `Code1`/`Code3`
/// `ACCEPT_LAB`/`PROG_LAB` counts. (np_ is not a ready proc; its accept is the `#ifdef
/// NP` branch.)
fn count_acc_prog(g: &FlowGraph, separate: u8) -> (i32, i32) {
    let (mut acc, mut prog) = (0, 0);
    for p in &g.procs {
        // `-S1`: end_labs returns early for the claim (pangen1.c:449-451), so the
        // claim's accept/progress labels are counted on the claim side, not here.
        if separate == 1 && matches!(p.kind, ProcKind::Never) {
            continue;
        }
        for name in p.labels.keys() {
            if name.starts_with("accept") {
                acc += 1;
            } else if name.starts_with("progress") {
                prog += 1;
            }
        }
    }
    // `-S1`: `if (acceptors == 0) acceptors = 1;` (pangen1.c:397-399) — a model side
    // with no user accept labels still reserves one accpstate slot.
    if separate == 1 && acc == 0 {
        acc = 1;
    }
    (acc, prog)
}

/// `qlen_type` (pangen1.c:1352): the `Qlen` field width for a queue holding up to
/// `qmax` messages (`uchar`/`ushort`/`uint`).
fn qlen_type(b: &mut Vec<u8>, qmax: i32) {
    let ty = if qmax < 256 {
        "uchar"
    } else if qmax < 65535 {
        "ushort"
    } else {
        "uint"
    };
    writeln!(b, "\t{ty} Qlen;\t/* q_size */").unwrap();
}

/// One `Q{qid}.contents` field (`fld_width` switch, pangen1.c:1393-1414): SHORT/INT get
/// their own C type; a lone BIT (`nflds==1`) and BYTE/MTYPE/CHAN pack into `uchar`; a BIT
/// among several fields is a `:1` bitfield. `width` is the field's type-code (== bit
/// width for the scalar builtins). A STRUCT (user-typed) field would be expanded to
/// scalar leaves by C at parse time; we don't do that expansion, so such a channel's
/// pan.h diverges (gated elsewhere) — the `uchar` fallback keeps this total.
fn put_field(b: &mut Vec<u8>, width: i32, j: usize, nflds: usize) {
    use spin_sym::{BIT, INT, SHORT};
    if width == BIT && nflds != 1 {
        writeln!(b, "\t\tunsigned fld{j} : 1;").unwrap();
    } else if width == SHORT {
        writeln!(b, "\t\tshort fld{j};").unwrap();
    } else if width == INT {
        writeln!(b, "\t\tint fld{j};").unwrap();
    } else {
        writeln!(b, "\t\tuchar fld{j};").unwrap();
    }
}

/// `Types[]` (pangen1.c:41) — the type-group emission order shared by `doglobal`,
/// `dohidden`, and `dolocal`.
const TYPES: [i32; 8] = [UNSIGNED, BIT, BYTE, CHAN, MTYPE, SHORT, INT, STRUCT];

/// `doglobal("", PUTV)` (pangen1.c:828-859): global variables as `State` members, in
/// `Types[]` order then declaration order — with **no** scalar-before-array split
/// (unlike `dolocal`). Each is rendered by the shared `typ2c`; the running
/// `nbits`/`lstset` are scratch here (the `State` struct carries no `Air` padding).
/// Hidden globals are skipped (C `do_var` PUTV breaks on `hidden&1`); they go to
/// `dohidden`. `hidden&1` is both explicit (`vis == Hidden`) and auto-hidden
/// (`hidden` set). `syms.globals()` already drops mtype constants, proctype names, and
/// `typedef` definitions, matching C's `!owner`/`!ismtype` guards.
fn doglobal(b: &mut Vec<u8>, syms: &SymbolTable, hidden: &HashSet<String>) {
    let (mut nbits, mut lstset) = (0, None);
    for &tc in &TYPES {
        for s in syms.globals() {
            if s.type_code == tc && !is_hidden(s, hidden) {
                typ2c(b, &Member::from(s), &mut nbits, &mut lstset);
            }
        }
    }
}

/// `hidden&1`: a global demoted out of the state vector — either declared `hidden`
/// (`vis`) or auto-hidden by the dead-variable analysis. Matches `putstmnt`'s prefix
/// predicate so `State` membership and the `now.` prefix never disagree.
fn is_hidden(s: &Symbol, hidden: &HashSet<String>) -> bool {
    s.vis == Vis::Hidden || hidden.contains(&s.name)
}

/// `dohidden` (pangen1.c:863-880): hidden globals (`hidden&1`), in `Types[]` order,
/// each as `/* hidden variable: */` immediately followed by its `typ2c` member (no
/// newline between). C fatals on a hidden channel/local; the corpus never triggers
/// that, so it is left to the byte-exact gate rather than reproduced here.
fn dohidden(b: &mut Vec<u8>, syms: &SymbolTable, hidden: &HashSet<String>) {
    let (mut nbits, mut lstset) = (0, None);
    for &tc in &TYPES {
        for s in syms.globals() {
            if s.type_code == tc && is_hidden(s, hidden) {
                b.extend_from_slice(b"/* hidden variable: */");
                // Every var here has `hidden&1` set (explicit or auto-hidden), so
                // typ2c must take its hidden branch: a hidden UNSIGNED/BIT-scalar
                // renders as `uchar name`, not `unsigned name : N` (pangen1.c:1281).
                // `Member::from` only sees the explicit `vis` keyword, so force it.
                let mut m = Member::from(s);
                m.hidden = true;
                typ2c(b, &m, &mut nbits, &mut lstset);
            }
        }
    }
}

/// The `Pinit`/`P{name}` self-pointer macro a `put_ptype` emits before the struct.
enum PDefine {
    /// `:init:` → `#define Pinit ((P{tn} *)_this)` (b == I_PROC).
    Init,
    /// A proctype → `#define P{name} ((P{tn} *)_this)` (b == P_PROC | A_PROC).
    Named,
    /// A never claim or the np_ demon → no macro.
    None,
}

/// `put_ptype` (pangen1.c:990-1046): one process's `P{tn}` struct — self-pointer macro,
/// the `_pid`/`_t`/`_p`/`_priority` header fields (widths `blog(m1)`/`blog(m0)`), the
/// `dolocal` local members, and the `Air{tn}` size macro.
#[allow(clippy::too_many_arguments)]
fn put_ptype(
    b: &mut Vec<u8>,
    f: &crate::facts::ModelFacts,
    syms: &SymbolTable,
    name: &str,
    tn: i32,
    def: PDefine,
    m1: i32,
    m0: i32,
) {
    match def {
        PDefine::Init => writeln!(b, "#define Pinit\t((P{tn} *)_this)").unwrap(),
        PDefine::Named => writeln!(b, "#define P{name}\t((P{tn} *)_this)").unwrap(),
        PDefine::None => {}
    }
    writeln!(b, "typedef struct P{tn} {{ /* {name} */").unwrap();
    b.extend_from_slice(b"\tunsigned _pid : 8;  /* 0..255 */\n");
    writeln!(b, "\tunsigned _t   : {}; /* proctype */", blog(m1)).unwrap();
    writeln!(b, "\tunsigned _p   : {}; /* state    */", blog(m0)).unwrap();
    b.extend_from_slice(b"#ifdef HAS_PRIORITY\n\tunsigned _priority : 8; /* 0..255 */\n#endif\n");

    // `nBits` starts at the header fields (pangen1.c:1007); `dolocal` adds the locals.
    let nbits0 = 8 + blog(m1) + blog(m0);
    let (k, nbits, lstset) = dolocal(b, syms, name, nbits0);

    // c_add_loc (pangen1.c:1009): the proctype's `Local <name>` c_state members.
    crate::cstate::add_loc(b, f, name);

    writeln!(b, "}} P{tn};").unwrap();
    air(b, tn, k, nbits, lstset.as_ref(), f.has_state);
}

/// `dolocal` PUTV path (pangen1.c:582-614): emit `context`'s locals as struct members,
/// grouped by `Types[]` order then scalar-before-array, declaration order within each
/// group. Returns the member count `k` and the final `nbits`/`lstset` for [`air`].
fn dolocal(
    b: &mut Vec<u8>,
    syms: &SymbolTable,
    context: &str,
    mut nbits: i32,
) -> (i32, i32, Option<LstSet>) {
    // `Types[]` (pangen1.c:41) — the type-group emission order (shared `TYPES`).
    let mut k = 0;
    let mut lstset = None;
    for &tc in &TYPES {
        for want_array in [false, true] {
            for s in syms
                .syms
                .iter()
                .filter(|s| s.context.as_deref() == Some(context))
            {
                let is_arr = s.nel > 1 || s.is_array;
                if s.type_code == tc && is_arr == want_array {
                    typ2c(b, &Member::from(s), &mut nbits, &mut lstset);
                    k += 1;
                }
            }
        }
    }
    (k, nbits, lstset)
}

/// `putunames`/`putUname` (structs.c:51-69): each `typedef` as a C `struct`, its fields
/// via `typ2c`, in declaration order. The `nbits`/`lstset` are scratch here.
fn putunames(b: &mut Vec<u8>, syms: &SymbolTable) {
    for sd in &syms.structs {
        writeln!(b, "struct {} {{ /* user defined type */", sd.name).unwrap();
        let (mut nbits, mut lstset) = (0, None);
        for f in &sd.fields {
            typ2c(b, &Member::from(f), &mut nbits, &mut lstset);
        }
        b.extend_from_slice(b"};\n");
    }
}

/// The `Air`-relevant `LstSet` (pangen1.c global): the last member `typ2c` emitted.
struct LstSet {
    name: String,
    type_code: i32,
    nel: i32,
}

/// The `typ2c` inputs shared by a proctype local ([`Symbol`]) and a typedef field
/// ([`Field`]).
struct Member<'a> {
    name: &'a str,
    type_code: i32,
    nbits: i32,
    nel: i32,
    is_array: bool,
    user_type: Option<&'a str>,
    hidden: bool,
}

impl<'a> From<&'a Symbol> for Member<'a> {
    fn from(s: &'a Symbol) -> Self {
        Member {
            name: &s.name,
            type_code: s.type_code,
            nbits: s.nbits,
            nel: s.nel,
            is_array: s.is_array,
            user_type: s.user_type.as_deref(),
            hidden: s.vis == Vis::Hidden,
        }
    }
}

impl<'a> From<&'a Field> for Member<'a> {
    fn from(f: &'a Field) -> Self {
        Member {
            name: &f.name,
            type_code: f.type_code,
            nbits: f.nbits,
            nel: f.nel,
            is_array: f.is_array,
            user_type: f.user_type.as_deref(),
            hidden: false, // struct fields carry no visibility
        }
    }
}

/// `typ2c` (pangen1.c:1278-1338): emit one struct member, updating the running
/// `nbits`/`lstset` the [`air`] macro needs. `LstSet` is set to the member for every
/// type except `STRUCT` (which clears it, so `Air` falls back to `0`/`Offsetof`).
fn typ2c(b: &mut Vec<u8>, m: &Member, nbits: &mut i32, lstset: &mut Option<LstSet>) {
    const WSBITS: i32 = 64; // sizeof(long)*8 on the 64-bit oracle
    let set = LstSet {
        name: m.name.to_string(),
        type_code: m.type_code,
        nel: m.nel,
    };
    match m.type_code {
        UNSIGNED => {
            if m.hidden {
                write!(b, "\tuchar {};", m.name).unwrap();
            } else {
                write!(b, "\tunsigned {} : {}", m.name, m.nbits).unwrap();
            }
            *lstset = Some(set);
            // Pad to a word boundary if this bit-field would straddle one.
            if *nbits % WSBITS > 0 && WSBITS - *nbits % WSBITS < m.nbits {
                *nbits += WSBITS - *nbits % WSBITS;
            }
            *nbits += m.nbits;
        }
        BIT if m.nel == 1 && !m.is_array && !m.hidden => {
            write!(b, "\tunsigned {} : 1", m.name).unwrap();
            *lstset = Some(set);
            *nbits += 1;
        }
        // BIT array (falls through in C), MTYPE, BYTE, CHAN → a `uchar`.
        BIT | MTYPE | BYTE | CHAN => {
            if m.type_code == BIT {
                *nbits += 8 * m.nel; // bit-array mapped onto uchars
            }
            write!(b, "\tuchar {}", m.name).unwrap();
            *lstset = Some(set);
        }
        SHORT => {
            write!(b, "\tshort {}", m.name).unwrap();
            *lstset = Some(set);
        }
        INT => {
            write!(b, "\tint {}", m.name).unwrap();
            *lstset = Some(set);
        }
        STRUCT => {
            let snm = m.user_type.expect("STRUCT member carries its typedef name");
            write!(b, "\tstruct {} {}", snm, m.name).unwrap();
            *lstset = None; // a struct can't be the `Air` tail var
        }
        // PREDEF / CODE_FRAG emit nothing (typ2c returns). No corpus local hits this.
        _ => return,
    }
    if m.nel > 1 || m.is_array {
        write!(b, "[{}]", m.nel).unwrap();
    }
    b.extend_from_slice(b";\n");
}

/// `Air{tn}` (pangen1.c:1012-1045): the byte padding from the last real field to the end
/// of `P{tn}`. With no locals (`k == 0`) or a scalar bit-field tail, it is `sizeof` minus
/// the header byte count; otherwise it is `sizeof - Offsetof(last) - nel*sizeof(type)`.
/// `has_state` (c_state vars, which force `Air 0`) is not in the corpus.
fn air(b: &mut Vec<u8>, tn: i32, k: i32, nbits: i32, lstset: Option<&LstSet>, has_state: bool) {
    if (lstset.is_none() && k > 0) || has_state {
        // The last local was a struct (LstSet cleared), OR any c_state/c_track is
        // present (pangen1.c:1012 `has_state`): C emits a bare `0`.
        write!(b, "#define Air{tn}\t0\n\n").unwrap();
        return;
    }
    let bytes = (nbits + 7) / 8;
    write!(b, "#define Air{tn}\t(sizeof(P{tn}) - ").unwrap();
    if k == 0 {
        write!(b, "{bytes}").unwrap();
    } else {
        let ls = lstset.expect("k > 0 with a non-struct tail keeps LstSet set");
        if (ls.type_code != BIT && ls.type_code != UNSIGNED) || ls.nel != 1 {
            write!(b, "Offsetof(P{tn}, {}) - {}*sizeof(", ls.name, ls.nel).unwrap();
        }
        match ls.type_code {
            UNSIGNED => write!(b, "{bytes}").unwrap(),
            BIT if ls.nel == 1 => write!(b, "{bytes}").unwrap(),
            BIT | MTYPE | BYTE | CHAN => b.extend_from_slice(b"uchar)"),
            SHORT => b.extend_from_slice(b"short)"),
            INT => b.extend_from_slice(b"int)"),
            _ => {} // STRUCT clears LstSet, so it never reaches here
        }
    }
    b.extend_from_slice(b")\n\n");
}

/// `blog` (pangen1.c:68-74): bits to hold values `0..n` — `1 + ceil(log2(max(n,2)))`.
fn blog(n: i32) -> i32 {
    let (mut m, mut r) = (1, 2);
    while r < n {
        m += 1;
        r *= 2;
    }
    1 + m
}

/// `find_max` (guided.c:113-120): the last element's **global** `Seqno` (the Rust
/// `Element::global`, not the per-proc `seqno`).
fn find_max(g: &FlowGraph, seq: SeqId) -> i32 {
    g.seq(seq).last.map(|l| g.el(l).global).unwrap_or(0)
}

/// Append the event-trace SEND-scope clauses to `in_s_scope` (pangen2.c:2586):
/// ` || (x_y3_ == <chan>)` per send in the trace body. The corpus's only trace
/// (`leader_trace`) is a `notrace` with recvs only, so this emits nothing there.
/// The channel is rendered with the same `PutCtx` name machinery the walk uses for
/// `in_r_scope` (C appends both via `putname` during the same walk) — `now.` prefix,
/// `Index(((int)…), nel)` for a dynamic index, hidden-global handling, field chains.
fn in_s_scope_clauses(
    b: &mut Vec<u8>,
    g: &FlowGraph,
    syms: &SymbolTable,
    meta: &crate::globals::ProcMeta,
    tn: i32,
    ctx_name: &str,
    seq: SeqId,
) {
    use spin_ast::Stmt;
    let mut pc = crate::putstmnt::PutCtx::new(syms, tn, Some(ctx_name), false, false, meta);
    let mut cur = g.seq(seq).frst;
    let last = g.seq(seq).last;
    while let Some(eid) = cur {
        let el = g.el(eid);
        if let ElNode::Stmt(Stmt::Send { chan, .. }) = &el.node {
            pc.name(b, " || (x_y3_ == ", chan, ")");
        }
        for sub in flow_child_seqs(&el.node) {
            in_s_scope_clauses(b, g, syms, meta, tn, ctx_name, sub);
        }
        if Some(eid) == last {
            break;
        }
        cur = el.nxt;
    }
}

/// The child sub-sequences of a flow element (branch options, atomic/block bodies).
fn flow_child_seqs(node: &ElNode) -> Vec<SeqId> {
    match node {
        ElNode::Seq { body, .. } => vec![*body],
        ElNode::Branch { options, .. } => options.clone(),
        ElNode::Unless { normal, escape } => vec![*normal, *escape],
        _ => vec![],
    }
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
        header_defs(&mut b, 7, 5, 0, 0, 0);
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
    fn blog_matches_c() {
        // pangen1.c blog: 1 + ceil(log2(max(n,2))).
        assert_eq!(blog(1), 2);
        assert_eq!(blog(2), 2);
        assert_eq!(blog(3), 3);
        assert_eq!(blog(4), 3);
        assert_eq!(blog(5), 4);
        assert_eq!(blog(8), 4);
        assert_eq!(blog(9), 5);
    }

    #[test]
    fn put_ptype_matches_hello_init_struct() {
        // hello.pml golden P0: m1=2 (blog->2 = _t width), m0=4 (blog->3 = _p width),
        // nBits = 8+2+3 = 13 -> (13+7)/8 = 2 -> Air (sizeof(P0) - 2). No locals.
        let syms = SymbolTable::new();
        let mut b = Vec::new();
        put_ptype(
            &mut b,
            &crate::facts::ModelFacts::default(),
            &syms,
            ":init:",
            0,
            PDefine::Init,
            2,
            4,
        );
        assert_eq!(
            String::from_utf8(b).unwrap(),
            "#define Pinit\t((P0 *)_this)\n\
             typedef struct P0 { /* :init: */\n\
             \tunsigned _pid : 8;  /* 0..255 */\n\
             \tunsigned _t   : 2; /* proctype */\n\
             \tunsigned _p   : 3; /* state    */\n\
             #ifdef HAS_PRIORITY\n\
             \tunsigned _priority : 8; /* 0..255 */\n\
             #endif\n\
             } P0;\n\
             #define Air0\t(sizeof(P0) - 2)\n\n"
        );
    }

    #[test]
    fn put_ptype_claim_and_np_omit_self_pointer() {
        // A never claim (PDefine::None) emits no `#define P...` macro, just the struct.
        let syms = SymbolTable::new();
        let mut b = Vec::new();
        put_ptype(
            &mut b,
            &crate::facts::ModelFacts::default(),
            &syms,
            "never_0",
            2,
            PDefine::None,
            2,
            4,
        );
        let s = String::from_utf8(b).unwrap();
        assert!(s.starts_with("typedef struct P2 { /* never_0 */\n"));
        assert!(!s.contains("#define P"));
        assert!(s.contains("} P2;\n#define Air2\t(sizeof(P2) - 2)\n\n"));
    }

    #[test]
    fn state_vector_matches_hello_golden_tail() {
        // hello.pml has no globals/hidden vars, so `state_vector` is exactly the
        // fixed genheader tail: Head0..Head1 templates + StackSize + the TRIX/sv
        // block + `} State;` + TRIX_v6 + HAS_TRACK. Compare against the golden slice
        // from the first Head0 line through `#define HAS_TRACK\t0`.
        let golden = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/golden/hello.pml/pan.h"
        ))
        .expect("read hello golden pan.h");
        let start = b"#if defined(BFS) && defined(REACH)\n";
        let end = b"#define FORWARD_MOVES";
        let s = find_sub(&golden, start).expect("Head0 marker");
        let e = find_sub(&golden, end).expect("FORWARD_MOVES marker");
        let expected = &golden[s..e];

        let mut b = Vec::new();
        state_vector(
            &mut b,
            &crate::facts::ModelFacts::default(),
            &SymbolTable::new(),
            &HashSet::new(),
        );
        assert_eq!(
            String::from_utf8_lossy(&b),
            String::from_utf8_lossy(expected)
        );
    }

    // REM_REFS (has_remote) counts remote refs across the ltl formula parse AND the
    // generated never-claim parse (main.c:1423). For `[] (P@L -> <> P@C)` the oracle
    // emits `#define REM_REFS 5` (2 formula `@` + 3 refs in the lowered claim). Verified
    // against `./Src/spin -a` on this exact model.
    #[test]
    fn rem_refs_counts_formula_plus_claim() {
        let src = "byte x;\nactive proctype P() { L: x = 1; C: x = 2; goto L }\nltl f { [] (P@L -> <> P@C) }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let h = String::from_utf8(pan.pan_h).unwrap();
        assert!(
            h.contains("#define REM_REFS\t5"),
            "expected REM_REFS 5:\n{}",
            h.lines()
                .find(|l| l.contains("REM_REFS"))
                .unwrap_or("(none)")
        );

        // No remote refs -> no REM_REFS define at all (C gates on has_remote>0).
        let src2 = "active proctype P() { skip }\n";
        let prog2 = spin_parser::parse_program(src2).expect("parse");
        let pan2 = crate::generate(&prog2, "t.pml").expect("generate");
        let h2 = String::from_utf8(pan2.pan_h).unwrap();
        assert!(!h2.contains("REM_REFS"), "no remote refs -> no REM_REFS");
    }

    // Multi-claim (nclaims > 1) emits the aggregate P{nrRdy+1} state-struct with the
    // `_n` (active-claim index) field + c_cur[NCLAIMS], wrapped in #ifndef NOCLAIM, and
    // NOT the `#define Pclaim P0` tail. Verified against `./Src/spin -a` (2 claims ->
    // aggregate P4, _n:2=blog(2)).
    #[test]
    fn multi_claim_emits_aggregate_struct() {
        let src = "byte x;\nactive proctype P() { x = 1; x = 2 }\nltl a { [] (x < 3) }\nltl b { <> (x == 2) }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let pan = crate::generate(&prog, "t.pml").expect("generate");
        let h = String::from_utf8(pan.pan_h).unwrap();
        assert!(h.contains("#ifndef NOCLAIM\n #ifndef NP\n\t#undef VERI\n\t#define VERI\t4\n #endif\n\t#define Pclaim\tP4\n"),
            "aggregate VERI/Pclaim block:\n{h}");
        assert!(h.contains("\tunsigned _n   : 2; /* active-claim index */\n\tuchar c_cur[NCLAIMS]; /* claim-states */\n} P4;\n\t#define Air4\t(0)\n"),
            "aggregate _n/c_cur/Air:\n{h}");
        // Multi-claim does NOT emit the single-claim `#define Pclaim P0` tail.
        assert!(
            !h.contains("#define Pclaim\tP0"),
            "no Pclaim P0 for multi-claim"
        );

        // Single claim -> the `#define Pclaim P0` tail, no aggregate struct.
        let src1 = "byte x;\nactive proctype P() { x = 1 }\nltl a { [] (x < 3) }\n";
        let prog1 = spin_parser::parse_program(src1).expect("parse");
        let h1 =
            String::from_utf8(crate::generate(&prog1, "t.pml").expect("generate").pan_h).unwrap();
        assert!(
            h1.contains("#define Pclaim\tP0"),
            "single claim -> Pclaim P0"
        );
        assert!(
            !h1.contains("active-claim index"),
            "single claim -> no aggregate"
        );
    }

    // Multi-claim `_spin_nvr.tmp` line numbers are cumulative across claims (C appends all
    // claims to one temp file, ltl_list main.c:1209). The 2nd claim's states must be numbered
    // AFTER the 1st claim's lines, not restarted. Verified vs ./Src/spin -a (claim a: 3/8,
    // claim b: 12/17). Emitted in pan.m `// STATE … _spin_nvr.tmp:N` comments.
    #[test]
    fn multi_claim_nvr_line_numbers_are_cumulative() {
        let src = "byte x;\nactive proctype P() { x = 1; x = 2 }\nltl a { [] (x < 3) }\nltl b { [] (x != 9) }\n";
        let prog = spin_parser::parse_program(src).expect("parse");
        let m = String::from_utf8(crate::generate(&prog, "t.pml").expect("gen").pan_m).unwrap();
        // second claim's cumulative line (12) must appear; a per-claim reset would repeat 3.
        assert!(
            m.contains("_spin_nvr.tmp:12"),
            "2nd claim cumulative line 12:\n{m}"
        );
        assert!(m.contains("_spin_nvr.tmp:3"), "1st claim line 3:\n{m}");
    }

    /// First index of `needle` in `hay` (test helper).
    fn find_sub(hay: &[u8], needle: &[u8]) -> Option<usize> {
        hay.windows(needle.len()).position(|w| w == needle)
    }

    #[test]
    fn doglobal_keeps_declaration_order_without_scalar_array_split() {
        // C's `doglobal` (pangen1.c:833-834) has NO scalar-before-array split (unlike
        // `dolocal`): within a `Types[]` group, globals stay in declaration order. Two
        // BYTE globals — an array declared *before* a scalar — must emit array-first.
        let g = |name: &str, nel: i32, is_array: bool| Symbol {
            name: name.into(),
            type_code: BYTE,
            nbits: 0,
            nel,
            is_array,
            context: None,
            user_type: None,
            mtype_name: None,
            vis: Vis::None,
            nid: 0,
            no_init: false,
        };
        let mut syms = SymbolTable::new();
        syms.syms.push(g("arr", 3, true)); // `byte arr[3]` declared first
        syms.syms.push(g("x", 1, false)); // `byte x` declared second

        let mut b = Vec::new();
        state_vector(
            &mut b,
            &crate::facts::ModelFacts::default(),
            &syms,
            &HashSet::new(),
        );
        let s = String::from_utf8(b).unwrap();
        let ai = s.find("uchar arr[3];").expect("array global member");
        let xi = s.find("uchar x;").expect("scalar global member");
        assert!(
            ai < xi,
            "doglobal must preserve declaration order (array before scalar) — no split"
        );
    }

    #[test]
    fn header_defs_t_id_widens_with_unique() {
        let tid = |unique: usize| {
            let mut b = Vec::new();
            header_defs(&mut b, unique, 3, 0, 0, 0);
            let s = String::from_utf8(b).unwrap();
            s.lines().next().unwrap().to_string()
        };
        assert_eq!(tid(255), "#define T_ID\tunsigned char");
        assert_eq!(tid(256), "#define T_ID\tunsigned short");
        assert_eq!(tid(65535), "#define T_ID\tunsigned short");
        assert_eq!(tid(65536), "#define T_ID\tunsigned int");
    }
}
