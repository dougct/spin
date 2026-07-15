//! Differential-fuzz helper: read a ProMeLa model from argv[1] (a file path),
//! simulate it with `spin_sim::simulate` (seed 1, cutoff 200) using the file's
//! basename as the model name, and print the result to stdout — byte-for-byte
//! comparable with `spin-oracle -n1 -u200 <model>`.
//!
//! This mirrors `crates/spin-ltl/examples/ltl.rs`: a thin CLI shim over a public
//! API so `tools/oracle/sim_fuzz.sh` can diff the port against the C oracle.
fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("usage: sim <model.pml> [name]");
    let src = std::fs::read_to_string(&path).expect("read model");
    // The oracle is invoked with a bare filename in the fuzzer's temp CWD, so the
    // `<file>:<line>` paths it prints use the basename. Match that here.
    let name = args.next().unwrap_or_else(|| {
        std::path::Path::new(&path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&path)
            .to_string()
    });
    let prog = match spin_parser::parse_program(&src) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("PARSE_ERROR: {e}");
            std::process::exit(2);
        }
    };
    // Seed defaults to 1 (the corpus_sim golden seed); `SIM_SEED=<n>` overrides it
    // for differential debugging against `spin -n<n> -u200`.
    let seed: u32 = std::env::var("SIM_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    // Write raw bytes (not a `String`) so `printf("%c", v)` with `v >= 128` emits
    // the single byte the C oracle does — the differential fuzzer compares bytes.
    use std::io::Write;
    let bytes = spin_sim::simulate_bytes(&prog, seed, 200, &name);
    std::io::stdout().write_all(&bytes).expect("write stdout");
}
