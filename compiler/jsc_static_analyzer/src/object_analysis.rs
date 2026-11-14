use crate::static_analyzer::StaticAnalyzer;

use jsc_ast::swc::visit::Visit;
use jsc_symbol_table::{ScopeKind, SymbolId};

/// Prelude functions the lowering of an object literal calls
const OBJECT_LITERAL_PRELUDE_FNS: [&str; 3] = [
    "gc_get_global_object_proto",
    "gc_alloc_object",
    "gc_add_key_value_to_obj",
];

pub fn collect_member_path(node: &jsc_ast::swc::ast::MemberExpr, path: &mut Vec<String>) -> bool {
    match &*node.obj {
        jsc_ast::swc::ast::Expr::Ident(ident) => path.push(ident.sym.to_string()),
        jsc_ast::swc::ast::Expr::Member(inner) => {
            if !collect_member_path(inner, path) {
                return false;
            }
        }
        _ => return false,
    }

    match &node.prop {
        jsc_ast::swc::ast::MemberProp::Ident(prop) => {
            path.push(prop.sym.to_string());
            true
        }
        _ => false,
    }
}

impl StaticAnalyzer<'_> {
    pub(crate) fn visit_object_lit_with_owner(
        &mut self,
        node: &jsc_ast::swc::ast::ObjectLit,
        owner: Option<SymbolId>,
    ) {
        for name in OBJECT_LITERAL_PRELUDE_FNS {
            let _ = self.symbol_table.add_prelude_reference(name);
        }

        let scope = self.symbol_table.enter_scope(ScopeKind::Object);

        if let Some(owner) = owner {
            self.symbol_table.set_child_scope(owner, scope);
        }

        for prop in &node.props {
            self.visit_prop_or_spread(prop);
        }

        self.symbol_table.leave_scope();
    }
}
