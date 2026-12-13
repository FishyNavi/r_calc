use std::{
    collections::HashMap,
    fmt::{Display, format},
};

use crate::Expr::{Neg, Num};

#[derive(Debug, PartialEq, Clone)]
enum Token {
    Number(f64),
    BadInput(String),
    Plus,
    Minus,
    Multiply,
    Divide,
    Pow,
    LParen,
    RParen,
    Variable(char),
    Equal,
    Semicolon,
}
impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}
#[derive(Debug, Clone)]
enum Expr {
    Num(f64),
    Var(char),
    Neg(Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Min(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}
impl Expr {
    fn eval(&self, vars: &VariableTable) -> Result<f64, String> {
        match self {
            Expr::Num(n) => Ok(*n),
            Expr::Var(v) => Ok(vars.get_var(v)?.0.eval(vars)?),
            Expr::Neg(e) => Ok(-e.eval(vars)?),
            Expr::Add(l, r) => Ok(l.eval(vars)? + r.eval(vars)?),
            Expr::Min(l, r) => Ok(l.eval(vars)? - r.eval(vars)?),
            Expr::Mul(l, r) => Ok(l.eval(vars)? * r.eval(vars)?),
            Expr::Div(l, r) => Ok(l.eval(vars)? / r.eval(vars)?),
            Expr::Pow(l, r) => Ok(f64::powf(l.eval(vars)?, r.eval(vars)?)),
        }
    }
    fn collapse(self) -> Self {
        match self {
            Expr::Num(n) => Expr::Num(n),
            Expr::Var(val) => Expr::Var(val), // No collapse
            Expr::Neg(inner) => match inner.collapse() {
                Expr::Num(n) => Expr::Num(-n),
                Expr::Neg(n) => *n,              // Double negation
                opt => Expr::Neg(Box::new(opt)), // Can't collapse(for future)
            },
            Expr::Add(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(b)) => Expr::Num(a + b),
                (Expr::Num(0.0), e) | (e, Expr::Num(0.0)) => e,
                (l, r) => Expr::Add(Box::new(l), Box::new(r)),
            },
            Expr::Min(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(b)) => Expr::Num(a - b),
                (Expr::Num(0.0), e) => Neg(Box::new(e)),
                (e, Expr::Num(0.0)) => e,
                (l, r) => Expr::Min(Box::new(l), Box::new(r)),
            },
            Expr::Mul(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(b)) => Expr::Num(a * b),
                (Expr::Num(0.0), _) | (_, Expr::Num(0.0)) => Num(0.0),
                (l, r) => Expr::Mul(Box::new(l), Box::new(r)),
            },

            // In this place, math was broken
            Expr::Div(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(b)) => Expr::Num(a / b),
                (Expr::Num(0.0), _) => Expr::Num(0.0),
                (l, r) => Expr::Div(Box::new(l), Box::new(r)),
            },
            Expr::Pow(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(b)) => Expr::Num(f64::powf(a, b)),
                (Expr::Num(0.0), _) => Expr::Num(0.0),
                (_, Expr::Num(0.0)) => Expr::Num(1.0),
                (l, r) => Expr::Pow(Box::new(l), Box::new(r)),
            },
        }
    }
}

struct Tokenizer(String);
impl Tokenizer {
    fn new(exp: String) -> Self {
        Self(exp)
    }
    fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens: Vec<Token> = Vec::new();
        let mut expr = self.0.chars().peekable();

        while let Some(&c) = expr.peek() {
            match c {
                ' ' => {
                    expr.next();
                }
                '+' => {
                    tokens.push(Token::Plus);
                    expr.next();
                }
                '-' => {
                    tokens.push(Token::Minus);
                    expr.next();
                }
                '*' => {
                    tokens.push(Token::Multiply);
                    expr.next();
                }
                '/' => {
                    tokens.push(Token::Divide);
                    expr.next();
                }
                '(' => {
                    if let Some(prev) = tokens.last() {
                        if matches!(prev, Token::Number(_) | Token::RParen) {
                            tokens.push(Token::Multiply);
                        }
                    }
                    tokens.push(Token::LParen);
                    expr.next();
                }
                ')' => {
                    tokens.push(Token::RParen);
                    expr.next();
                }
                '^' => {
                    tokens.push(Token::Pow);
                    expr.next();
                }
                '0'..='9' => {
                    let mut stack = String::new();

                    while let Some(&d) = expr.peek() {
                        if d.is_ascii_digit() {
                            stack.push(d);
                            expr.next();
                        } else {
                            break;
                        }
                    }
                    let num = stack.parse::<f64>();
                    if let Some(num) = num.ok() {
                        tokens.push(Token::Number(num));
                    } else {
                        tokens.push(Token::BadInput(stack));
                    }
                }
                'a'..'z' => {
                    if let Some(&c) = expr.peek() {
                        expr.next();
                        if let Some(&next) = expr.peek() {
                            if ('a'..'z').contains(&next) {
                                continue;
                            }
                        }
                        tokens.push(Token::Variable(c));
                    }
                }
                '=' => {
                    tokens.push(Token::Equal);
                    expr.next();
                }
                ';' => {
                    tokens.push(Token::Semicolon);
                    expr.next();
                }

                _ => {
                    tokens.push(Token::BadInput(c.to_string()));
                    expr.next();
                }
            }
        }

        tokens
    }
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    variables: VariableTable,
}
impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }
    fn next(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        t
    }

    // The one to rule them all
    fn parse(&mut self) -> Result<Vec<Expr>, String> {
        let mut out = vec![self.parse_stat()?];
        while self.peek() == Some(&Token::Semicolon) {
            self.next();
            if self.peek().is_none() {
                break;
            }
            out.push(self.parse_stat()?);
        }

        if self.peek().is_some() {
            return Err(format!(
                "Unexpected end at position [{}](Did you forget to add ';')",
                self.pos
            ));
        }

        Ok(out)
    }

    // Holy 5 layers of nesting(this one is for variables)
    fn parse_stat(&mut self) -> Result<Expr, String> {
        if let Some(Token::Variable(n)) = self.peek().cloned() {
            if self.tokens.get(self.pos + 1) == Some(&Token::Equal) {
                self.next();
                self.next();
                let value = self.parse_stat()?.collapse();
                self.variables.set_var(n, value.clone());
                return Ok(value);
            }
        }
        self.parse_expr()
    }

    // Addition and subtraction
    fn parse_expr(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_term()?;
        while let Some(op) = self.peek() {
            match op {
                Token::Plus => {
                    self.next();
                    let right = self.parse_term()?;
                    left = Expr::Add(Box::new(left), Box::new(right));
                }
                Token::Minus => {
                    self.next();
                    let right = self.parse_term()?;
                    left = Expr::Min(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    // Multiplication and division
    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_power()?; // ....
        while let Some(op) = self.peek() {
            match op {
                Token::Multiply => {
                    self.next();
                    let right = self.parse_power()?;
                    left = Expr::Mul(Box::new(left), Box::new(right))
                }
                Token::Divide => {
                    self.next();
                    let right = self.parse_power()?;
                    left = Expr::Div(Box::new(left), Box::new(right))
                }

                _ => break,
            }
        }
        Ok(left)
    }

    // Powers
    fn parse_power(&mut self) -> Result<Expr, String> {
        let base = self.parse_fact()?;
        if let Some(Token::Pow) = self.peek() {
            self.next();
            let exp = self.parse_power()?; // Get exponent
            return Ok(Expr::Pow(Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    // Factors
    fn parse_fact(&mut self) -> Result<Expr, String> {
        match self.next() {
            Some(Token::Variable(n)) => Ok(Expr::Var(n)), // Box::new(self.variables.get_var(&n)?.0.clone()
            Some(Token::Number(n)) => Ok(Expr::Num(n)),
            Some(Token::Minus) => {
                let inner = self.parse_fact()?;
                Ok(Expr::Neg(Box::new(inner)))
            }
            Some(Token::Plus) => self.parse_fact(), // Skip
            Some(Token::LParen) => {
                let expr = self.parse_expr()?;
                match self.next() {
                    Some(Token::RParen) => Ok(expr),
                    _ => Err("Expected ')'".to_string()),
                }
            }
            Some(Token::BadInput(input)) => Err(format!(
                "Unexpected input {} at position [{}]",
                input, self.pos
            )),
            Some(tok) => Err(format!(
                "Unexpected token {} at position [{}]",
                tok, self.pos
            )),
            None => Err("Unexpected end".to_string()),
        }
    }
}

struct Variable(Expr);
struct VariableTable(HashMap<char, Variable>);
impl VariableTable {
    fn set_var(&mut self, name: char, value: Expr) {
        if let Some(var) = self.0.get_mut(&name) {
            var.0 = value;
        } else {
            self.0.insert(name, Variable(value));
        }
    }
    fn get_var(&self, name: &char) -> Result<&Variable, String> {
        if let Some(var) = self.0.get(name) {
            return Ok(var);
        } else {
            return Err(format!("No such variable {}", name));
        }
    }
}

pub fn main() {
    let expr = "x=y=5; y=1; x + y + (2+2*2)".to_string();

    let mut tokenizer = Tokenizer::new(expr.clone());
    let tokens = tokenizer.tokenize();
    println!("Expression: {}", expr);
    println!("Tokens: {:?}", tokens);
    let mut parser = Parser {
        tokens,
        pos: 0,
        variables: VariableTable(HashMap::new()),
    };
    let ast = parser.parse();
    println!("Tree: {:?}", ast);

    if let Ok(exprs) = ast {
        for expr in exprs {
            println!("Expr: {:?}", expr);
            let collapsed = expr.collapse();

            let r = collapsed.eval(&parser.variables);
            if let Ok(result) = r {
                println!("={}", result)
            }
        }
    }
}
