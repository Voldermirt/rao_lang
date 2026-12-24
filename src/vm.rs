use crate::common::bytecode::{CodeBlock, OpCode};
use crate::common::value::Value;
use crate::RunError;

pub struct VM {
    code: CodeBlock,
    ip: usize,
    vals: Vec<Value>,
}

impl VM {
    pub fn new() -> VM {
        VM {
            code: CodeBlock::new(), // Dummy code; not used (bad code, I know)
            ip: 0,
            vals: vec![],
        }
    }

    pub fn run(&mut self, src: CodeBlock) -> Result<(), RunError>{
        self.code = src;
        self.ip = 0;

        while let Ok(b) = self.next_byte() {
            let Ok(byte) = OpCode::from_byte(b) else {
                return Self::error("Unrecognized byte {b} !");
            };

            match byte {
                OpCode::Return => break,
                OpCode::Add => {
                    let lhs = *self.pop_val()?.get();
                    let rhs = *self.pop_val()?.get();
                    self.push_val(Value::new(lhs + rhs));
                }
                OpCode::Sub => {
                    let rhs = *self.pop_val()?.get();
                    let lhs = *self.pop_val()?.get();
                    self.push_val(Value::new(lhs - rhs));
                }
                OpCode::Mul => {
                    let rhs = *self.pop_val()?.get();
                    let lhs = *self.pop_val()?.get();
                    self.push_val(Value::new(lhs * rhs));
                }
                OpCode::Div => {
                    let rhs = *self.pop_val()?.get();
                    let lhs = *self.pop_val()?.get();
                    if rhs == 0.0 {
                        return Self::error("Division by zero!");
                    }
                    self.push_val(Value::new(lhs / rhs));
                }
                OpCode::Mod => {
                    let rhs = *self.pop_val()?.get();
                    let lhs = *self.pop_val()?.get();
                    if rhs == 0.0 {
                        return Self::error("Division by zero!");
                    }
                    self.push_val(Value::new(lhs % rhs));
                }
                OpCode::Print => {
                    let val = *self.pop_val()?.get();
                    println!("{}", val)
                }
                OpCode::Constant => {
                    let con = self.next_byte()?;
                    let Some(val) = self.code.get_constant(con) else {
                        return Self::error(&format!("Constant at index {} doesn't exist", con));
                    };
                    self.push_val(val);
                }
                OpCode::LoadVar => {}
                OpCode::StoreVar => {}
                OpCode::Negate => {
                    let val = *self.pop_val()?.get();
                    self.push_val(Value::new(-val));
                }
                _ => unimplemented!()
            }
        }

        println!("FINAL RESULT: {}", self.vals.last().expect("No values to display"));
        Ok(())
    }

    fn next_byte(&mut self) -> Result<u8, RunError> {
        self.ip += 1;
        self.code.get_byte(self.ip - 1).ok_or(RunError::RuntimeError("Attemped reading past the end of the code".to_string()))
    }

    fn peek_byte(&mut self) -> Result<u8, RunError> {
        self.code.get_byte(self.ip).ok_or(RunError::RuntimeError("Attemped reading past the end of the code".to_string()))
    }

    fn pop_val(&mut self) -> Result<Value, RunError> {
        self.vals.pop().ok_or(RunError::RuntimeError("No values on the stack to read".to_string()))
    }

    fn peek_val(&mut self) -> Result<&Value, RunError> {
        self.vals.last().ok_or(RunError::RuntimeError("No values on the stack to read".to_string()))
    }

    fn push_val(&mut self, val: Value) {
        self.vals.push(val);
    }
    fn error(msg: &str) -> Result<(), RunError> {
        Err(RunError::RuntimeError(msg.to_string()))
    }
}