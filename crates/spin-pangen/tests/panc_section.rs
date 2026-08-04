//! Section gate for pan.c, two tiers (each ratchets as Stage G lands; the whole-file
//! pan.c gate in `corpus_gen.rs` only turns green at the end of Stage G). Each tier
//! compares the golden against a deeper prefix of our emitted pan.c, so a deeper tier
//! is stricter (its match count is ≤ the shallower one's):
//!
//! * **C1-C6** — the `gensrc` pan.c head up to and including the `Index` bound-check
//!   macro. Compared against our pan.c **truncated at the `Index` macro**, so this tier
//!   stays immune to the C7+ sections that now follow.
//! * **C1-C7** — adds the per-proctype source-map arrays `src_ln`/`src_file`/`reached`/
//!   `loopstate` + the post-loop `src_all`/`flref` ([`spin_pangen`]'s `srcmap`), walked
//!   models only (a bailed walk emits no C7). Truncated at the C8 boundary.
//! * **C1-C8** — adds `code_lookup[]` + `Air[]`/`procname[]`/`btypes`/`Btypes[]`
//!   ([`spin_pangen`]'s `panc::code_lookup_and_air`). Full emitted pan.c, walked only.

use std::fs;
use std::path::Path;

// The pan.c head is model-invariant except the banner path and the per-proctype
// locinit count, so all 78 match. Unchanged by C7 (truncated at the Index macro).
const FLOOR_C6: usize = 78;

// C1-C7 prefix (full emitted, walked models only). The source-map arrays derive
// faithfully from the walker's per-state line/file (`putsrc`) + the `putskip`
// reached-set; a model matches only when BOTH already agree with C through C7. The
// Line fixes took this 17->31: `do` break-target line (flow.c:447, 17->29), the claim
// `_spin_nvr.tmp` origin (lineno 0 + file, main.c:1171, 29->30), and the bare-condition
// expr line (nn, spin.y:712) + the option-last `next_line` lookahead (flow `if_seq`,
// 30->31, closing ex_6). Then 31->37: the `select` desugaring pins every expansion
// state to the select's line (sel_index/for_body, salesman1/2), the if/do join target
// takes the NEXT statement's HEAD line not its nn state line (`Step::head_line`,
// flow.c:394), and a merge-chain-internal `.`/goto/break is `putskip`ed via `doforward`
// (putstmnt pangen2.c:3293), closing sat/sort/werkplaats/ltl_gen. Then 37->38: the
// d_step body `putskip`s each in-block leaf (dstep.c:382, putCode's `default:` case)
// and `unskip`s the block's first state (dstep.c:310), closing life. The remaining
// miss caps it below the walked set — MISS-only (a wrong/short byte breaks
// `starts_with`, so it can't false-match):
//   * patterns: a permanent divergence on a MALFORMED formula, not a fixable gap.
//     Its `ltl pc10` has `!R&` (a bitwise `&`, evidently a typo for `&&`) immediately
//     followed by the temporal `X(...)`. C leniently scans the leaf as a raw ProMeLa
//     expression and embeds `X(...)` as a garbage sub-expression (renders
//     `(!(R)&337)`, an undeclared-name artifact), keeping the claim; our LTL parser
//     correctly rejects the propositional/temporal mix, so we inject one fewer claim
//     and the proctype numbering shifts. Every OTHER patterns formula parses; only
//     pc10 diverges. Reproducing C's `337` byte-for-byte would mean porting C's
//     malformed-leaf embedding + exact symbol numbering — garbage-in/garbage-out from
//     a typo, so it is deliberately NOT reproduced.
// Ratchets up as each is closed.
// 38->52: the full async receive statement (8.E12) lets the recv models walk instead
// of bailing, so their pan.c C7 source-map arrays (`src_ln`/`src_file`/reached) are now
// emitted — matching for every model whose walk completes byte-exactly (async recv +
// rendezvous recv, whose C7 topology is walk-driven and handshake-independent).
// 52->60: lock the true actual (the floor had lagged the count).
// 60->70: lock the current actual — the source-map prefix (through `code_lookup`)
// is walk-driven and unaffected by the Stage-G engine that now follows it.
const FLOOR_C7: usize = 70;

// C1-C8 prefix: adds the `code_lookup[]` table + `Air[]`/`procname[]`/`btypes`/
// `Btypes[]` (panc::code_lookup_and_air, right after the source-map). Truncated at
// the `spin_c_typ` line (the genheader tail that begins the Stage-G runtime engine),
// so this stays a genuine *prefix* check even now that the whole engine is emitted.
// The whole-file pan.c gate lives in `corpus_gen.rs` (Stage G).
// 60->66: with the C8 tier now truncated at the engine boundary, its true actual
// (prefix through `Btypes[]`) is 66 — code_lookup/Air/Btypes add divergence beyond
// the source-map for a few channel models but match for 66.
const FLOOR_C8: usize = 66;

const INDEX_END: &[u8] = b"\t#define Index(x, y)\tx\n#endif\n";
// C7 is present iff the walk ran and emitted the per-proctype source-map arrays.
const C7_MARK: &[u8] = b"short src_ln";
// Start of C8 (the `code_lookup[]` table) — the C7/src-map tier truncates here.
const CODELOOKUP_MARK: &[u8] = b"struct {\n\tchar *c; char *t;\n} code_lookup[] = {\n";
// The `genheader` tail (`spin_c_typ`, right after `Btypes[]`) begins the Stage-G
// engine section. The C8 tier truncates here so it remains a C1-C8 prefix (through
// `Btypes[]`) rather than the whole file. For a multi-claim model this line is
// wrapped in `#ifndef NOCLAIM\n`, so the boundary backs up over that guard too.
const SPIN_C_TYP_MARK: &[u8] = b"uchar spin_c_typ[NCLAIMS];";
const NOCLAIM_GUARD: &[u8] = b"#ifndef NOCLAIM\n";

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
    let (mut ok_c6, mut ok_c7, mut ok_c8) = (0usize, 0usize, 0usize);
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

        let emits_c7 = find_sub(&pan.pan_c, C7_MARK).is_some();

        // C1-C7 tier: the source-map arrays, truncated at the C8 (code_lookup) boundary
        // so it stays insulated from C8.
        let c7_end = find_sub(&pan.pan_c, CODELOOKUP_MARK).unwrap_or(pan.pan_c.len());
        if emits_c7 && golden.starts_with(&pan.pan_c[..c7_end]) {
            ok_c7 += 1;
        }

        // C1-C8 tier: prefix through `Btypes[]`, truncated at the engine boundary
        // (the `spin_c_typ` genheader tail, backing up over a multi-claim
        // `#ifndef NOCLAIM` guard) so it stays a prefix check, not the whole file.
        let c8_end = match find_sub(&pan.pan_c, SPIN_C_TYP_MARK) {
            Some(i)
                if i >= NOCLAIM_GUARD.len()
                    && &pan.pan_c[i - NOCLAIM_GUARD.len()..i] == NOCLAIM_GUARD =>
            {
                i - NOCLAIM_GUARD.len()
            }
            Some(i) => i,
            None => pan.pan_c.len(),
        };
        if emits_c7 && golden.starts_with(&pan.pan_c[..c8_end]) {
            ok_c8 += 1;
        } else if first_miss.is_none() && emits_c7 {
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
    eprintln!("pan.c C1-C8 prefix: {ok_c8}/{total} match");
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
    assert!(
        ok_c8 >= FLOOR_C8,
        "pan.c C1-C8 prefix regressed: {ok_c8} < floor {FLOOR_C8}"
    );
}

/// First index of `needle` in `hay`.
fn find_sub(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}
