use swc_ecma_ast as ast;

/// Visitor trait for traversing the AST.
///
/// This trait allows for custom return type which is useful for codegeneration.
pub trait AstVisitor<'ast, ReturnType>: Sized {
    fn visit_program(&self, program: &'ast crate::Program);
    fn visit_module_item(&self, module_item: &'ast ast::ModuleItem);
    fn visit_modules(&self, modules: &'ast [ast::Module]);
    fn visit_module(&self, module: &'ast ast::Module);
    fn visit_stmts(&self, stmts: &'ast [ast::Stmt]);

    fn visit_ident(&self, ident: &'ast ast::Ident) -> ReturnType;
    fn visit_stmt(&self, stmt: &'ast ast::Stmt) -> ReturnType;
    fn visit_expr(&self, expr: &'ast ast::Expr) -> ReturnType;
    fn visit_decl(&self, decl: &'ast ast::Decl) -> ReturnType;
    fn visit_pat(&self, pat: &'ast ast::Pat) -> ReturnType;
}
