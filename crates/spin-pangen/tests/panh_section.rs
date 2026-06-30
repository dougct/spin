//! Section gate for pan.h, two tiers (both ratchet as features land; the whole-file
//! pan.h gate in `corpus_gen.rs` turns green only at Stage H):
//!
//! * **H1-H4** — the `gensrc` prologue up to and including the `S_F_MAP` typedef. We
//!   compare the golden against our emitted pan.h **truncated at `} S_F_MAP;`**, so
//!   this tier is unaffected by the H5+ sections that now follow.
//! * **H1-H4 + H5** — the per-proctype state inventory + `extern` source-map decls
//!   ([`spin_pangen`]'s `panh::states`). Compares the **full** emitted pan.h as a
//!   golden prefix. A claim-bearing model needs its `ltl`→never claim lowered (so
//!   `g.procs` has the claim proctype); a model whose flags/claims aren't yet computed
//!   diverges and is counted below the H5 floor until its step lands.

use std::fs;
use std::path::Path;

// H1-H4 prefix (unchanged by H5). The 10 below diverge on a deferred flag:
//   * 8 (ex_3a, bakery, mobile1/2, petersonN, train, zune): REM_REFS (proc@label in ltl).
//   * 2 (priorities, rtos1): HAS_PRIORITY (multi-source count).
//   * 1 (leader_trace): EVENT_TRACE (trace/notrace support, 8.E17).
const FLOOR_H1H4: usize = 68;

// H1-H4 + H5 prefix. Below the H1-H4 floor by the H5-specific divergers (a deeper
// prefix is stricter): the 10 above PLUS the pftp family (App.F.pftp, p337.pftp.ses,
// p123) — a pre-existing flow global-Seqno off-by-one (`_nstates`/`maxseq`/`_endstate`
// differ; `minseq`/find_min MATCHES), for/select state-count (for_select_example), and
// patterns (its `pc10` is untranslatable, so its claim set is incomplete). The ltl
// claim models (diskhead, ltl_example, leader, salesman, …) DO match — the claim
// injection gives them the right `_nstatesN`. Ratchets up as the above are fixed.
const FLOOR_H5: usize = 63;

const SFMAP_END: &[u8] = b"} S_F_MAP;\n";

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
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
    let (mut ok_h4, mut ok_h5) = (0usize, 0usize);
    let mut h5_misses: Vec<String> = Vec::new();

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

        // Sanity: H5 now follows S_F_MAP; the full emitted pan.h ends at the H5 extern
        // decls (`src_file0[]`, since the reverse `ready` loop ends at tn=0).
        assert!(
            pan.pan_h.ends_with(b"extern S_F_MAP src_file0[];\n\n"),
            "{base}: emitted pan.h does not end at the H5 extern decls"
        );

        // H1-H4 tier: compare the golden against our pan.h truncated at S_F_MAP.
        let h4_end = find_sub(&pan.pan_h, SFMAP_END)
            .map(|i| i + SFMAP_END.len())
            .unwrap_or(pan.pan_h.len());
        if golden.starts_with(&pan.pan_h[..h4_end]) {
            ok_h4 += 1;
        }

        // H1-H4 + H5 tier: the full emitted pan.h must be a golden prefix.
        if golden.starts_with(&pan.pan_h) {
            ok_h5 += 1;
        } else {
            h5_misses.push(base.to_string());
        }
    }

    eprintln!("pan.h H1-H4 prefix:    {ok_h4}/{total} match");
    eprintln!("pan.h H1-H4+H5 prefix: {ok_h5}/{total} match");
    if !h5_misses.is_empty() {
        eprintln!("H5 misses: {h5_misses:?}");
    }
    assert!(
        ok_h4 >= FLOOR_H1H4,
        "pan.h H1-H4 prefix regressed: {ok_h4} < floor {FLOOR_H1H4}"
    );
    assert!(
        ok_h5 >= FLOOR_H5,
        "pan.h H1-H4+H5 prefix regressed: {ok_h5} < floor {FLOOR_H5}"
    );
}

/// First index of `needle` in `hay`.
fn find_sub(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}
