use crate::lexer::Span;
use ariadne::{Color, Fmt, Label, Report, ReportKind, Source};

#[derive(Debug, Clone)]
pub enum ErrorKind {
    UnexpectedToken {
        expected: String,
        found: String,
    },
    UnexpectedCharacter {
        character: char,
    },
    UnterminatedString,
    UndefinedVariable {
        name: String,
    },
    DivisionByZero,
    InvalidOperation {
        operation: String,
        left_type: String,
        right_type: String,
    },
    ParseError {
        message: String,
    },
}

#[derive(Debug, Clone)]
pub struct Error {
    pub kind: ErrorKind,
    pub span: Span,
}

impl Error {
    pub fn new(kind: ErrorKind, span: Span) -> Self {
        Self { kind, span }
    }

    pub fn unexpected_token(expected: String, found: String, span: Span) -> Self {
        Self::new(ErrorKind::UnexpectedToken { expected, found }, span)
    }

    pub fn unexpected_character(character: char, span: Span) -> Self {
        Self::new(ErrorKind::UnexpectedCharacter { character }, span)
    }

    pub fn unterminated_string(span: Span) -> Self {
        Self::new(ErrorKind::UnterminatedString, span)
    }

    pub fn undefined_variable(name: String, span: Span) -> Self {
        Self::new(ErrorKind::UndefinedVariable { name }, span)
    }

    pub fn division_by_zero(span: Span) -> Self {
        Self::new(ErrorKind::DivisionByZero, span)
    }

    pub fn invalid_operation(
        operation: String,
        left_type: String,
        right_type: String,
        span: Span,
    ) -> Self {
        Self::new(
            ErrorKind::InvalidOperation {
                operation,
                left_type,
                right_type,
            },
            span,
        )
    }

    pub fn parse_error(message: String, span: Span) -> Self {
        Self::new(ErrorKind::ParseError { message }, span)
    }

    pub fn report(&self, source: &str, filename: &str) {
        let mut report = Report::build(ReportKind::Error, filename, self.span.start);

        match &self.kind {
            ErrorKind::UnexpectedToken { expected, found } => {
                report = report
                    .with_message(format!("Unexpected token"))
                    .with_label(
                        Label::new((filename, self.span.start..self.span.end))
                            .with_message(format!("Expected {}, found {}", expected.fg(Color::Green), found.fg(Color::Red)))
                            .with_color(Color::Red),
                    );
            }
            ErrorKind::UnexpectedCharacter { character } => {
                report = report
                    .with_message(format!("Unexpected character"))
                    .with_label(
                        Label::new((filename, self.span.start..self.span.end))
                            .with_message(format!("Unexpected character '{}'", character.fg(Color::Red)))
                            .with_color(Color::Red),
                    );
            }
            ErrorKind::UnterminatedString => {
                report = report
                    .with_message(format!("Unterminated string literal"))
                    .with_label(
                        Label::new((filename, self.span.start..self.span.end))
                            .with_message("String literal started here but never closed")
                            .with_color(Color::Red),
                    );
            }
            ErrorKind::UndefinedVariable { name } => {
                report = report
                    .with_message(format!("Undefined variable"))
                    .with_label(
                        Label::new((filename, self.span.start..self.span.end))
                            .with_message(format!("Variable '{}' is not defined", name.fg(Color::Red)))
                            .with_color(Color::Red),
                    );
            }
            ErrorKind::DivisionByZero => {
                report = report
                    .with_message(format!("Division by zero"))
                    .with_label(
                        Label::new((filename, self.span.start..self.span.end))
                            .with_message("Division by zero is not allowed")
                            .with_color(Color::Red),
                    );
            }
            ErrorKind::InvalidOperation {
                operation,
                left_type,
                right_type,
            } => {
                report = report
                    .with_message(format!("Invalid operation"))
                    .with_label(
                        Label::new((filename, self.span.start..self.span.end))
                            .with_message(format!(
                                "Cannot perform {} on {} and {}",
                                operation.fg(Color::Red),
                                left_type.fg(Color::Blue),
                                right_type.fg(Color::Blue)
                            ))
                            .with_color(Color::Red),
                    );
            }
            ErrorKind::ParseError { message } => {
                report = report
                    .with_message(format!("Parse error"))
                    .with_label(
                        Label::new((filename, self.span.start..self.span.end))
                            .with_message(message)
                            .with_color(Color::Red),
                    );
            }
        }

        report
            .finish()
            .print((filename, Source::from(source)))
            .unwrap();
    }
}