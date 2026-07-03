//! Throwaway: dump generated pan.* for one model into a dir for diffing vs golden.
//! Usage: cargo run -p spin-pangen --example dump -- <model.pml> <outdir>
use std::path::Path;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let model = &args[1];
    let outdir = &args[2];
    std::fs::create_dir_all(outdir).unwrap();
    let pre = spin_lexer::preprocess(Path::new(model), &[]).unwrap();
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
