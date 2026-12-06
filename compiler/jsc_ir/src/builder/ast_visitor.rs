use jsc_abi::JSValue;
use jsc_ast::swc::visit::Visit;

use super::utils::const_eval;
use crate::IrBuilder;

impl Visit for IrBuilder<'_> {
    fn visit_module_item(&mut self, node: &jsc_ast::swc::ast::ModuleItem) {
        match node {
            jsc_ast::swc::ast::ModuleItem::ModuleDecl(module_decl) => {
                self.visit_module_decl(module_decl)
            }
            jsc_ast::swc::ast::ModuleItem::Stmt(stmt) => self.visit_stmt(stmt),
        }
    }

    fn visit_stmt(&mut self, node: &jsc_ast::swc::ast::Stmt) {
        if let jsc_ast::swc::ast::Stmt::Decl(decl) = node {
            self.visit_decl(decl);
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
        let Some(sym) = self
            .symbol_table
            .symbol_for_ident(&node.ident)
            .filter(|sym| sym.is_referenced())
        else {
            return;
        };

        self.lower_function(sym.name(), &node.function, node.declare, sym.id());
    }

    fn visit_var_decl(&mut self, node: &jsc_ast::swc::ast::VarDecl) {
        for declaration in &node.decls {
            let Some(ident) = declaration.name.as_ident() else {
                continue;
            };
            let Some(sym) = self.is_symbol_reference(&ident.id) else {
                continue;
            };
            let Some(value) = declaration.init.as_deref().and_then(const_eval) else {
                continue;
            };

            self.bind_const_global(&sym, JSValue::from_f64(value));
        }
    }
}
