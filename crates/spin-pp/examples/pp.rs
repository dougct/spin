fn main() {
    // Mirror `spin -pp`: read stdin by default; an optional path arg is a
    // convenience (the real `spin -pp` ignores a path and reads stdin).
    let src = match std::env::args().nth(1) {
        Some(p) => std::fs::read_to_string(p).unwrap_or_default(),
        None => {
            use std::io::Read;
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s).ok();
            s
        }
    };
    print!("{}", spin_pp::pretty_print(&src));
}
