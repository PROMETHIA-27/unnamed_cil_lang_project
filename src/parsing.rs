use std::fmt::Display;

use miette::{Diagnostic, SourceOffset, SourceSpan};
use pomelo::pomelo;

pub use parser::*;
use snafu::Snafu;

pub enum TreeKind {
    File,
    Function,
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    TypeExpr,
}

pub struct Tree<'s> {
    kind: TreeKind,
    children: Vec<Child<'s>>,
}

pub enum Child<'s> {
    Token(Token<'s>),
    Tree(Tree<'s>),
}

#[derive(Debug)]
pub struct Ast {
    pub items: Vec<Item>,
}

#[derive(Debug)]
pub enum Item {
    FunctionDef(FunctionDef),
    FunctionDefError(FunctionDefError),
    Error(ParseError),
}

#[derive(Clone, Diagnostic, Debug, Snafu)]
pub enum ItemError {
    #[snafu(display("unexpected top-level expression"))]
    #[diagnostic(help("was this meant to be part of the previous item?"))]
    UnexpectedExpr { exprs: Vec<Expr> },
}

#[derive(Debug)]
pub struct FunctionDef {
    pub name: String,
    pub body: Expr,
    pub return_type: Option<Spanned<String>>,
}

#[derive(Clone, Debug)]
pub enum Expr {
    Literal(Const),
    Return(Option<Box<Expr>>),
    Error(ExprError),
    Add(Box<Expr>, Box<Expr>),
    Subtract(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
    Divide(Box<Expr>, Box<Expr>),
    Modulo(Box<Expr>, Box<Expr>),
}

#[derive(Clone, Diagnostic, Debug, Snafu)]
pub enum ExprError {
    #[snafu(transparent)]
    Parse { source: ParseError },
    // TODO: If the expressions are numbers or strings, provide more relevant possibilities than
    // `;` or `()`
    #[snafu(display("expressions cannot be placed consecutively without a `;` in between"))]
    #[diagnostic(help("are you missing a `;` in between?"))]
    InvalidPlacement {
        #[label("unexpected expression")]
        span: Span,
    },
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum Const {
    Number(String),
}

#[derive(Clone, Debug)]
pub struct ExpectedTokens(Vec<&'static str>);

impl From<Vec<&'static str>> for ExpectedTokens {
    fn from(value: Vec<&'static str>) -> Self {
        ExpectedTokens(value)
    }
}

impl std::fmt::Display for ExpectedTokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut output = String::new();
        for &token in &self.0 {
            let display_str = match token {
                "Number" => "a number",
                "Ident" => "an identifier",
                "Newline" => "a newline",
                "Whitespace" => "whitespace",
                "Equals" => "`=`",
                "Lambdarrow" => "`=>`",
                "Func" => "`func`",
                "End" => "`end`",
                "RArrow" => "`->`",
                "LParen" => "`(`",
                "RParen" => "`)`",
                "Return" => "`return`",
                "Plus" => "`+`",
                "Minus" => "`+`",
                "Asterisk" => "`*`",
                "Slash" => "`/`",
                "Modulo" => "`%`",
                "Semicolon" => "`;`",
                "Invalid" => "`{ERROR}`",
                "EndOfFile" => "end of file",
                _ => unreachable!(
                    "the language author forgot to add the token `{token}` to the display string list"
                ),
            };

            if output.is_empty() {
                if self.0.len() > 1 {
                    output.push_str("one of ");
                }

                output.push_str(display_str);
            } else {
                output.push_str(", ");
                output.push_str(display_str);
            }
        }

        if output.is_empty() {
            output.push_str("nothing");
        }

        f.write_str(&output)
    }
}

#[derive(Clone, Diagnostic, Debug, Snafu)]
pub enum ParseError {
    #[snafu(display("expected {expected}, got `{token}`"))]
    UnexpectedToken {
        #[label("unexpected token")]
        span: Span,
        token: String,
        expected: ExpectedTokens,
    },
    #[snafu(display("expected {expected}; got invalid token `{token}`"))]
    #[diagnostic(help("remove `{token}`"))]
    InvalidToken {
        #[label("invalid token")]
        span: Span,
        token: String,
        expected: ExpectedTokens,
    },
    #[snafu(display("parser encountered an unrecoverable error"))]
    Unrecoverable,
    #[snafu(display("stack overflowed while parsing"))]
    StackOverflow,
    #[snafu(display("unexpected end of file"))]
    EndOfInput,
}

impl ParseError {
    fn span(&self) -> Span {
        match self {
            ParseError::UnexpectedToken { span, .. } => *span,
            ParseError::InvalidToken { span, .. } => *span,
            ParseError::Unrecoverable => span(0, 0),
            ParseError::StackOverflow => span(0, 0),
            ParseError::EndOfInput => span(0, 0),
        }
    }
}

#[derive(Clone, Diagnostic, Debug, Snafu)]
pub enum FunctionDefError {
    #[snafu(display("invalid function name"))]
    Name {
        #[diagnostic_source]
        source: ParseError,
    },
    #[snafu(display("function missing parameter list"))]
    LParen {
        #[diagnostic_source]
        source: ParseError,
    },
    #[snafu(display("unmatched parenthesis in function parameter list"))]
    RParen {
        #[diagnostic_source]
        source: ParseError,
    },
    #[snafu(display("invalid function return type"))]
    ReturnType {
        #[diagnostic_source]
        source: ParseError,
    },
    #[snafu(display("body of function should be a sequence of expressions"))]
    Body {
        #[diagnostic_source]
        source: ParseError,
    },
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span {
    start: u32,
    end: u32,
}

impl Span {
    fn to(self, other: Span) -> Span {
        Span {
            start: self.start,
            end: other.end,
        }
    }

    fn of<T>(self, value: T) -> Spanned<T> {
        Spanned(self, value)
    }
}

impl From<Span> for SourceSpan {
    fn from(value: Span) -> Self {
        SourceSpan::new(
            SourceOffset::from(value.start as usize),
            (value.end - value.start) as usize,
        )
    }
}

impl From<logos::Span> for Span {
    fn from(value: logos::Span) -> Self {
        Span {
            start: value.start.try_into().unwrap(),
            end: value.end.try_into().unwrap(),
        }
    }
}

pub fn span(start: usize, end: usize) -> Span {
    Span {
        start: start.try_into().unwrap(),
        end: end.try_into().unwrap(),
    }
}

#[derive(Debug)]
pub struct Spanned<T>(Span, T);

impl<T> Spanned<T> {
    fn span(&self) -> Span {
        self.0
    }

    fn map<R>(self, f: impl FnOnce(T) -> R) -> Spanned<R> {
        Spanned(self.0, f(self.1))
    }
}

impl<T> From<(Span, T)> for Spanned<T> {
    fn from(value: (Span, T)) -> Self {
        Spanned(value.0, value.1)
    }
}

impl Display for Span {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}..{}", self.start, self.end))
    }
}

pomelo! {
    %include {
        use super::*;
        use logos::Logos;

        impl<'s> std::fmt::Display for Token<'s> {
            fn fmt(&self, fmt: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
                match self {
                    Token::Number((_, num)) => fmt.write_str(num),
                    Token::Ident((_, ident)) => fmt.write_str(ident),
                    Token::Newline(_) => fmt.write_str("\\n"),
                    Token::Whitespace((_, _)) => fmt.write_str(" "),
                    Token::Semicolon(_) => fmt.write_str(";"),
                    Token::Equals(_) => fmt.write_str("="),
                    Token::Lambdarrow(_) => fmt.write_str("=>"),
                    Token::RArrow(_) => fmt.write_str("->"),
                    Token::Func(_) => fmt.write_str("func"),
                    Token::LParen(_) => fmt.write_str("("),
                    Token::RParen(_) => fmt.write_str(")"),
                    Token::Return(_) => fmt.write_str("return"),
                    Token::End(_) => fmt.write_str("end"),
                    Token::Plus(_) => fmt.write_str("+"),
                    Token::Minus(_) => fmt.write_str("-"),
                    Token::Asterisk(_) => fmt.write_str("*"),
                    Token::Slash(_) => fmt.write_str("/"),
                    Token::Modulo(_) => fmt.write_str("%"),
                    Token::EndOfFile(_) => fmt.write_str("end of file"),
                    Token::Invalid((_, tok)) => fmt.write_str(tok),
                }
            }
        }

        fn span<'s>(lex: &mut logos::Lexer<'s, Token<'s>>) -> (Span, &'s str) {
            let slice = lex.slice();
            let span = lex.span().into();
            (span, slice)
        }

        fn only_span<'s>(lex: &mut logos::Lexer<'s, Token<'s>>) -> Span {
            lex.span().into()
        }
    }

    %error ParseError;
    %syntax_error {
        match token {
            Some(token @ Token::Invalid(tok)) => Ok(ParseError::InvalidToken {
                span: *token.extra(),
                token: token.to_string(),
                expected: expected.clone().into(),
            }),
            Some(token) => Ok(ParseError::UnexpectedToken {
                span: *token.extra(),
                token: token.to_string(),
                expected: expected.clone().into(),
            }),
            None => Err(ParseError::EndOfInput),
        }
    }
    %parse_fail {
        UnrecoverableSnafu.fail::<()>().unwrap_err()
    }
    %stack_overflow {
        StackOverflowSnafu.fail::<()>().unwrap_err()
    }

    %extra_token Span;

    %token
    #[derive(Debug, Logos, PartialEq, Eq)]
    pub enum Token<'s> {};

    // !! Remember to update `ExpectedTokens`'s `Display` impl when adding new tokens
    %type #[regex(r"[0-9]+", span)] Number &'s str;
    %type #[regex(r"[a-zA-Z0-9_]*[a-zA-Z_][a-zA-Z0-9_]*", span)] Ident &'s str;
    %type #[regex(r"\s*\n\s*", priority = 3, callback = only_span)] Newline;
    %type #[regex(r"\s+", span)] Whitespace &'s str;

    %type #[token("func", only_span)] Func;
    %type #[token("return", only_span)] Return;
    %type #[token("end", only_span)] End;

    %type #[token("(", only_span)] LParen;
    %type #[token(")", only_span)] RParen;
    %type #[token("=", only_span)] Equals;
    %type #[token("+", only_span)] Plus;
    %type #[token("-", only_span)] Minus;
    %type #[token("*", only_span)] Asterisk;
    %type #[token("/", only_span)] Slash;
    %type #[token("%", only_span)] Modulo;
    %type #[token(";", only_span)] Semicolon;
    %type #[token("->", only_span)] RArrow;
    %type #[token("=>", only_span)] Lambdarrow;
    %type EndOfFile;

    %type Invalid &'s str;

    %type program Ast;
    %type ast Ast;
    %type item Item;
    %type function_def Result<FunctionDef, FunctionDefError>;
    %type function_return_type (Span, String);
    %type expr Expr;
    %type atom Spanned<Expr>;
    %type constant Spanned<Const>;
    %type error ParseError;

    %left Plus Minus;
    %left Asterisk Slash Modulo;

    program ::= ast(ast) { ast }

    ast ::= ast(mut ast) item(item) { ast.items.push(item); ast }
    ast ::= ast(ast) Newline { ast }
    ast ::= { Ast { items: vec![] }}

    item ::= function_def(def) {
        match def {
            Ok(def) => Item::FunctionDef(def),
            Err(err) => Item::FunctionDefError(err),
        }
    }

    // function error cases
    item ::= Func error(source) { Item::FunctionDefError(FunctionDefError::Name { source }) }
    item ::= Func Ident(name) error(source) { Item::FunctionDefError(FunctionDefError::LParen { source }) }
    item ::= Func Ident(name) LParen error(source) { Item::FunctionDefError(FunctionDefError::RParen { source }) }
    item ::= Func Ident(name) LParen RParen function_return_type?(return_type) error(source) {
        Item::FunctionDefError(FunctionDefError::Body { source })
    }

    item ::= error(err) { Item::Error(err) }
    // item ::= expr(expr) { panic!() }

    function_def ::= Func Ident(name) LParen RParen function_return_type?(return_type) Newline? expr(body) Newline? End {
        Ok(FunctionDef {
            name: name.1.to_string(),
            body,
            return_type: return_type.map(|(span, str)| (span, str)).map(Spanned::from),
        })
    }

    function_return_type ::= RArrow Ident((span, return_type)) {
        (span, return_type.to_string())
    }

    expr ::= expr(lhs) Plus expr(rhs) { Expr::Add(Box::new(lhs), Box::new(rhs)) }
    expr ::= expr(lhs) Minus expr(rhs) { Expr::Subtract(Box::new(lhs), Box::new(rhs)) }
    expr ::= expr(lhs) Asterisk expr(rhs) { Expr::Multiply(Box::new(lhs), Box::new(rhs)) }
    expr ::= expr(lhs) Slash expr(rhs) { Expr::Divide(Box::new(lhs), Box::new(rhs)) }
    expr ::= expr(lhs) Modulo expr(rhs) { Expr::Modulo(Box::new(lhs), Box::new(rhs)) }
    expr ::= Asterisk expr(value) { value }
    expr ::= atom(atom) { atom.1 };

    // Expr errors
    expr ::= atom(first) atom(second) error(_) {
        Expr::Error(ExprError::InvalidPlacement {
            span: second.span(),
        })
    }

    atom ::= constant(value) { value.map(|value| Expr::Literal(value)) }
    atom ::= Return(start) LParen expr?(value) RParen(end) { start.to(end).of(Expr::Return(value.map(Box::new))) }
    // atom ::= error(source) { source.span().of(Expr::Error(ExprError::Parse { source })) }

    constant ::= Number((span, value)) { span.of(Const::Number(value.to_string())) }
}

#[cfg(test)]
mod test {
    use logos::Logos;

    use crate::parsing::span;

    use super::parser::Token;

    macro_rules! source_produces_tokens {
        ($src:expr, $($toks:expr)*) => {
            use Token::*;
            let lexer = Token::lexer($src);
            assert_eq!(
                &lexer.filter(|tok| !matches!(tok, Ok(Token::Whitespace(_)))).collect::<Result<Vec<_>, _>>().unwrap()[..],
                &[$($toks),*]
            )
        };
    }

    #[test]
    fn return_12() {
        source_produces_tokens!(
            "func foo() = 12",
            Func(span(0,4)) Ident((span(5,8), "foo")) LParen(span(8,9)) RParen(span(9,10))
            Equals(span(11,12)) Number((span(13,15), "12"))
        );
    }
}
