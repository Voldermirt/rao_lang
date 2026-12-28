use std::fmt::{Display, Formatter};
use crate::common::bytecode::{CodeBlock, OpCode};
use crate::common::value::Value;
use crate::parser::Parser;
use crate::tokenizer::Tokenizer;
use crate::vm::VM;

mod tokenizer;
mod parser;
mod vm;
mod common;

#[derive(Debug)]
pub enum RunError {
    CompileError(String),
    RuntimeError(String),
}

impl Display for RunError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            RunError::CompileError(err) => {
                f.write_str(err)
            },
            RunError::RuntimeError(err) => {
                f.write_str(err)
            },
        }
    }
}

pub fn run(mut src: String, debug: bool) -> Result<(), RunError> {
    println!("{}", src);

    src.push('\n'); // Hacky solution because idk how to properly use iterators

    let tokenizer = Tokenizer::new(&src);
    let tokens = tokenizer.tokenize()?;

    if debug {
        for tok in &tokens {
            println!("{tok:?}");
        }
    }

    let parser = Parser::new(tokens);
    let bytecode = parser.parse()?;

    if debug {
        println!("\n");
        bytecode.disassemle();
    }

    let mut vm = VM::new();
    vm.run(bytecode)?;
    Ok(())
}