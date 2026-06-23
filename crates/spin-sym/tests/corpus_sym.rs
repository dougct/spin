//! Corpus smoke test: building the symbol table must not panic on any model
//! that the parser accepts. This guards the AST→symbol-table lowering against
//! regressions as the builder grows (structs, nested locals, …).

use std::fs;
use std::path::Path;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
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
