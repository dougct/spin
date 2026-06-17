#![allow(dead_code)]

pub mod ast;
pub mod lexer;
pub mod norm;
pub mod parser;
pub mod rewrite;

#[cfg(test)]
mod smoke {
    #[test]
    fn it_builds() {}
}
