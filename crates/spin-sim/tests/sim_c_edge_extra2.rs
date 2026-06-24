//! Additional byte-exact simulator pins for C Spin edge paths that are not in
//! the corpus-style integration file. Expected strings were captured from:
//!
//! `tools/oracle/spin-oracle -n1 -u200 model.pml </dev/null`
//!
//! and checked with `cat -A` before embedding.

fn run(fname: &str, src: &str) -> String {
    let prog = spin_parser::parse_program(src).expect("parse");
    spin_sim::simulate(&prog, 1, 200, fname)
}

#[test]
fn random_receive_skips_to_eval_match_and_consumes_that_slot() {
    let out = run(
        "rand_eval_recv.pml",
        "chan c = [3] of { byte };\n\
         init {\n\
           c!1; c!2; c!3;\n\
           byte v;\n\
           c??eval(2);\n\
           printf(\"len=%d\\n\", len(c));\n\
           c?v; printf(\"first=%d\\n\", v);\n\
           c?v; printf(\"second=%d\\n\", v)\n\
         }\n",
    );
    assert_eq!(
        out,
        "      len=2\n      first=1\n      second=3\n1 process created\n"
    );
}

#[test]
fn provided_clause_disables_process_until_global_condition_changes() {
    let out = run(
        "provided.pml",
        "byte gate;\n\
         active proctype P() provided (gate == 1) { printf(\"P ran gate=%d\\n\", gate) }\n\
         init { gate = 1 }\n",
    );
    assert_eq!(out, "      P ran gate=1\n2 processes created\n");
}

#[test]
fn get_and_set_priority_report_oracle_diagnostic() {
    let out = run(
        "priority.pml",
        "active proctype P() priority 3 {\n\
           printf(\"before=%d\\n\", get_priority(_pid));\n\
           set_priority(_pid, 5);\n\
           printf(\"after=%d\\n\", get_priority(_pid))\n\
         }\n",
    );
    assert_eq!(
        out,
        "      before=3\n  2: setting priority of proc 0 (P) to 5\n      after=5\n1 process created\n"
    );
}

#[test]
fn large_integer_select_uses_do_loop_rewrite() {
    let out = run(
        "select33.pml",
        "init {\n\
           byte n;\n\
           select (n : 1 .. 33);\n\
           printf(\"n=%d\\n\", n)\n\
         }\n",
    );
    assert_eq!(out, "      n=11\n1 process created\n");
}
