use crate::lexer::Lexer;

mod lexer;

fn main() {
    let file = std::fs::read_to_string("setup.fes").unwrap();
    let mut lexer = Lexer::new(file);
    let tokens = lexer.tokenize();
    println!("{:?}", tokens);
}
