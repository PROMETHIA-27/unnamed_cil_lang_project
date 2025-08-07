#![feature(try_blocks, unsafe_cell_access)]

use std::io;
use std::path::Path;
use std::sync::Arc;

use aether_qcf::{QueryKey, qcf_database};
use cilly::asm::Assembly;
use cilly::il_exporter::ILExporter;
use cilly::{Exporter, IlasmFlavour, MethodDef};
use db::{DatabaseItem, Id};
use ir::{CompileErrors, lower_ast};
use logos::Lexer;
use miette::Diagnostic;
use parsing::{Ast, Const, Expr, FunctionDef, Item, ParseError, Parser, Span, Token, span};
use snafu::{ResultExt, Snafu};

mod diagnostic_chain;
mod highlighting;
mod ir;
mod parsing;
mod reporter;
mod utils;

#[qcf_database]
#[types(
    intern(String),
    Ast,
    Item,
    FunctionDef,
    Expr,
    intern(Const),
    Option<MethodDef>,
    Vec<MethodDef>,
    Vec<Id<Item>>,
)]
pub struct Database;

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

// TODO: Catch and report queries that return nothing
// TODO: Track queries that access unreported Ids
const parse_QUERY_ID: QueryKey = QueryKey {
    file: file!(),
    line: line!(),
    column: column!(),
};
macro_rules! parse {
    ($_0:expr) => {{
        use aether_qcf::QueryResult;

        let _0: Id<String> = $_0;
        let key = db::MemoKey {
            query: parse_QUERY_ID,
            args: ::std::vec![_0.typeless()],
        };

        if let ::std::option::Option::Some(memoized) =
            db::Database_INSTANCE.memo.read(&key, |_, id| *id)
        {
            ::aether_qcf::QueryResult::wrap(memoized.typed().unwrap())
        } else {
            let last = db::Database_QUERY_STACK.replace(::std::option::Option::Some(key));
            let identifier = db::DatabaseQueryIdentifier { last };
            let result = $crate::parse(_0).extract();
            identifier.end_with(result);
            result
        }
    }};
}
fn parse(source: Id<String>) -> Result<Id<Ast>, CompileError> {
    let mut lexer = Lexer::<Token>::new(&source);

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

    parser
        .end_of_input()
        .map(|it| it.alloc())
        .context(InvalidEofSnafu {
            span: span(source.len() - 1, source.len() - 1),
        })
}

fn compile_assembly(
    asm: &mut Assembly,
    source: Id<String>,
) -> Result<Id<Vec<MethodDef>>, CompileError> {
    query!(source);

    let ast = parse!(source)?;

    let defs = lower_ast(asm, ast).map_err(|errors| CompileError::CompilationFailed { errors })?;

    Ok(defs)
}

pub fn compile_dll(source: &str) -> Result<(), CompileError> {
    let src = source.to_string().alloc();
    let mut asm = Assembly::default();
    let defs = compile_assembly(&mut asm, src)?;

    for def in &*defs {
        asm.new_method(def.clone());
    }

    let mut exporter = ILExporter::new(IlasmFlavour::Modern, true);
    exporter
        .export(&asm, Path::new("test.dll"))
        .map_err(Arc::new)
        .context(ILExportSnafu)?;

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::reporter::Reporter;
    use crate::{CompileError, compile_dll};
    use miette::{GraphicalTheme, NamedSource, Result, ThemeCharacters, ThemeStyles};
    use owo_colors::{OwoColorize, Style};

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
                        styles: ThemeStyles {
                            help: Style::new().bold().bright_cyan(),
                            ..ThemeStyles::ansi()
                        },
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
