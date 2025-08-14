mod lexer;
mod ast;
mod parser;
mod evaluator;
mod error;

use lexer::Lexer;
use parser::Parser;
use evaluator::Evaluator;
use std::env;
use std::fs;
use std::io::{self, Write};

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() > 1 {
        run_file(&args[1]);
    } else {
        run_repl();
    }
}

fn run_file(filename: &str) {
    match fs::read_to_string(filename) {
        Ok(content) => {
            run(&content, filename);
        }
        Err(err) => {
            eprintln!("Error reading file '{}': {}", filename, err);
        }
    }
}

fn run_repl() {
    println!("BCC Interpreter v0.1.0");
    println!("Type 'exit' to quit");
    
    let mut evaluator = Evaluator::new();
    
    loop {
        print!("> ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                let input = input.trim();
                if input == "exit" {
                    break;
                }
                if input.is_empty() {
                    continue;
                }
                
                run_with_evaluator(&input, "<repl>", &mut evaluator);
            }
            Err(err) => {
                eprintln!("Error reading input: {}", err);
                break;
            }
        }
    }
}

fn run(source: &str, filename: &str) {
    let mut evaluator = Evaluator::new();
    run_with_evaluator(source, filename, &mut evaluator);
}

fn run_with_evaluator(source: &str, filename: &str, evaluator: &mut Evaluator) {
    let lexer = Lexer::new(source);
    let mut parser = match Parser::new(lexer) {
        Ok(parser) => parser,
        Err(err) => {
            err.report(source, filename);
            return;
        }
    };
    
    match parser.parse_program() {
        Ok(program) => {
            match evaluator.evaluate_program(&program) {
                Ok(Some(value)) => println!("{}", value),
                Ok(None) => {},
                Err(err) => {
                    err.report(source, filename);
                }
            }
        }
        Err(err) => {
            err.report(source, filename);
        }
    }
}
