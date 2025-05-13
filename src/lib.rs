#![feature(try_blocks, unsafe_cell_access)]

use std::io;
use std::path::Path;
use std::sync::Arc;

use cilly::asm::Assembly;
use cilly::il_exporter::ILExporter;
use cilly::{Exporter, IlasmFlavour};
use db::{Database, Id, Query};
use ir::{CompileErrors, lower_ast};
use logos::Lexer;
use miette::Diagnostic;
use parsing::{Ast, ParseError, Parser, Span, Token, span};
use snafu::{ResultExt, Snafu};
use utils::CloneResultExt;

mod db;
mod diagnostic_chain;
mod highlighting;
mod ir;
mod parsing;
mod reporter;
mod utils;

#[derive(Clone, Debug, Diagnostic, Snafu)]
pub enum CompileError {
    #[snafu(display("IO error during IL export"))]
    ILExport { source: Arc<io::Error> },
    #[snafu(display("{errors:?}"))]
    CompilationFailed { errors: CompileErrors },
    #[snafu(display("failed to parse"))]
    ParseFailed {
        #[diagnostic_source]
        source: ParseError,
    },
    #[snafu(display("unexpected end of file"))]
    InvalidEof {
        #[diagnostic_source]
        source: ParseError,
        #[label("here")]
        span: Span,
    },
}

fn parse(query: &mut Query, source: Id<String>) -> Result<Ast, CompileError> {
    let source = query.get(source);
    let mut lexer = Lexer::<Token>::new(source);

    let mut parser = Parser::new();
    while let Some(tok) = lexer.next() {
        if matches!(tok, Ok(Token::Whitespace(_))) {
            continue;
        }

        if let Ok(tok) = tok {
            parser.parse(tok).context(ParseFailedSnafu)?;
        } else {
            parser
                .parse(Token::Invalid((lexer.span().into(), lexer.slice())))
                .context(ParseFailedSnafu)?;
        }
    }

    parser.end_of_input().context(InvalidEofSnafu {
        span: span(source.len() - 1, source.len() - 1),
    })
}

fn compile_assembly(
    query: &mut Query,
    asm: Id<Assembly>,
    source: Id<String>,
) -> Result<(), CompileError> {
    let ast = query.query(parse, (source,));

    let (asm, &mut ref ast) = query.get_disjoint((asm, ast)).unwrap();
    let ast = ast.clone_err()?;

    lower_ast(asm, ast).map_err(|errors| CompileError::CompilationFailed { errors })?;

    Ok(())
}

pub fn compile_dll(source: &str) -> Result<(), CompileError> {
    let mut db = Database::new();
    let src = db.root(source.to_string());
    let asm = db.root(Assembly::default());
    let result = db.query(compile_assembly, (asm, src));
    db.get(result).clone_err()?;

    let asm = db.get(asm);

    let mut exporter = ILExporter::new(IlasmFlavour::Modern, true);
    exporter
        .export(asm, Path::new("test.dll"))
        .map_err(Arc::new)
        .context(ILExportSnafu)?;

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::reporter::Reporter;
    use crate::{CompileError, compile_dll};
    use miette::{GraphicalTheme, NamedSource, Result, ThemeCharacters, ThemeStyles};
    use owo_colors::OwoColorize;

    #[test]
    fn make_dll() -> Result<(), ()> {
        miette::set_hook(Box::new(|_| {
            Box::new(
                Reporter::new()
                    .tab_width(2)
                    .with_links(true)
                    .with_show_related_as_nested(false)
                    .with_context_lines(3)
                    .with_theme(GraphicalTheme {
                        characters: ThemeCharacters {
                            error: "".to_string(),
                            ..ThemeCharacters::unicode()
                        },
                        styles: ThemeStyles::ansi(),
                    }),
            )
        }))
        .unwrap();

        let src = "
        func a() -> int => 12

        func morbius_sweep() => 400 % 7 + 20 / 5

        func munk() -> foo => ******1 + 1
        ";

        let result = compile_dll(src);

        match result {
            Ok(()) => Ok(()),
            Err(CompileError::CompilationFailed { errors }) => {
                let error_len = errors.errors.len();

                for error in errors.errors {
                    let error = miette::Report::new(error)
                        .with_source_code(NamedSource::new("foo.foo", src));
                    print!("{}{:?}", "Error:".red(), error);
                }

                println!(
                    "{}: failed to compile due to {} previous errors",
                    "error".red().bold(),
                    error_len.to_string().red().bold()
                );
                Err(())
            }
            Err(error) => {
                let error =
                    miette::Report::new(error).with_source_code(NamedSource::new("foo.foo", src));
                print!("{}{:?}", "Error:".red(), error);
                Err(())
            }
        }
    }
}
