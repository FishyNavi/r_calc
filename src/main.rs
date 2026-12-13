use std::{collections::HashMap, fmt::Display};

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
    Function(String),
    Equal,
    Semicolon,
    Comma,
}
impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self) // :?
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
    FuncCall(String, Vec<Expr>),
}
impl Expr {
    fn eval(&self, vars: &VariableTable, func: &FunctionTable) -> Result<f64, String> {
        match self {
            Expr::Num(n) => Ok(*n),
            Expr::Var(v) => Ok(vars.get_var(v)?.0.eval(vars, func)?),
            Expr::Pow(l, r) => Ok(f64::powf(l.eval(vars, func)?, r.eval(vars, func)?)),
            Expr::Neg(e) => Ok(-e.eval(vars, func)?),
            Expr::Add(l, r) => Ok(l.eval(vars, func)? + r.eval(vars, func)?),
            Expr::Min(l, r) => Ok(l.eval(vars, func)? - r.eval(vars, func)?),
            Expr::Mul(l, r) => Ok(l.eval(vars, func)? * r.eval(vars, func)?),
            Expr::Div(l, r) => Ok(l.eval(vars, func)? / r.eval(vars, func)?),
            Expr::FuncCall(n, v) => Ok(func.get_func(n)?.eval(v, func)?),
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
            Expr::FuncCall(a, b) => Expr::FuncCall(a, b), // No simplifying for now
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
                        let mut stack = vec![c];
                        while let Some(&next) = expr.peek()
                            && ('a'..'z').contains(&next)
                        {
                            stack.push(next);
                            expr.next();
                        }
                        match (stack.len() > 1, expr.peek()) {
                            (true | false, Some('(')) => {
                                tokens.push(Token::Function(stack.into_iter().collect()));
                            }
                            (false, _) => {
                                tokens.push(Token::Variable(c));
                            }
                            (_, _) => tokens.push(Token::BadInput(c.to_string())),
                        }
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
                ',' => {
                    tokens.push(Token::Comma);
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
    functions: FunctionTable,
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
        if let Some(Token::Variable(n)) = self.peek().cloned()
            && self.tokens.get(self.pos + 1) == Some(&Token::Equal)
        {
            self.pos += 2;
            let value = self.parse_stat()?.collapse();
            self.variables.set_var(n, value.clone());
            return Ok(value);
        }

        if let Some(Token::Function(name)) = self.peek().cloned()
            && self.tokens.get(self.pos + 1) == Some(&Token::LParen)
        {
            self.pos += 2;

            let mut args = vec![];
            while let Some(t) = self.peek() {
                if t == &Token::RParen {
                    self.next();
                    break;
                }
                if t == &Token::Comma {
                    self.next();
                    continue;
                }
                args.push(self.parse_expr()?);
            }

            let valid_var_names = args.iter().all(|a| matches!(a, Expr::Var(_)));

            if let Some(t) = self.peek()
                && t == &Token::Equal
                && valid_var_names
            {
                self.next();
                let body = self.parse_expr()?.collapse();

                // aaaaaaa
                let variables: Vec<char> = args
                    .into_iter()
                    .map(|arg| match arg {
                        Expr::Var(v) => Ok(v),
                        _ => {
                            Err("Function definition parameters must be variable names".to_string())
                        }
                    })
                    .collect::<Result<_, _>>()?;

                let func = Function {
                    variables,
                    body: body.clone(),
                };
                self.functions.set_func(name, func, &self.variables)?;
                return Ok(body);
            }
            return Ok(Expr::FuncCall(name, args));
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

struct Function {
    variables: Vec<char>,
    body: Expr,
}
impl Function {
    fn eval(&self, arguments: &Vec<Expr>, func: &FunctionTable) -> Result<f64, String> {
        let mut vars = VariableTable(HashMap::new());
        if self.variables.len() != arguments.len() {
            return Err(format!(
                "Error while evaluating a function: Provided {} arguments, while the function expected {} ",
                arguments.len(),
                self.variables.len()
            ));
        }
        for (name, value) in self.variables.iter().zip(arguments.clone()) {
            vars.set_var(*name, value);
        }

        // I think i might change it to vector in future in case i would want for a function to have multiple outputs, but it's not essential for current moment
        let output = self.body.eval(&vars, func)?;

        Ok(output)
    }
}
struct FunctionTable(HashMap<String, Function>);
impl FunctionTable {
    fn set_func(
        &mut self,
        name: String,
        func: Function,
        vars: &VariableTable,
    ) -> Result<(), String> {
        if let Ok(c) = name.parse::<char>()
            && vars.get_var(&c).is_ok()
        {
            return Err(
                "Error while creating a function: A variable with such name already exists"
                    .to_string(),
            );
        }
        if let Some(f) = self.0.get_mut(&name) {
            f.body = func.body;
            f.variables = func.variables; // aaaaaaaaaa
        } else {
            self.0.insert(name, func);
        }
        Ok(())
    }
    fn get_func(&self, name: &String) -> Result<&Function, String> {
        if let Some(func) = self.0.get(name) {
            return Ok(func);
        } else {
            return Err(format!("No such function {}", name));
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
    let expr = "f(a,b) = a+b; (2+2*2)".to_string();

    let mut tokenizer = Tokenizer::new(expr.clone());
    let tokens = tokenizer.tokenize();
    println!("Expression: {}", expr);
    println!("Tokens: {:?}", tokens);
    let mut parser = Parser {
        tokens,
        pos: 0,
        variables: VariableTable(HashMap::new()),
        functions: FunctionTable(HashMap::new()),
    };
    let ast = parser.parse();
    println!("Tree: {:?}", ast);

    if let Ok(exprs) = ast {
        for expr in exprs {
            println!("Expr: {:?}", expr);
            let collapsed = expr.collapse();

            let r = collapsed.eval(&parser.variables, &parser.functions);
            if let Ok(result) = r {
                println!("={}", result)
            }
            println!("{:?}", &parser.functions.0.keys());
        }
    }
}
