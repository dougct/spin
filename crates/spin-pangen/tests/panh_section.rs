//! Section gate for pan.h, three tiers (each ratchets as features land; the whole-file
//! pan.h gate in `corpus_gen.rs` turns green only at Stage H). Each tier compares the
//! golden against a deeper prefix of our emitted pan.h, so a deeper tier is stricter
//! (its match count is ≤ the shallower one's):
//!
//! * **H1-H4** — the `gensrc` prologue up to and including the `S_F_MAP` typedef.
//!   Compared against our emitted pan.h **truncated at `} S_F_MAP;`**.
//! * **H1-H5** — adds the per-proctype state inventory + `extern` source-map decls
//!   ([`spin_pangen`]'s `panh::states`). Compared against our pan.h **truncated at the
//!   H5 boundary** (`extern S_F_MAP src_file0[];` + its trailing blank), so this tier
//!   stays immune to H6a regressions.
//! * **H1-H6a** — adds the post-walk `T_ID`/`_T5`/`_T2`/`WS`/`SYNC`/`ASYNC`/`NCORE`
//!   block ([`panh::header_defs`]). Compared against our pan.h **truncated at the NCORE
//!   block end**, and counted only for models that actually emit H6a (the walk
//!   completed). Insulated from H6b regressions.
//! * **H1-H6b** — adds the per-proctype `P`-structs (header fields + `dolocal`
//!   locals + `Air`), the `putunames` typedef structs, and the `Pclaim`/`NCLAIMS`
//!   tail ([`panh::structs`]). Full emitted pan.h, walked models only — now capped
//!   by H6a (every walked H6a match also renders its full P-struct section).

use std::fs;
use std::path::Path;

// H1-H4 prefix (unchanged by H5/H6, and — being FlowGraph-only — independent of the
// transition walk / receive rendering). The 9 below diverge on a deferred flag:
//   * 7 (ex_3a, bakery, mobile1/2, petersonN, train, zune): REM_REFS (proc@label in ltl).
//   * 1 (rtos1): HAS_PRIORITY (multi-source count).
//   * 1 (leader_trace): EVENT_TRACE (trace/notrace support, 8.E17).
// Floor 68->69: `priorities` joined the match set via the earlier has_priority work
// (8.E9-era, commits 708853a/4904328), NOT the receive statement — the floor was stale.
const FLOOR_H1H4: usize = 69;

// H1-H5 prefix (truncated at the H5 boundary, so independent of H6a). Below the H1-H4
// floor by the H5-specific divergers (a deeper prefix is stricter): the 9 above PLUS
// the pftp family (App.F.pftp, p337.pftp.ses, p123) — a pre-existing flow global-Seqno
// off-by-one (`_nstates`/`maxseq`/`_endstate` differ; `minseq`/find_min MATCHES),
// for/select state-count (for_select_example), and patterns (its `pc10` is
// untranslatable, so its claim set is incomplete). The ltl claim models (diskhead,
// ltl_example, leader, salesman, …) DO match. Floor 63->64 is the same `priorities`
// has_priority gain (not recv). Ratchets up as the above are fixed.
const FLOOR_H5: usize = 64;

// H1-H6a prefix (truncated at the NCORE block end, so independent of H6b). H6a's
// `_T5`/`_T2` need the walker's transition count, so only models the walker fully
// supports can match; of those, the count and `T_ID`/`SYNC`/`ASYNC` must also agree.
// 36->53 with the async receive statement (8.E12): every newly-walked recv model (async
// AND rendezvous — H6a is walk-count-driven, handshake-independent) now emits H6a.
// 53->56: lock the true actual (the floor had lagged the count).
const FLOOR_H6A: usize = 56;

// H1-H6b prefix (truncated at the Head0 boundary, so independent of H8-H9). With
// `typ2c`/`dolocal` local rendering + `putunames`, most walked H6a matches also render
// their full P-struct section; slightly below H6a (51 vs 53) where a struct-local
// render still diverges. Rises with the H6a floor.
// 51->54: lock the true actual (the floor had lagged the count).
const FLOOR_H6B: usize = 54;

// H1-H9 prefix (full emitted pan.h, walked models only). Adds the state-vector block
// (`state_vector`: Head0/Header/Header0/Head1 templates, `#define StackSize`, the
// global `State` members via `doglobal`, the sv[] area, `} State;`, TRIX_v6,
// `#define HAS_TRACK 0`, hidden globals). **Equals H6b (54)**: the state-vector block
// is byte-exact for every model that reaches it. `doglobal`/`dohidden` consult the
// dead-variable auto-hide set (`globals::hidden_globals`, C's `chanaccess`/`deadvar`)
// so a write-only/print-only global is demoted to `/* hidden variable: */`, matching
// `putstmnt`'s `now.`-prefix rule. Remaining pan.h misses diverge EARLIER (REM_REFS,
// event-trace, pftp, patterns), not in H8-H9. Whole-file pan.h waits on Stage H.
const FLOOR_H9: usize = 54;

const SFMAP_END: &[u8] = b"} S_F_MAP;\n";
// End of H5: the last `extern S_F_MAP src_fileN[]` is `src_file0` (reverse loop ends at
// tn=0), followed by H5's trailing blank line. H6a begins immediately after.
const H5_END: &[u8] = b"extern S_F_MAP src_file0[];\n\n";
// H6a's static block opener — present iff the walk completed and H6a was emitted.
const H6_MARK: &[u8] = b"#ifndef NCORE\n";
// End of H6a: the full static NCORE block. H6b (the P-structs) begins immediately after.
const NCORE_END: &[u8] = b"#ifndef NCORE\n\t#ifdef DUAL_CORE\n\t\t#define NCORE\t2\n\t#elif QUAD_CORE\n\t\t#define NCORE\t4\n\t#else\n\t\t#define NCORE\t1\n\t#endif\n#endif\n\n";
// Start of the H8-H9 state-vector block (`Head0`'s first line). H6b ends here; H9
// begins with it.
const HEAD0_MARK: &[u8] = b"#if defined(BFS) && defined(REACH)\n";
// Start of the H10-H12 tail (`gensrc` after `genheader`). H9 ends here; whole-file
// pan.h (tail included) is gated separately by `corpus_gen`'s FLOOR_PAN_H.
const TAIL_MARK: &[u8] = b"#define FORWARD_MOVES\t\"pan.m\"\n";

fn root() -> String {
    {
        // Normalized, so the path handed to `preprocess` is the SAME one the oracle was
        // invoked with. cpp echoes it verbatim into its `#` line markers and the port now
        // keeps it verbatim (as C's `Fname` does), so a `..`-carrying root would put
        // `crates/spin-pangen/../../Examples/x.pml` into pan.c's `S_F_MAP` and every
        // `file:line` the goldens pin.
        let raw = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
        std::fs::canonicalize(&raw)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or(raw)
    }
}

#[test]
fn panh_prefix_ratchet() {
    let root = root();
    let gdir = format!("{root}/tests/golden");
    if !Path::new(&gdir).exists() {
        eprintln!("skipping: no tests/golden");
        return;
    }
    let manifest =
        fs::read_to_string(format!("{root}/tests/corpus/MANIFEST.txt")).unwrap_or_default();

    let mut total = 0;
    let (mut ok_h4, mut ok_h5, mut ok_h6a, mut ok_h6b, mut ok_h9) =
        (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut h9_misses: Vec<String> = Vec::new();

    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let base = Path::new(line).file_name().unwrap().to_str().unwrap();
        let model = format!("{root}/{line}");
        let Ok(pre) = spin_lexer::preprocess(Path::new(&model), &[]) else {
            continue;
        };
        let Ok(prog) = spin_parser::parse_program(&pre) else {
            continue;
        };
        let fname = std::fs::canonicalize(&model)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or(model.clone());
        let Ok(pan) = spin_pangen::generate(&prog, &fname) else {
            continue;
        };
        let Ok(golden) = fs::read(format!("{gdir}/{base}/pan.h")) else {
            continue;
        };
        total += 1;

        // Sanity: H5 is always present (every model has ≥1 proc, so `src_file0`).
        assert!(
            find_sub(&pan.pan_h, H5_END).is_some(),
            "{base}: emitted pan.h is missing the H5 extern decls"
        );

        // H1-H4 tier: compare the golden against our pan.h truncated at S_F_MAP.
        let h4_end = find_sub(&pan.pan_h, SFMAP_END)
            .map(|i| i + SFMAP_END.len())
            .unwrap_or(pan.pan_h.len());
        if golden.starts_with(&pan.pan_h[..h4_end]) {
            ok_h4 += 1;
        }

        // H1-H5 tier: truncate at the H5 boundary (independent of H6a).
        let h5_end = find_sub(&pan.pan_h, H5_END)
            .map(|i| i + H5_END.len())
            .unwrap_or(pan.pan_h.len());
        if golden.starts_with(&pan.pan_h[..h5_end]) {
            ok_h5 += 1;
        }

        // The H6a/H6b tiers count only models that actually emitted H6a (walk completed).
        let emits_h6 = find_sub(&pan.pan_h, H6_MARK).is_some();

        // H1-H6a tier: truncate at the NCORE block end (independent of H6b).
        let h6a_end = find_sub(&pan.pan_h, NCORE_END)
            .map(|i| i + NCORE_END.len())
            .unwrap_or(pan.pan_h.len());
        if emits_h6 && golden.starts_with(&pan.pan_h[..h6a_end]) {
            ok_h6a += 1;
        }

        // H1-H6b tier: truncate at the Head0 boundary (independent of H8-H9).
        let h6b_end = find_sub(&pan.pan_h, HEAD0_MARK).unwrap_or(pan.pan_h.len());
        if emits_h6 && golden.starts_with(&pan.pan_h[..h6b_end]) {
            ok_h6b += 1;
        }

        // H1-H9 tier: truncate at the H10-H12 tail boundary (independent of the tail;
        // whole-file pan.h is gated by corpus_gen's FLOOR_PAN_H).
        let h9_end = find_sub(&pan.pan_h, TAIL_MARK).unwrap_or(pan.pan_h.len());
        if emits_h6 && golden.starts_with(&pan.pan_h[..h9_end]) {
            ok_h9 += 1;
        } else if emits_h6 {
            h9_misses.push(base.to_string());
        }
    }

    eprintln!("pan.h H1-H4 prefix:  {ok_h4}/{total} match");
    eprintln!("pan.h H1-H5 prefix:  {ok_h5}/{total} match");
    eprintln!("pan.h H1-H6a prefix: {ok_h6a}/{total} match");
    eprintln!("pan.h H1-H6b prefix: {ok_h6b}/{total} match");
    eprintln!("pan.h H1-H9 prefix:  {ok_h9}/{total} match");
    if !h9_misses.is_empty() {
        eprintln!("H9 misses (walked, diverge in state-vector): {h9_misses:?}");
    }
    assert!(
        ok_h4 >= FLOOR_H1H4,
        "pan.h H1-H4 prefix regressed: {ok_h4} < floor {FLOOR_H1H4}"
    );
    assert!(
        ok_h5 >= FLOOR_H5,
        "pan.h H1-H5 prefix regressed: {ok_h5} < floor {FLOOR_H5}"
    );
    assert!(
        ok_h6a >= FLOOR_H6A,
        "pan.h H1-H6a prefix regressed: {ok_h6a} < floor {FLOOR_H6A}"
    );
    assert!(
        ok_h6b >= FLOOR_H6B,
        "pan.h H1-H6b prefix regressed: {ok_h6b} < floor {FLOOR_H6B}"
    );
    assert!(
        ok_h9 >= FLOOR_H9,
        "pan.h H1-H9 prefix regressed: {ok_h9} < floor {FLOOR_H9}"
    );
}

/// First index of `needle` in `hay`.
fn find_sub(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}
