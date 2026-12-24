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
                x => Err(RunError::CompileError(format!("Unknown opcode: {x}")))
            }
        }
    }

    pub struct CodeBlock {
        bytes: Vec<u8>,
        constants: Vec<Value>,
    }

    impl CodeBlock {
        pub fn new() -> CodeBlock {
            CodeBlock {
                bytes: vec![],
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

        pub fn write_byte(&mut self, byte: u8) {
            self.bytes.push(byte);
        }

        // Whoa. (are there varargs in Rust? Idc to google it)
        pub fn write_bytes(&mut self, byte1: u8, byte2: u8) {
            self.write_byte(byte1);
            self.write_byte(byte2);
        }

        pub fn get_byte(&self, idx: usize) -> Option<u8> {
            if idx >= self.bytes.len() {
                return None;
            }
            Some(self.bytes[idx])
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
    use std::fmt::{Display, Formatter};

    pub struct Value {
        val: Box<f64>,
    }

    impl Value {
        pub fn new(val: f64) -> Value {
            Value {
                val: Box::from(val),
            }
        }

        pub fn get(&self) -> &f64 {
            &self.val
        }
    }

    impl Clone for Value {
        fn clone(&self) -> Self {
            Value {
                val: Box::new(*self.get())
            }
        }
    }

    impl Display for Value {
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            f.write_str(&format!("{}", self.get()))
        }
    }
}
