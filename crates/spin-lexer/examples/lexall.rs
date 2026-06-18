// Smoke helper: lex a file, print OK/ERR (gauges real-world scanner coverage).
fn main() {
    let path = std::env::args().nth(1).expect("path");
    let src = std::fs::read_to_string(&path).unwrap_or_default();
    match spin_lexer::lex(&src) {
        Ok(ts) => println!("OK {} {} tokens", path, ts.len()),
        Err(e) => println!("ERR {} {}", path, e),
    }
}
