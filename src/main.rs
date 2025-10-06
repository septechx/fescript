use crate::{lexer::Lexer, parser::Parser};

mod ast;
mod lexer;
mod parser;

fn main() {
    let file = std::fs::read_to_string("setup.fes").unwrap();
    let mut lexer = Lexer::new(file);
    let tokens = lexer.tokenize();
    let mut parser = Parser::new(tokens.to_vec());
    let ast = parser.parse().unwrap();
    println!("{ast:#?}");
}
