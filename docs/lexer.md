# Lexer Documentation

The lexer (`src/lexer.rs`) is responsible for converting raw source code into a stream of tokens that the parser can work with. This process is called **lexical analysis** or **tokenization**.

## Core Components

### Span Structure
```rust
pub struct Span {
    pub start: usize,
    pub end: usize,
}
```

**Purpose**: Tracks the location of tokens in the source code for error reporting.

**Usage**: Each token knows exactly where it appears in the original source, enabling precise error messages.

### TokenKind Enum
```rust
pub enum TokenKind {
    // Literals
    Integer(i64),
    Float(f64),
    String(String),
    Boolean(bool),
    
    // Identifiers
    Identifier(String),
    
    // Operators
    Plus, Minus, Multiply, Divide,
    
    // Assignment
    Assign,
    
    // Punctuation
    LeftParen, RightParen,
    
    // End of file
    Eof,
}
```

**Purpose**: Represents all possible types of tokens in our language.

**Design**: Uses Rust's enum with associated data to store values directly in tokens (like the actual number for `Integer(i64)`).

### Token Structure
```rust
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}
```

**Purpose**: Combines a token type with its location information.

### Lexer Structure
```rust
pub struct Lexer<'a> {
    pub input: &'a str,
    pub position: usize,
    pub current_char: Option<char>,
}
```

**Purpose**: Maintains state while scanning through the input string.

**Fields**:
- `input`: Reference to the source code string
- `position`: Current position in the input
- `current_char`: Current character being examined

## Key Functions

### `new(input: &'a str) -> Self`
**Purpose**: Creates a new lexer instance and positions it at the first character.

**Implementation**: Initializes the lexer and sets `current_char` to the first character.

### `advance(&mut self)`
**Purpose**: Moves to the next character in the input.

**Implementation**: Increments position and updates `current_char`. Handles end-of-input gracefully.

### `skip_whitespace(&mut self)`
**Purpose**: Advances past whitespace characters (spaces, tabs, newlines).

**Why needed**: Whitespace is typically not significant in our language syntax.

### `read_number(&mut self) -> TokenKind`
**Purpose**: Reads a complete number (integer or float) from the input.

**Algorithm**:
1. Scan consecutive digits
2. If a decimal point is found, continue scanning for more digits
3. Parse the resulting string as either `i64` or `f64`

**Example**: Input `"123.45"` → `TokenKind::Float(123.45)`

### `read_string(&mut self) -> TokenKind`
**Purpose**: Reads a string literal enclosed in double quotes.

**Algorithm**:
1. Skip the opening quote
2. Read characters until the closing quote
3. Return the content as a `String`

**Example**: Input `"\"hello\""` → `TokenKind::String("hello".to_string())`

### `read_identifier(&mut self) -> TokenKind`
**Purpose**: Reads identifiers and keywords.

**Algorithm**:
1. Read alphanumeric characters and underscores
2. Check if the result is a keyword (`true`, `false`)
3. Return appropriate token type

**Examples**: 
- `"variable"` → `TokenKind::Identifier("variable".to_string())`
- `"true"` → `TokenKind::Boolean(true)`

### `next_token(&mut self) -> Token`
**Purpose**: The main lexing function that returns the next token from input.

**Algorithm**:
1. Skip whitespace
2. Match the current character:
   - Digits → call `read_number()`
   - Quote → call `read_string()`
   - Letter/underscore → call `read_identifier()`
   - Operators (`+`, `-`, etc.) → return corresponding token
   - End of input → return `Eof`
3. Create a `Token` with the appropriate `TokenKind` and `Span`

## Error Handling

The lexer includes basic error handling:
- **Unterminated strings**: Panics if a string is not properly closed
- **Unexpected characters**: Panics on characters that don't match any token pattern

In a production implementation, these would return `Result` types instead of panicking.

## Usage Example

```rust
let source = "x = 42 + 3.14";
let mut lexer = Lexer::new(source);

let tokens = vec![
    lexer.next_token(), // Identifier("x")
    lexer.next_token(), // Assign
    lexer.next_token(), // Integer(42)
    lexer.next_token(), // Plus
    lexer.next_token(), // Float(3.14)
    lexer.next_token(), // Eof
];
```

## Design Decisions

1. **Single-character lookahead**: The lexer only looks at the current character, making it simple but limiting some token types.

2. **Embedded values**: Token kinds store their values directly (like `Integer(i64)`) rather than storing spans and looking up values later.

3. **Panic on errors**: For simplicity, the current implementation panics on lexical errors rather than using proper error handling.

4. **UTF-8 support**: Uses Rust's `char` type which properly handles Unicode characters.

This lexer provides a solid foundation for the parser while keeping the implementation straightforward and educational.