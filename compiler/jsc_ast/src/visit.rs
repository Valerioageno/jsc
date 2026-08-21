use swc_ecma_ast as ast;

/// Visitor trait for traversing the AST.
///
/// This trait allows for custom return type which is useful for codegeneration.
pub trait AstVisitor<'ast, ReturnValue, ReturnType>: Sized {
    fn visit_program(&mut self, program: &'ast crate::Program);
    fn visit_module_item(&mut self, module_item: &'ast ast::ModuleItem);
    fn visit_modules(&mut self, modules: &'ast [(String, ast::Module)]);
    fn visit_module(&mut self, module: &'ast ast::Module);
    fn visit_module_decl(&mut self, _decl: &'ast ast::ModuleDecl);
    fn visit_stmts(&mut self, stmts: &'ast [ast::Stmt]);
    fn visit_stmt(&mut self, stmt: &'ast ast::Stmt);
    fn visit_return_stmt(&mut self, stmt: &'ast ast::ReturnStmt);
    fn visit_if_stmt(&mut self, stmt: &'ast ast::IfStmt);
    fn visit_decl(&mut self, decl: &'ast ast::Decl);
    fn visit_var_declarators(&mut self, decls: &'ast [ast::VarDeclarator]);
    fn visit_var_declarator(&mut self, decls: &'ast ast::VarDeclarator);

    fn visit_ident(&mut self, ident: &'ast ast::Ident) -> ReturnValue;
    fn visit_expr(&mut self, expr: &'ast ast::Expr) -> ReturnValue;
    fn visit_pat(&mut self, pat: &'ast ast::Pat) -> ReturnValue;
    fn visit_block_stmt(&mut self, stmts: &'ast ast::BlockStmt);
    fn visit_member_expr(&mut self, member_expr: &'ast ast::MemberExpr) -> ReturnValue;
    fn visit_call_expr(&mut self, call_expr: &'ast ast::CallExpr) -> ReturnValue;
    fn visit_indirect_call_expr(
        &mut self,
        call_expr: &'ast ast::CallExpr,
        member: &'ast ast::MemberExpr,
        object_name: &str,
    ) -> ReturnValue;
    fn visit_object_lit(&mut self, obj: &'ast ast::ObjectLit) -> ReturnValue;
    fn visit_assign_expr(&mut self, assign_expr: &'ast ast::AssignExpr) -> ReturnValue;

    fn visit_fn_decl(&mut self, fn_decl: &'ast ast::FnDecl);
    fn visit_fn_expr(&mut self, fn_expr: &'ast ast::FnExpr, name: &str) -> ReturnValue;

    fn visit_ts_type_ann(&mut self, type_ann: &'ast ast::TsTypeAnn) -> ReturnType;
    fn visit_ts_type(&mut self, ts_type: &'ast ast::TsType) -> ReturnType;
    fn visit_ts_keyword_type(&mut self, ts_keyword_type: &'ast ast::TsKeywordType) -> ReturnType;
}
