//! pan.h sections H1-H4: the `gensrc()` prologue (`Src/pangen2.c:223-459`) — the
//! `PAN_H` guard, version/source/width macros, BFS_PAR/BFS boilerplate, the
//! model-specific feature `#define`s, the `#ifdef NP` block, and the `S_F_MAP`
//! typedef. Byte-for-byte against the goldens' pan.h prefix (up to and including
//! `} S_F_MAP;`). The per-proctype/state-vector sections H5+ follow in later steps.

use crate::facts::ModelFacts;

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

    b.extend_from_slice(format!("#define SpinVersion\t\"{SPIN_VERSION}\"\n").as_bytes());
    b.extend_from_slice(b"#define PanSource\t\"");
    push_source(b, source);
    b.extend_from_slice(b"\"\n\n");

    b.extend_from_slice(format!("#define G_long\t{G_LONG}\n").as_bytes());
    b.extend_from_slice(format!("#define G_int\t{G_INT}\n\n").as_bytes());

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
    b.extend_from_slice(format!("\t#define NRUNS\t{}\n", f.runstmnts as i32).as_bytes());

    // --- fixed: rest of BFS_PAR, `#if defined(BFS)`, uchar/uint (pangen2.c:251-316) ---
    b.extend_from_slice(
        b"\t#ifndef BFS\n\
          \t\t#define BFS\n\
          \t#endif\n\
          \t#ifndef PUTPID\n\
          \t\t#define PUTPID\n\
          \t#endif\n\n\
          \t#if !defined(USE_TDH) && !defined(NO_TDH)\n\
          \t\t#define USE_TDH\n\
          \t#endif\n\
          \t#if defined(USE_TDH) && !defined(NO_HC)\n\
          \t\t#define HC /* default for USE_TDH */\n\
          \t#endif\n\
          \t#ifndef BFS_MAXPROCS\n\
          \t\t#define BFS_MAXPROCS\t64\t/* max nr of cores to use */\n\
          \t#endif\n\
          \t#define BFS_GLOB\t0\t/* global lock */\n\
          \t#define BFS_ORD\t\t1\t/* used with -DCOLLAPSE */\n\
          \t#define BFS_MEM\t\t2\t/* malloc from shared heap */\n\
          \t#define BFS_PRINT\t3\t/* protect printfs */\n\
          \t#define BFS_STATE\t4\t/* hashtable */\n\n\
          \t#define BFS_INQ \t2\t/* state is in q */\n\n\
          \t#ifdef BFS_FIFO\n\
          \t  #define BFS_ID(a,b)\t(BFS_STATE + (int) ((a)*BFS_MAXPROCS+(b)))\n\
          \t  #define BFS_MAXLOCKS\t(BFS_STATE + (BFS_MAXPROCS*BFS_MAXPROCS))\n\
          \t#else\n\
          \t  #ifndef BFS_W\n\
          \t\t#define BFS_W\t10\n\
          \t  #endif\n\
          \t  #define BFS_MASK\t((1<<BFS_W) - 1)\n\
          \t  #define BFS_ID\t(BFS_STATE + (int) (j1_spin & (BFS_MASK)))\n\
          \t  #define BFS_MAXLOCKS\t(BFS_STATE + (1<<BFS_W))\n\
          \t#endif\n\
          \t#undef NCORE\n\
          \textern int Cores, who_am_i;\n\
          \t#ifndef SAFETY\n\
          \t  #if !defined(BFS_STAGGER) && !defined(BFS_DISK)\n\
          \t\t#define BFS_STAGGER\t64 /* randomizer, was 16 */\n\
          \t  #endif\n\
          \t  #ifndef L_BOUND\n\
          \t\t#define L_BOUND \t10 /* default */\n\
          \t  #endif\n\
          \t  extern int L_bound;\n\
          \t#endif\n\
          \t#if defined(BFS_DISK) && defined(BFS_STAGGER)\n\
          \t\t#error BFS_DISK and BFS_STAGGER are not compatible\n\
          \t#endif\n\
          #endif\n\n\
          #if defined(BFS)\n\
          \t#ifndef SAFETY\n\
          \t\t#define SAFETY\n\
          \t#endif\n\
          \t#ifndef XUSAFE\n\
          \t\t#define XUSAFE\n\
          \t#endif\n\
          #endif\n\
          #ifndef uchar\n\
          \t#define uchar\tunsigned char\n\
          #endif\n\
          #ifndef uint\n\
          \t#define uint\tunsigned int\n\
          #endif\n",
    );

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
        def(b, "NTIM", f.n_timeouts);
    }
    if f.e_timeouts > 0 {
        def(b, "ETIM", f.e_timeouts);
    }
    if f.has_remvar {
        b.extend_from_slice(b"#define REM_VARS\t1\n");
    }
    if f.has_remote > 0 {
        def(b, "REM_REFS", f.has_remote);
    }
    if f.has_hidden > 0 {
        def(b, "HAS_HIDDEN", f.has_hidden);
        b.extend_from_slice(
            b"#if defined(BFS_PAR) || defined(BFS)\n\
              \t#error cannot use BFS on models with variables declared hidden\n\
              #endif\n",
        );
    }
    if f.has_last > 0 {
        def(b, "HAS_LAST", f.has_last);
    }
    if f.has_priority > 0 && !OLD_PRIORITY_RULES {
        def(b, "HAS_PRIORITY", f.has_priority);
    }
    if f.has_sorted > 0 {
        def(b, "HAS_SORTED", f.has_sorted);
    }
    if f.m_loss {
        b.extend_from_slice(b"#define M_LOSS\n");
    }
    if f.has_random > 0 {
        def(b, "HAS_RANDOM", f.has_random);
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
        def(b, "HAS_STACK", f.has_stack);
    }
    if f.has_enabled || (f.has_priority > 0 && !OLD_PRIORITY_RULES) {
        b.extend_from_slice(b"#define HAS_ENABLED\t1\n");
    }
    if f.has_unless > 0 {
        def(b, "HAS_UNLESS", f.has_unless);
    }
    if f.has_provided {
        // HAS_PROVIDED carries `has_provided` (a count in C); the sole corpus user
        // is pathfinder.pml with value 1.
        def(b, "HAS_PROVIDED", 1);
    }
    if f.has_pcvalue > 0 {
        def(b, "HAS_PCVALUE", f.has_pcvalue);
    }
    if f.has_badelse > 0 {
        def(b, "HAS_BADELSE", f.has_badelse);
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
        def(b, "HAS_NP", f.has_np);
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
    b.extend_from_slice(format!("\t#define VERI\t{}\t/* np_ */\n", f.nr_rdy).as_bytes());
    b.extend_from_slice(b"#endif\n");

    // NOCLAIM/NP shim (pangen2.c:437-439).
    b.extend_from_slice(b"#if defined(NOCLAIM) && defined(NP)\n\t#undef NOCLAIM\n#endif\n");

    // Claim block (pangen2.c:440-448): emitted whenever a never/ltl claim exists.
    // claimnr = process index of the default (last-declared) claim.
    if f.has_claim {
        b.extend_from_slice(b"#ifndef NOCLAIM\n");
        b.extend_from_slice(format!("\t#define NCLAIMS\t{}\n", f.nclaims).as_bytes());
        b.extend_from_slice(b"\t#ifndef NP\n");
        b.extend_from_slice(format!("\t\t#define VERI\t{}\n", f.claimnr).as_bytes());
        b.extend_from_slice(b"\t#endif\n#endif\n");
    }

    // NOTE: the event-trace `#define`s (`EVENT_TRACE`/`endevent`/`NEGATED_TRACE`,
    // pangen2.c:449-455) land with trace/notrace support (8.E17).

    // --- S_F_MAP typedef (pangen2.c:457-459); leading blank line ---
    b.extend_from_slice(
        b"\ntypedef struct S_F_MAP {\n\tchar *fnm;\n\tint from;\n\tint upto;\n} S_F_MAP;\n",
    );
}

/// `#define X\t<n>\n`.
fn def(b: &mut Vec<u8>, name: &str, n: i32) {
    b.extend_from_slice(format!("#define {name}\t{n}\n").as_bytes());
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
