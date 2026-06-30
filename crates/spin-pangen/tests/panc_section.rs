//! Section gate for pan.c, two tiers (each ratchets as Stage G lands; the whole-file
//! pan.c gate in `corpus_gen.rs` only turns green at the end of Stage G). Each tier
//! compares the golden against a deeper prefix of our emitted pan.c, so a deeper tier
//! is stricter (its match count is ≤ the shallower one's):
//!
//! * **C1-C6** — the `gensrc` pan.c head up to and including the `Index` bound-check
//!   macro. Compared against our pan.c **truncated at the `Index` macro**, so this tier
//!   stays immune to the C7+ sections that now follow.
//! * **C1-C7** — adds the per-proctype source-map arrays `src_ln`/`src_file`/`reached`/
//!   `loopstate` + the post-loop `src_all`/`flref` ([`spin_pangen`]'s `srcmap`). Full
//!   emitted pan.c, walked models only (a bailed walk emits no C7).

use std::fs;
use std::path::Path;

// The pan.c head is model-invariant except the banner path and the per-proctype
// locinit count, so all 78 match. Unchanged by C7 (truncated at the Index macro).
const FLOOR_C6: usize = 78;

// C1-C7 prefix (full emitted, walked models only). The source-map arrays derive
// faithfully from the walker's per-state line/file (`putsrc`) + the `putskip`
// reached-set; a model matches only when BOTH already agree with C through C7. Three
// pre-existing, separately-tracked limiters cap this below the 36 walked models — all
// MISS-only (a wrong/short byte breaks `starts_with`, so none can false-match):
//   * (majority) the flow gives a `do` loop-back `.` target `next_line`, but C gives it
//     the `do`'s own line (flow.c:445) — a flow line-assignment issue C7 newly exposes
//     (the `.` is a generic state, so it never showed in pan.m). Incl. `select`-expanded
//     loops. A flow-crate fix, its own batch.
//   * claim/LTL proctypes need claim-specific line numbering for their `src_ln`/
//     `src_file`; until that lands (the never-claim sub-plan) claim models miss.
//   * `reached` for d_step inner CONTROL states (the putstmnt putskip, pangen2.c:3293,
//     covering `.`/goto/break inside a d_step, plus the dstep.c:310 unskip) is deferred;
//     the lone d_step model (life) misses — though it is also do-`.`-blocked.
// Ratchets up as each limiter closes.
const FLOOR_C7: usize = 17;

const INDEX_END: &[u8] = b"\t#define Index(x, y)\tx\n#endif\n";
// C7 is present iff the walk ran and emitted the per-proctype source-map arrays.
const C7_MARK: &[u8] = b"short src_ln";

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn panc_prefix_ratchet() {
    let root = root();
    let gdir = format!("{root}/tests/golden");
    if !Path::new(&gdir).exists() {
        eprintln!("skipping: no tests/golden");
        return;
    }
    let manifest =
        fs::read_to_string(format!("{root}/tests/corpus/MANIFEST.txt")).unwrap_or_default();

    let mut total = 0;
    let (mut ok_c6, mut ok_c7) = (0usize, 0usize);
    let mut first_miss: Option<String> = None;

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
        let Ok(golden) = fs::read(format!("{gdir}/{base}/pan.c")) else {
            continue;
        };
        total += 1;

        // Sanity: we always emit at least through the Index macro.
        assert!(
            find_sub(&pan.pan_c, INDEX_END).is_some(),
            "{base}: emitted pan.c is missing the Index macro"
        );

        // C1-C6 tier: compare the golden against our pan.c truncated at the Index macro.
        let c6_end = find_sub(&pan.pan_c, INDEX_END)
            .map(|i| i + INDEX_END.len())
            .unwrap_or(pan.pan_c.len());
        if golden.starts_with(&pan.pan_c[..c6_end]) {
            ok_c6 += 1;
        }

        // C1-C7 tier: full emitted pan.c (only models that actually emitted C7).
        if find_sub(&pan.pan_c, C7_MARK).is_some() && golden.starts_with(&pan.pan_c) {
            ok_c7 += 1;
        } else if first_miss.is_none() && find_sub(&pan.pan_c, C7_MARK).is_some() {
            let n = pan
                .pan_c
                .iter()
                .zip(golden.iter())
                .position(|(a, b)| a != b)
                .unwrap_or(pan.pan_c.len().min(golden.len()));
            let around = |buf: &[u8]| {
                let s = n.saturating_sub(30);
                let e = (n + 30).min(buf.len());
                String::from_utf8_lossy(&buf[s..e]).into_owned()
            };
            first_miss = Some(format!(
                "{base}: first C7 diff at byte {n}\n  got:  {:?}\n  want: {:?}",
                around(&pan.pan_c),
                around(&golden)
            ));
        }
    }

    eprintln!("pan.c C1-C6 prefix: {ok_c6}/{total} match");
    eprintln!("pan.c C1-C7 prefix: {ok_c7}/{total} match");
    if let Some(m) = &first_miss {
        eprintln!("{m}");
    }
    assert!(
        ok_c6 >= FLOOR_C6,
        "pan.c C1-C6 prefix regressed: {ok_c6} < floor {FLOOR_C6}"
    );
    assert!(
        ok_c7 >= FLOOR_C7,
        "pan.c C1-C7 prefix regressed: {ok_c7} < floor {FLOOR_C7}"
    );
}

/// First index of `needle` in `hay`.
fn find_sub(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}
