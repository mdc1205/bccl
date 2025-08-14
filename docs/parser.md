# Parser Documentation

The parser (`src/parser.rs`) transforms a stream of tokens from the lexer into an Abstract Syntax Tree (AST). This process is called **syntactic analysis** or **parsing**.

## Parsing Strategy

This parser uses **Recursive Descent Parsing**, a top-down parsing technique where each grammar rule is implemented as a function that calls other functions recursively.

## Core Components

### Parser Structure
```rust
pub struct Parser<'a> {
    lexer: Lexer<'a>,
    current_token: Token,
}
```

**Purpose**: Maintains parsing state including the token stream and current position.

**Fields**:
- `lexer`: Source of tokens
- `current_token`: The token currently being examined

## Key Functions

### `new(mut lexer: Lexer<'a>) -> Self`
**Purpose**: Creates a new parser and reads the first token.

**Implementation**: Initializes the parser and positions it at the first token for immediate parsing.

### `advance(&mut self)`
**Purpose**: Moves to the next token in the stream.

**Implementation**: Calls `lexer.next_token()` and updates `current_token`.

### `expect(&mut self, expected: TokenKind) -> Result<Token, String>`
**Purpose**: Consumes a token of a specific type or returns an error.

**Usage**: Used when the parser expects a specific token (like `=` in assignments).

**Example**: `self.expect(TokenKind::Assign)?` ensures the current token is `=`.

## Grammar Implementation

The parser implements this grammar:

```
Program     → Statement*
Statement   → Assignment | ExpressionStatement
Assignment  → IDENTIFIER "=" Expression
ExpressionStatement → Expression
Expression  → Additive
Additive    → Multiplicative (('+' | '-') Multiplicative)*
Multiplicative → Primary (('*' | '/') Primary)*
Primary     → NUMBER | STRING | BOOLEAN | IDENTIFIER | '(' Expression ')'
```

### `parse_program(&mut self) -> Result<Program, String>`
**Purpose**: Entry point for parsing. Parses multiple statements until EOF.

**Algorithm**:
1. Create empty statement list
2. While not at EOF:
   - Parse a statement
   - Add to statement list
3. Return `Program` containing all statements

### `parse_statement(&mut self) -> Result<Stmt, String>`
**Purpose**: Determines whether to parse an assignment or expression statement.

**Algorithm**:
1. If current token is an identifier:
   - Peek ahead to see if next token is `=`
   - If yes, parse assignment
   - If no, parse expression statement
2. Otherwise, parse expression statement

**Design Note**: Uses `peek_token()` to look ahead without consuming tokens.

### `peek_token(&self) -> Token`
**Purpose**: Looks at the next token without consuming it.

**Implementation**: Clones the lexer, advances it once, and returns the token.

**Why needed**: Distinguishes between `x = 5` (assignment) and `x + 5` (expression).

### `parse_assignment(&mut self) -> Result<Stmt, String>`
**Purpose**: Parses variable assignment statements.

**Grammar**: `IDENTIFIER "=" Expression`

**Algorithm**:
1. Extract identifier name from current token
2. Advance and expect `=` token
3. Parse the expression on the right side
4. Create `Stmt::Assignment` node

**Example**: `x = 42` → `Stmt::Assignment { name: "x", value: Expr::Literal(Integer(42)) }`

### `parse_expression_statement(&mut self) -> Result<Stmt, String>`
**Purpose**: Wraps expressions as statements.

**Purpose**: Allows expressions to be used as standalone statements (like `2 + 3;`).

### `parse_expression(&mut self) -> Result<Expr, String>`
**Purpose**: Entry point for expression parsing. Currently delegates to `parse_additive()`.

### `parse_additive(&mut self) -> Result<Expr, String>`
**Purpose**: Handles addition and subtraction with left-associativity.

**Grammar**: `Multiplicative (('+' | '-') Multiplicative)*`

**Algorithm** (Left-associative):
1. Parse first multiplicative expression
2. While current token is `+` or `-`:
   - Save the operator
   - Advance past operator
   - Parse next multiplicative expression
   - Create binary expression node with left side, operator, and right side
   - Use this as the new left side for next iteration

**Example**: `1 + 2 - 3` is parsed as `((1 + 2) - 3)`, not `(1 + (2 - 3))`.

### `parse_multiplicative(&mut self) -> Result<Expr, String>`
**Purpose**: Handles multiplication and division with left-associativity.

**Grammar**: `Primary (('*' | '/') Primary)*`

**Algorithm**: Same pattern as additive but with higher precedence operators.

**Precedence**: Multiplication/division have higher precedence than addition/subtraction because `parse_additive()` calls `parse_multiplicative()`.

### `parse_primary(&mut self) -> Result<Expr, String>`
**Purpose**: Handles atomic expressions (literals, identifiers, parentheses).

**Algorithm**:
1. Match current token type:
   - `Integer(val)` → `Expr::Literal { value: Value::Integer(val) }`
   - `Float(val)` → `Expr::Literal { value: Value::Float(val) }`
   - `String(val)` → `Expr::Literal { value: Value::String(val) }`
   - `Boolean(val)` → `Expr::Literal { value: Value::Boolean(val) }`
   - `Identifier(name)` → `Expr::Identifier { name }`
   - `LeftParen` → Parse parenthesized expression: `'(' Expression ')'`
2. Advance past the consumed token
3. Return appropriate expression node

## Operator Precedence

The parser implements correct operator precedence through the call hierarchy:

1. **Additive** (`+`, `-`) - Lowest precedence
2. **Multiplicative** (`*`, `/`) - Higher precedence  
3. **Primary** (literals, identifiers, parentheses) - Highest precedence

Example: `2 + 3 * 4` is correctly parsed as `2 + (3 * 4)` because `parse_additive()` calls `parse_multiplicative()`.

## Error Handling

The parser uses `Result<T, String>` for error handling:
- **Success**: Returns the parsed AST node
- **Failure**: Returns a descriptive error message

Common errors:
- Unexpected token types
- Missing expected tokens (like closing parentheses)
- Invalid expression structures

## AST Node Creation

Each parsing function creates appropriate AST nodes:
- **Expressions**: `Expr::Literal`, `Expr::Identifier`, `Expr::Binary`
- **Statements**: `Stmt::Assignment`, `Stmt::Expression`
- **Spans**: Every node includes location information for error reporting

## Usage Example

```rust
let source = "result = 2 + 3 * 4";
let lexer = Lexer::new(source);
let mut parser = Parser::new(lexer);
let program = parser.parse_program().unwrap();

// Results in:
// Program {
//     statements: [
//         Stmt::Assignment {
//             name: "result",
//             value: Expr::Binary {
//                 left: Expr::Literal(Integer(2)),
//                 op: Add,
//                 right: Expr::Binary {
//                     left: Expr::Literal(Integer(3)),
//                     op: Multiply, 
//                     right: Expr::Literal(Integer(4))
//                 }
//             }
//         }
//     ]
// }
```

## Design Decisions

1. **Recursive Descent**: Chosen for its simplicity and direct mapping from grammar rules to code.

2. **Left-Associative Operators**: Binary operators associate left-to-right, which is conventional for arithmetic.

3. **Precedence via Call Hierarchy**: Higher precedence operators are parsed by functions called from lower precedence functions.

4. **Lookahead for Disambiguation**: Uses `peek_token()` to distinguish assignments from expressions without backtracking.

5. **Error Propagation**: Uses `?` operator to propagate parsing errors up the call stack.

This parser provides a clean, extensible foundation that can easily accommodate new operators, precedence levels, and statement types.