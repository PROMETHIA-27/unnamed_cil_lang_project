use cilly::cilnode::MethodKind;
use cilly::{
    Assembly, BasicBlock, BinOp, CILNode, CILRoot, FnSig, Int, Interned, MethodDef, MethodImpl,
};
use miette::Diagnostic;
use snafu::{ResultExt, Snafu};

use crate::db::{Id, query};
use crate::parsing::{
    Ast, Const, Expr, ExprError, FunctionDef, FunctionDefError, Item, ParseError,
};

#[derive(Clone, Debug)]
pub struct CompileErrors {
    pub errors: Vec<CompileAstError>,
}

#[derive(Clone, Debug, Diagnostic, Snafu)]
pub enum CompileAstError {
    #[snafu(display("invalid top-level item"))]
    Item {
        #[diagnostic_source]
        source: ParseError,
    },
    #[snafu(transparent)]
    #[diagnostic(transparent)]
    FunctionDef {
        #[diagnostic_source]
        source: CompileFunctionDefError,
    },
    #[snafu(transparent)]
    #[diagnostic(transparent)]
    FunctionDefParse {
        #[diagnostic_source]
        source: FunctionDefError,
    },
}

pub fn lower_ast(asm: &mut Assembly, ast: Id<Ast>) -> Result<Id<Vec<MethodDef>>, CompileErrors> {
    query!(ast);

    let mut errors = None;
    let mut defs = vec![];

    let mut post_error = |error: CompileAstError| match &mut errors {
        None => {
            errors = Some(CompileErrors {
                errors: vec![error],
            })
        }
        Some(errors) => errors.errors.push(error),
    };

    let mut post_generic_errors = true;
    for &item in &*ast.items {
        if let Item::Error(parse_error) = &*item {
            if post_generic_errors {
                post_error(CompileAstError::Item {
                    source: parse_error.clone(),
                });

                post_generic_errors = false;
            }

            continue;
        }

        match lower_item(asm, item) {
            Ok(item) => {
                if let Some(def) = &*item {
                    defs.push(def.clone())
                }
                post_generic_errors = true;
            }
            Err(err) => {
                post_error(err);
                post_generic_errors = false;
            }
        }
    }

    match errors {
        Some(errors) => Err(errors),
        None => Ok(defs.alloc()),
    }
}

fn lower_item(
    asm: &mut Assembly,
    item: Id<Item>,
) -> Result<Id<Option<MethodDef>>, CompileAstError> {
    query!(item);

    Ok(match &*item {
        Item::FunctionDef(def) => Some(lower_function_def(asm, *def)?).alloc(),
        Item::FunctionDefError(err) => Err(err.clone())?,
        Item::Error(err) => Err(err.clone()).context(ItemSnafu)?,
    })
}

pub struct BlockIdCounter(u32);

impl BlockIdCounter {
    pub fn alloc(&mut self) -> u32 {
        let id = self.0;
        self.0 += 1;
        id
    }
}

#[derive(Clone, Debug, Diagnostic, Snafu)]
#[snafu(display("failed to compile function definition"))]
pub struct CompileFunctionDefError {
    #[diagnostic_source]
    source: ExprError,
}

pub fn lower_function_def(
    asm: &mut Assembly,
    def: Id<FunctionDef>,
) -> Result<MethodDef, CompileFunctionDefError> {
    let mut block_id = BlockIdCounter(0);

    let mut body = MethodImpl::MethodBody {
        blocks: vec![],
        locals: vec![],
    };

    let root = match lower_expr(asm, def.body).context(CompileFunctionDefSnafu)? {
        CilNodeOrRoot::Node(interned) => asm.alloc_root(CILRoot::Ret(interned)),
        CilNodeOrRoot::Root(interned) => interned,
    };

    body.blocks_mut()
        .unwrap()
        .insert(0, BasicBlock::new(vec![root], block_id.alloc(), None));

    let def = MethodDef::new(
        cilly::Access::Public,
        asm.main_module(),
        asm.alloc_string(def.name.to_string()),
        asm.alloc_sig(FnSig::new([], Int::I32.into())),
        MethodKind::Static,
        body,
        vec![],
    );

    Ok(def)
}

pub enum CilNodeOrRoot {
    Node(Interned<CILNode>),
    Root(Interned<CILRoot>),
}

impl CilNodeOrRoot {
    pub fn unwrap_node(&self) -> Interned<CILNode> {
        match self {
            CilNodeOrRoot::Node(node) => *node,
            _ => panic!(),
        }
    }

    pub fn unwrap_root(&self) -> Interned<CILRoot> {
        match self {
            CilNodeOrRoot::Root(root) => *root,
            _ => panic!(),
        }
    }
}

pub fn lower_expr(asm: &mut Assembly, expr: Id<Expr>) -> Result<CilNodeOrRoot, ExprError> {
    Ok(match &*expr {
        &Expr::Literal(value) => {
            CilNodeOrRoot::Node(asm.alloc_node(CILNode::Const(Box::new(match &*value {
                Const::Number(value) => cilly::Const::I32(value.parse().unwrap()),
            }))))
        }
        &Expr::Return(Some(value)) => {
            let return_value = lower_expr(asm, value)?.unwrap_node();
            CilNodeOrRoot::Root(asm.alloc_root(CILRoot::Ret(return_value)))
        }
        &Expr::Return(None) => CilNodeOrRoot::Root(asm.alloc_root(CILRoot::VoidRet)),
        &Expr::Add(lhs, rhs) => {
            let lhs = lower_expr(asm, lhs)?.unwrap_node();
            let rhs = lower_expr(asm, rhs)?.unwrap_node();
            CilNodeOrRoot::Node(asm.alloc_node(CILNode::BinOp(lhs, rhs, BinOp::Add)))
        }
        &Expr::Subtract(lhs, rhs) => {
            let lhs = lower_expr(asm, lhs)?.unwrap_node();
            let rhs = lower_expr(asm, rhs)?.unwrap_node();
            CilNodeOrRoot::Node(asm.alloc_node(CILNode::BinOp(lhs, rhs, BinOp::Sub)))
        }
        &Expr::Multiply(lhs, rhs) => {
            let lhs = lower_expr(asm, lhs)?.unwrap_node();
            let rhs = lower_expr(asm, rhs)?.unwrap_node();
            CilNodeOrRoot::Node(asm.alloc_node(CILNode::BinOp(lhs, rhs, BinOp::Mul)))
        }
        &Expr::Divide(lhs, rhs) => {
            let lhs = lower_expr(asm, lhs)?.unwrap_node();
            let rhs = lower_expr(asm, rhs)?.unwrap_node();
            CilNodeOrRoot::Node(asm.alloc_node(CILNode::BinOp(lhs, rhs, BinOp::Div)))
        }
        &Expr::Modulo(lhs, rhs) => {
            let lhs = lower_expr(asm, lhs)?.unwrap_node();
            let rhs = lower_expr(asm, rhs)?.unwrap_node();
            CilNodeOrRoot::Node(asm.alloc_node(CILNode::BinOp(lhs, rhs, BinOp::Rem)))
        }
        Expr::Error(err) => Err(err.clone())?,
    })
}
