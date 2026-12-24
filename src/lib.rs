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
                f.write_str(err).expect("Error displaying error (ironic)");
                Ok(())
            },
            RunError::RuntimeError(err) => {
                f.write_str(err).expect("Error displaying error (ironic)");
                Ok(())
            },
        }
    }
}

pub fn run(mut src: String) -> Result<(), RunError> {
    println!("{}", src);

    src.push('\n'); // Hacky solution because idk how to properly use iterators

    let tokenizer = Tokenizer::new(&src);
    let tokens = tokenizer.tokenize()?;

    for tok in &tokens {
        println!("{tok:?}");
    }


    let parser = Parser::new(tokens);
    let bytecode = parser.parse()?;

    println!("\n");
    bytecode.disassemle();

    let mut vm = VM::new();
    vm.run(bytecode)?;

    /*
    let mut code = CodeBlock::new();
    let mut con = code.add_constant(Value::new(1.0))?;
    code.write_byte(OpCode::Constant as u8);
    code.write_byte(con);

    con = code.add_constant(Value::new(2.0))?;
    code.write_byte(OpCode::Constant as u8);
    code.write_byte(con);

    code.write_byte(OpCode::Mul as u8);

    //code.write_byte(OpCode::Return as u8);

    con = code.add_constant(Value::new(3.0))?;
    code.write_byte(OpCode::Constant as u8);
    code.write_byte(con);

    code.write_byte(OpCode::Add as u8);

    code.disassemle();

    // ------
    */

    Ok(())
}