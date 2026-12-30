use crate::common::{bytecode::*, value::Value};
use crate::RunError;
use crate::tokenizer::{Token, TokenType};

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
            return self.error("Expected expression");
        };
        // Generate lhs code
        unary(self)?;

        loop {
            // Get operator
            let op = self.peek_tok()?.clone();
            let prec = Prec::of(&op.tok_type);
            if prec < min_prec {
                break;
            }
            self.next_tok()?;

            // Get the binary handler
            let Some(binary) = Self::get_binary_parser(&op) else {
                return self.error("Expected expression");
            };
            // Generate rhs and operator code
            binary(self)?;
        }

        Ok(())
    }

    fn get_unary_parser(tok: &Token) -> Option<fn(&mut Self) -> Result<(), RunError>>{
        match tok.tok_type {
            TokenType::Minus | TokenType::Not => Some(Self::unary_op),
            TokenType::LParen => Some(Self::grouping),
            //Token::If => {}
            //Token::While => {}
            //Token::For => {}
            //Token::Var => {}
            //Token::Func => {}
            //Token::Print => {}
            TokenType::Number(_) | TokenType::String(_)| TokenType::True | TokenType::False => Some(Self::literal),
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

        match op.tok_type {
            TokenType::Minus => self.code.write_byte(OpCode::Negate as u8, op.line),
            TokenType::Not => self.code.write_byte(OpCode::Not as u8, op.line),
            _ => return self.error("Unrecognized unary operator")
        }

        Ok(())
    }

    fn binary_op(&mut self) -> Result<(), RunError> {
        let op = self.prev_tok()?.clone();
        let prec = Prec::of(&op.tok_type).next();

        self.parse_precedence(prec)?;

        match op.tok_type {
            TokenType::Plus => self.code.write_byte(OpCode::Add as u8, op.line),
            TokenType::Minus => self.code.write_byte(OpCode::Sub as u8, op.line),
            TokenType::Star => self.code.write_byte(OpCode::Mul as u8, op.line),
            TokenType::Slash => self.code.write_byte(OpCode::Div as u8, op.line),
            TokenType::Modulus => self.code.write_byte(OpCode::Mod as u8, op.line),
            //Token::Equal => {}
            TokenType::EqualEqual => self.code.write_byte(OpCode::Equals as u8, op.line),
            TokenType::Less => self.code.write_byte(OpCode::Less as u8, op.line),
            TokenType::LessEqual => self.code.write_bytes(OpCode::Greater as u8, OpCode::Not as u8, op.line),
            TokenType::Greater => self.code.write_byte(OpCode::Greater as u8, op.line),
            TokenType::GreaterEqual => self.code.write_bytes(OpCode::Less as u8, OpCode::Not as u8, op.line),
            TokenType::NotEqual => self.code.write_bytes(OpCode::Equals as u8, OpCode::Not as u8, op.line),
            TokenType::LogicAnd => self.code.write_byte(OpCode::LogicAnd as u8, op.line),
            TokenType::LogicOr => self.code.write_byte(OpCode::LogicOr as u8, op.line),
            _ => return self.error("Unrecognized binary operator")
        };

        Ok(())
    }

    fn literal(&mut self) -> Result<(), RunError> {
        let prev = self.prev_tok()?.clone();
        let Some(val) = Self::constant_value(&prev) else {
            return self.error("Not a literal");
        };
        let con = self.code.add_constant(val)?;

        self.code.write_bytes(OpCode::Constant as u8, con, prev.line);

        Ok(())
    }

    fn constant_value(tok: &Token) -> Option<Value> {
        match tok.tok_type {
            TokenType::String(s) => Some(Value::Str(s.to_string())),
            TokenType::Identifier(i) => Some(Value::Str(i.to_string())),
            TokenType::Number(n) => Some(Value::Num(n)),
            TokenType::True => Some(Value::Bool(true)),
            TokenType::False => Some(Value::Bool(false)),
            _ => None
        }
    }

    fn grouping(&mut self) -> Result<(), RunError> {
        self.parse_precedence(Prec::Expression)?;
        self.expect(TokenType::RParen, "Expected ')'")?;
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

    fn expect(&mut self, tok: TokenType, err: &str) -> Result<(), RunError> {
        if self.next_tok()?.tok_type != tok {
            return self.error(err);
        }
        Ok(())
    }

    fn error(&mut self, msg: &str) -> Result<(), RunError> {
        Err(RunError::CompileError(format!("Error on line {}: {}", self.prev_tok()?.line, msg)))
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
    pub fn of(tok: &TokenType) -> Self {
        use Prec::*;
        use TokenType::*;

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