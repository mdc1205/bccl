#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Literals
    Integer(i64),
    Float(f64),
    String(String),
    Boolean(bool),
    
    // Identifiers
    Identifier(String),
    
    // Operators
    Plus,
    Minus,
    Multiply,
    Divide,
    
    // Assignment
    Assign,
    
    // Punctuation
    LeftParen,
    RightParen,
    
    // End of file
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }
}

#[derive(Clone)]
pub struct Lexer {
    pub input: String,
    pub position: usize,
    pub current_char: Option<char>,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        let input = input.to_string();
        Self {
            current_char: input.chars().next(),
            input,
            position: 0,
        }
    }

    fn advance(&mut self) {
        if self.position < self.input.len() {
            self.position += 1;
            self.current_char = self.input.chars().nth(self.position);
        }
    }

    fn peek(&self) -> Option<char> {
        self.input.chars().nth(self.position + 1)
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn read_number(&mut self) -> TokenKind {
        let start = self.position;
        let mut is_float = false;

        while let Some(ch) = self.current_char {
            if ch.is_ascii_digit() {
                self.advance();
            } else if ch == '.' && !is_float {
                is_float = true;
                self.advance();
            } else {
                break;
            }
        }

        let number_str = &self.input[start..self.position];
        if is_float {
            TokenKind::Float(number_str.parse().unwrap())
        } else {
            TokenKind::Integer(number_str.parse().unwrap())
        }
    }

    fn read_string(&mut self) -> Result<TokenKind, crate::error::Error> {
        let string_start = self.position;
        self.advance(); // Skip opening quote
        let start = self.position;

        while let Some(ch) = self.current_char {
            if ch == '"' {
                let string_val = self.input[start..self.position].to_string();
                self.advance(); // Skip closing quote
                return Ok(TokenKind::String(string_val));
            }
            self.advance();
        }

        Err(crate::error::Error::unterminated_string(Span::new(string_start, self.position)))
    }

    fn read_identifier(&mut self) -> TokenKind {
        let start = self.position;

        while let Some(ch) = self.current_char {
            if ch.is_alphanumeric() || ch == '_' {
                self.advance();
            } else {
                break;
            }
        }

        let identifier = &self.input[start..self.position];
        match identifier {
            "true" => TokenKind::Boolean(true),
            "false" => TokenKind::Boolean(false),
            _ => TokenKind::Identifier(identifier.to_string()),
        }
    }

    pub fn next_token(&mut self) -> Result<Token, crate::error::Error> {
        loop {
            match self.current_char {
                None => return Ok(Token::new(TokenKind::Eof, Span::new(self.position, self.position))),
                
                Some(ch) if ch.is_whitespace() => {
                    self.skip_whitespace();
                    continue;
                }
                
                Some(ch) if ch.is_ascii_digit() => {
                    let start = self.position;
                    let kind = self.read_number();
                    return Ok(Token::new(kind, Span::new(start, self.position)));
                }
                
                Some('"') => {
                    let start = self.position;
                    let kind = self.read_string()?;
                    return Ok(Token::new(kind, Span::new(start, self.position)));
                }
                
                Some(ch) if ch.is_alphabetic() || ch == '_' => {
                    let start = self.position;
                    let kind = self.read_identifier();
                    return Ok(Token::new(kind, Span::new(start, self.position)));
                }
                
                Some('+') => {
                    let start = self.position;
                    self.advance();
                    return Ok(Token::new(TokenKind::Plus, Span::new(start, self.position)));
                }
                
                Some('-') => {
                    let start = self.position;
                    self.advance();
                    return Ok(Token::new(TokenKind::Minus, Span::new(start, self.position)));
                }
                
                Some('*') => {
                    let start = self.position;
                    self.advance();
                    return Ok(Token::new(TokenKind::Multiply, Span::new(start, self.position)));
                }
                
                Some('/') => {
                    let start = self.position;
                    self.advance();
                    return Ok(Token::new(TokenKind::Divide, Span::new(start, self.position)));
                }
                
                Some('=') => {
                    let start = self.position;
                    self.advance();
                    return Ok(Token::new(TokenKind::Assign, Span::new(start, self.position)));
                }
                
                Some('(') => {
                    let start = self.position;
                    self.advance();
                    return Ok(Token::new(TokenKind::LeftParen, Span::new(start, self.position)));
                }
                
                Some(')') => {
                    let start = self.position;
                    self.advance();
                    return Ok(Token::new(TokenKind::RightParen, Span::new(start, self.position)));
                }
                
                Some(ch) => {
                    let start = self.position;
                    self.advance();
                    return Err(crate::error::Error::unexpected_character(ch, Span::new(start, self.position)));
                }
            }
        }
    }
}