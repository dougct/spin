//! Corpus smoke test: building the symbol table must not panic on any model
//! that the parser accepts. This guards the AST→symbol-table lowering against
//! regressions as the builder grows (structs, nested locals, …).

use std::fs;
use std::path::Path;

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
fn build_symbol_table_for_whole_corpus() {
    let root = root();
    let Ok(manifest) = fs::read_to_string(format!("{root}/tests/corpus/MANIFEST.txt")) else {
        eprintln!("skipping: no corpus/MANIFEST.txt");
        return;
    };
    let mut parsed = 0;
    let mut built = 0;
    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let path = format!("{root}/{line}");
        if !Path::new(&path).exists() {
            continue;
        }
        // The parser consumes preprocessed source; preprocess first (gcc -E) so
        // models with `#define`/`#include` reach the parser as the simulator
        // will see them.
        let Ok(pre) = spin_lexer::preprocess(Path::new(&path), &[]) else {
            continue;
        };
        if let Ok(prog) = spin_parser::parse_program(&pre) {
            parsed += 1;
            // Must not panic.
            let _table = spin_sym::build(&prog);
            built += 1;
        }
    }
    eprintln!("symbol table: built {built}/{parsed} parsed models");
    assert_eq!(built, parsed, "build() panicked or skipped a parsed model");
}
