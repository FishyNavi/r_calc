use std::{collections::HashMap, fmt::Display, ops::Deref};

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
}
impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}
#[derive(Debug)]
enum Expr {
    Num(f64),
    Neg(Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Min(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}
impl Expr {
    fn eval(&self) -> Result<f64, String> {
        match self {
            Expr::Num(n) => Ok(*n),
            Expr::Neg(e) => Ok(-e.eval()?),
            Expr::Add(l, r) => Ok(l.eval()? + r.eval()?),
            Expr::Min(l, r) => Ok(l.eval()? - r.eval()?),
            Expr::Mul(l, r) => Ok(l.eval()? * r.eval()?),
            Expr::Div(l, r) => Ok(l.eval()? / r.eval()?),
            Expr::Pow(l, r) => Ok(f64::powf(l.eval()?, r.eval()?)),
        }
    }
    fn collapse(self) -> Self {
        match self {
            Expr::Num(n) => Expr::Num(n),
            Expr::Neg(inner) => match inner.collapse() {
                Expr::Num(n) => Expr::Num(-n),
                Expr::Neg(n) => *n,              // Double negation
                opt => Expr::Neg(Box::new(opt)), // Can't collapse(for future)
            },
            Expr::Add(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(b)) => Expr::Num(a + b),
                (Expr::Num(_), e) | (e, Expr::Num(_)) => e,
                (l, r) => Expr::Add(Box::new(l), Box::new(r)),
            },
            Expr::Min(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(b)) => Expr::Num(a - b),
                (Expr::Num(_), e) | (e, Expr::Num(_)) => e,
                (l, r) => Expr::Min(Box::new(l), Box::new(r)),
            },
            Expr::Mul(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(b)) => Expr::Num(a * b),
                (Expr::Num(_), e) | (e, Expr::Num(_)) => e,
                (l, r) => Expr::Mul(Box::new(l), Box::new(r)),
            },
            Expr::Div(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(b)) => Expr::Num(a / b),
                (Expr::Num(_), e) | (e, Expr::Num(_)) => e,
                (l, r) => Expr::Div(Box::new(l), Box::new(r)),
            },
            Expr::Pow(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(b)) => Expr::Num(f64::powf(a, b)),
                (Expr::Num(_), e) | (e, Expr::Num(_)) => e,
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
                'a'..'z' => if let Some(&c) = expr.peek() {},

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
        let mut left = self.parse_fact()?;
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
pub fn main() {
    let mut tokenizer = Tokenizer::new("1+-1(1+1)".to_string());
    let tokens = tokenizer.tokenize();
    println!("Tokens: {:?}", tokens);
    let mut parser = Parser { tokens, pos: 0 };
    let ast = parser.parse_expr();
    println!("Tree: {:?}", ast);

    if let Ok(expr) = ast {
        let collapsed = expr.collapse();
        println!("Collapsed: {:?}", collapsed);
        let r = collapsed.eval();
        if let Ok(result) = r {
            println!("={}", result)
        }
    }
}
struct Variable(f64);
struct VariableTable(HashMap<String, Variable>);
impl VariableTable {
    fn set_var(&mut self, name: String, value: f64) {
        if let Some(var) = self.0.get_mut(&name) {
            var.0 = value;
        } else {
            self.0.insert(name, Variable(value));
        }
    }
    fn get_var(&self, name: &String) -> Result<&Variable, String> {
        if let Some(var) = self.0.get(name) {
            return Ok(var);
        } else {
            return Err("No such variable".to_string());
        }
    }
}
