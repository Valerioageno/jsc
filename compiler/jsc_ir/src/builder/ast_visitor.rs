use jsc_ast::swc::transform_base::rename::RenamedVariable;
use jsc_ast::swc::visit::Visit;
use jsc_symbol_table::ScopeKind;

use crate::{Global, IrBuilder, Ty};

use super::lowering::LoweredExpr;

impl Visit for IrBuilder<'_> {
    fn visit_module_item(&mut self, node: &jsc_ast::swc::ast::ModuleItem) {
        match node {
            jsc_ast::swc::ast::ModuleItem::ModuleDecl(_) => {}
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
            jsc_ast::swc::ast::Expr::Call(call_expr) => self.visit_call_expr(call_expr),
            jsc_ast::swc::ast::Expr::Object(_) => {}
            _ => {}
        }
    }

    fn visit_call_expr(&mut self, node: &jsc_ast::swc::ast::CallExpr) {
        if let Some(instruction) = self.lower_call(node) {
            self.append_instruction(instruction);
        }
    }

    fn visit_decl(&mut self, node: &jsc_ast::swc::ast::Decl) {
        match node {
            jsc_ast::swc::ast::Decl::Var(var_decl) => self.visit_var_decl(var_decl),
            jsc_ast::swc::ast::Decl::Class(_) => {}
            jsc_ast::swc::ast::Decl::Fn(fn_decl) => self.visit_fn_decl(fn_decl),
            _ => {}
        }
    }

    fn visit_fn_decl(&mut self, node: &jsc_ast::swc::ast::FnDecl) {
        if node.declare {
            let symbol = self
                .symbol_table
                .get_symbol_by_ast_id(node.ident.sym.to_id());

            if let Some(sym) = symbol
                && sym.is_referenced()
            {
                let function = self.create_function((sym.name(), node).into());
                self.functions.insert(sym.id(), function);
            }
        }
    }

    fn visit_var_decl(&mut self, node: &jsc_ast::swc::ast::VarDecl) {
        for declaration in &node.decls {
            let symbol = declaration
                .name
                .as_ident()
                .map(|name| self.symbol_table.get_symbol_by_ast_id(name.sym.to_id()));

            if let Some(Some(sym)) = symbol
                && sym.is_referenced()
                && let Some(expr) = declaration.init.clone()
            {
                let value = Self::lower_expr(&expr);

                if let LoweredExpr::Number(num) = value {
                    let global = Global::new(sym.name().to_string(), Ty::F64, num);
                    match self.symbol_table.scope(sym.scope()).kind() {
                        ScopeKind::Module => {
                            let global = self.create_global(global);
                            self.globals.insert(sym.id(), global);
                        }
                        ScopeKind::GlobalScope => {}
                        ScopeKind::PreludeModule => {}
                        ScopeKind::Function => {}
                        _ => {}
                    }
                }
            }
        }
    }
}
