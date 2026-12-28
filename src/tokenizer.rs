use std::iter::Peekable;
use std::str::{CharIndices};
use crate::RunError;

#[derive(Debug, Clone, PartialEq)]
pub enum Token<'a> {
    // Arithmetic operators
    Plus,
    Minus,
    Star,
    Slash,
    Modulus,

    // Equality
    Equal,
    EqualEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    NotEqual,

    // Logic
    Not,
    LogicAnd,
    LogicOr,

    // Organization
    LParen,
    RParen,
    LBrace,
    RBrace,
    Semicolon,

    // Keywords
    If,
    While,
    For,
    Var,
    Func,
    Print,

    // Literals
    String(&'a str),
    True,
    False,
    Number(f64),
    Identifier(&'a str),

    // Misc
    Eof,
}

pub struct Tokenizer<'a> {
    src: &'a str,
    tok_start: usize,
    cur: (usize, char),
    line: i32,

    indices: Peekable<CharIndices<'a>>,
    toks: Vec<Token<'a>>,
}

impl<'a> Tokenizer<'a> {
    pub fn new(src: &'a str) -> Tokenizer<'a> {
        Tokenizer {
            src,
            tok_start: 0,
            cur: (0, '\0'),
            line: 1,
            indices: src.char_indices().peekable(),
            toks: vec![],
        }
    }

    // Takes ownership of self. A tokenizer should really be used only once
    pub fn tokenize(mut self) -> Result<Vec<Token<'a>>, RunError> {
        while !self.is_at_end() {
            let tok = self.create_token()?;
            self.toks.push(tok);
        }

        //self.toks.push(Token::Eof);
        Ok(self.toks)
    }

    fn create_token(&mut self) -> Result<Token<'a>, RunError> {
        self.advance();

        self.skip_whitespace();
        self.tok_start = self.cur.0;

        if self.is_at_end() {
            return Ok(Token::Eof);
        }

        match self.cur.1 {
            '+' => Ok(Token::Plus),
            '-' => Ok(Token::Minus),
            '*' => Ok(Token::Star),
            '/' => Ok(Token::Slash),
            '%' => Ok(Token::Modulus),

            '=' => {
                if self.check('=') {
                    self.advance();
                    Ok(Token::EqualEqual)
                } else {
                    Ok(Token::Equal)
                }
            },
            '<' => {
                if self.check('=') {
                    self.advance();
                    Ok(Token::LessEqual)
                } else {
                    Ok(Token::Less)
                }
            },
            '>' => {
                if self.check('=') {
                    self.advance();
                    Ok(Token::GreaterEqual)
                } else {
                    Ok(Token::Greater)
                }
            },
            '!' => {
                if self.check('=') {
                    self.advance();
                    Ok(Token::NotEqual)
                } else {
                    Ok(Token::Not)
                }
            },

            '(' => Ok(Token::LParen),
            ')' => Ok(Token::RParen),
            '{' => Ok(Token::LBrace),
            '}' => Ok(Token::RBrace),
            ';' => Ok(Token::Semicolon),

            '&' => {
                if self.check('&') {
                    self.advance();
                    Ok(Token::LogicAnd)
                } else {
                    Err(RunError::CompileError("Unexpected character '&'".to_string()))
                }
            }
            '|' => {
                if self.check('|') {
                    self.advance();
                    Ok(Token::LogicOr)
                } else {
                    Err(RunError::CompileError("Unexpected character '|'".to_string()))
                }
            }
            
            '"' => self.generate_string(),
            
            c => {
                // Number
                if c.is_ascii_digit() {
                    return Ok(self.generate_number());
                }

                // Identifier or keyword
                if c.is_alphabetic() || c == '_' {
                    return Ok(self.keyword_or_identifier());
                }

                // Something??
                Err(RunError::CompileError(format!("Unexpected character '{}'", c)))
            }
        }
    }

    fn advance(&mut self) {
        if self.is_at_end() {
            return
        }

        let c = self.indices.next().expect("Somehow attempted reading past the end of the source code!");
        self.cur = c;
    }

    fn peek(&mut self) -> Option<&(usize, char)> {
        self.indices.peek()
    }

    fn is_at_end(&mut self) -> bool {
        self.indices.peek().is_none()
    }

    fn check(&mut self, c: char) -> bool {
        if let Some(next) = self.peek() && next.1 == c {
            true
        } else {
            false
        }
    }

    fn skip_whitespace(&mut self) {
        while !self.is_at_end() && self.cur.1.is_whitespace() {
            if self.cur.1 == '\n' {
                self.line += 1;
            }

            self.advance();
        }
    }

    fn generate_string(&mut self) -> Result<Token<'a>, RunError> {
        // At this point cur is '"'
        self.advance();
        self.tok_start = self.cur.0;

        while !self.is_at_end() && self.cur.1 != '"' {
            self.advance();
        }

        // Now cur should be '"' again
        if self.cur.1 != '"' {
            return Err(RunError::CompileError("Unterminated string".to_string()));
        }

        Ok(Token::String(&self.src[self.tok_start..self.cur.0]))
    }

    fn generate_number(&mut self) -> Token<'a> {
        while !self.is_at_end() && self.peek().unwrap().1.is_ascii_digit() {
            self.advance();
        }

        if self.peek().unwrap().1 == '.' {
            // Decimal stuff
            self.advance();

            while !self.is_at_end() && self.peek().unwrap().1.is_ascii_digit() {
                self.advance();
            }
        }

        let literal = &self.src[self.tok_start..self.peek().unwrap().0];
        let number : f64 = literal.parse().expect(&format!("Error parsing '{}' to a number!", literal));

        Token::Number(number)
    }

    fn keyword_or_identifier(&mut self) -> Token<'a> {
        while !self.is_at_end() && (self.peek().unwrap().1.is_alphanumeric() || self.peek().unwrap().1 == '_') {
            self.advance();
        }

        let literal = &self.src[self.tok_start..self.peek().unwrap().0];
        if let Some(keyword) = Self::keyword(literal) {
            return keyword;
        }

        Token::Identifier(literal)
    }

    fn keyword(literal: &str) -> Option<Token<'a>> {
        match literal {
            "if" => Some(Token::If),
            "while" => Some(Token::While),
            "for" => Some(Token::For),
            "var" => Some(Token::Var),
            "func" => Some(Token::Func),
            "print" => Some(Token::Print),
            "true" => Some(Token::True),
            "false" => Some(Token::False),
            _ => None
        }
    }
}
