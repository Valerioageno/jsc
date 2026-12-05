use crate::static_analyzer::StaticAnalyzer;

use jsc_ast::swc::visit::Visit;
use jsc_symbol_table::{ScopeKind, SymbolId};

/// Prelude functions the lowering of an object literal calls
const OBJECT_LITERAL_PRELUDE_FNS: [&str; 3] = [
    "gc_get_global_object_proto",
    "gc_alloc_object",
    "gc_add_key_value_to_obj",
];

impl StaticAnalyzer<'_> {
    pub(crate) fn analyze_assigned_member(
        &mut self,
        node: &jsc_ast::swc::ast::MemberExpr,
    ) -> Option<SymbolId> {
        let (Some(object), Some(property)) = (node.obj.as_ident(), node.prop.as_ident()) else {
            return None;
        };

        if self
            .symbol_table
            .add_reference(object.sym.to_string())
            .is_err()
        {
            self.error(object.span, &format!("Symbol \"{}\" not found", object.sym));
            return None;
        }

        let member = self
            .symbol_table
            .declare_member(&object.sym, &property.sym, property.span);

        if member.is_err() {
            self.error(
                node.span,
                &format!("Cannot assign property \"{}\"", property.sym),
            );
        }

        member.ok()
    }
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
