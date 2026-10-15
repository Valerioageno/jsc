use jsc_ast::swc::ast::CallExpr;
use jsc_ast::swc::visit::Visit;
use jsc_symbol_table::{ScopeKind, SymbolKind};

use crate::static_analyzer::StaticAnalyzer;

impl<'a> Visit for StaticAnalyzer<'a> {
    fn visit_module(&mut self, node: &jsc_ast::swc::ast::Module) {
        let filename = self.source_map.span_to_filename(node.span);

        let is_prelude = filename.to_string().starts_with("jsc://");

        if is_prelude {
            self.symbol_table.enter_scope(ScopeKind::PreludeModule);
        } else {
            self.symbol_table.enter_scope(ScopeKind::Module);
        }

        self.visit_module_items(&node.body);

        self.symbol_table.leave_scope();
    }

    fn visit_module_items(&mut self, node: &[jsc_ast::swc::ast::ModuleItem]) {
        for item in node {
            self.visit_module_item(item);
        }
    }

    fn visit_module_item(&mut self, node: &jsc_ast::swc::ast::ModuleItem) {
        match node {
            jsc_ast::swc::ast::ModuleItem::ModuleDecl(module_decl) => {
                self.visit_module_decl(module_decl)
            }
            jsc_ast::swc::ast::ModuleItem::Stmt(stmt) => self.visit_stmt(stmt),
        }
    }

    fn visit_stmt(&mut self, node: &jsc_ast::swc::ast::Stmt) {
        match node {
            jsc_ast::swc::ast::Stmt::Decl(decl) => self.visit_decl(decl),
            jsc_ast::swc::ast::Stmt::Expr(expr_stmt) => self.visit_expr_stmt(expr_stmt),
            _ => {}
        }
    }

    fn visit_expr_stmt(&mut self, node: &jsc_ast::swc::ast::ExprStmt) {
        self.visit_expr(&node.expr);
    }

    fn visit_expr(&mut self, node: &jsc_ast::swc::ast::Expr) {
        match node {
            jsc_ast::swc::ast::Expr::Ident(ident) => self.visit_ident(ident),
            jsc_ast::swc::ast::Expr::Assign(_) => {}
            jsc_ast::swc::ast::Expr::Call(call_expr) => self.visit_call_expr(call_expr),
            _ => {}
        }
    }

    fn visit_call_expr(&mut self, node: &CallExpr) {
        for arg in &node.args {
            self.visit_expr_or_spread(arg);
        }
    }

    fn visit_expr_or_spread(&mut self, node: &jsc_ast::swc::ast::ExprOrSpread) {
        self.visit_expr(&node.expr);
    }

    fn visit_ident(&mut self, node: &jsc_ast::swc::ast::Ident) {
        if self
            .symbol_table
            .add_reference(node.sym.to_string())
            .is_err()
        {
            self.error(node.span, &format!("Symbol \"{}\" not found", node.sym));
        }
    }

    fn visit_decl(&mut self, node: &jsc_ast::swc::ast::Decl) {
        match node {
            jsc_ast::swc::ast::Decl::Var(var_decl) => self.visit_var_decl(var_decl),
            jsc_ast::swc::ast::Decl::Class(_) => {}
            _ => {}
        }
    }

    fn visit_var_decl(&mut self, node: &jsc_ast::swc::ast::VarDecl) {
        for declaration in &node.decls {
            if let Some(name) = declaration.name.as_ident() {
                self.symbol_table.declare_value(
                    name.sym.to_string(),
                    SymbolKind::ValueVar,
                    declaration.span,
                );
            }

            if let Some(expr) = &declaration.init {
                self.visit_expr(expr);
            }
        }
    }

    fn visit_module_decl(&mut self, _node: &jsc_ast::swc::ast::ModuleDecl) {}

    fn visit_var_declarator(&mut self, node: &jsc_ast::swc::ast::VarDeclarator) {
        if let Some(name) = node.name.as_ident() {
            self.symbol_table
                .declare_value(name.to_string(), SymbolKind::ValueVar, node.span);
        }
    }
}
