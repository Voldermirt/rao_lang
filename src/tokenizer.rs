use std::iter::Peekable;
use std::str::{CharIndices};
use crate::RunError;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType<'a> {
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

#[derive(Debug, Clone, PartialEq)]
pub struct Token<'a> {
    pub tok_type: TokenType<'a>,
    pub line: i32,
}

impl<'a> Token<'a> {
    pub fn new(tok: TokenType<'a>, line: i32) -> Self {
        Token {
            tok_type: tok,
            line
        }
    }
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
        self.advance()?;

        self.skip_whitespace()?;
        self.tok_start = self.cur.0;

        if self.is_at_end() {
            return Ok(self.make_tok(TokenType::Eof));
        }

        match self.cur.1 {
            '+' => Ok(self.make_tok(TokenType::Plus)),
            '-' => Ok(self.make_tok(TokenType::Minus)),
            '*' => Ok(self.make_tok(TokenType::Star)),
            '/' => Ok(self.make_tok(TokenType::Slash)),
            '%' => Ok(self.make_tok(TokenType::Modulus)),

            '=' => {
                if self.check('=') {
                    self.advance()?;
                    Ok(self.make_tok(TokenType::EqualEqual))
                } else {
                    Ok(self.make_tok(TokenType::Equal))
                }
            },
            '<' => {
                if self.check('=') {
                    self.advance()?;
                    Ok(self.make_tok(TokenType::LessEqual))
                } else {
                    Ok(self.make_tok(TokenType::Less))
                }
            },
            '>' => {
                if self.check('=') {
                    self.advance()?;
                    Ok(self.make_tok(TokenType::GreaterEqual))
                } else {
                    Ok(self.make_tok(TokenType::Greater))
                }
            },
            '!' => {
                if self.check('=') {
                    self.advance()?;
                    Ok(self.make_tok(TokenType::NotEqual))
                } else {
                    Ok(self.make_tok(TokenType::Not))
                }
            },

            '(' => Ok(self.make_tok(TokenType::LParen)),
            ')' => Ok(self.make_tok(TokenType::RParen)),
            '{' => Ok(self.make_tok(TokenType::LBrace)),
            '}' => Ok(self.make_tok(TokenType::RBrace)),
            ';' => Ok(self.make_tok(TokenType::Semicolon)),

            '&' => {
                if self.check('&') {
                    self.advance()?;
                    Ok(self.make_tok(TokenType::LogicAnd))
                } else {
                    Err(self.error("Unexpected character '&'"))
                }
            }
            '|' => {
                if self.check('|') {
                    self.advance()?;
                    Ok(self.make_tok(TokenType::LogicOr))
                } else {
                    Err(self.error("Unexpected character '|'"))
                }
            }
            
            '"' => self.generate_string(),
            
            c => {
                // Number
                if c.is_ascii_digit() {
                    return Ok(self.generate_number())?;
                }

                // Identifier or keyword
                if c.is_alphabetic() || c == '_' {
                    return Ok(self.keyword_or_identifier())?;
                }

                // Something??
                Err(self.error(&format!("Unexpected character '{c}'")))
            }
        }
    }

    fn advance(&mut self) -> Result<(), RunError> {
        if self.is_at_end() {
            return Ok(())
        }

        let c = match self.indices.next() {
            Some(x) => x,
            None => return Err(self.error("Somehow attempted reading past the end of the source code!"))
        };

        self.cur = c;
        Ok(())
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

    fn skip_whitespace(&mut self) -> Result<(), RunError> {
        while !self.is_at_end() && self.cur.1.is_whitespace() {
            if self.cur.1 == '\n' {
                self.line += 1;
            }

            self.advance()?;
        }

        Ok(())
    }

    fn generate_string(&mut self) -> Result<Token<'a>, RunError> {
        // At this point cur is '"'
        self.advance()?;
        self.tok_start = self.cur.0;

        while !self.is_at_end() && self.cur.1 != '"' {
            if self.cur.1 == '\n' {
                self.line += 1;
            }
            self.advance()?;
        }

        // Now cur should be '"' again
        if self.cur.1 != '"' {
            return Err(self.error("Unterminated string"));
        }

        Ok(self.make_tok(TokenType::String(&self.src[self.tok_start..self.cur.0])))
    }

    fn generate_number(&mut self) -> Result<Token<'a>, RunError> {
        while !self.is_at_end() && self.peek().unwrap().1.is_ascii_digit() {
            self.advance()?;
        }

        if self.peek().unwrap().1 == '.' {
            // Decimal stuff
            self.advance()?;

            while !self.is_at_end() && self.peek().unwrap().1.is_ascii_digit() {
                self.advance()?;
            }
        }

        let literal = &self.src[self.tok_start..self.peek().unwrap().0];
        let number : f64 = match literal.parse() {
            Ok(x) => x,
            Err(_) => return Err(self.error(&format!("Error parsing '{}' to a number!", literal)))
        };

        Ok(self.make_tok(TokenType::Number(number)))
    }

    fn keyword_or_identifier(&mut self) -> Result<Token<'a>, RunError> {
        while !self.is_at_end() && (self.peek().unwrap().1.is_alphanumeric() || self.peek().unwrap().1 == '_') {
            self.advance()?;
        }

        let literal = &self.src[self.tok_start..self.peek().unwrap().0];
        if let Some(keyword) = self.keyword(literal) {
            return Ok(keyword);
        }

        Ok(self.make_tok(TokenType::Identifier(literal)))
    }

    fn keyword(&self, literal: &str) -> Option<Token<'a>> {
        match literal {
            "if" => Some(self.make_tok(TokenType::If)),
            "while" => Some(self.make_tok(TokenType::While)),
            "for" => Some(self.make_tok(TokenType::For)),
            "var" => Some(self.make_tok(TokenType::Var)),
            "func" => Some(self.make_tok(TokenType::Func)),
            "print" => Some(self.make_tok(TokenType::Print)),
            "true" => Some(self.make_tok(TokenType::True)),
            "false" => Some(self.make_tok(TokenType::False)),
            _ => None
        }
    }

    fn make_tok(&self, tok: TokenType<'a>) -> Token<'a> {
        Token::new(tok, self.line)
    }

    fn error(&self, msg: &str) -> RunError {
        RunError::CompileError(format!("Error on line: {}: {}", self.line, msg))
    }
}
