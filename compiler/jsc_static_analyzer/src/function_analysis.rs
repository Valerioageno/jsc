use crate::static_analyzer::StaticAnalyzer;

use jsc_ast::swc::ast::{Expr, IdentName, MemberExpr};
use jsc_ast::swc::visit::Visit;
use jsc_symbol_table::{ScopeKind, SymbolId, SymbolKind};

impl StaticAnalyzer<'_> {
    pub(crate) fn visit_function_scope(
        &mut self,
        function: &jsc_ast::swc::ast::Function,
        is_declare_only: bool,
    ) {
        self.symbol_table.enter_scope(ScopeKind::Function);

        for param in &function.params {
            if let jsc_ast::swc::ast::Pat::Ident(param_ident) = &param.pat {
                self.symbol_table
                    .declare_ident(param_ident, SymbolKind::FunctionArgument);

                if is_declare_only {
                    let _ = self.symbol_table.add_reference(param_ident.sym.to_string());
                }
            }
        }

        if let Some(body) = &function.body {
            self.visit_function_body(body);
        }

        self.symbol_table.leave_scope();
    }

    pub(crate) fn visit_member_assign(
        &mut self,
        owner: SymbolId,
        member: &MemberExpr,
        value: &Expr,
    ) {
        let Some(property) = member.prop.as_ident() else {
            return;
        };

        match self.symbol_table.symbol(owner).kind() {
            SymbolKind::ValueVar | SymbolKind::ObjIdent => {
                self.declare_function_property(owner, property, value)
            }
            _ => {}
        }
    }

    fn declare_function_property(&mut self, owner: SymbolId, property: &IdentName, value: &Expr) {
        match value {
            Expr::Fn(fn_expr) => {
                self.symbol_table.declare_member(
                    owner,
                    &property.sym,
                    property.span,
                    SymbolKind::ValueFunction,
                );
                self.visit_function_scope(&fn_expr.function, false);
            }
            value => {
                self.symbol_table.declare_member(
                    owner,
                    &property.sym,
                    property.span,
                    SymbolKind::ObjIdent,
                );
                self.visit_expr(value);
            }
        }
    }
}
