use crate::{Ident, Program, Stmt};

pub trait AstVisitor<'ast, ReturnType>: Sized {
    fn visit_program(&mut self, program: &'ast Program) -> ReturnType;
    fn visit_ident(&mut self, ident: &'ast Ident) -> ReturnType;
    fn visit_stmt(&mut self, stmt: &'ast Stmt) -> ReturnType;
}
