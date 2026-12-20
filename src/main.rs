use std::{collections::HashMap, env, fmt::Display, fs, time::Instant};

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
    Differential(char),
    Function(String),
    Equal,
    Semicolon,
    Comma,
    EqEq,
    NotEq,
    Lt,
    Gt,
    Le,
    Ge,
    And,
    Or,
    Not,
    Mode(Modes),
    GraphConf(usize, usize, usize), // w, h, labels
}

impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self) // :?
    }
}
#[derive(Debug, Clone)]
enum CmpOp {
    EqEq,
    NotEq,
    Lt,
    Gt,
    Le,
    Ge,
}
impl Display for CmpOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CmpOp::EqEq => write!(f, "=="),
            CmpOp::NotEq => write!(f, "!="),
            CmpOp::Lt => write!(f, "<"),
            CmpOp::Gt => write!(f, ">"),
            CmpOp::Le => write!(f, "<="),
            CmpOp::Ge => write!(f, ">="),
        }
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
    Stat(char, Box<Expr>, Box<Expr>, Box<Expr>, Box<Expr>), // variable, body, start, end, step
    NoOp,
    Assign(char, Box<Expr>),

    Cmp(CmpOp, Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
}

impl Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Num(x) => write!(f, "{}", x),
            Expr::Var(x) => write!(f, "{}", x),
            Expr::Neg(x) => match **x {
                Expr::Num(_) | Expr::Var(_) => write!(f, "-{}", x),
                _ => write!(f, "-({})", x),
            },
            Expr::Pow(l, r) => write!(f, "({} ^ {})", l, r),
            Expr::Add(l, r) => write!(f, "({} + {})", l, r),
            Expr::Min(l, r) => write!(f, "({} - {})", l, r),
            Expr::Mul(l, r) => write!(f, "({} * {})", l, r),
            Expr::Div(l, r) => write!(f, "({} / {})", l, r),
            Expr::Cmp(op, l, r) => write!(f, "({} {} {})", l, op, r),
            Expr::And(l, r) => write!(f, "({} & {})", l, r),
            Expr::Or(l, r) => write!(f, "({} | {})", l, r),
            Expr::Not(x) => write!(f, "!({})", x),
            Expr::FuncCall(name, args) => {
                let args_str: Vec<String> = args.iter().map(|a| a.to_string()).collect();
                write!(f, "{}({})", name, args_str.join(", "))
            }
            Expr::Assign(name, val) => write!(f, "{} = {}", name, val),
            Expr::Stat(a, b, c, d, e) => write!(f, "{} d{} {}, {}, {}", b, a, c, d, e), // f(x) dx 0, 10, 1;
            Expr::NoOp => Ok(()),
        }
    }
}

const BUILTINS: [&str; 3] = ["if", "floor", "mod"];

fn truth(x: bool) -> f64 {
    if x { 1.0 } else { 0.0 } // Logical 1 and 0
}

fn fold(
    a: f64,
    b: f64,
    op: fn(f64, f64) -> Result<f64, String>,
    rebuild: fn(Box<Expr>, Box<Expr>) -> Expr,
) -> Expr {
    match op(a, b) {
        Ok(v) => Expr::Num(v),
        Err(_) => rebuild(Box::new(Expr::Num(a)), Box::new(Expr::Num(b))),
    }
}

fn check(x: f64) -> Result<f64, String> {
    if x.is_nan() {
        Err("Result is not a number".to_string())
    } else if x.is_infinite() {
        Err("Result is infinite".to_string())
    } else {
        Ok(x)
    }
}
fn div(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err("Division by zero".to_string());
    }
    check(a / b)
}
fn pow(a: f64, b: f64) -> Result<f64, String> {
    if a == 0.0 && b < 0.0 {
        return Err("Zero to negative power".to_string());
    }
    if a < 0.0 && b.fract() != 0.0 {
        return Err("Negative base with fractional exponent".to_string());
    }
    check(a.powf(b))
}

impl Expr {
    fn eval(
        &self,
        vars: &VariableTable,
        func: &FunctionTable,
        depth: usize,
        trace: &mut Vec<String>,
    ) -> Result<f64, String> {
        let depth = depth + 1;
        if depth >= 1000 {
            return Err("Max recursion depth reached".to_string());
        }
        let mut evl = |expr: &Expr| -> Result<f64, String> { expr.eval(vars, func, depth, trace) };
        match self {
            Expr::Num(n) => Ok(*n),
            Expr::Var(v) => vars.get_var(v)?.0.eval(vars, func, depth, trace),
            Expr::Pow(l, r) => pow(evl(l)?, evl(r)?),
            Expr::Neg(e) => check(-evl(e)?),
            Expr::Add(l, r) => check(evl(l)? + evl(r)?),
            Expr::Min(l, r) => check(evl(l)? - evl(r)?),
            Expr::Mul(l, r) => check(evl(l)? * evl(r)?),
            Expr::Div(l, r) => div(evl(l)?, evl(r)?),

            Expr::Cmp(op, l, r) => {
                let (a, c) = (evl(l)?, evl(r)?);
                Ok(truth(match op {
                    CmpOp::EqEq => a == c,
                    CmpOp::NotEq => a != c,
                    CmpOp::Lt => a < c,
                    CmpOp::Gt => a > c,
                    CmpOp::Le => a <= c,
                    CmpOp::Ge => a >= c,
                }))
            }
            Expr::And(l, r) => Ok(truth(evl(l)? != 0.0 && evl(r)? != 0.0)),
            Expr::Or(l, r) => Ok(truth(evl(l)? != 0.0 || evl(r)? != 0.0)),
            Expr::Not(e) => Ok(truth(evl(e)? == 0.0)),

            Expr::FuncCall(n, v) => match (n.as_str(), v.as_slice()) {
                ("if", [c, t, e]) => {
                    if evl(c)? != 0.0 {
                        evl(t)
                    } else {
                        evl(e)
                    }
                }
                ("floor", [x]) => Ok(evl(x)?.floor()),
                ("mod", [x, y]) => {
                    let (x, y) = (evl(x)?, evl(y)?);
                    if y == 0.0 {
                        Err("Modulo by zero".to_string())
                    } else {
                        Ok(x.rem_euclid(y))
                    }
                }
                (name, _) if BUILTINS.contains(&name) => {
                    Err(format!("Wrong number of arguments for {}", name))
                }
                _ => func.get_func(n)?.eval(v, func, vars, depth, trace),
            },

            Expr::Stat(..) => Err("Statistics are only allowed at statement level".to_string()),
            Expr::Assign(..) => Err("Assignment is only allowed at statement level".to_string()),
            Expr::NoOp => Err("Nothing to evaluate".to_string()),
        }
    }
    fn collapse(self) -> Self {
        match self {
            Expr::Num(n) => Expr::Num(n),
            Expr::Var(v) => Expr::Var(v),
            Expr::Neg(inner) => match inner.collapse() {
                Expr::Num(n) => Expr::Num(-n),
                Expr::Neg(n) => *n,
                e => Expr::Neg(Box::new(e)),
            },

            Expr::Add(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(c)) => fold(a, c, |x, y| check(x + y), Expr::Add),
                (Expr::Num(z), e) | (e, Expr::Num(z)) if z == 0.0 => e,
                (l, r) => Expr::Add(Box::new(l), Box::new(r)),
            },
            Expr::Min(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(c)) => fold(a, c, |x, y| check(x - y), Expr::Min),
                (Expr::Num(z), e) if z == 0.0 => Expr::Neg(Box::new(e)),
                (e, Expr::Num(z)) if z == 0.0 => e,
                (l, r) => Expr::Min(Box::new(l), Box::new(r)),
            },
            Expr::Mul(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(c)) => fold(a, c, |x, y| check(x * y), Expr::Mul),
                (Expr::Num(o), e) | (e, Expr::Num(o)) if o == 1.0 => e,
                (l, r) => Expr::Mul(Box::new(l), Box::new(r)),
            },
            Expr::Div(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(c)) => fold(a, c, div, Expr::Div),
                (e, Expr::Num(o)) if o == 1.0 => e,
                (l, r) => Expr::Div(Box::new(l), Box::new(r)),
            },
            Expr::Pow(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(c)) => fold(a, c, pow, Expr::Pow),
                (e, Expr::Num(o)) if o == 1.0 => e,
                (l, r) => Expr::Pow(Box::new(l), Box::new(r)),
            },

            Expr::Not(e) => match e.collapse() {
                Expr::Num(n) => Expr::Num(truth(n == 0.0)),
                e => Expr::Not(Box::new(e)), // no !!x => x
            },
            Expr::And(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(c)) => Expr::Num(truth(a != 0.0 && c != 0.0)),
                (Expr::Num(z), _) if z == 0.0 => Expr::Num(0.0), // left is false, right never runs
                (l, r) => Expr::And(Box::new(l), Box::new(r)),
            },
            Expr::Or(l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(c)) => Expr::Num(truth(a != 0.0 || c != 0.0)),
                (Expr::Num(z), _) if z != 0.0 => Expr::Num(1.0), // left is true, right never runs
                (l, r) => Expr::Or(Box::new(l), Box::new(r)),
            },
            Expr::Cmp(op, l, r) => match (l.collapse(), r.collapse()) {
                (Expr::Num(a), Expr::Num(c)) => Expr::Num(truth(match op {
                    CmpOp::EqEq => a == c,
                    CmpOp::NotEq => a != c,
                    CmpOp::Lt => a < c,
                    CmpOp::Gt => a > c,
                    CmpOp::Le => a <= c,
                    CmpOp::Ge => a >= c,
                })),
                (l, r) => Expr::Cmp(op, Box::new(l), Box::new(r)),
            },

            Expr::FuncCall(n, args) => {
                let args: Vec<Expr> = args.into_iter().map(Expr::collapse).collect();
                if n == "if" {
                    if let [Expr::Num(c), t, e] = args.as_slice() {
                        return if *c != 0.0 { t.clone() } else { e.clone() };
                    }
                }
                Expr::FuncCall(n, args)
            }
            Expr::Stat(a, b, c, d, e) => Expr::Stat(
                a,
                Box::new(b.collapse()),
                Box::new(c.collapse()),
                Box::new(d.collapse()),
                Box::new(e.collapse()),
            ),

            Expr::Assign(n, e) => Expr::Assign(n, Box::new(e.collapse())),
            Expr::NoOp => Expr::NoOp,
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
            if c.is_whitespace() {
                expr.next();
                continue;
            }
            match c {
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
                        if d.is_ascii_digit() || d == '.' {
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
                'a'..='z' => {
                    if let Some(&c) = expr.peek() {
                        expr.next();
                        let mut stack = vec![c];
                        while let Some(&next) = expr.peek()
                            && ('a'..='z').contains(&next)
                        {
                            stack.push(next);
                            expr.next();
                        }
                        let name: String = stack.iter().collect();

                        // If it's defining mode then we can try to handle it before everything else
                        if name.eq_ignore_ascii_case("mode") {
                            while expr.peek() == Some(&':') {
                                expr.next();
                            }
                            let mut arg = String::new();
                            while let Some(&next) = expr.peek()
                                && (next.is_ascii_lowercase() // If it works it works(until it doesnt)
                                    || next.is_ascii_digit()
                                    || next == ':')
                            {
                                arg.push(next);
                                expr.next();
                            }
                            let arg = arg.to_lowercase();
                            let parts: Vec<&str> = arg.split(':').collect();
                            let (base, conf) = match parts.as_slice() {
                                [a, b, w, h, l] => match (
                                    w.parse::<usize>(),
                                    h.parse::<usize>(),
                                    l.parse::<usize>(),
                                ) {
                                    (Ok(w), Ok(h), Ok(l)) => (format!("{a}:{b}"), Some((w, h, l))),
                                    _ => (arg.clone(), None),
                                },
                                _ => (arg.clone(), None),
                            };
                            match (base.as_str(), expr.peek()) {
                                ("full", Some(';')) => {
                                    expr.next();
                                    tokens.push(Token::Mode(Modes::Full));
                                }
                                ("math", Some(';')) => {
                                    expr.next();
                                    tokens.push(Token::Mode(Modes::Math));
                                }
                                ("logic", Some(';')) => {
                                    expr.next();
                                    tokens.push(Token::Mode(Modes::Logic));
                                }
                                ("stat:table", Some(';')) => {
                                    expr.next();
                                    tokens.push(Token::Mode(Modes::Stat(false)));
                                }
                                ("stat:graph", Some(';')) => {
                                    expr.next();
                                    tokens.push(Token::Mode(Modes::Stat(true)));
                                    if let Some((w, h, l)) = conf {
                                        tokens.push(Token::GraphConf(w, h, l));
                                    }
                                }
                                _ => tokens.push(Token::BadInput(format!("mode {arg}"))),
                            }
                            continue;
                        }
                        match (stack.len() > 1, expr.peek()) {
                            (_, Some('(')) => tokens.push(Token::Function(name)),
                            (true, _) if stack.len() == 2 && stack[0] == 'd' => {
                                // d*
                                tokens.push(Token::Differential(stack[1]))
                            }
                            (false, _) => tokens.push(Token::Variable(c)),
                            _ => tokens.push(Token::BadInput(name)),
                        }
                    }
                }

                '=' => {
                    expr.next();
                    if expr.peek() == Some(&'=') {
                        expr.next();
                        tokens.push(Token::EqEq);
                    } else {
                        tokens.push(Token::Equal);
                    }
                }
                ';' => {
                    tokens.push(Token::Semicolon);
                    expr.next();
                }
                ',' => {
                    tokens.push(Token::Comma);
                    expr.next();
                }

                '!' => {
                    expr.next();
                    if expr.peek() == Some(&'=') {
                        expr.next();
                        tokens.push(Token::NotEq);
                    } else {
                        tokens.push(Token::Not);
                    }
                }
                '<' => {
                    expr.next();
                    if expr.peek() == Some(&'=') {
                        expr.next();
                        tokens.push(Token::Le);
                    } else {
                        tokens.push(Token::Lt);
                    }
                }
                '>' => {
                    expr.next();
                    if expr.peek() == Some(&'=') {
                        expr.next();
                        tokens.push(Token::Ge);
                    } else {
                        tokens.push(Token::Gt);
                    }
                }
                '&' => {
                    tokens.push(Token::And);
                    expr.next();
                }
                '|' => {
                    tokens.push(Token::Or);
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
    mode: Modes,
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
    fn is_logic(t: &Token) -> bool {
        matches!(
            t,
            Token::And
                | Token::Or
                | Token::Not
                | Token::EqEq
                | Token::NotEq
                | Token::Lt
                | Token::Gt
                | Token::Le
                | Token::Ge
        )
    }
    fn mode_error(&self, t: &Token) -> String {
        format!("{} is not allowed in mode {:?}", t, self.mode)
    }
    fn forbid_math_in_logic(&self, t: &Token) -> Result<(), String> {
        if self.mode == Modes::Logic {
            Err(self.mode_error(t))
        } else {
            Ok(())
        }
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

            return Ok(Expr::Assign(n, Box::new(value)));
        }

        if let Some(Token::Function(name)) = self.peek().cloned()
            && self.tokens.get(self.pos + 1) == Some(&Token::LParen)
        {
            let pos = self.pos;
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
                args.push(self.decide_what_parse_function_to_call_and_call_it()?);
            }

            let valid_var_names = args.iter().all(|a| matches!(a, Expr::Var(_)));

            if let Some(t) = self.peek()
                && t == &Token::Equal
                && valid_var_names
            {
                self.next();
                let body = self
                    .decide_what_parse_function_to_call_and_call_it()?
                    .collapse();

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
                self.functions.set_func(name, func)?;
                return Ok(Expr::NoOp);
            }

            // Rewind back if it's not a definition
            self.pos = pos;
        }

        let body = self.decide_what_parse_function_to_call_and_call_it()?;

        if self.mode == Modes::Stat(true | false)
            && let Some(Token::Differential(v)) = self.peek().cloned()
        {
            self.next();
            let mut bounds = Vec::new();
            for i in 0..3 {
                if i > 0 && self.next() != Some(Token::Comma) {
                    return Err(
                        "Wrong arguments. Expected 'start, end, step' after the differential"
                            .to_string(),
                    );
                }
                bounds.push(self.decide_what_parse_function_to_call_and_call_it());
            }
            let mut iter = bounds.into_iter();
            let (a, b, c) = (
                iter.next().unwrap()?,
                iter.next().unwrap()?,
                iter.next().unwrap()?,
            );
            return Ok(Expr::Stat(
                v,
                Box::new(body),
                Box::new(a),
                Box::new(b),
                Box::new(c),
            ));
        }
        Ok(body)
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_and()?;
        while self.peek() == Some(&Token::Or) {
            self.next();
            left = Expr::Or(Box::new(left), Box::new(self.parse_and()?))
        }
        Ok(left)
    }
    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_not()?;
        while self.peek() == Some(&Token::And) {
            self.next();
            left = Expr::And(Box::new(left), Box::new(self.parse_not()?))
        }
        Ok(left)
    }
    fn parse_not(&mut self) -> Result<Expr, String> {
        if self.peek() == Some(&Token::Not) {
            self.next();
            return Ok(Expr::Not(Box::new(self.parse_not()?)));
        }
        self.parse_cmp()
    }
    fn parse_cmp(&mut self) -> Result<Expr, String> {
        let left = self.parse_expr()?;
        let op = match self.peek() {
            Some(Token::EqEq) => CmpOp::EqEq,
            Some(Token::NotEq) => CmpOp::NotEq,
            Some(Token::Lt) => CmpOp::Lt,
            Some(Token::Gt) => CmpOp::Gt,
            Some(Token::Le) => CmpOp::Le,
            Some(Token::Ge) => CmpOp::Ge,
            _ => return Ok(left),
        };
        self.next();
        let right = self.parse_expr()?;
        // Return a cmp expression if there's an op
        Ok(Expr::Cmp(op, Box::new(left), Box::new(right)))
    }

    // Addition and subtraction
    fn parse_expr(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_term()?;
        while let Some(op) = self.peek() {
            match op {
                Token::Plus => {
                    self.forbid_math_in_logic(op)?;
                    self.next();
                    let right = self.parse_term()?;
                    left = Expr::Add(Box::new(left), Box::new(right));
                }
                Token::Minus => {
                    self.forbid_math_in_logic(op)?;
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
                    self.forbid_math_in_logic(op)?;
                    self.next();
                    let right = self.parse_power()?;
                    left = Expr::Mul(Box::new(left), Box::new(right))
                }
                Token::Divide => {
                    self.forbid_math_in_logic(op)?;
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
        if let Some(Token::Minus) = self.peek() {
            self.forbid_math_in_logic(&Token::Minus)?;
            self.next();
            return Ok(Expr::Neg(Box::new(self.parse_power()?)));
        }

        let base = self.parse_fact()?;
        if let Some(Token::Pow) = self.peek() {
            self.forbid_math_in_logic(&Token::Pow)?;
            self.next();
            let exp = self.parse_power()?; // Get exponent
            return Ok(Expr::Pow(Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    fn decide_what_parse_function_to_call_and_call_it(&mut self) -> Result<Expr, String> {
        match self.mode {
            Modes::Full | Modes::Logic => self.parse_or(),
            Modes::Math | Modes::Stat(_) => {
                let e = self.parse_expr()?;
                // It stopped at logic stuff
                if let Some(t) = self.peek() {
                    if Self::is_logic(t) {
                        return Err(self.mode_error(&t.clone()));
                    }
                }
                Ok(e)
            }
        }
    }

    // Factors
    fn parse_fact(&mut self) -> Result<Expr, String> {
        match self.next() {
            Some(Token::Variable(n)) => Ok(Expr::Var(n)), // Box::new(self.variables.get_var(&n)?.0.clone()
            Some(Token::Function(name)) => {
                if self.next() != Some(Token::LParen) {
                    return Err(format!("Expected '(' after function {}", name));
                }
                let mut args = Vec::new();
                while let Some(t) = self.peek() {
                    if t == &Token::RParen {
                        self.next();
                        break;
                    }
                    if t == &Token::Comma {
                        self.next();
                        continue;
                    }
                    args.push(self.decide_what_parse_function_to_call_and_call_it()?);
                }
                Ok(Expr::FuncCall(name, args))
            }
            Some(Token::Number(n)) => Ok(Expr::Num(n)),
            Some(Token::Not) if !matches!(self.mode, Modes::Full | Modes::Logic) => {
                Err(self.mode_error(&Token::Not))
            }
            Some(Token::Plus) => {
                self.forbid_math_in_logic(&Token::Plus)?;
                self.parse_fact()
            } // Skip
            Some(Token::LParen) => {
                let expr = self.decide_what_parse_function_to_call_and_call_it()?;
                match self.next() {
                    Some(Token::RParen) => Ok(expr),
                    Some(Token::BadInput(a)) => Err(format!("Expected ')', but got {}", a)),
                    _ => Err("An error accured".to_string()),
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
    fn eval(
        &self,
        arguments: &Vec<Expr>,
        func: &FunctionTable,
        global_vars: &VariableTable,
        depth: usize,
        trace: &mut Vec<String>,
    ) -> Result<f64, String> {
        let mut vars = global_vars.clone();
        if self.variables.len() != arguments.len() {
            return Err(format!(
                "Error while evaluating a function: Provided {} arguments, while the function expected {} ",
                arguments.len(),
                self.variables.len()
            ));
        }

        for (name, value) in self.variables.iter().zip(arguments) {
            let val = value.eval(global_vars, func, depth, trace)?;
            vars.set_var(*name, Expr::Num(val));
        }

        // I think i might change it to vector in future in case i would want for a function to have multiple outputs, but it's not essential for current moment
        let output = self.body.eval(&vars, func, depth, trace)?;

        trace.push(format!(
            "Function {} {:?} {}",
            self.body,
            self.variables,
            normalize(output)
        ));

        Ok(output)
    }
}

struct FunctionTable(HashMap<String, Function>);
impl FunctionTable {
    fn set_func(&mut self, name: String, func: Function) -> Result<(), String> {
        if BUILTINS.contains(&name.as_str()) {
            return Err("A builtin with such name already exists".to_string());
        }
        self.0.insert(name, func);
        Ok(())
    }
    // Good. It's not really like it was needed
    fn get_func(&self, name: &String) -> Result<&Function, String> {
        if let Some(func) = self.0.get(name) {
            return Ok(func);
        } else {
            return Err(format!("No such function {}", name));
        }
    }
}
#[derive(Clone)]
struct Variable(Expr);
#[derive(Clone)]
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

fn highlight(src: &str) -> String {
    const RESET: &str = "\x1b[0m";
    const YELLOW: &str = "\x1b[33m"; // numbers
    const GREEN: &str = "\x1b[32m"; // variables
    const CYAN: &str = "\x1b[36m"; // function names
    const MAGENTA: &str = "\x1b[35m"; // operators
    const GRAY: &str = "\x1b[90m"; // punctuation
    const RED: &str = "\x1b[31m"; // bad input

    let chars: Vec<char> = src.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let mut prev: Option<char> = None;

    let paint = |out: &mut String, color: &str, text: &str| {
        out.push_str(color);
        out.push_str(text);
        out.push_str(RESET);
    };

    while i < chars.len() {
        let c = chars[i];

        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() {
            if prev == Some('x') || prev == Some('d') {
                out.push(' ');
            }
            let s = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            paint(&mut out, YELLOW, &chars[s..i].iter().collect::<String>());
            prev = Some('x');
        } else if c.is_ascii_lowercase() {
            if prev == Some('x') || prev == Some(')') {
                out.push(' ');
            }
            let s = i;
            while i < chars.len()
                && (chars[i].is_ascii_lowercase()
                    || chars[i] == ':'
                    || (chars[i].is_ascii_digit() && chars[s..i].contains(&':')))
            {
                i += 1;
            }

            let slice = &chars[s..i].iter().collect::<String>();
            let is_diff = prev == Some(')') && i - s == 2 && slice.starts_with('d');
            let color = if chars.get(i) == Some(&'(') {
                CYAN
            } else if slice.starts_with("mode:") || is_diff {
                CYAN
            } else if i - s == 1 {
                GREEN
            } else {
                RED
            };

            paint(&mut out, color, slice);
            prev = Some(if is_diff { 'd' } else { 'x' });
        } else if "+-*/^=!<>&|".contains(c) {
            let op: String = if "=!<>".contains(c) && chars.get(i + 1) == Some(&'=') {
                i += 2;
                format!("{}=", c)
            } else {
                i += 1;
                c.to_string()
            };
            let unary = prev.map_or(true, |p| "+-*/^=!<>&|(,;d".contains(p));
            if op == "!" || (unary && (op == "-" || op == "+")) {
                if prev == Some('d') {
                    out.push(' ');
                }
                paint(&mut out, MAGENTA, &op);
            } else {
                out.push(' ');
                paint(&mut out, MAGENTA, &op);
                out.push(' ');
            }
            prev = Some(c);
        } else if c == ',' || c == ';' {
            i += 1;
            paint(&mut out, GRAY, &c.to_string());
            out.push(' ');
            prev = Some(c);
        } else if c == '(' || c == ')' {
            i += 1;
            paint(&mut out, GRAY, &c.to_string());
            prev = Some(c);
        } else {
            i += 1;
            paint(&mut out, RED, &c.to_string());
            prev = Some('x');
        }
    }
    out.trim_end().to_string()
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Modes {
    Full,
    Math,
    Logic,
    Stat(bool),
}

fn normalize(val: f64) -> f64 {
    let factor = 1e12;
    if val.abs() < 1e4 {
        // Normalize, but only if it's small
        (val * factor).round() / factor
    } else {
        val
    }
}
fn nice_step(span: f64, count: usize) -> f64 {
    let raw = span / count as f64;
    let mag = 10f64.powf(raw.log10().floor());
    let f = raw / mag;
    let nice = if f <= 1.0 {
        1.0
    } else if f <= 2.0 {
        2.0
    } else if f <= 2.5 {
        2.5
    } else if f <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice * mag
}

fn braille_graph(points: Vec<(f64, f64)>, size: (usize, usize, usize)) {
    let (width, height, labels) = size;
    let labels = labels.max(1);
    let points: Vec<(f64, f64)> = points
        .iter()
        .copied()
        .filter(|(x, y)| x.is_finite() && y.is_finite())
        .collect();
    if points.len() < 2 || width == 0 || height == 0 {
        println!("Not enough points for a graph");
        return;
    }

    let min_x = points.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let max_x = points.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    let min_y = points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let max_y = points.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);

    let span_x = max_x - min_x;
    let span_y = max_y - min_y;

    let (pw, ph) = (width * 2, height * 4);

    let scale = ((pw - 1) as f64 / span_x).min((ph - 1) as f64 / span_y);
    let (scale_x, scale_y) = (scale, scale);

    let max_x = min_x + (pw - 1) as f64 / scale;
    let max_y = min_y + (ph - 1) as f64 / scale;

    let mut grid = vec![vec![0u8; width]; height];
    let mut curve = vec![vec![false; width]; height];

    let to_pixel_pos = |x: f64, y: f64| -> (usize, usize) {
        let px = ((x - min_x) * scale_x).round() as usize;
        let py = (ph - 1).saturating_sub(((y - min_y) * scale_y).round() as usize);
        (px.min(pw - 1), py.min(ph - 1))
    };
    let mut set_point = |px: usize, py: usize, is_curve: bool| {
        let bch = match (px % 2, py % 4) {
            (0, 0) => 0x01,
            (0, 1) => 0x02,
            (0, 2) => 0x04,
            (0, 3) => 0x40,
            (1, 0) => 0x08,
            (1, 1) => 0x10,
            (1, 2) => 0x20,
            (1, 3) => 0x80,
            _ => 0,
        };
        grid[py / 4][px / 2] |= bch;
        if is_curve {
            curve[py / 4][px / 2] = true;
        }
    };

    if min_x <= 0.0 && max_x >= 0.0 {
        let (ax, _) = to_pixel_pos(0.0, min_y);
        for py in (0..ph).step_by(2) {
            set_point(ax, py, false);
        }
    }
    if min_y <= 0.0 && max_y >= 0.0 {
        let (_, ay) = to_pixel_pos(min_x, 0.0);
        for px in (0..pw).step_by(2) {
            set_point(px, ay, false);
        }
    }

    for pair in points.windows(2) {
        let (mut x0, mut y0) = to_pixel_pos(pair[0].0, pair[0].1);
        let (x1, y1) = to_pixel_pos(pair[1].0, pair[1].1);

        let dx = x0.abs_diff(x1) as isize;
        let dy = y0.abs_diff(y1) as isize;
        let mut err = dx - dy;

        loop {
            set_point(x0, y0, true);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                if x0 < x1 {
                    x0 += 1;
                } else {
                    x0 -= 1;
                }
            }
            if e2 < dx {
                err += dx;
                if y0 < y1 {
                    y0 += 1;
                } else {
                    y0 -= 1;
                }
            }
        }
    }

    let step_x = nice_step(max_x - min_x, labels);
    let step_y = nice_step(max_y - min_y, labels);

    let mut x_ticks: Vec<(usize, f64)> = Vec::new();
    let mut k = (min_x / step_x - 1e-9).ceil();
    while k * step_x <= max_x + step_x * 1e-9 {
        let v = k * step_x + 0.0;
        x_ticks.push((
            (((v - min_x) * scale).round() as usize / 2).min(width - 1),
            v,
        ));
        k += 1.0;
    }
    let mut y_ticks: Vec<Option<f64>> = vec![None; height];
    let mut k = (min_y / step_y - 1e-9).ceil();
    while k * step_y <= max_y + step_y * 1e-9 {
        let v = k * step_y + 0.0;
        let py = (ph - 1).saturating_sub(((v - min_y) * scale).round() as usize);
        y_ticks[(py / 4).min(height - 1)] = Some(v);
        k += 1.0;
    }

    println!("             y ▲");

    const CYAN: &str = "\x1b[36m";
    const RESET: &str = "\x1b[0m";
    for (r, row) in grid.iter().enumerate() {
        let y_label = match y_ticks[r] {
            Some(v) => format!("{:>14.2} ┤", v),
            None => "               │".to_string(), // 15 spaces
        };
        let line: String = row
            .iter()
            .enumerate()
            .map(|(c, &mask)| {
                let ch = char::from_u32(0x2800 + mask as u32).unwrap_or(' ');
                if curve[r][c] {
                    format!("{CYAN}{ch}{RESET}")
                } else {
                    ch.to_string()
                }
            })
            .collect();

        println!("{}{}", y_label, line);
    }

    let mut label = "               └".to_string();
    for c in 0..width {
        if x_ticks.iter().any(|&(col, _)| col == c) {
            label.push('┬');
        } else {
            label.push('─');
        }
    }

    label.push_str("─▶ x");
    println!("{}", label);

    let mut num_row = vec![' '; 16 + width + 50]; // safety buffer trust
    let mut last_end = 0;

    for (c, val) in x_ticks {
        let text = format!("{:.2}", val);

        let center = 16 + c;
        let start = center.saturating_sub(text.len() / 2);

        if start >= last_end {
            for (i, ch) in text.chars().enumerate() {
                if start + i < num_row.len() {
                    num_row[start + i] = ch;
                }
            }
            last_end = start + text.len() + 1;
        }
    }

    println!("{}", num_row.into_iter().collect::<String>().trim_end());
}

fn main() {
    let start = Instant::now();

    let mut args = env::args().skip(1);
    let input_path = args.next().unwrap_or_else(|| "input.txt".into());
    let prelude_path = args.next().unwrap_or_else(|| "prelude.txt".into());

    let prelude = fs::read_to_string(&prelude_path).unwrap_or_default();
    let input = fs::read_to_string(&input_path).unwrap_or_default();

    if input.trim().is_empty() {
        println!("Nothing to evaluate.");
        return;
    }

    let expr = format!("{}{}", prelude, input);
    let mut tokenizer = Tokenizer::new(expr.clone());
    let mut tokens = tokenizer.tokenize();
    let mut graph_conf = (60, 30, 5);
    let mode = match tokens.first().cloned() {
        Some(Token::Mode(m)) => {
            tokens.remove(0);
            m
        }
        _ => Modes::Full,
    };
    if let Some(Token::GraphConf(w, h, l)) = tokens.first().cloned() {
        tokens.remove(0);
        graph_conf = (w, h, l);
    }
    if tokens.is_empty() {
        println!("Nothing to evaluate.");
        return;
    }

    println!("Expression: {}", highlight(&expr));
    let mut parser = Parser {
        tokens,
        pos: 0,
        variables: VariableTable(HashMap::new()),
        functions: FunctionTable(HashMap::new()),
        mode: mode.clone(),
    };
    let ast = parser.parse();
    let mut trace = Vec::new();
    let mut vars = parser.variables;
    let func = &parser.functions;
    let mut stat: Vec<(f64, f64)> = Vec::new();
    if let Ok(exprs) = ast {
        for expr in exprs {
            if matches!(expr, Expr::NoOp) {
                continue;
            }
            println!("{};", highlight(&expr.to_string()));
            match expr.collapse() {
                Expr::Assign(n, v) => match v.eval(&vars, func, 0, &mut trace) {
                    Ok(v) => {
                        vars.set_var(n, Expr::Num(v));
                        println!("{} = {}", n, v);
                    }
                    Err(e) => println!("Error: {}", e),
                },
                Expr::Stat(v, body, from, to, step) => {
                    let bounds = (
                        from.eval(&vars, func, 0, &mut trace),
                        to.eval(&vars, func, 0, &mut trace),
                        step.eval(&vars, func, 0, &mut trace),
                    );
                    match bounds {
                        (Ok(a), Ok(b), Ok(c)) if (c > 0.0 && a <= b) || (c < 0.0 && a >= b) => {
                            let n = ((b - a) / c).floor() as usize;
                            for i in 0..=n {
                                let x = normalize(a + i as f64 * c);
                                vars.set_var(v, Expr::Num(x));
                                match body.eval(&vars, func, 0, &mut trace) {
                                    Ok(r) => {
                                        if parser.mode == Modes::Stat(false) {
                                            println!("{} = {} -> {}", v, x, normalize(r));
                                        } else {
                                            stat.push((x, normalize(r)));
                                        }
                                    }
                                    Err(e) => println!("{} = {} -> Error: {}", v, x, e),
                                }
                            }
                        }
                        (Ok(_), Ok(_), Ok(_)) => {
                            println!("Error: Invalid arguments. Step must be the right direction.")
                        }
                        (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => {
                            println!("Error: {}", e)
                        }
                    }
                }
                e => match e.eval(&vars, func, 0, &mut trace) {
                    Ok(v) => println!("={}", v),
                    Err(e) => println!("Error: {}", e),
                },
            }
            println!();
        }
    } else {
        println!("{:?}", ast.err());
    }
    if parser.mode == Modes::Stat(true) {
        braille_graph(stat, graph_conf);
    }
    let duration = start.elapsed();

    println!("Time elapsed: {:?}", duration);
}
