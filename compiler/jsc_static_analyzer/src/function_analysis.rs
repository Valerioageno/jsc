use crate::static_analyzer::StaticAnalyzer;

use jsc_ast::swc::visit::Visit;
use jsc_symbol_table::{ScopeKind, SymbolId, SymbolKind};

impl StaticAnalyzer<'_> {
    pub(crate) fn analyze_function(
        &mut self,
        node: &jsc_ast::swc::ast::Function,
        declare: bool,
        owner: Option<SymbolId>,
    ) {
        self.symbol_table.enter_scope(ScopeKind::Function);
        self.function_owners.push(owner);

        for param in &node.params {
            match &param.pat {
                jsc_ast::swc::ast::Pat::Ident(param_ident) => {
                    self.symbol_table
                        .declare_ident(param_ident, SymbolKind::FunctionArgument);

                    // If the function is just declared, all the arguments are automatically marked
                    // as referenced
                    if declare {
                        let _ = self.symbol_table.add_reference(param_ident.sym.to_string());
                    }
                }
                jsc_ast::swc::ast::Pat::Array(_) => {}
                _ => {}
            }
        }

        if let Some(body) = &node.body {
            self.visit_function_body(body);
        }
        self.function_owners.pop();
        self.symbol_table.leave_scope();
    }

    pub(crate) fn mark_enclosing_function_uses_this(&mut self) {
        if let Some(Some(owner)) = self.function_owners.last() {
            self.symbol_table.mark_uses_this(*owner);
        }
    }
}
