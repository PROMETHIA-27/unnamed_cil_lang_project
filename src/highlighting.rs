use logos::Lexer;
use owo_colors::colors::{self, BrightMagenta};
use owo_colors::{FgColorDisplay, OwoColorize, Style, Styled};

use crate::parsing::Token;

#[derive(Clone)]
pub struct Highlighter;

impl miette::highlighters::Highlighter for Highlighter {
    fn start_highlighter_state<'h>(
        &'h self,
        source: &dyn miette::SpanContents<'_>,
    ) -> Box<dyn miette::highlighters::HighlighterState + 'h> {
        Box::new(HighlightState)
    }
}

pub struct HighlightState;

impl miette::highlighters::HighlighterState for HighlightState {
    fn highlight_line<'s>(&mut self, line: &'s str) -> Vec<Styled<&'s str>> {
        let mut lexer = Lexer::<Token>::new(line);

        let mut styles = vec![];
        while let Some(tok) = lexer.next() {
            let default_style = Style::default();
            let keyword_style = Style::new().bold().green();
            let punct_style = Style::new().yellow();
            let paren_style = Style::new().blue();
            let error_style = Style::new().bright_red().bold();

            let tok = match tok {
                Ok(tok) => tok,
                Err(()) => Token::Invalid((lexer.span().into(), lexer.slice())),
            };

            match tok {
                Token::Number((_, val)) => styles.push(Style::new().yellow().style(val)),
                Token::Ident((_, val)) => styles.push(Style::new().bright_cyan().style(val)),
                Token::Newline(_) => styles.push(default_style.style("\\n")),
                Token::Whitespace((_, val)) => styles.push(default_style.style(val)),
                Token::Semicolon(_) => styles.push(punct_style.style(";")),
                Token::Equals(_) => styles.push(keyword_style.style("=")),
                Token::Plus(_) => styles.push(keyword_style.style("+")),
                Token::Minus(_) => styles.push(keyword_style.style("-")),
                Token::Asterisk(_) => styles.push(keyword_style.style("*")),
                Token::Slash(_) => styles.push(keyword_style.style("/")),
                Token::Modulo(_) => styles.push(keyword_style.style("%")),
                Token::LParen(_) => styles.push(paren_style.style("(")),
                Token::RParen(_) => styles.push(paren_style.style(")")),
                Token::RArrow(_) => styles.push(keyword_style.style("->")),
                Token::Lambdarrow(_) => styles.push(keyword_style.style("=>")),
                Token::Return(_) => styles.push(keyword_style.style("return")),
                Token::Func(_) => styles.push(keyword_style.style("func")),
                Token::End(_) => styles.push(keyword_style.style("end")),
                Token::EndOfFile(_) => (),
                Token::Invalid((_, val)) => styles.push(error_style.style(val)),
            }
        }

        styles
    }
}
