fn main() {
    let path = std::env::args().nth(1).expect("path");
    let src = std::fs::read_to_string(&path).unwrap_or_default();
    match spin_pp::pretty_print(&src) {
        Ok(s) => print!("{s}"),
        Err(e) => eprintln!("ERR {e}"),
    }
}
