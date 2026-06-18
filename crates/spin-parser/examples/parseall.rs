// Smoke helper: preprocess + parse a model, print OK/ERR (gauges parser coverage).
fn main() {
    let path = std::env::args().nth(1).expect("path");
    match spin_lexer::preprocess(std::path::Path::new(&path), &[]) {
        Ok(src) => match spin_parser::parse_program(&src) {
            Ok(p) => println!("OK {} {} units", path, p.0.len()),
            Err(e) => println!("ERR {} {}", path, e),
        },
        Err(e) => println!("PPERR {} {}", path, e),
    }
}
