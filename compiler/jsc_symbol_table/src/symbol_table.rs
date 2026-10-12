use jsc_ast::swc::common::Span;

use crate::reference::Reference;
use crate::scope::{Scope, ScopeId, ScopeKind};
use crate::symbol::{Symbol, SymbolId, SymbolKind};

pub enum AddReferenceErr {
    CantFindSymbolInThisScope,
}

#[derive(Debug, Clone)]
pub struct SymbolTable {
    symbols: Vec<Symbol>,
    scopes: Vec<Scope>,
    references: Vec<Reference>,
    current_scope: ScopeId,
}

impl SymbolTable {
    pub fn new() -> Self {
        let scopes = vec![Scope::new_global_scope()];

        Self {
            symbols: Vec::new(),
            scopes: scopes.clone(),
            references: Vec::new(),
            current_scope: ScopeId(scopes.len() - 1),
        }
    }

    pub fn enter_scope(&mut self, kind: ScopeKind) -> ScopeId {
        let scope_id = ScopeId(self.scopes.len());

        self.scopes
            .push(Scope::new(scope_id, kind, Some(self.current_scope)));

        self.current_scope = scope_id;

        scope_id
    }

    pub fn leave_scope(&mut self) {
        let current_scope = self.scopes[self.current_scope.0].clone();
        if let Some(current_scope_parent_id) = current_scope.parent() {
            self.current_scope = current_scope_parent_id
        }
    }

    pub fn get_scope_by_id(&self, id: ScopeId) -> Scope {
        self.scopes[id.0].clone()
    }

    pub fn declare_value(&mut self, name: String, kind: SymbolKind, span: Span) -> SymbolId {
        let symbol_id = SymbolId(self.symbols.len());

        self.symbols.push(Symbol::new(
            symbol_id,
            name.clone(),
            kind,
            self.current_scope,
            span,
        ));

        self.scopes[self.current_scope.0]
            .value_bindings
            .insert(name, symbol_id);

        symbol_id
    }

    pub fn declare_type(&mut self, name: String, kind: SymbolKind, span: Span) -> SymbolId {
        let symbol_id = SymbolId(self.symbols.len());

        self.symbols.push(Symbol::new(
            symbol_id,
            name.clone(),
            kind,
            self.current_scope,
            span,
        ));

        self.scopes[self.current_scope.0]
            .type_bindings
            .insert(name, symbol_id);

        symbol_id
    }

    /// Add a reference to an existing symbol in the table.
    ///
    /// Note: to prevent hoisting missing symbols, declarations must be recorded first
    pub fn add_reference(&mut self, name: String) -> Result<(), AddReferenceErr> {
        let symbol = {
            self.traverse_upward_scopes_until(|scope| scope.value_bindings.contains_key(&name))
                .find_map(|scope| scope.value_bindings.get(&name).copied())
        };

        if let Some(symbol_id) = symbol {
            self.symbols[symbol_id.0].mark_referenced();

            self.references
                .push(Reference::new(name, self.current_scope, symbol_id));

            return Ok(());
        }
        Err(AddReferenceErr::CantFindSymbolInThisScope)
    }

    /// Traverse the scopes from `self.current_scope` upward until the predicate condition
    /// is met
    fn traverse_upward_scopes_until<'a, P>(
        &'a self,
        mut predicate: P,
    ) -> impl Iterator<Item = &'a Scope> + 'a
    where
        P: FnMut(&&Scope) -> bool + 'a,
    {
        let mut next = Some(self.current_scope);

        std::iter::from_fn(move || {
            let id = next?;
            let scope = &self.scopes[id.0];
            next = if predicate(&scope) {
                None
            } else {
                scope.parent()
            };

            Some(scope)
        })
    }

    pub fn symbols_where<P>(&self, predicate: P) -> impl Iterator<Item = &Symbol>
    where
        P: FnMut(&&Symbol) -> bool,
    {
        self.symbols.iter().filter(predicate)
    }

    /// Dump the whole symbol table state for debugging purposes.
    pub fn dump(&self) {
        println!("Scopes:");
        println!("{:<6} {:<15} {:<8}", "Id", "Kind", "Parent");
        println!("{}", "-".repeat(32));
        for scope in &self.scopes {
            let parent = scope
                .parent()
                .map(|id| id.0.to_string())
                .unwrap_or_else(|| "<None>".to_string());

            println!(
                "{:<6} {:<15} {:<8}",
                scope.id().0,
                scope.kind().to_string(),
                parent
            );
        }

        println!();
        println!("Symbols:");
        println!(
            "{:<6} {:<15} {:<15} {:<8} {:<10}",
            "Id", "Name", "Kind", "Scope", "Referenced"
        );
        println!("{}", "-".repeat(58));
        for symbol in &self.symbols {
            println!(
                "{:<6} {:<15} {:<15} {:<8} {:<10}",
                symbol.id().0,
                symbol.name(),
                symbol.kind(),
                symbol.scope().0,
                symbol.is_referenced()
            );
        }

        println!();
        println!("References:");
        println!("{:<6} {:<15} {:<8}", "Symbol", "Name", "Scope");
        println!("{}", "-".repeat(32));
        for reference in &self.references {
            println!(
                "{:<6} {:<15} {:<8}",
                reference.symbol().0,
                reference.name(),
                reference.scope().0
            );
        }

        println!();
        println!("Current scope: {}", self.current_scope.0);
    }
}

impl Default for SymbolTable {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {

    // Required for Span::dummy()
    use jsc_ast::swc::common::util::take::Take;

    use super::*;

    #[test]
    fn it_add_a_reference_to_an_existing_symbol() {
        let mut st = SymbolTable::new();

        st.declare_value(
            "variableName".to_string(),
            SymbolKind::ValueVar,
            Span::dummy(),
        );

        let new_ref = st.add_reference("variableName".to_string());

        assert!(new_ref.is_ok());
    }

    #[test]
    fn it_fails_to_add_a_reference_to_a_non_existing_symbol() {
        let mut st = SymbolTable::new();

        let new_ref = st.add_reference("variableName".to_string());

        assert!(new_ref.is_err());
    }

    #[test]
    fn it_finds_a_symbol_declared_in_an_outer_scope() {
        let mut st = SymbolTable::new();

        st.declare_value(
            "variableName".to_string(),
            SymbolKind::ValueVar,
            Span::dummy(),
        );

        st.enter_scope(ScopeKind::Block);

        let new_ref = st.add_reference("variableName".to_string());

        assert!(new_ref.is_ok());
    }

    #[test]
    fn it_picks_the_symbol_declared_in_the_inner_scope_when_shadowed() {
        let mut st = SymbolTable::new();

        st.declare_value(
            "variableName".to_string(),
            SymbolKind::ValueVar,
            Span::dummy(),
        );

        st.enter_scope(ScopeKind::Block);

        let inner_symbol = st.declare_value(
            "variableName".to_string(),
            SymbolKind::ValueFunction,
            Span::dummy(),
        );

        let new_ref = st.add_reference("variableName".to_string());

        assert!(new_ref.is_ok());

        let resolved_symbol = st.get_scope_by_id(st.current_scope).value_bindings["variableName"];

        assert_eq!(resolved_symbol.0, inner_symbol.0);
    }

    #[test]
    fn it_updates_the_current_scope_when_entering_and_leaving_scopes() {
        let mut st = SymbolTable::new();
        let global_scope = st.current_scope;

        let block_scope = st.enter_scope(ScopeKind::Block);

        assert_eq!(st.current_scope.0, block_scope.0);

        st.leave_scope();

        assert_eq!(st.current_scope.0, global_scope.0);
    }

    #[test]
    fn it_declares_a_type_in_the_type_bindings_only() {
        let mut st = SymbolTable::new();

        let type_symbol =
            st.declare_type("TypeName".to_string(), SymbolKind::TsType, Span::dummy());

        let scope = st.get_scope_by_id(st.current_scope);

        assert_eq!(scope.type_bindings["TypeName"].0, type_symbol.0);
        assert!(!scope.value_bindings.contains_key("TypeName"));
        assert!(st.add_reference("TypeName".to_string()).is_err());
    }

    #[test]
    fn it_marks_the_symbol_as_referenced_when_adding_a_reference() {
        let mut st = SymbolTable::new();

        st.declare_value(
            "variableName".to_string(),
            SymbolKind::ValueVar,
            Span::dummy(),
        );

        assert_eq!(st.symbols_where(|symbol| symbol.is_referenced()).count(), 0);

        assert!(st.add_reference("variableName".to_string()).is_ok());

        let referenced: Vec<_> = st
            .symbols_where(|symbol| symbol.is_referenced())
            .map(|symbol| symbol.name().to_string())
            .collect();

        assert_eq!(referenced, vec!["variableName".to_string()]);
    }
}
