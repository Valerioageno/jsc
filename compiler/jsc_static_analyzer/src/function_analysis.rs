use crate::static_analyzer::StaticAnalyzer;

use jsc_ast::swc::visit::Visit;
use jsc_symbol_table::{ScopeKind, SymbolKind};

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
}
