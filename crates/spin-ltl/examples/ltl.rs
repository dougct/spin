// Debug helper: print the never claim for argv[1] (for differential testing vs the oracle).
fn main() {
    let f = std::env::args().nth(1).expect("formula");
    match spin_ltl::translate::translate(&f) {
        Ok(s) => print!("{s}"),
        Err(e) => println!("ERROR: {e}"),
    }
}
