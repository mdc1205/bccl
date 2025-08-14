# Error Handling Documentation

The error handling system (`src/error.rs`) provides comprehensive error reporting with precise source location information using the Ariadne library. This enables user-friendly error messages that help developers understand and fix issues in their code.

## Core Components

### ErrorKind Enum
```rust
pub enum ErrorKind {
    UnexpectedToken { expected: String, found: String },
    UnexpectedCharacter { character: char },
    UnterminatedString,
    UndefinedVariable { name: String },
    DivisionByZero,
    InvalidOperation { operation: String, left_type: String, right_type: String },
    ParseError { message: String },
}
```

**Purpose**: Represents all possible error types in our interpreter.

**Design**: Uses structured error types with associated data for detailed error information.

**Categories**:
1. **Lexical Errors**: Issues during tokenization
2. **Parse Errors**: Issues during AST construction
3. **Runtime Errors**: Issues during evaluation

### Error Structure
```rust
pub struct Error {
    pub kind: ErrorKind,
    pub span: Span,
}
```

**Purpose**: Combines an error type with its precise location in source code.

**Components**:
- `kind`: What kind of error occurred
- `span`: Where in the source code it occurred

## Error Creation Functions

### `new(kind: ErrorKind, span: Span) -> Self`
**Purpose**: Creates a new error with the given kind and location.

### Specialized Constructors

#### `unexpected_token(expected: String, found: String, span: Span) -> Self`
**Usage**: When parser expects one token type but finds another.
**Example**: Expecting `=` but finding `+` in an assignment.

#### `unexpected_character(character: char, span: Span) -> Self`  
**Usage**: When lexer encounters a character that doesn't start any valid token.
**Example**: Encountering `@` in source code.

#### `unterminated_string(span: Span) -> Self`
**Usage**: When a string literal is opened but never closed.
**Example**: `"hello` without closing quote.

#### `undefined_variable(name: String, span: Span) -> Self`
**Usage**: When evaluator tries to access a variable that doesn't exist.
**Example**: Referencing `x` before it's been assigned.

#### `division_by_zero(span: Span) -> Self`
**Usage**: When evaluator attempts division by zero.
**Example**: `5 / 0` or `3.14 / 0.0`.

#### `invalid_operation(operation: String, left_type: String, right_type: String, span: Span) -> Self`
**Usage**: When evaluator attempts an unsupported operation on given types.
**Example**: `"hello" * true`.

#### `parse_error(message: String, span: Span) -> Self`
**Usage**: General parsing errors with custom messages.

## Error Reporting with Ariadne

### `report(&self, source: &str, filename: &str)`
**Purpose**: Generates and prints a beautifully formatted error report.

**Features**:
- **Colored output**: Different colors for different error elements
- **Source context**: Shows the relevant source code lines
- **Precise highlighting**: Points exactly to the error location
- **Descriptive messages**: Clear explanations of what went wrong

### Report Examples

#### Unexpected Token Error
```
Error: Unexpected token
  ┌─ example.bcc:1:3
  │
1 │ x + = 5
  │     ^^^^ Expected identifier, found =
```

#### Undefined Variable Error
```
Error: Undefined variable
  ┌─ example.bcc:2:5
  │  
2 │ y = x + 5
  │     ^^^^^ Variable 'x' is not defined
```

#### Division by Zero Error
```
Error: Division by zero
  ┌─ example.bcc:1:5
  │
1 │ x = 5 / 0
  │       ^^^^^ Division by zero is not allowed
```

#### Invalid Operation Error
```
Error: Invalid operation
  ┌─ example.bcc:1:9
  │
1 │ result = "hello" * 5
  │          ^^^^^^^^^^^ Cannot perform * on String and Integer
```

## Error Handling Patterns

### Result-Based Error Propagation
All major functions return `Result<T, String>` for simple error handling:

```rust
fn parse_expression(&mut self) -> Result<Expr, String> {
    let left = self.parse_term()?; // Propagate parse errors
    // ... more parsing logic
    Ok(expression)
}
```

**Benefits**:
- **Explicit**: All functions that can fail are marked with `Result`
- **Propagation**: `?` operator automatically propagates errors up the call stack
- **Composable**: Multiple fallible operations can be chained

### Error Context Preservation
Each error maintains its precise source location:

```rust
// When creating an error, always include span information
let error = Error::undefined_variable(name.clone(), span.clone());
```

**Benefits**:
- **Precise**: Users see exactly where the error occurred
- **Contextual**: Error messages can reference specific source code
- **Debuggable**: Developers can quickly locate and fix issues

## Integration with Language Components

### Lexer Error Handling
Currently uses `panic!` for simplicity:
```rust
Some(ch) => {
    panic!("Unexpected character: {}", ch);
}
```

**Production Alternative**:
```rust
Some(ch) => {
    let span = Span::new(self.position, self.position + 1);
    return Err(Error::unexpected_character(ch, span));
}
```

### Parser Error Handling
Uses string-based errors that could be enhanced:
```rust
fn expect(&mut self, expected: TokenKind) -> Result<Token, String> {
    if std::mem::discriminant(&self.current_token.kind) == std::mem::discriminant(&expected) {
        // ... success case
    } else {
        Err(format!("Expected {:?}, found {:?}", expected, self.current_token.kind))
    }
}
```

**Enhanced Version**:
```rust
fn expect(&mut self, expected: TokenKind) -> Result<Token, Error> {
    if std::mem::discriminant(&self.current_token.kind) == std::mem::discriminant(&expected) {
        // ... success case  
    } else {
        let expected_str = format!("{:?}", expected);
        let found_str = format!("{:?}", self.current_token.kind);
        Err(Error::unexpected_token(expected_str, found_str, self.current_token.span.clone()))
    }
}
```

### Evaluator Error Handling
Uses string-based errors:
```rust
fn evaluate_expression(&self, expr: &Expr) -> Result<Value, String> {
    match expr {
        Expr::Identifier { name, .. } => {
            self.env.get(name)
                .cloned()
                .ok_or_else(|| format!("Undefined variable: {}", name))
        }
        // ... other cases
    }
}
```

**Enhanced Version**:
```rust
fn evaluate_expression(&self, expr: &Expr) -> Result<Value, Error> {
    match expr {
        Expr::Identifier { name, span } => {
            self.env.get(name)
                .cloned()
                .ok_or_else(|| Error::undefined_variable(name.clone(), span.clone()))
        }
        // ... other cases
    }
}
```

## Error Recovery Strategies

### Current Approach
The interpreter currently uses "fail-fast" error handling:
- **Lexical errors**: Panic immediately
- **Parse errors**: Stop parsing and return error
- **Runtime errors**: Stop evaluation and return error

### Production Enhancements

#### Error Recovery in Parsing
```rust
fn parse_statement(&mut self) -> Result<Stmt, Vec<Error>> {
    match self.current_token.kind {
        TokenKind::Identifier(_) => {
            // Try to parse assignment
            match self.parse_assignment() {
                Ok(stmt) => Ok(stmt),
                Err(err) => {
                    // Recover by skipping to next statement
                    self.skip_to_next_statement();
                    Err(vec![err])
                }
            }
        }
        // ... other cases
    }
}
```

#### Multiple Error Reporting
Collect multiple errors instead of stopping at the first:
```rust
pub struct ErrorCollector {
    errors: Vec<Error>,
}

impl ErrorCollector {
    pub fn add_error(&mut self, error: Error) {
        self.errors.push(error);
    }
    
    pub fn report_all(&self, source: &str, filename: &str) {
        for error in &self.errors {
            error.report(source, filename);
        }
    }
}
```

## Testing Error Handling

### Error Message Testing
```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_undefined_variable_error() {
        let source = "x + 5";
        let mut evaluator = Evaluator::new();
        let error = evaluate_source(source, &mut evaluator).unwrap_err();
        assert!(error.contains("Undefined variable: x"));
    }
    
    #[test] 
    fn test_division_by_zero_error() {
        let source = "5 / 0";
        let mut evaluator = Evaluator::new();
        let error = evaluate_source(source, &mut evaluator).unwrap_err();
        assert!(error.contains("Division by zero"));
    }
}
```

### Error Position Testing
```rust
#[test]
fn test_error_spans() {
    let source = "x = y + 5"; // y is undefined
    let error = parse_and_evaluate(source).unwrap_err();
    assert_eq!(error.span.start, 4); // Points to 'y'
    assert_eq!(error.span.end, 5);
}
```

## Future Enhancements

### Structured Error Types
Replace string-based errors with structured types:
```rust
pub type Result<T> = std::result::Result<T, Error>;
```

### Error Codes
Add error codes for programmatic handling:
```rust
pub enum ErrorCode {
    E001, // Undefined variable
    E002, // Division by zero
    E003, // Type mismatch
    // ...
}
```

### Suggestions and Fix Hints
Enhanced error messages with suggestions:
```rust
Error: Undefined variable 'x'
  ┌─ example.bcc:1:1
  │
1 │ x + 5
  │ ^ Variable 'x' is not defined
  │
  help: Did you mean 'y'? Or did you forget to declare 'x'?
```

### Warning System
Non-fatal warnings for code quality:
```rust
Warning: Unused variable 'result'
  ┌─ example.bcc:2:1
  │
2 │ result = x + 5
  │ ^^^^^^ This variable is assigned but never used
```

The error handling system provides a foundation for user-friendly diagnostics that can be enhanced as the language grows in complexity.