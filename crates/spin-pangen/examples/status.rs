//! Throwaway: report per-model match status for one output file across the corpus.
//! Usage: cargo run -p spin-pangen --example status -- [pan.c]
use std::path::Path;
fn main() {
    let which = std::env::args().nth(1).unwrap_or_else(|| "pan.c".into());
    let root = {
        // Normalized, so the path handed to `preprocess` is the SAME one the oracle was
        // invoked with. cpp echoes it verbatim into its `#` line markers and the port now
        // keeps it verbatim (as C's `Fname` does), so a `..`-carrying root would put
        // `crates/spin-pangen/../../Examples/x.pml` into pan.c's `S_F_MAP` and every
        // `file:line` the goldens pin.
        let raw = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
        std::fs::canonicalize(&raw)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or(raw)
    };
    let manifest = std::fs::read_to_string(format!("{root}/tests/corpus/MANIFEST.txt")).unwrap();
    let gdir = format!("{root}/tests/golden");
    let mut ok = 0;
    let mut fail: Vec<String> = vec![];
    let mut total = 0;
    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let base = Path::new(line).file_name().unwrap().to_str().unwrap();
        let model = format!("{root}/{line}");
        let pre = match spin_lexer::preprocess(Path::new(&model), &[]) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("preprocess {base}: {e:?}");
                continue;
            }
        };
        let prog = match spin_parser::parse_program(&pre) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("parse {base}: {e:?}");
                continue;
            }
        };
        let fname = std::fs::canonicalize(&model)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or(model.clone());
        let pan = spin_pangen::generate(&prog, &fname).unwrap();
        total += 1;
        let got: &[u8] = match which.as_str() {
            "pan.c" => &pan.pan_c,
            "pan.h" => &pan.pan_h,
            "pan.t" => &pan.pan_t,
            "pan.m" => &pan.pan_m,
            "pan.b" => &pan.pan_b,
            "pan.p" => &pan.pan_p,
            "gen.txt" => &pan.gen_txt,
            _ => panic!("unknown file {which}"),
        };
        let golden = std::fs::read(format!("{gdir}/{base}/{which}")).unwrap();
        if got == golden.as_slice() {
            ok += 1;
        } else {
            fail.push(base.to_string());
        }
    }
    eprintln!("{which}: {ok}/{total} match");
    eprintln!("FAIL ({}):", fail.len());
    for f in &fail {
        eprintln!("  {f}");
    }
}
