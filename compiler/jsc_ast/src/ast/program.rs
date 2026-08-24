use crate::visit;
/// A simple representation of a JavaScript program, consisting of multiple modules.
///
/// We don't use the `swc` crate directly here, but rather define our own representation
/// since we don't support the `Script` case + our representation is simply a sorted
/// array of `Module` items.
#[derive(Debug)]
pub struct Program {
    pub modules: Vec<(String, swc_ecma_ast::Module)>,
}

impl Program {
    pub fn new(modules: Vec<(String, swc_ecma_ast::Module)>) -> Self {
        Self { modules }
    }

    pub fn visit<'ast>(&'ast self, visitor: &'ast mut impl visit::AstVisitor<'ast, (), ()>) {
        visitor.visit_program(self)
    }
}
