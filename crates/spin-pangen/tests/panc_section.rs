//! Section gate for pan.c **C1-C6** (the `gensrc` pan.c head, up to the `Index`
//! bound-check macro). Our emitted pan.c currently ends at that macro, so for a
//! correctly-handled model it must be an exact **prefix** of the golden pan.c.
//! Stage-D analogue of `panh_section.rs`; ratchets as C7/C9 (8.7/8.8) and the
//! gen* sections (Stage G) land. The whole-file pan.c gate (`corpus_gen.rs`) only
//! turns green at the end of Stage G.

use std::fs;
use std::path::Path;

// The pan.c head is model-invariant except the banner path and the per-proctype
// locinit count, so all 78 match. Raised as 8.7/8.8 extend the emitted prefix.
const FLOOR: usize = 78;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn panc_head_is_golden_prefix_ratchet() {
    let root = root();
    let gdir = format!("{root}/tests/golden");
    if !Path::new(&gdir).exists() {
        eprintln!("skipping: no tests/golden");
        return;
    }
    let manifest =
        fs::read_to_string(format!("{root}/tests/corpus/MANIFEST.txt")).unwrap_or_default();

    let mut total = 0;
    let mut ok = 0;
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

        // Sanity: we always emit through the Index macro.
        assert!(
            pan.pan_c.ends_with(b"\t#define Index(x, y)\tx\n#endif\n"),
            "{base}: emitted pan.c does not end at the Index macro"
        );

        if golden.starts_with(&pan.pan_c) {
            ok += 1;
        } else if first_miss.is_none() {
            let n = pan
                .pan_c
                .iter()
                .zip(golden.iter())
                .position(|(a, b)| a != b)
                .unwrap_or(pan.pan_c.len().min(golden.len()));
            let around = |buf: &[u8]| {
                let s = n.saturating_sub(20);
                let e = (n + 20).min(buf.len());
                String::from_utf8_lossy(&buf[s..e]).into_owned()
            };
            first_miss = Some(format!(
                "{base}: first diff at byte {n}\n  got:  {:?}\n  want: {:?}",
                around(&pan.pan_c),
                around(&golden)
            ));
        }
    }

    eprintln!("pan.c C1-C6 prefix: {ok}/{total} match");
    if let Some(m) = &first_miss {
        eprintln!("{m}");
    }
    assert!(
        ok >= FLOOR,
        "pan.c C1-C6 prefix coverage regressed: {ok} < floor {FLOOR}"
    );
}
