pub mod bytecode {
    use crate::common::bytecode::OpCode::*;
    use crate::common::value::*;
    use crate::RunError;

    #[repr(u8)]
    pub enum OpCode {
        Return = 0,
        Add = 1,
        Sub = 2,
        Mul = 3,
        Div = 4,
        Mod = 5,
        Print = 6,
        Constant = 7,
        LoadVar = 8,
        StoreVar = 9,
        Negate = 10,
        Not = 11,
        Less = 12,
        Greater = 13,
        Equals = 14,
        LogicAnd = 15,
        LogicOr = 16,
        Pop = 17,
    }

    impl OpCode {
        pub fn from_byte(byte: u8) -> Result<OpCode, RunError> {
            match byte {
                0 => Ok(Return),
                1 => Ok(Add),
                2 => Ok(Sub),
                3 => Ok(Mul),
                4 => Ok(Div),
                5 => Ok(Mod),
                6 => Ok(Print),
                7 => Ok(Constant),
                8 => Ok(LoadVar),
                9 => Ok(StoreVar),
                10 => Ok(Negate),
                11 => Ok(Not),
                12 => Ok(Less),
                13 => Ok(Greater),
                14 => Ok(Equals),
                15 => Ok(LogicAnd),
                16 => Ok(LogicOr),
                17 => Ok(Pop),
                x => Err(RunError::CompileError(format!("Unknown opcode: {x}")))
            }
        }
    }

    pub struct CodeBlock {
        bytes: Vec<u8>,
        lines: Vec<(i32, usize)>, // (line, # of bytes per line)
        constants: Vec<Value>,
    }

    impl CodeBlock {
        pub fn new() -> CodeBlock {
            CodeBlock {
                bytes: vec![],
                lines: vec![],
                constants: vec![],
            }
        }

        pub fn disassemle(&self) {
            println!("DISASSEMBLE BLOCK: ");
            let mut idx = 0;
            while idx < self.bytes.len() {
                idx = self.dis_instr(idx);
            }
        }

        pub fn write_byte(&mut self, byte: u8, line: i32) {
            self.bytes.push(byte);
            let last_line = self.lines.last().clone();
            match last_line {
                Some(last_line) => {
                    if line == last_line.0 {
                        let len = self.lines.len();
                        self.lines[len - 1] = (last_line.0, last_line.1 + 1)
                    } else {
                        self.lines.push((line, 1));
                    }
                }
                None => {self.lines.push((line, 1));}
            }
        }

        // Whoa. (are there varargs in Rust? Idc to google it)
        pub fn write_bytes(&mut self, byte1: u8, byte2: u8, line: i32) {
            self.write_byte(byte1, line);
            self.write_byte(byte2, line);
        }

        pub fn get_byte(&self, idx: usize) -> Option<u8> {
            if idx >= self.bytes.len() {
                return None;
            }
            Some(self.bytes[idx])
        }

        pub fn get_line(&self, byte_idx: usize) -> i32 {
            let mut cur_byte = 0;
            let mut line_idx = 0;
            let mut line = 0;

            while cur_byte < byte_idx {
                if self.lines[line_idx].0 > line {
                    line = self.lines[line_idx].0;
                    cur_byte += self.lines[line_idx].1;
                }
                line_idx += 1;
            }

            line
        }

        pub fn get_constant(&self, idx: u8) -> Option<Value> {
            if idx >= self.constants.len() as u8 {
                return None;
            }
            Some(self.constants[idx as usize].clone())
        }

        // Returns the index of the new constant
        pub fn add_constant(&mut self, con: Value) -> Result<u8, RunError> {
            if self.constants.len() >= 256 {
                return Err(RunError::CompileError("Can't have more than 256 constants".to_string()));
            }

            self.constants.push(con);
            Ok(self.constants.len() as u8 - 1)
        }

        fn dis_instr(&self, idx: usize) -> usize {
            idx + match OpCode::from_byte(self.bytes[idx]).expect("asd") {
                Return => Self::dis_simple(idx, "RETURN"),
                Add => Self::dis_simple(idx, "ADD"),
                Sub => Self::dis_simple(idx, "SUB"),
                Mul => Self::dis_simple(idx, "MUL"),
                Div => Self::dis_simple(idx, "DIV"),
                Mod => Self::dis_simple(idx, "MOD"),
                Print => Self::dis_simple(idx, "PRINT"),
                Constant => self.dis_one_arg(idx, "CONSTANT"),
                LoadVar => 1,
                StoreVar => 1,
                Negate => Self::dis_simple(idx, "NEGATE"),
                Not => Self::dis_simple(idx, "NOT"),
                Less => Self::dis_simple(idx, "LESS"),
                Greater => Self::dis_simple(idx, "GREATER"),
                Equals => Self::dis_simple(idx, "EQUALS"),
                LogicAnd => Self::dis_simple(idx, "LOGIC_AND"),
                LogicOr => Self::dis_simple(idx, "LOGIC_OR"),
                Pop => Self::dis_simple(idx, "POP"),
            }
        }

        fn dis_simple(idx: usize, code: &str) -> usize {
            println!("\t{idx:08}: {code}");
            1
        }

        fn dis_one_arg(&self, idx: usize, code: &str) -> usize {
            println!("\t{idx:08}: {code} - {:08}", self.bytes[idx + 1]);
            2
        }

    }
}

pub mod value {
    use std::cmp::Ordering;
    use std::fmt::{Display, Formatter};

    #[derive(Clone, PartialEq)]
    pub enum Value {
        Num(f64),
        Str(String),
        Bool(bool),
        Null,
    }

    impl Value {
        pub fn is_num(&self) -> bool {
            match self {
                Value::Num(_) => true,
                _ => false,
            }
        }

        pub fn is_str(&self) -> bool {
            match self {
                Value::Str(_) => true,
                _ => false,
            }
        }

        pub fn is_bool(&self) -> bool {
            match self {
                Value::Bool(_) => true,
                _ => false,
            }
        }

        pub fn is_null(&self) -> bool {
            match self {
                Value::Null => true,
                _ => false,
            }
        }

        pub fn get_num(&self) -> Option<f64> {
            match self {
                Value::Num(val) => Some(*val),
                _ => None,
            }
        }

        pub fn get_str(&self) -> Option<&str> {
            match self {
                Value::Str(val) => Some(val),
                _ => None,
            }
        }

        pub fn get_bool(&self) -> Option<bool> {
            match self {
                Value::Bool(val) => Some(*val),
                _ => None,
            }
        }
    }


    impl Display for Value {
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            match self {
                Value::Num(val) => f.write_str(&format!("{}", val)),
                Value::Str(val) => f.write_str(&format!("{}", val)),
                Value::Bool(val) => f.write_str(&format!("{}", val)),
                Value::Null => f.write_str("null"),
            }
        }
    }

    impl PartialOrd for Value {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            match self {
                Value::Num(val) => {
                    let Value::Num(otherval) = other else {
                      return None
                    };
                    val.partial_cmp(otherval)
                },
                Value::Str(val) => {
                    let Value::Str(otherval) = other else {
                      return None;
                    };
                    val.partial_cmp(otherval)
                },
                Value::Bool(val) => {
                    let Value::Bool(otherval) = other else {
                        return None;
                    };
                    val.partial_cmp(otherval)
                },
                Value::Null => {
                    if !matches!(other, Value::Null) {
                        return None;
                    }
                    Some(Ordering::Equal)
                }
            }
        }
    }
}
