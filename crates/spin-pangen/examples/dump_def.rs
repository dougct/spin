//! Like `dump`, but forwards cpp `-D`/`-U` defines to the preprocessor so that
//! PARAMETRIZED models (many real-world Promela models reference `N`/`M`, resolved
//! via `-DN=…`/`-DM=…`) generate the same way the oracle does.
//!
//! Usage: cargo run -p spin-pangen --example dump_def -- [-DNAME=VAL ...] <model.pml> <outdir>
//!
//! With NO `-D` args this is byte-for-byte identical to `dump` (the defines slice
//! is empty, exactly like `dump`'s `&[]`). The oracle stores each `-D` arg verbatim
//! (`main.c:908`: `PreArg[++PreCnt] = &argv[1][0]`) and concatenates it into the cpp
//! command, so we forward each `-DNAME=VAL` token unchanged — pass the IDENTICAL
//! tokens to the oracle for a valid differential comparison.
use std::path::Path;
fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    // Split leading -D/-U preprocessor flags from the two positional args
    // (model, outdir). Forward the flag tokens verbatim to cpp.
    let mut defines: Vec<String> = Vec::new();
    let mut positional: Vec<String> = Vec::new();
    for a in raw {
        if a.starts_with("-D") || a.starts_with("-U") {
            defines.push(a);
        } else {
            positional.push(a);
        }
    }
    assert!(
        positional.len() == 2,
        "usage: dump_def [-DNAME=VAL ...] <model.pml> <outdir> (got positional {positional:?})"
    );
    let model = &positional[0];
    let outdir = &positional[1];
    std::fs::create_dir_all(outdir).unwrap();
    let pre = spin_lexer::preprocess(Path::new(model), &defines).unwrap();
    let prog = spin_parser::parse_program(&pre).unwrap();
    let fname = std::fs::canonicalize(model)
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let pan = spin_pangen::generate(&prog, &fname).unwrap();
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
