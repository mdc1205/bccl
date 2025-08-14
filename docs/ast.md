# AST Documentation

The AST (Abstract Syntax Tree) module (`src/ast.rs`) defines the data structures that represent the parsed program. The AST is the intermediate representation between the raw source code and the executed program.

## Core Concepts

An **Abstract Syntax Tree** is a tree representation of the syntactic structure of source code. Each node represents a construct occurring in the programming language:

- **Abstract**: Ignores details like whitespace and punctuation that don't affect meaning
- **Syntax**: Represents the syntactic structure of the code
- **Tree**: Organized as a hierarchical tree structure

## Data Structures

### Value Enum
```rust
pub enum Value {
    Integer(i64),
    Float(f64),
    String(String),
    Boolean(bool),
}
```

**Purpose**: Represents all possible runtime values in our language.

**Design**: Uses Rust's enum with associated data to store the actual value and its type together.

**Usage**: 
- Literal expressions store these values directly
- The evaluator produces and manipulates these values

### BinaryOp Enum
```rust
pub enum BinaryOp {
    Add,      // +
    Subtract, // -
    Multiply, // *
    Divide,   // /
}
```

**Purpose**: Represents all binary operators in the language.

**Design**: Simple enum without associated data since the operator type is sufficient.

**Extensibility**: New operators can be added easily (comparison, logical, etc.).

### Expression Types

#### `Expr` Enum
```rust
pub enum Expr {
    Literal {
        value: Value,
        span: Span,
    },
    Identifier {
        name: String,
        span: Span,
    },
    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
        span: Span,
    },
}
```

**Purpose**: Represents all possible expressions in the language.

**Variants**:

1. **Literal**: Direct values like `42`, `"hello"`, `true`
   - `value`: The actual value
   - `span`: Location in source code

2. **Identifier**: Variable references like `x`, `result`
   - `name`: Variable name
   - `span`: Location in source code

3. **Binary**: Binary operations like `a + b`, `x * y`
   - `left`: Left operand (boxed for recursive structure)
   - `op`: The operator
   - `right`: Right operand (boxed for recursive structure)
   - `span`: Location covering the entire expression

**Boxing**: Uses `Box<Expr>` for recursive references because Rust needs to know the size of enum variants at compile time.

#### `span(&self) -> &Span`
**Purpose**: Provides uniform access to span information for any expression.

**Implementation**: Pattern matches on expression type and returns the appropriate span field.

**Usage**: Error reporting and debugging tools can get location information from any expression.

### Statement Types

#### `Stmt` Enum
```rust
pub enum Stmt {
    Assignment {
        name: String,
        value: Expr,
        span: Span,
    },
    Expression {
        expr: Expr,
        span: Span,
    },
}
```

**Purpose**: Represents all possible statements in the language.

**Variants**:

1. **Assignment**: Variable assignments like `x = 42`
   - `name`: Variable being assigned to
   - `value`: Expression being assigned
   - `span`: Location covering the entire statement

2. **Expression**: Standalone expressions like `2 + 3`
   - `expr`: The expression being evaluated
   - `span`: Location covering the statement

**Design Note**: Separates statements (which don't return values) from expressions (which do return values).

#### `span(&self) -> &Span`
**Purpose**: Provides uniform access to span information for any statement.

### Program Structure

#### `Program` Struct
```rust
pub struct Program {
    pub statements: Vec<Stmt>,
}
```

**Purpose**: Represents a complete program as a list of statements.

**Design**: Simple wrapper around a vector of statements.

**Usage**: The parser produces this as the final result, and the evaluator processes it.

## AST Examples

### Simple Literal
```rust
// Source: 42
Expr::Literal {
    value: Value::Integer(42),
    span: Span::new(0, 2),
}
```

### Variable Assignment
```rust
// Source: x = 5
Stmt::Assignment {
    name: "x".to_string(),
    value: Expr::Literal {
        value: Value::Integer(5),
        span: Span::new(4, 5),
    },
    span: Span::new(0, 5),
}
```

### Binary Expression
```rust
// Source: 2 + 3 * 4
Expr::Binary {
    left: Box::new(Expr::Literal {
        value: Value::Integer(2),
        span: Span::new(0, 1),
    }),
    op: BinaryOp::Add,
    right: Box::new(Expr::Binary {
        left: Box::new(Expr::Literal {
            value: Value::Integer(3),
            span: Span::new(4, 5),
        }),
        op: BinaryOp::Multiply,
        right: Box::new(Expr::Literal {
            value: Value::Integer(4),
            span: Span::new(8, 9),
        }),
        span: Span::new(4, 9),
    }),
    span: Span::new(0, 9),
}
```

### Complete Program
```rust
// Source:
// x = 10
// x + 5

Program {
    statements: vec![
        Stmt::Assignment {
            name: "x".to_string(),
            value: Expr::Literal {
                value: Value::Integer(10),
                span: Span::new(4, 6),
            },
            span: Span::new(0, 6),
        },
        Stmt::Expression {
            expr: Expr::Binary {
                left: Box::new(Expr::Identifier {
                    name: "x".to_string(),
                    span: Span::new(7, 8),
                }),
                op: BinaryOp::Add,
                right: Box::new(Expr::Literal {
                    value: Value::Integer(5),
                    span: Span::new(11, 12),
                }),
                span: Span::new(7, 12),
            },
            span: Span::new(7, 12),
        },
    ],
}
```

## Design Decisions

### 1. **Span Information Everywhere**
Every AST node contains span information for precise error reporting and debugging tools.

### 2. **Value Enum for Type Safety**
Rather than using a generic value type, the `Value` enum makes types explicit and enables exhaustive pattern matching.

### 3. **Boxed Recursive Types**
Uses `Box<Expr>` for recursive expression trees because Rust requires known sizes for enum variants.

### 4. **Separation of Expressions and Statements**
Clear distinction between expressions (which produce values) and statements (which perform actions).

### 5. **Owned Data**
All AST nodes own their data (using `String`, not `&str`) making them independent of the original source code lifetime.

## Tree Traversal Patterns

The AST structure enables several traversal patterns:

### Visitor Pattern
```rust
trait ExprVisitor<T> {
    fn visit_literal(&mut self, value: &Value, span: &Span) -> T;
    fn visit_identifier(&mut self, name: &str, span: &Span) -> T;
    fn visit_binary(&mut self, left: T, op: &BinaryOp, right: T, span: &Span) -> T;
}
```

### Recursive Processing
```rust
fn process_expr(expr: &Expr) -> Result<Value, String> {
    match expr {
        Expr::Literal { value, .. } => Ok(value.clone()),
        Expr::Identifier { name, .. } => lookup_variable(name),
        Expr::Binary { left, op, right, .. } => {
            let left_val = process_expr(left)?;
            let right_val = process_expr(right)?;
            apply_operator(left_val, op, right_val)
        }
    }
}
```

## Future Extensions

The AST design easily accommodates new language features:

- **Function calls**: `Expr::Call { name, arguments }`
- **Control flow**: `Stmt::If`, `Stmt::While`, `Stmt::Block`
- **More operators**: Extend `BinaryOp` or add `UnaryOp`
- **Complex types**: Arrays, objects, etc.

This AST provides a solid foundation for language evolution while maintaining clarity and type safety.