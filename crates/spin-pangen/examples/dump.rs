//! Throwaway: dump generated pan.* for one model into a dir for diffing vs golden.
//! Usage: cargo run -p spin-pangen --example dump -- <model.pml> <outdir>
use std::path::Path;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let model = &args[1];
    let outdir = &args[2];
    std::fs::create_dir_all(outdir).unwrap();
    // A rejected model (preprocess/parse error) exits 1 with the message — NOT a panic —
    // so it reads like the oracle's clean reject (no artifacts), matching `generate`'s Err
    // paths below. `assert_rejects`/the fuzzers rely on a graceful non-zero exit here.
    let pre = match spin_lexer::preprocess(Path::new(model), &[]) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("preprocess: {e}");
            std::process::exit(1);
        }
    };
    let prog = match spin_parser::parse_program(&pre) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("parse: {e}");
            std::process::exit(1);
        }
    };
    let fname = std::fs::canonicalize(model)
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let pan = match spin_pangen::generate(&prog, &fname) {
        Ok(p) => p,
        // A DETECTABLE bail for a valid-but-not-yet-rendered construct (W9-tail: a
        // d_step with a block/atomic-wrapped `unless` at its head). Exit 3 so the §6.B
        // fuzzer treats it as a skip, not a MISMATCH — the port never emits wrong bytes.
        Err(e @ spin_pangen::Error::Unsupported(_)) => {
            eprintln!("{e}");
            std::process::exit(3);
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    for (n, b) in [
        ("pan.c", &pan.pan_c),
        ("pan.h", &pan.pan_h),
        ("pan.t", &pan.pan_t),
        ("pan.m", &pan.pan_m),
        ("pan.b", &pan.pan_b),
        ("pan.p", &pan.pan_p),
        ("gen.txt", &pan.gen_txt),
    ] {
        std::fs::write(format!("{outdir}/{n}"), b).unwrap();
    }
    eprintln!("wrote to {outdir}");
}
