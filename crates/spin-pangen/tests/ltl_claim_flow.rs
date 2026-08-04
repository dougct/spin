//! Feasibility gate for the LTL->never-claim integration (step 2): the never claim
//! `spin_ltl::translate_claim` produces for an `ltl name { f }` must **parse and flow**
//! to a proctype whose state count matches the oracle's claim `_nstatesN`. This proves
//! the chain render(f)->`!(fm)`->translate_claim->parse->flow end-to-end, so wiring it
//! into `generate()` (injecting the claim as a proctype) will give pan.h H5 / pan.t/m/b
//! the right claim. `fm` is taken from the (already gated) gen.txt golden, the exact
//! string spin's parser passes to `ltl_list` (Src/main.c:1217).

use std::fs;
use std::path::Path;

use spin_flow::ProcKind;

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

/// (model basename, claim name, oracle `_nstatesN` of the claim).
const CASES: &[(&str, &str, i32)] = &[("ltl_example.pml", "c6", 11), ("diskhead.pml", "p", 14)];

#[test]
fn ltl_claim_parses_and_flows_to_oracle_state_count() {
    let root = root();
    let gdir = format!("{root}/tests/golden");
    if !Path::new(&gdir).exists() {
        eprintln!("skipping: no tests/golden");
        return;
    }

    for &(base, name, want_nstates) in CASES {
        // `fm` = the formula spin's parser renders (the gen.txt echo after "ltl <n>: ").
        let gen = fs::read_to_string(format!("{gdir}/{base}/gen.txt")).expect("gen.txt");
        let prefix = format!("ltl {name}: ");
        let fm = gen
            .lines()
            .find_map(|l| l.strip_prefix(&prefix))
            .unwrap_or_else(|| panic!("{base}: no `{prefix}` line in gen.txt"))
            .to_string();

        // spin -a: ltl_list builds `tl_main -c name -f "!(fm)"` (Src/main.c:1217-1224).
        let neg = format!("!({fm})");
        let never_text = spin_ltl::tl::translate_claim(name, &neg)
            .unwrap_or_else(|e| panic!("{base}: translate_claim: {e}"));

        // The generated never claim must round-trip through the parser...
        let prog = spin_parser::parse_program(&never_text)
            .unwrap_or_else(|e| panic!("{base}: parse never:\n{never_text}\n{e:?}"));

        // ...and flow to a single Never proctype with `maxel == _nstatesN`.
        let g = spin_flow::build(&prog);
        let claim = g
            .procs
            .iter()
            .find(|p| p.kind == ProcKind::Never)
            .unwrap_or_else(|| panic!("{base}: no never proc in flow graph"));
        assert_eq!(claim.name, name, "{base}: claim name");
        let maxel = g.seq(claim.body).maxel;
        assert_eq!(
            maxel, want_nstates,
            "{base}: claim `{name}` flowed to maxel {maxel}, oracle _nstates = {want_nstates}\nclaim:\n{never_text}"
        );
    }
}
