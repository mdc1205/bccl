use crate::ast::*;
use crate::error::Error;
use std::collections::HashMap;

pub struct Environment {
    variables: HashMap<String, Value>,
}

impl Environment {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        self.variables.get(name)
    }

    pub fn set(&mut self, name: String, value: Value) {
        self.variables.insert(name, value);
    }
}

pub struct Evaluator {
    env: Environment,
}

impl Evaluator {
    pub fn new() -> Self {
        Self {
            env: Environment::new(),
        }
    }

    pub fn evaluate_program(&mut self, program: &Program) -> Result<Option<Value>, Error> {
        let mut last_value = None;

        for stmt in &program.statements {
            last_value = self.evaluate_statement(stmt)?;
        }

        Ok(last_value)
    }

    fn evaluate_statement(&mut self, stmt: &Stmt) -> Result<Option<Value>, Error> {
        match stmt {
            Stmt::Assignment { name, value, .. } => {
                let val = self.evaluate_expression(value)?;
                self.env.set(name.clone(), val);
                Ok(None)
            }
            Stmt::Expression { expr, .. } => {
                let val = self.evaluate_expression(expr)?;
                Ok(Some(val))
            }
        }
    }

    fn evaluate_expression(&self, expr: &Expr) -> Result<Value, Error> {
        match expr {
            Expr::Literal { value, .. } => Ok(value.clone()),
            Expr::Identifier { name, span } => {
                self.env.get(name)
                    .cloned()
                    .ok_or_else(|| Error::undefined_variable(name.clone(), span.clone()))
            }
            Expr::Binary { left, op, right, span } => {
                let left_val = self.evaluate_expression(left)?;
                let right_val = self.evaluate_expression(right)?;
                self.apply_binary_op(&left_val, op, &right_val, span)
            }
        }
    }

    fn apply_binary_op(&self, left: &Value, op: &BinaryOp, right: &Value, span: &crate::lexer::Span) -> Result<Value, Error> {
        match (left, op, right) {
            (Value::Integer(a), BinaryOp::Add, Value::Integer(b)) => {
                Ok(Value::Integer(a + b))
            }
            (Value::Integer(a), BinaryOp::Subtract, Value::Integer(b)) => {
                Ok(Value::Integer(a - b))
            }
            (Value::Integer(a), BinaryOp::Multiply, Value::Integer(b)) => {
                Ok(Value::Integer(a * b))
            }
            (Value::Integer(a), BinaryOp::Divide, Value::Integer(b)) => {
                if *b == 0 {
                    Err(Error::division_by_zero(span.clone()))
                } else {
                    Ok(Value::Integer(a / b))
                }
            }
            (Value::Float(a), BinaryOp::Add, Value::Float(b)) => {
                Ok(Value::Float(a + b))
            }
            (Value::Float(a), BinaryOp::Subtract, Value::Float(b)) => {
                Ok(Value::Float(a - b))
            }
            (Value::Float(a), BinaryOp::Multiply, Value::Float(b)) => {
                Ok(Value::Float(a * b))
            }
            (Value::Float(a), BinaryOp::Divide, Value::Float(b)) => {
                if *b == 0.0 {
                    Err(Error::division_by_zero(span.clone()))
                } else {
                    Ok(Value::Float(a / b))
                }
            }
            (Value::Integer(a), BinaryOp::Add, Value::Float(b)) => {
                Ok(Value::Float(*a as f64 + b))
            }
            (Value::Float(a), BinaryOp::Add, Value::Integer(b)) => {
                Ok(Value::Float(a + *b as f64))
            }
            (Value::Integer(a), BinaryOp::Subtract, Value::Float(b)) => {
                Ok(Value::Float(*a as f64 - b))
            }
            (Value::Float(a), BinaryOp::Subtract, Value::Integer(b)) => {
                Ok(Value::Float(a - *b as f64))
            }
            (Value::Integer(a), BinaryOp::Multiply, Value::Float(b)) => {
                Ok(Value::Float(*a as f64 * b))
            }
            (Value::Float(a), BinaryOp::Multiply, Value::Integer(b)) => {
                Ok(Value::Float(a * *b as f64))
            }
            (Value::Integer(a), BinaryOp::Divide, Value::Float(b)) => {
                if *b == 0.0 {
                    Err(Error::division_by_zero(span.clone()))
                } else {
                    Ok(Value::Float(*a as f64 / b))
                }
            }
            (Value::Float(a), BinaryOp::Divide, Value::Integer(b)) => {
                if *b == 0 {
                    Err(Error::division_by_zero(span.clone()))
                } else {
                    Ok(Value::Float(a / *b as f64))
                }
            }
            (Value::String(a), BinaryOp::Add, Value::String(b)) => {
                Ok(Value::String(format!("{}{}", a, b)))
            }
            _ => {
                let op_str = format!("{:?}", op);
                let left_type = match left {
                    Value::Integer(_) => "Integer",
                    Value::Float(_) => "Float", 
                    Value::String(_) => "String",
                    Value::Boolean(_) => "Boolean",
                };
                let right_type = match right {
                    Value::Integer(_) => "Integer",
                    Value::Float(_) => "Float",
                    Value::String(_) => "String", 
                    Value::Boolean(_) => "Boolean",
                };
                Err(Error::invalid_operation(op_str, left_type.to_string(), right_type.to_string(), span.clone()))
            }
        }
    }
}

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