use crate::declarations::Decl;
use crate::expressions::Expr;
use jsc_common::Span;

#[derive(Debug)]
pub struct Program {
    pub span: Span,

    pub body: Vec<Stmt>,
}

impl Program {
    pub fn visit<'ast, V: crate::AstVisitor<'ast, ReturnType>, ReturnType>(
        &'ast self,
        visitor: &V,
    ) -> ReturnType {
        visitor.visit_program(self)
    }
}

impl Program {
    pub fn new(span: Span, body: Vec<Stmt>) -> Self {
        Self { span, body }
    }
}

#[derive(Debug)]
pub enum Stmt {
    Decl(Decl),
    Expr(ExprStmt),
}

#[derive(Debug)]
pub struct ExprStmt {
    pub span: Span,
    pub expr: Box<Expr>,
}
