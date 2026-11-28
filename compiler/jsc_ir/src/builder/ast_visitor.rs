use jsc_abi::JSValue;
use jsc_ast::swc::visit::Visit;

use crate::{IrBuilder, Operand, Terminator, Ty};

use super::fn_ctx::FnCtx;
use super::utils::const_eval;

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
        let symbol = self.symbol_table.symbol_for_ident(&node.ident);

        if let Some(sym) = symbol
            && sym.is_referenced()
        {
            let function = self.create_function((sym.name(), node).into());
            self.functions.insert(sym.id(), function);

            let block = self.create_block(function, "entry");

            let mut ctx = FnCtx::new(function, block);

            // Params are `local` in the IR
            for param in &node.function.params {
                let Some(ident) = param.pat.as_ident() else {
                    continue;
                };
                let name = ident.id.sym.to_string();
                let ty = Ty::from(&ident.type_ann);

                let local = self.create_local(&ctx, name, ty);

                self.ir
                    .current_module_mut()
                    .function_mut(function)
                    .add_parameter(local);

                if let Some(sym) = self.symbol_table.symbol_for_ident(&ident.id) {
                    ctx.register_local(sym.id(), local);
                }
            }

            if node.declare {
                return;
            };

            if let Some(body) = &node.function.body {
                self.lower_fn_body(&mut ctx, body);
            }

            if self
                .ir
                .current_module_mut()
                .block(block)
                .terminator()
                .is_none()
            {
                let ret_type = Ty::from(&node.function.return_type);

                match ret_type {
                    Ty::Void => self.terminate(&ctx, Terminator::void()),
                    _ => self.terminate(
                        &ctx,
                        Terminator::Return {
                            op: Operand::Value(JSValue::UNDEFINED),
                        },
                    ),
                }
            }
        }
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
