//! Lucid Script is an original, deliberately small JavaScript-like interpreter.
//!
//! This is the first execution foundation, not an ECMAScript implementation. It
//! has no host filesystem, network, process, timer, DOM or native-module access.
//! Remote scripts should remain disabled until the language and browser security
//! model have conformance tests and resource isolation.

use std::collections::HashMap;
use std::fmt;

const MAX_SOURCE_BYTES: usize = 256 * 1024;
const MAX_TOKENS: usize = 32 * 1024;
const MAX_STEPS: usize = 50_000;
const MAX_PARSE_DEPTH: usize = 128;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Undefined,
    Null,
    Boolean(bool),
    Number(f64),
    String(String),
}

impl Value {
    fn truthy(&self) -> bool {
        match self {
            Self::Undefined | Self::Null => false,
            Self::Boolean(value) => *value,
            Self::Number(value) => *value != 0.0 && !value.is_nan(),
            Self::String(value) => !value.is_empty(),
        }
    }

    fn as_number(&self) -> Result<f64, ScriptError> {
        match self {
            Self::Number(value) => Ok(*value),
            Self::Boolean(true) => Ok(1.0),
            Self::Boolean(false) | Self::Null => Ok(0.0),
            Self::String(value) if value.trim().is_empty() => Ok(0.0),
            Self::String(value) => value.trim().parse().map_err(|_| ScriptError::new("Cannot convert value to a number")),
            Self::Undefined => Err(ScriptError::new("Cannot convert undefined to a number")),
        }
    }

    fn to_js_string(&self) -> String {
        match self {
            Self::Undefined => "undefined".into(),
            Self::Null => "null".into(),
            Self::Boolean(value) => value.to_string(),
            Self::Number(value) if value.fract() == 0.0 => format!("{value:.0}"),
            Self::Number(value) => value.to_string(),
            Self::String(value) => value.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScriptReport {
    pub logs: Vec<String>,
    pub document_title: Option<String>,
    pub executed_steps: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptError {
    message: String,
}

impl ScriptError {
    fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ScriptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ScriptError {}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Identifier(String),
    Number(f64),
    String(String),
    Symbol(String),
    End,
}

struct Lexer<'a> {
    chars: Vec<char>,
    cursor: usize,
    _source: &'a str,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self { chars: source.chars().collect(), cursor: 0, _source: source }
    }

    fn lex(mut self) -> Result<Vec<Token>, ScriptError> {
        let mut tokens = Vec::new();
        while self.cursor < self.chars.len() {
            self.skip_trivia();
            if self.cursor >= self.chars.len() { break; }
            if tokens.len() >= MAX_TOKENS {
                return Err(ScriptError::new("Script contains too many tokens"));
            }

            let ch = self.peek().unwrap();
            if ch.is_ascii_alphabetic() || ch == '_' || ch == '$' {
                tokens.push(Token::Identifier(self.read_identifier()));
            } else if ch.is_ascii_digit() || (ch == '.' && self.peek_next().is_some_and(|v| v.is_ascii_digit())) {
                tokens.push(Token::Number(self.read_number()?));
            } else if ch == '"' || ch == '\'' || ch == '\u{0060}' {
                tokens.push(Token::String(self.read_string(ch)?));
            } else {
                tokens.push(Token::Symbol(self.read_symbol()?));
            }
        }
        tokens.push(Token::End);
        Ok(tokens)
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.cursor).copied()
    }

    fn peek_next(&self) -> Option<char> {
        self.chars.get(self.cursor + 1).copied()
    }

    fn skip_trivia(&mut self) {
        loop {
            while self.peek().is_some_and(char::is_whitespace) { self.cursor += 1; }
            if self.peek() == Some('/') && self.peek_next() == Some('/') {
                self.cursor += 2;
                while self.peek().is_some_and(|ch| ch != '\n') { self.cursor += 1; }
                continue;
            }
            if self.peek() == Some('/') && self.peek_next() == Some('*') {
                self.cursor += 2;
                while self.cursor + 1 < self.chars.len()
                    && !(self.chars[self.cursor] == '*' && self.chars[self.cursor + 1] == '/')
                {
                    self.cursor += 1;
                }
                if self.cursor + 1 >= self.chars.len() {
                    self.cursor = self.chars.len();
                } else {
                    self.cursor += 2;
                }
                continue;
            }
            break;
        }
    }

    fn read_identifier(&mut self) -> String {
        let start = self.cursor;
        while self.peek().is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '$') {
            self.cursor += 1;
        }
        self.chars[start..self.cursor].iter().collect()
    }

    fn read_number(&mut self) -> Result<f64, ScriptError> {
        let start = self.cursor;
        let mut seen_exponent = false;
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() || ch == '.' {
                self.cursor += 1;
            } else if matches!(ch, 'e' | 'E') && !seen_exponent {
                seen_exponent = true;
                self.cursor += 1;
                if self.peek().is_some_and(|value| matches!(value, '+' | '-')) {
                    self.cursor += 1;
                }
            } else {
                break;
            }
        }
        let raw: String = self.chars[start..self.cursor].iter().collect();
        raw.parse().map_err(|_| ScriptError::new("Invalid numeric literal"))
    }

    fn read_string(&mut self, quote: char) -> Result<String, ScriptError> {
        self.cursor += 1;
        let mut value = String::new();
        while let Some(ch) = self.peek() {
            self.cursor += 1;
            if ch == quote { return Ok(value); }
            if ch == '\\' {
                let Some(escaped) = self.peek() else { break };
                self.cursor += 1;
                value.push(match escaped {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'b' => '\u{0008}',
                    'f' => '\u{000c}',
                    '\\' => '\\',
                    '\'' => '\'',
                    '"' => '"',
                    other => other,
                });
            } else {
                value.push(ch);
            }
        }
        Err(ScriptError::new("Unterminated string literal"))
    }

    fn read_symbol(&mut self) -> Result<String, ScriptError> {
        const OPERATORS: [&str; 13] = [
            "===", "!==", "=>", "==", "!=", "<=", ">=", "&&", "||", "++", "--", "+=", "-=",
        ];
        for operator in OPERATORS {
            let chars = operator.chars().collect::<Vec<_>>();
            if self.chars.get(self.cursor..self.cursor + chars.len()) == Some(chars.as_slice()) {
                self.cursor += chars.len();
                return Ok(operator.into());
            }
        }
        let ch = self.peek().ok_or_else(|| ScriptError::new("Unexpected end of script"))?;
        if "{}()[];,.?:+-*/%!<>= ".contains(ch) {
            self.cursor += 1;
            return Ok(ch.to_string());
        }
        Err(ScriptError::new(format!("Unsupported character: {ch}")))
    }
}

#[derive(Clone, Debug)]
enum Expr {
    Literal(Value),
    Identifier(String),
    Member(Box<Expr>, String),
    Call(Box<Expr>, Vec<Expr>),
    Unary(String, Box<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
    Assign(Box<Expr>, Box<Expr>),
}

#[derive(Clone, Debug)]
enum Stmt {
    Empty,
    Variable(String, Option<Expr>),
    Expression(Expr),
    Block(Vec<Stmt>),
    If(Expr, Box<Stmt>, Option<Box<Stmt>>),
    While(Expr, Box<Stmt>),
}

struct Parser {
    tokens: Vec<Token>,
    cursor: usize,
    expression_depth: usize,
    statement_depth: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, cursor: 0, expression_depth: 0, statement_depth: 0 }
    }

    fn current(&self) -> &Token {
        self.tokens.get(self.cursor).unwrap_or(&Token::End)
    }

    fn advance(&mut self) -> Token {
        let token = self.current().clone();
        if token != Token::End { self.cursor += 1; }
        token
    }

    fn is_symbol(&self, symbol: &str) -> bool {
        matches!(self.current(), Token::Symbol(value) if value == symbol)
    }

    fn is_identifier(&self, name: &str) -> bool {
        matches!(self.current(), Token::Identifier(value) if value == name)
    }

    fn expect_symbol(&mut self, symbol: &str) -> Result<(), ScriptError> {
        if self.is_symbol(symbol) {
            self.advance();
            Ok(())
        } else {
            Err(ScriptError::new(format!("Expected '{symbol}'")))
        }
    }

    fn parse_program(&mut self) -> Result<Vec<Stmt>, ScriptError> {
        let mut statements = Vec::new();
        while self.current() != &Token::End {
            let before = self.cursor;
            statements.push(self.parse_statement()?);
            if self.cursor == before {
                return Err(ScriptError::new("Parser made no progress"));
            }
        }
        Ok(statements)
    }

    fn parse_statement(&mut self) -> Result<Stmt, ScriptError> {
        self.statement_depth += 1;
        if self.statement_depth > MAX_PARSE_DEPTH {
            self.statement_depth -= 1;
            return Err(ScriptError::new("Script nesting limit exceeded"));
        }
        let result = self.parse_statement_inner();
        self.statement_depth -= 1;
        result
    }

    fn parse_statement_inner(&mut self) -> Result<Stmt, ScriptError> {
        if self.is_symbol(";") {
            self.advance();
            return Ok(Stmt::Empty);
        }
        if self.is_symbol("{") {
            self.advance();
            let mut statements = Vec::new();
            while self.current() != &Token::End && !self.is_symbol("}") {
                statements.push(self.parse_statement()?);
            }
            self.expect_symbol("}")?;
            return Ok(Stmt::Block(statements));
        }
        if self.is_identifier("let") || self.is_identifier("const") || self.is_identifier("var") {
            self.advance();
            let name = match self.advance() {
                Token::Identifier(name) => name,
                _ => return Err(ScriptError::new("Expected a variable name")),
            };
            let value = if self.is_symbol("=") {
                self.advance();
                Some(self.parse_expression(1)?)
            } else {
                None
            };
            self.optional_semicolon();
            return Ok(Stmt::Variable(name, value));
        }
        if self.is_identifier("if") {
            self.advance();
            self.expect_symbol("(")?;
            let condition = self.parse_expression(1)?;
            self.expect_symbol(")")?;
            let then_branch = Box::new(self.parse_statement()?);
            let else_branch = if self.is_identifier("else") {
                self.advance();
                Some(Box::new(self.parse_statement()?))
            } else {
                None
            };
            return Ok(Stmt::If(condition, then_branch, else_branch));
        }
        if self.is_identifier("while") {
            self.advance();
            self.expect_symbol("(")?;
            let condition = self.parse_expression(1)?;
            self.expect_symbol(")")?;
            let body = Box::new(self.parse_statement()?);
            return Ok(Stmt::While(condition, body));
        }

        let expression = self.parse_expression(1)?;
        self.optional_semicolon();
        Ok(Stmt::Expression(expression))
    }

    fn optional_semicolon(&mut self) {
        if self.is_symbol(";") { self.advance(); }
    }

    fn parse_expression(&mut self, minimum_precedence: u8) -> Result<Expr, ScriptError> {
        self.expression_depth += 1;
        if self.expression_depth > MAX_PARSE_DEPTH {
            self.expression_depth -= 1;
            return Err(ScriptError::new("Expression nesting limit exceeded"));
        }
        let result = self.parse_expression_inner(minimum_precedence);
        self.expression_depth -= 1;
        result
    }

    fn parse_expression_inner(&mut self, minimum_precedence: u8) -> Result<Expr, ScriptError> {
        let mut left = self.parse_unary()?;
        loop {
            if self.is_symbol(".") {
                self.advance();
                let property = match self.advance() {
                    Token::Identifier(name) => name,
                    _ => return Err(ScriptError::new("Expected property name after '.'")),
                };
                left = Expr::Member(Box::new(left), property);
                continue;
            }
            if self.is_symbol("(") {
                self.advance();
                let mut arguments = Vec::new();
                if !self.is_symbol(")") {
                    loop {
                        arguments.push(self.parse_expression(1)?);
                        if !self.is_symbol(",") { break; }
                        self.advance();
                    }
                }
                self.expect_symbol(")")?;
                left = Expr::Call(Box::new(left), arguments);
                continue;
            }

            let Some((operator, precedence, right_associative)) = self.current_binary_operator() else {
                break;
            };
            if precedence < minimum_precedence { break; }
            self.advance();
            let right_minimum = if right_associative { precedence } else { precedence + 1 };
            let right = self.parse_expression(right_minimum)?;
            left = if operator == "=" {
                Expr::Assign(Box::new(left), Box::new(right))
            } else {
                Expr::Binary(operator, Box::new(left), Box::new(right))
            };
        }
        Ok(left)
    }

    fn current_binary_operator(&self) -> Option<(String, u8, bool)> {
        let Token::Symbol(operator) = self.current() else { return None };
        let (precedence, right) = match operator.as_str() {
            "=" => (1, true),
            "||" => (2, false),
            "&&" => (3, false),
            "==" | "===" | "!=" | "!==" => (4, false),
            "<" | "<=" | ">" | ">=" => (5, false),
            "+" | "-" => (6, false),
            "*" | "/" | "%" => (7, false),
            _ => return None,
        };
        Some((operator.clone(), precedence, right))
    }

    fn parse_unary(&mut self) -> Result<Expr, ScriptError> {
        if self.is_symbol("!") || self.is_symbol("-") || self.is_symbol("+") {
            let operator = match self.advance() { Token::Symbol(value) => value, _ => unreachable!() };
            return Ok(Expr::Unary(operator, Box::new(self.parse_expression(8)?)));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, ScriptError> {
        match self.advance() {
            Token::Number(value) => Ok(Expr::Literal(Value::Number(value))),
            Token::String(value) => Ok(Expr::Literal(Value::String(value))),
            Token::Identifier(value) => match value.as_str() {
                "true" => Ok(Expr::Literal(Value::Boolean(true))),
                "false" => Ok(Expr::Literal(Value::Boolean(false))),
                "null" => Ok(Expr::Literal(Value::Null)),
                "undefined" => Ok(Expr::Literal(Value::Undefined)),
                _ => Ok(Expr::Identifier(value)),
            },
            Token::Symbol(symbol) if symbol == "(" => {
                let expression = self.parse_expression(1)?;
                self.expect_symbol(")")?;
                Ok(expression)
            }
            _ => Err(ScriptError::new("Expected an expression")),
        }
    }
}

pub struct ScriptRuntime {
    variables: HashMap<String, Value>,
    logs: Vec<String>,
    document_title: Option<String>,
    steps: usize,
}

impl ScriptRuntime {
    pub fn new() -> Self {
        Self { variables: HashMap::new(), logs: Vec::new(), document_title: None, steps: 0 }
    }

    pub fn set_document_title(&mut self, title: impl Into<String>) {
        self.document_title = Some(title.into());
    }

    pub fn document_title(&self) -> Option<&str> {
        self.document_title.as_deref()
    }

    pub fn execute(&mut self, source: &str) -> Result<ScriptReport, ScriptError> {
        if source.len() > MAX_SOURCE_BYTES {
            return Err(ScriptError::new("Script source exceeds the 256 KiB execution limit"));
        }
        let tokens = Lexer::new(source).lex()?;
        let statements = Parser::new(tokens).parse_program()?;
        self.steps = 0;
        self.logs.clear();
        for statement in &statements {
            self.execute_statement(statement)?;
        }
        Ok(ScriptReport {
            logs: self.logs.clone(),
            document_title: self.document_title.clone(),
            executed_steps: self.steps,
        })
    }

    fn tick(&mut self) -> Result<(), ScriptError> {
        self.steps += 1;
        if self.steps > MAX_STEPS {
            Err(ScriptError::new("Script execution step limit exceeded"))
        } else {
            Ok(())
        }
    }

    fn execute_statement(&mut self, statement: &Stmt) -> Result<(), ScriptError> {
        self.tick()?;
        match statement {
            Stmt::Empty => Ok(()),
            Stmt::Variable(name, value) => {
                let value = value.as_ref().map(|expr| self.evaluate(expr)).transpose()?.unwrap_or(Value::Undefined);
                self.variables.insert(name.clone(), value);
                Ok(())
            }
            Stmt::Expression(expression) => {
                self.evaluate(expression)?;
                Ok(())
            }
            Stmt::Block(statements) => {
                for statement in statements { self.execute_statement(statement)?; }
                Ok(())
            }
            Stmt::If(condition, then_branch, else_branch) => {
                if self.evaluate(condition)?.truthy() {
                    self.execute_statement(then_branch)
                } else if let Some(branch) = else_branch {
                    self.execute_statement(branch)
                } else {
                    Ok(())
                }
            }
            Stmt::While(condition, body) => {
                while self.evaluate(condition)?.truthy() {
                    self.tick()?;
                    self.execute_statement(body)?;
                }
                Ok(())
            }
        }
    }

    fn evaluate(&mut self, expression: &Expr) -> Result<Value, ScriptError> {
        self.tick()?;
        match expression {
            Expr::Literal(value) => Ok(value.clone()),
            Expr::Identifier(name) => Ok(self.variables.get(name).cloned().unwrap_or(Value::Undefined)),
            Expr::Member(object, property) => {
                if matches!(object.as_ref(), Expr::Identifier(name) if name == "document") && property == "title" {
                    return Ok(self.document_title.clone().map(Value::String).unwrap_or(Value::Undefined));
                }
                let object = self.evaluate(object)?;
                match (object, property.as_str()) {
                    (Value::String(value), "length") => Ok(Value::Number(value.chars().count() as f64)),
                    _ => Ok(Value::Undefined),
                }
            }
            Expr::Call(callee, arguments) => {
                let values = arguments.iter().map(|argument| self.evaluate(argument)).collect::<Result<Vec<_>, _>>()?;
                match callee.as_ref() {
                    Expr::Member(object, method) if matches!(object.as_ref(), Expr::Identifier(name) if name == "console") && method == "log" => {
                        self.logs.push(values.iter().map(Value::to_js_string).collect::<Vec<_>>().join(" "));
                        Ok(Value::Undefined)
                    }
                    Expr::Identifier(name) if name == "String" => {
                        Ok(Value::String(values.first().cloned().unwrap_or(Value::Undefined).to_js_string()))
                    }
                    Expr::Identifier(name) if name == "Number" => {
                        Ok(Value::Number(values.first().cloned().unwrap_or(Value::Undefined).as_number()?))
                    }
                    Expr::Identifier(name) if name == "Boolean" => {
                        Ok(Value::Boolean(values.first().is_some_and(Value::truthy)))
                    }
                    _ => Err(ScriptError::new("Calling this function is not supported by the Lucid Script prototype")),
                }
            }
            Expr::Unary(operator, operand) => {
                let value = self.evaluate(operand)?;
                match operator.as_str() {
                    "!" => Ok(Value::Boolean(!value.truthy())),
                    "-" => Ok(Value::Number(-value.as_number()?)),
                    "+" => Ok(Value::Number(value.as_number()?)),
                    _ => Err(ScriptError::new("Unsupported unary operator")),
                }
            }
            Expr::Binary(operator, left, right) => {
                let left = self.evaluate(left)?;
                if operator == "&&" && !left.truthy() { return Ok(left); }
                if operator == "||" && left.truthy() { return Ok(left); }
                let right = self.evaluate(right)?;
                match operator.as_str() {
                    "+" if matches!(left, Value::String(_)) || matches!(right, Value::String(_)) => {
                        Ok(Value::String(left.to_js_string() + &right.to_js_string()))
                    }
                    "+" => Ok(Value::Number(left.as_number()? + right.as_number()?)),
                    "-" => Ok(Value::Number(left.as_number()? - right.as_number()?)),
                    "*" => Ok(Value::Number(left.as_number()? * right.as_number()?)),
                    "/" => Ok(Value::Number(left.as_number()? / right.as_number()?)),
                    "%" => Ok(Value::Number(left.as_number()? % right.as_number()?)),
                    "==" | "===" => Ok(Value::Boolean(left == right)),
                    "!=" | "!==" => Ok(Value::Boolean(left != right)),
                    "<" => Ok(Value::Boolean(left.as_number()? < right.as_number()?)),
                    "<=" => Ok(Value::Boolean(left.as_number()? <= right.as_number()?)),
                    ">" => Ok(Value::Boolean(left.as_number()? > right.as_number()?)),
                    ">=" => Ok(Value::Boolean(left.as_number()? >= right.as_number()?)),
                    "&&" | "||" => Ok(right),
                    _ => Err(ScriptError::new("Unsupported binary operator")),
                }
            }
            Expr::Assign(target, value) => {
                let value = self.evaluate(value)?;
                match target.as_ref() {
                    Expr::Identifier(name) => {
                        self.variables.insert(name.clone(), value.clone());
                        Ok(value)
                    }
                    Expr::Member(object, property)
                        if matches!(object.as_ref(), Expr::Identifier(name) if name == "document")
                            && property == "title" =>
                    {
                        self.document_title = Some(value.to_js_string());
                        Ok(value)
                    }
                    _ => Err(ScriptError::new("This assignment target is not supported")),
                }
            }
        }
    }
}

impl Default for ScriptRuntime {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_variables_arithmetic_and_console_output() {
        let mut runtime = ScriptRuntime::new();
        let report = runtime.execute("let answer = 6 * 7; console.log('answer', answer);").unwrap();
        assert_eq!(report.logs, vec!["answer 42"]);
    }

    #[test]
    fn supports_conditionals_and_bounded_loops() {
        let mut runtime = ScriptRuntime::new();
        let report = runtime.execute("let n = 0; while (n < 3) { n = n + 1; } if (n === 3) console.log('done');").unwrap();
        assert_eq!(report.logs, vec!["done"]);
    }

    #[test]
    fn can_update_document_title_without_exposing_host_access() {
        let mut runtime = ScriptRuntime::new();
        runtime.set_document_title("Original");
        let report = runtime.execute("document.title = 'Updated'; console.log(document.title);").unwrap();
        assert_eq!(report.document_title.as_deref(), Some("Updated"));
        assert_eq!(report.logs, vec!["Updated"]);
    }

    #[test]
    fn rejects_execution_without_resource_boundaries() {
        let mut runtime = ScriptRuntime::new();
        let error = runtime.execute("while (true) {}").unwrap_err();
        assert!(error.message().contains("step limit"));
    }

    #[test]
    fn rejects_unknown_characters_and_unterminated_strings() {
        let mut runtime = ScriptRuntime::new();
        assert!(runtime.execute("let x = 'unterminated").is_err());
        assert!(runtime.execute("let x = @").is_err());
    }

    #[test]
    fn parser_limits_nested_expressions() {
        let mut runtime = ScriptRuntime::new();
        let source = format!("{}1{}", "(".repeat(200), ")".repeat(200));
        assert!(runtime.execute(&source).unwrap_err().message().contains("nesting limit"));
    }
}
