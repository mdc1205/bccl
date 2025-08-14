use crate::ast::*;
use crate::lexer::{Lexer, Token, TokenKind, Span};
use crate::error::Error;

pub struct Parser {
    lexer: Lexer,
    current_token: Token,
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Result<Self, Error> {
        let current_token = lexer.next_token()?;
        Ok(Self {
            lexer,
            current_token,
        })
    }

    fn advance(&mut self) -> Result<(), Error> {
        self.current_token = self.lexer.next_token()?;
        Ok(())
    }

    fn expect(&mut self, expected: TokenKind) -> Result<Token, Error> {
        if std::mem::discriminant(&self.current_token.kind) == std::mem::discriminant(&expected) {
            let token = self.current_token.clone();
            self.advance()?;
            Ok(token)
        } else {
            let expected_str = format!("{:?}", expected);
            let found_str = format!("{:?}", self.current_token.kind);
            Err(Error::unexpected_token(expected_str, found_str, self.current_token.span.clone()))
        }
    }

    pub fn parse_program(&mut self) -> Result<Program, Error> {
        let mut statements = Vec::new();

        while self.current_token.kind != TokenKind::Eof {
            let stmt = self.parse_statement()?;
            statements.push(stmt);
        }

        Ok(Program { statements })
    }

    fn parse_statement(&mut self) -> Result<Stmt, Error> {
        if let TokenKind::Identifier(_) = &self.current_token.kind {
            if self.peek_token()?.kind == TokenKind::Assign {
                return self.parse_assignment();
            }
        }
        self.parse_expression_statement()
    }

    fn peek_token(&self) -> Result<Token, Error> {
        let mut temp_lexer = self.lexer.clone();
        temp_lexer.next_token()
    }

    fn parse_assignment(&mut self) -> Result<Stmt, Error> {
        let start_span = self.current_token.span.clone();
        
        if let TokenKind::Identifier(name) = &self.current_token.kind {
            let name = name.clone();
            self.advance()?;
            self.expect(TokenKind::Assign)?;
            let value = self.parse_expression()?;
            let end_span = value.span().clone();
            
            Ok(Stmt::Assignment {
                name,
                value,
                span: Span::new(start_span.start, end_span.end),
            })
        } else {
            Err(Error::parse_error("Expected identifier in assignment".to_string(), self.current_token.span.clone()))
        }
    }

    fn parse_expression_statement(&mut self) -> Result<Stmt, Error> {
        let expr = self.parse_expression()?;
        let span = expr.span().clone();
        Ok(Stmt::Expression { expr, span })
    }

    fn parse_expression(&mut self) -> Result<Expr, Error> {
        self.parse_additive()
    }

    fn parse_additive(&mut self) -> Result<Expr, Error> {
        let mut left = self.parse_multiplicative()?;

        while matches!(self.current_token.kind, TokenKind::Plus | TokenKind::Minus) {
            let op = match self.current_token.kind {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Subtract,
                _ => unreachable!(),
            };
            self.advance()?;
            let right = self.parse_multiplicative()?;
            let span = Span::new(left.span().start, right.span().end);
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, Error> {
        let mut left = self.parse_primary()?;

        while matches!(self.current_token.kind, TokenKind::Multiply | TokenKind::Divide) {
            let op = match self.current_token.kind {
                TokenKind::Multiply => BinaryOp::Multiply,
                TokenKind::Divide => BinaryOp::Divide,
                _ => unreachable!(),
            };
            self.advance()?;
            let right = self.parse_primary()?;
            let span = Span::new(left.span().start, right.span().end);
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
                span,
            };
        }

        Ok(left)
    }

    fn parse_primary(&mut self) -> Result<Expr, Error> {
        match &self.current_token.kind {
            TokenKind::Integer(val) => {
                let value = Value::Integer(*val);
                let span = self.current_token.span.clone();
                self.advance()?;
                Ok(Expr::Literal { value, span })
            }
            TokenKind::Float(val) => {
                let value = Value::Float(*val);
                let span = self.current_token.span.clone();
                self.advance()?;
                Ok(Expr::Literal { value, span })
            }
            TokenKind::String(val) => {
                let value = Value::String(val.clone());
                let span = self.current_token.span.clone();
                self.advance()?;
                Ok(Expr::Literal { value, span })
            }
            TokenKind::Boolean(val) => {
                let value = Value::Boolean(*val);
                let span = self.current_token.span.clone();
                self.advance()?;
                Ok(Expr::Literal { value, span })
            }
            TokenKind::Identifier(name) => {
                let name = name.clone();
                let span = self.current_token.span.clone();
                self.advance()?;
                Ok(Expr::Identifier { name, span })
            }
            TokenKind::LeftParen => {
                self.advance()?;
                let expr = self.parse_expression()?;
                self.expect(TokenKind::RightParen)?;
                Ok(expr)
            }
            _ => {
                let found_str = format!("{:?}", self.current_token.kind);
                Err(Error::parse_error(format!("Unexpected token: {}", found_str), self.current_token.span.clone()))
            }
        }
    }
}