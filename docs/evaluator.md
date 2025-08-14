# Evaluator Documentation

The evaluator (`src/evaluator.rs`) is the execution engine of our interpreter. It traverses the Abstract Syntax Tree (AST) and executes the program by evaluating expressions and executing statements. This approach is called **tree-walk interpretation**.

## Core Concepts

**Tree-walk interpretation** executes a program by recursively walking through the AST nodes and performing the operations they represent. This is different from:
- **Compilation**: Converting to machine code or bytecode first
- **Bytecode interpretation**: Converting to bytecode then executing

## Core Components

### Environment Structure
```rust
pub struct Environment {
    variables: HashMap<String, Value>,
}
```

**Purpose**: Stores variable bindings (variable names → their values).

**Design**: Uses Rust's `HashMap` for O(1) average case lookups.

**Lifetime**: In our simple interpreter, there's one global environment. More complex interpreters would have scoped environments.

#### Environment Methods

##### `new() -> Self`
**Purpose**: Creates an empty environment with no variables.

##### `get(&self, name: &str) -> Option<&Value>`
**Purpose**: Looks up a variable's value by name.
**Returns**: `Some(value)` if found, `None` if undefined.

##### `set(&mut self, name: String, value: Value)`
**Purpose**: Assigns a value to a variable (creates or updates).

### Evaluator Structure
```rust
pub struct Evaluator {
    env: Environment,
}
```

**Purpose**: Maintains the execution state, including the environment.

**Design**: Wraps an environment and provides evaluation methods.

## Key Functions

### `new() -> Self`
**Purpose**: Creates a new evaluator with an empty environment.

### `evaluate_program(&mut self, program: &Program) -> Result<Option<Value>, String>`
**Purpose**: Executes an entire program by evaluating each statement in sequence.

**Algorithm**:
1. Initialize `last_value` to `None`
2. For each statement in the program:
   - Evaluate the statement
   - If it produces a value, store it as `last_value`
3. Return the last computed value (for REPL display)

**Return Type**: 
- `Ok(Some(value))` - Program completed and produced a value
- `Ok(None)` - Program completed but didn't produce a value 
- `Err(message)` - Runtime error occurred

### `evaluate_statement(&mut self, stmt: &Stmt) -> Result<Option<Value>, String>`
**Purpose**: Executes a single statement.

**Algorithm**: Pattern match on statement type:
- **Assignment**: Evaluate the expression and store in environment
- **Expression**: Evaluate the expression and return its value

**Assignment Example**:
```rust
// x = 42
Stmt::Assignment { name: "x", value: Expr::Literal(42) }
// 1. Evaluate the expression: 42
// 2. Store in environment: env["x"] = 42
// 3. Return None (assignments don't produce values)
```

**Expression Statement Example**:
```rust
// 2 + 3
Stmt::Expression { expr: Expr::Binary(2, Add, 3) }
// 1. Evaluate the expression: 5
// 2. Return Some(5) (expressions produce values)
```

### `evaluate_expression(&self, expr: &Expr) -> Result<Value, String>`
**Purpose**: Evaluates an expression and returns its value.

**Algorithm**: Pattern match on expression type:

#### Literal Expressions
```rust
Expr::Literal { value, .. } => Ok(value.clone())
```
**Behavior**: Simply return the stored value.
**Example**: `42` → `Value::Integer(42)`

#### Identifier Expressions  
```rust
Expr::Identifier { name, .. } => {
    self.env.get(name)
        .cloned()
        .ok_or_else(|| format!("Undefined variable: {}", name))
}
```
**Behavior**: Look up variable in environment, error if undefined.
**Example**: `x` → looks up `env["x"]`, returns its value or error.

#### Binary Expressions
```rust
Expr::Binary { left, op, right, .. } => {
    let left_val = self.evaluate_expression(left)?;
    let right_val = self.evaluate_expression(right)?;
    self.apply_binary_op(&left_val, op, &right_val)
}
```
**Behavior**: 
1. Recursively evaluate left operand
2. Recursively evaluate right operand  
3. Apply the operator to both values

**Example**: `2 + 3`
1. Evaluate `2` → `Value::Integer(2)`
2. Evaluate `3` → `Value::Integer(3)`
3. Apply `Add` → `Value::Integer(5)`

### `apply_binary_op(&self, left: &Value, op: &BinaryOp, right: &Value) -> Result<Value, String>`
**Purpose**: Applies a binary operator to two values with proper type handling.

**Type Combinations Supported**:

#### Integer Operations
```rust
(Value::Integer(a), BinaryOp::Add, Value::Integer(b)) => Value::Integer(a + b)
(Value::Integer(a), BinaryOp::Subtract, Value::Integer(b)) => Value::Integer(a - b)
(Value::Integer(a), BinaryOp::Multiply, Value::Integer(b)) => Value::Integer(a * b)
(Value::Integer(a), BinaryOp::Divide, Value::Integer(b)) => Value::Integer(a / b)
```

#### Float Operations
```rust
(Value::Float(a), BinaryOp::Add, Value::Float(b)) => Value::Float(a + b)
// ... similar for subtract, multiply, divide
```

#### Mixed Integer/Float Operations
```rust
(Value::Integer(a), BinaryOp::Add, Value::Float(b)) => Value::Float(*a as f64 + b)
(Value::Float(a), BinaryOp::Add, Value::Integer(b)) => Value::Float(a + *b as f64)
// ... similar for other operators
```

#### String Operations
```rust
(Value::String(a), BinaryOp::Add, Value::String(b)) => Value::String(format!("{}{}", a, b))
```

#### Error Cases
- **Division by zero**: Returns error for both integer and float division
- **Invalid operations**: Returns error for unsupported type/operator combinations

**Design Decision**: Automatic type promotion from integers to floats in mixed operations.

## Value Display

```rust
impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Integer(i) => write!(f, "{}", i),
            Value::Float(fl) => write!(f, "{}", fl), 
            Value::String(s) => write!(f, "{}", s),
            Value::Boolean(b) => write!(f, "{}", b),
        }
    }
}
```

**Purpose**: Enables printing values in the REPL and for debugging.

**Design**: String values print without quotes (unlike debug formatting).

## Execution Examples

### Simple Expression
```rust
// Source: 2 + 3
// AST: Expr::Binary(Literal(2), Add, Literal(3))

1. evaluate_expression(Binary(...))
2. evaluate_expression(Literal(2)) → Value::Integer(2)
3. evaluate_expression(Literal(3)) → Value::Integer(3)  
4. apply_binary_op(Integer(2), Add, Integer(3)) → Value::Integer(5)
```

### Variable Assignment and Usage
```rust
// Source: 
// x = 10
// y = x + 5

1. evaluate_statement(Assignment("x", Literal(10)))
   - evaluate_expression(Literal(10)) → Value::Integer(10)
   - env.set("x", Value::Integer(10))
   
2. evaluate_statement(Assignment("y", Binary(Identifier("x"), Add, Literal(5))))
   - evaluate_expression(Binary(...))
   - evaluate_expression(Identifier("x")) → Value::Integer(10) [lookup]
   - evaluate_expression(Literal(5)) → Value::Integer(5)
   - apply_binary_op(Integer(10), Add, Integer(5)) → Value::Integer(15)
   - env.set("y", Value::Integer(15))
```

### Type Coercion
```rust
// Source: 5 + 2.5
1. evaluate_expression(Literal(5)) → Value::Integer(5)
2. evaluate_expression(Literal(2.5)) → Value::Float(2.5)
3. apply_binary_op(Integer(5), Add, Float(2.5))
   - Convert 5 to 5.0
   - Compute 5.0 + 2.5 = 7.5
   - Return Value::Float(7.5)
```

## Error Handling

The evaluator provides comprehensive error handling:

### Runtime Errors
- **Undefined variables**: Accessing variables that haven't been defined
- **Division by zero**: Both integer and float division by zero
- **Type errors**: Invalid operations like `"hello" * 5`

### Error Propagation
Uses Rust's `?` operator to propagate errors up the call stack:
```rust
let left_val = self.evaluate_expression(left)?; // Propagates evaluation errors
let right_val = self.evaluate_expression(right)?; // Propagates evaluation errors
self.apply_binary_op(&left_val, op, &right_val) // May return operation errors
```

## Design Decisions

### 1. **Tree-Walk Approach**
Chosen for simplicity and directness. Each AST node corresponds to immediate execution.

### 2. **Single Global Environment**
Simplified variable storage. Real interpreters would have lexical scoping with environment chains.

### 3. **Eager Evaluation**
All expressions are evaluated immediately when encountered (no lazy evaluation).

### 4. **Type Coercion**
Automatic promotion from integers to floats in mixed arithmetic operations.

### 5. **Value Cloning**
Uses `.clone()` liberally for simplicity, though a production interpreter might use references or copy-on-write.

### 6. **Error Strings**
Uses simple string error messages. A production system would use structured error types.

## Performance Characteristics

- **Variable lookup**: O(1) average case (HashMap)
- **Expression evaluation**: O(n) where n is the number of nodes in the expression tree
- **Memory usage**: Each value is stored independently (no sharing)

## Future Enhancements

The evaluator can be extended to support:
- **Function calls** with local environments
- **Control flow** (if/else, loops) with proper scoping
- **Built-in functions** (print, input, math functions)
- **Error recovery** and better error messages
- **Debugging support** (breakpoints, step execution)

This evaluator provides a solid foundation for a more sophisticated interpreter while demonstrating the core concepts clearly.