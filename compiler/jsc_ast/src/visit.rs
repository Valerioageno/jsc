use swc_ecma_ast as ast;

/// Visitor trait for traversing the AST.
///
/// This trait allows for custom return type which is useful for codegeneration.
pub trait AstVisitor<'ast, ReturnValue, ReturnType>: Sized {
    fn visit_program(&mut self, program: &'ast crate::Program);
    fn visit_module_item(&self, module_item: &'ast ast::ModuleItem);
    fn visit_modules(&mut self, modules: &'ast [(String, ast::Module)]);
    fn visit_module(&self, module: &'ast ast::Module);
    fn visit_module_decl(&self, _decl: &'ast ast::ModuleDecl);
    fn visit_stmts(&self, stmts: &'ast [ast::Stmt]);
    fn visit_stmt(&self, stmt: &'ast ast::Stmt);
    fn visit_decl(&self, decl: &'ast ast::Decl);

    fn visit_ident(&self, ident: &'ast ast::Ident) -> ReturnValue;
    fn visit_expr(&self, expr: &'ast ast::Expr) -> ReturnValue;
    fn visit_pat(&self, pat: &'ast ast::Pat) -> ReturnValue;
    fn visit_block_stmt(&self, stmts: &'ast ast::BlockStmt);
    fn visit_member_expr(&self, member_expr: &'ast ast::MemberExpr) -> ReturnValue;
    fn visit_call_expr(&self, call_expr: &'ast ast::CallExpr) -> ReturnValue;

    /// Function declarations defined in typescript are considered
    /// function to be mapped at link time.
    fn visit_fn_decl(&self, fn_decl: &'ast ast::FnDecl);

    // Typescript
    fn visit_ts_type_ann(&self, type_ann: &'ast ast::TsTypeAnn) -> ReturnType;
    fn visit_ts_type(&self, ts_type: &'ast ast::TsType) -> ReturnType;
    fn visit_ts_keyword_type(&self, ts_keyword_type: &'ast ast::TsKeywordType) -> ReturnType;
}
