use crate::{Decl, Expr, Ident, Pat, Program, Stmt};

pub trait AstVisitor<'ast, ReturnType>: Sized {
    fn visit_program(&self, program: &'ast Program) -> ReturnType;
    fn visit_ident(&self, ident: &'ast Ident) -> ReturnType;
    fn visit_stmt(&self, stmt: &'ast Stmt) -> ReturnType;
    fn visit_expr(&self, expr: &'ast Expr) -> ReturnType;
    fn visit_decl(&self, decl: &'ast Decl) -> ReturnType;
    fn visit_pat(&self, pat: &'ast Pat) -> ReturnType;
}
