mod lexer;
mod parser;
mod ast;
mod interpreter;
use std::env;

fn main()
{
    let args: Vec<String> = env::args().collect();

    let path = args.get(1).expect("Usage: Interpreter <file>");
    let file = std::fs::read_to_string(path).expect("Failed To Read File");

    let tokens = lexer::keywords(&file).expect("Lexing Failed");

    let instructions = parser::parse(tokens).expect("Parsing failed");

    if let Err(e) = interpreter::execute(instructions)
    {
        eprintln!("{}", e);
    }
}
