//! Throwaway: dump `spin -a -S<n>` output for one model, using the on-disk names the
//! oracle picks from `Cfile[i].nm[separate]` (`pan_s.*` for -S1, `pan_t.*` for -S2).
//! Usage: cargo run -p spin-pangen --example dump_sep -- <model.pml> <outdir> <1|2>
use spin_pangen::GenOpts;
use std::path::Path;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let model = &args[1];
    let outdir = &args[2];
    let sep: u8 = args[3].parse().unwrap();
    std::fs::create_dir_all(outdir).unwrap();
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
    let opts = GenOpts {
        separate: sep,
        ..GenOpts::default()
    };
    let pan = match spin_pangen::generate_with_opts(&prog, &fname, &opts) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    // The on-disk column selected by `separate` (pangen2.c:197-205).
    let stem = match sep {
        1 => "pan_s",
        2 => "pan_t",
        _ => "pan",
    };
    for (ext, b) in [
        ("c", &pan.pan_c),
        ("h", &pan.pan_h),
        ("t", &pan.pan_t),
        ("m", &pan.pan_m),
        ("b", &pan.pan_b),
    ] {
        std::fs::write(format!("{outdir}/{stem}.{ext}"), b).unwrap();
    }
    eprintln!("wrote {stem}.* to {outdir}");
}
