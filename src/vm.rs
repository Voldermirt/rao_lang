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
            code: CodeBlock::new(), // Dummy code; not used
            ip: 0,
            vals: vec![],
        }
    }

    pub fn run(&mut self, src: CodeBlock) -> Result<(), RunError>{
        self.code = src;
        self.ip = 0;

        while let Ok(b) = self.next_byte() {
            let Ok(byte) = OpCode::from_byte(b) else {
                return self.error("Unrecognized byte {b} !");
            };

            match byte {
                OpCode::Return => break,
                OpCode::Add => {
                    let Some(rhs) = self.pop_val()?.get_num() else {
                        return self.error("Expected number");
                    };

                    let Some(lhs) = self.pop_val()?.get_num() else {
                        return self.error("Expected number");
                    };

                    self.push_val(Value::Num(lhs + rhs));
                }
                OpCode::Sub => {
                    let Some(rhs) = self.pop_val()?.get_num() else {
                        return self.error("Expected number");
                    };

                    let Some(lhs) = self.pop_val()?.get_num() else {
                        return self.error("Expected number");
                    };


                    self.push_val(Value::Num(lhs - rhs));
                }
                OpCode::Mul => {
                    let Some(rhs) = self.pop_val()?.get_num() else {
                        return self.error("Expected number");
                    };

                    let Some(lhs) = self.pop_val()?.get_num() else {
                        return self.error("Expected number");
                    };


                    self.push_val(Value::Num(lhs * rhs));
                }
                OpCode::Div => {
                    let Some(rhs) = self.pop_val()?.get_num() else {
                        return self.error("Expected number");
                    };

                    let Some(lhs) = self.pop_val()?.get_num() else {
                        return self.error("Expected number");
                    };

                    if rhs == 0.0 {
                        return self.error("Division by zero!");
                    }

                    self.push_val(Value::Num(lhs / rhs));
                }
                OpCode::Mod => {
                    let Some(rhs) = self.pop_val()?.get_num() else {
                        return self.error("Expected number");
                    };

                    let Some(lhs) = self.pop_val()?.get_num() else {
                        return self.error("Expected number");
                    };

                    if rhs == 0.0 {
                        return self.error("Division by zero!");
                    }

                    self.push_val(Value::Num(lhs % rhs));
                }
                OpCode::Print => {
                    let val = self.pop_val()?;
                    println!("{}", val)
                }
                OpCode::Constant => {
                    let con = self.next_byte()?;
                    let Some(val) = self.code.get_constant(con) else {
                        return self.error(&format!("Constant at index {} doesn't exist", con));
                    };
                    self.push_val(val);
                }
                OpCode::LoadVar => {}
                OpCode::StoreVar => {}
                OpCode::Negate => {
                    let Some(val) = self.pop_val()?.get_num() else {
                        return self.error("Expected number");
                    };
                    self.push_val(Value::Num(-val));
                }
                OpCode::Not => {
                    let Some(val) = self.pop_val()?.get_bool() else {
                      return self.error("Expected boolean");
                    };
                    self.push_val(Value::Bool(!val));
                }
                OpCode::Less => {
                    let rhs = self.pop_val()?;
                    let lhs = self.pop_val()?;

                    self.push_val(Value::Bool(lhs < rhs));
                }
                OpCode::Greater => {
                    let rhs = self.pop_val()?;
                    let lhs = self.pop_val()?;

                    self.push_val(Value::Bool(lhs > rhs));
                }
                OpCode::Equals => {
                    let rhs = self.pop_val()?;
                    let lhs = self.pop_val()?;

                    self.push_val(Value::Bool(lhs == rhs));
                }
                OpCode::LogicAnd => {
                    let Some(lhs) = self.pop_val()?.get_bool() else {
                        return self.error("Expected boolean")
                    };
                    let Some(rhs) = self.pop_val()?.get_bool() else {
                        return self.error("Expected boolean")
                    };

                    self.push_val(Value::Bool(lhs && rhs));
                }
                OpCode::LogicOr => {
                    let Some(lhs) = self.pop_val()?.get_bool() else {
                        return self.error("Expected boolean")
                    };
                    let Some(rhs) = self.pop_val()?.get_bool() else {
                        return self.error("Expected boolean")
                    };

                    self.push_val(Value::Bool(lhs || rhs));
                }
                OpCode::Pop => {
                    self.pop_val()?;
                }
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
    fn error(&self, msg: &str) -> Result<(), RunError> {
        Err(RunError::RuntimeError(format!("Error on line {}: {}", self.code.get_line(self.ip - 1), msg)))
    }
}