use crate::common::{bytecode::*, value::Value};
use crate::RunError;
use crate::tokenizer::Token;

pub struct Parser<'a> {
    src: Vec<Token<'a>>,
    cur: usize,
    code: CodeBlock,
}

impl<'a> Parser<'a> {
    pub fn new(src: Vec<Token<'a>>) -> Parser<'a> {
        Parser {
            src,
            cur: 0,
            code: CodeBlock::new(),
        }
    }

    pub fn parse(mut self) -> Result<CodeBlock, RunError> {
        self.parse_precedence(Prec::Expression)?;

        Ok(self.code)
    }

    fn parse_precedence(&mut self, min_prec: Prec) -> Result<(), RunError> {
        // Get the unary handler
        let Some(unary) = Self::get_unary_parser(self.next_tok()?) else {
            return Self::error("Expected expression");
        };
        // Generate lhs code
        unary(self)?;

        loop {
            // Get operator
            let op = self.peek_tok()?.clone();
            let prec = Prec::of(&op);
            if prec < min_prec {
                break;
            }
            self.next_tok()?;

            // Get the binary handler
            let Some(binary) = Self::get_binary_parser(&op) else {
                return Self::error("Expected expression");
            };
            // Generate rhs and operator code
            binary(self)?;
        }

        Ok(())
    }

    fn get_unary_parser(tok: &Token) -> Option<fn(&mut Self) -> Result<(), RunError>>{
        match tok {
            Token::Minus | Token::Not => Some(Self::unary_op),
            Token::LParen => Some(Self::grouping),
            //Token::If => {}
            //Token::While => {}
            //Token::For => {}
            //Token::Var => {}
            //Token::Func => {}
            //Token::Print => {}
            Token::Number(_) | Token::String(_)| Token::True | Token::False => Some(Self::literal),
            //Token::Identifier(_) => {}
            _ => None
        }

    }

    fn get_binary_parser(tok: &Token) -> Option<fn(&mut Self) -> Result<(), RunError>> {
        Some(Self::binary_op)
    }

    fn unary_op(&mut self) -> Result<(), RunError> {
        let op = self.prev_tok()?.clone();
        self.parse_precedence(Prec::Unary)?;

        match op {
            Token::Minus => self.code.write_byte(OpCode::Negate as u8),
            Token::Not => self.code.write_byte(OpCode::Not as u8),
            _ => return Self::error("Unrecognized unary operator")
        }

        Ok(())
    }

    fn binary_op(&mut self) -> Result<(), RunError> {
        let op = self.prev_tok()?.clone();
        let prec = Prec::of(&op).next();

        self.parse_precedence(prec)?;

        match op {
            Token::Plus => self.code.write_byte(OpCode::Add as u8),
            Token::Minus => self.code.write_byte(OpCode::Sub as u8),
            Token::Star => self.code.write_byte(OpCode::Mul as u8),
            Token::Slash => self.code.write_byte(OpCode::Div as u8),
            Token::Modulus => self.code.write_byte(OpCode::Mod as u8),
            //Token::Equal => {}
            Token::EqualEqual => self.code.write_byte(OpCode::Equals as u8),
            Token::Less => self.code.write_byte(OpCode::Less as u8),
            Token::LessEqual => self.code.write_bytes(OpCode::Greater as u8, OpCode::Not as u8),
            Token::Greater => self.code.write_byte(OpCode::Greater as u8),
            Token::GreaterEqual => self.code.write_bytes(OpCode::Less as u8, OpCode::Not as u8),
            Token::NotEqual => self.code.write_bytes(OpCode::Equals as u8, OpCode::Not as u8),
            Token::LogicAnd => self.code.write_byte(OpCode::LogicAnd as u8),
            Token::LogicOr => self.code.write_byte(OpCode::LogicOr as u8),
            _ => return Self::error("Unrecognized binary operator")
        };

        Ok(())
    }

    fn literal(&mut self) -> Result<(), RunError> {
        let Some(val) = Self::constant_value(self.prev_tok()?) else {
            return Self::error("Not a literal");
        };
        let con = self.code.add_constant(val)?;

        self.code.write_byte(OpCode::Constant as u8);
        self.code.write_byte(con);

        Ok(())
    }

    fn constant_value(tok: &Token) -> Option<Value> {
        match tok {
            Token::String(s) => Some(Value::Str(s.to_string())), // Temp
            Token::Identifier(i) => Some(Value::Str(i.to_string())), // Temp
            Token::Number(n) => Some(Value::Num(*n)),
            Token::True => Some(Value::Bool(true)),
            Token::False => Some(Value::Bool(false)),
            _ => None
        }
    }

    fn grouping(&mut self) -> Result<(), RunError> {
        self.parse_precedence(Prec::Expression)?;
        self.expect(Token::RParen, "Expected ')'")?;
        Ok(())
    }

    fn next_tok(&mut self) -> Result<&Token<'a>, RunError> {
        self.cur += 1;
        self.src.get(self.cur - 1).ok_or(RunError::RuntimeError("Attemped reading past the end of the code".to_string()))
    }

    fn peek_tok(&self) -> Result<&Token<'a>, RunError> {
        self.src.get(self.cur).ok_or(RunError::RuntimeError("Attemped reading past the end of the code".to_string()))
    }

    fn prev_tok(&mut self) -> Result<&Token<'a>, RunError> {
        self.src.get(self.cur - 1).ok_or(RunError::RuntimeError("Attemped reading before the start of the code".to_string()))
    }

    fn expect(&mut self, tok: Token, err: &str) -> Result<(), RunError> {
        if *self.next_tok()? != tok {
            return Self::error(err);
        }
        Ok(())
    }

    fn error(msg: &str) -> Result<(), RunError> {
        Err(RunError::CompileError(msg.to_string()))
    }
}

#[derive(PartialOrd, PartialEq)]
enum Prec {
    None,
    Expression,
    Assign, // =
    Logic, // && ||
    Comparison, // == < <= > >= !=
    Term, // + -
    Factor, // * / %
    Unary, // ! -
    Max, // I guess??
}

impl Prec {
    pub fn of(tok: &Token) -> Self {
        use Prec::*;
        use Token::*;

        match tok {
            Plus | Minus => Term,
            Star | Slash | Modulus => Factor,
            Equal => Assign,
            LogicAnd | LogicOr => Logic,
            EqualEqual | Less | LessEqual | Greater | GreaterEqual | NotEqual => Comparison,
            Not => Unary,
            _ => None
        }
    }

    pub fn next(&self) -> Self {
        use Prec::*;
        match self {
            None => Expression,
            Expression => Assign,
            Assign => Logic,
            Logic => Comparison,
            Comparison => Term,
            Term => Factor,
            Factor => Unary,
            Unary => Max,
            Max => Max,
        }
    }
}