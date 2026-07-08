//! Differential echo fuzzer helper (see `tools/oracle/ltl_echo_fuzz.sh`).
//!
//! Reads one `ltl {}` formula body per line from stdin and prints the C
//! `recursive()`/`comwork` echo form (`spin_pangen::ltl_echo`) per line, or
//! `PARSE_ERR` when the body does not parse. Kept parse+render only (no claim
//! translation) so a tableau-blowup formula can never hang the fuzzer.
use std::io::BufRead;
fn main() {
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let f = line.unwrap();
        match spin_pangen::ltl_echo(&f) {
            Some(s) => println!("{s}"),
            None => println!("PARSE_ERR"),
        }
    }
}
