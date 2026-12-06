use std::collections::HashMap;

use jsc_ast::swc::ast::Ident;
use jsc_ast::swc::common::Span;

use crate::binding_key::BindingKey;
use crate::reference::Reference;
use crate::scope::{Scope, ScopeId, ScopeKind};
use crate::symbol::{Symbol, SymbolId, SymbolKind};

pub enum SymbolLookupError {
    CantFindSymbolInThisScope,
}

#[derive(Debug, Clone)]
pub struct SymbolTable {
    symbols: Vec<Symbol>,
    scopes: Vec<Scope>,
    references: Vec<Reference>,
    current_scope: ScopeId,
    bindings: HashMap<BindingKey, SymbolId>,
}

impl SymbolTable {
    pub fn new() -> Self {
        let scopes = vec![Scope::new_global_scope()];

        Self {
            symbols: Vec::new(),
            scopes: scopes.clone(),
            references: Vec::new(),
            current_scope: ScopeId(scopes.len() - 1),
            bindings: HashMap::new(),
        }
    }

    pub fn symbol(&self, symbol: SymbolId) -> Symbol {
        self.symbols[symbol.0].clone()
    }

    /// Return the Symbol of a member given it's full path
    /// ie. `vec!["obj", "field1", "field2"]` -> `field2's Symbol`
    pub fn resolve_member_path(&self, root: SymbolId, rest: &[String]) -> Option<SymbolId> {
        rest.iter()
            .try_fold(root, |owner, segment| self.child_symbol(owner, segment))
    }

    /// Declare an object member lazily, ie `const x = {}; x.a = 2`
    pub fn declare_member(
        &mut self,
        owner: SymbolId,
        name: &str,
        span: Span,
        kind: SymbolKind,
    ) -> SymbolId {
        let scope = match self.symbols[owner.0].child_scope() {
            Some(scope) => scope,
            None => {
                let scope = ScopeId(self.scopes.len());
                self.scopes.push(Scope::new(
                    scope,
                    ScopeKind::Object,
                    Some(self.symbols[owner.0].scope()),
                ));
                self.symbols[owner.0].set_child_scope(scope);
                scope
            }
        };

        let symbol_id = SymbolId(self.symbols.len());
        self.symbols
            .push(Symbol::new(symbol_id, name.to_string(), kind, scope, span));
        self.scopes[scope.0]
            .value_bindings
            .insert(name.to_string(), symbol_id);

        symbol_id
    }

    pub fn set_symbol_kind(&mut self, symbol: SymbolId, kind: SymbolKind) {
        self.symbols[symbol.0].set_kind(kind);
    }

    pub fn child_symbol(&self, owner: SymbolId, name: &str) -> Option<SymbolId> {
        let scope = self.symbols[owner.0].child_scope()?;
        self.scopes[scope.0].value_bindings.get(name).copied()
    }

    pub fn symbol_for_ident(&self, ident: &Ident) -> Option<Symbol> {
        let symbol_id = self.bindings.get(&BindingKey::from(ident))?;
        Some(self.symbols[symbol_id.0].clone())
    }

    pub fn set_child_scope(&mut self, symbol: SymbolId, scope: ScopeId) {
        self.symbols[symbol.0].set_child_scope(scope);
    }

    pub fn enter_scope(&mut self, kind: ScopeKind) -> ScopeId {
        let scope_id = ScopeId(self.scopes.len());

        self.scopes
            .push(Scope::new(scope_id, kind, Some(self.current_scope)));

        self.current_scope = scope_id;

        scope_id
    }

    pub fn resolve_path(&self, path: &[String]) -> Option<SymbolId> {
        let (first, rest) = path.split_first()?;
        let mut symbol = self.lookup_value(self.current_scope, first)?;

        for segment in rest {
            let scope = self.symbols[symbol.0].child_scope()?;
            symbol = *self.scopes[scope.0].value_bindings.get(segment)?;
        }
        Some(symbol)
    }

    fn lookup_value(&self, from: ScopeId, name: &str) -> Option<SymbolId> {
        self.scope_chain(from)
            .find_map(|scope| scope.value_bindings.get(name).copied())
    }

    fn scope_chain(&self, from: ScopeId) -> impl Iterator<Item = &Scope> + '_ {
        let mut next = Some(from);

        std::iter::from_fn(move || {
            let scope = &self.scopes[next?.0];
            next = scope.parent();
            Some(scope)
        })
    }

    pub fn leave_scope(&mut self) {
        let current_scope = self.scopes[self.current_scope.0].clone();
        if let Some(current_scope_parent_id) = current_scope.parent() {
            self.current_scope = current_scope_parent_id
        }
    }

    pub fn scope(&self, id: ScopeId) -> Scope {
        self.scopes[id.0].clone()
    }

    pub fn declare_ident(&mut self, ident: &Ident, kind: SymbolKind) -> SymbolId {
        self.declare(
            ident.sym.to_string(),
            kind,
            ident.span,
            Some(BindingKey::from(ident)),
        )
    }

    pub fn declare_property(&mut self, name: &str, span: Span) -> SymbolId {
        self.declare(name.to_string(), SymbolKind::ObjIdent, span, None)
    }

    pub(crate) fn declare(
        &mut self,
        name: String,
        kind: SymbolKind,
        span: Span,
        key: Option<BindingKey>,
    ) -> SymbolId {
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

        if let Some(key) = key {
            self.bindings.insert(key, symbol_id);
        }

        symbol_id
    }

    /// Declare a namespace in the current scope whose members live in `scope`
    pub fn declare_namespace(&mut self, name: &str, span: Span, scope: ScopeId) -> SymbolId {
        let id = self.declare(name.to_string(), SymbolKind::Namespace, span, None);
        self.symbols[id.0].set_child_scope(scope);
        id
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

    fn find_symbol_from_current_scope(&self, name: &str) -> Result<SymbolId, SymbolLookupError> {
        self.lookup_value(self.current_scope, name)
            .ok_or(SymbolLookupError::CantFindSymbolInThisScope)
    }

    pub fn add_nested_reference(&mut self, path: &[String]) -> Result<(), SymbolLookupError> {
        let first_segment = path
            .first()
            .ok_or(SymbolLookupError::CantFindSymbolInThisScope)?;
        let mut symbol = self.find_symbol_from_current_scope(first_segment)?;

        self.record_reference(first_segment, symbol);

        for path_segment in &path[1..] {
            let scope_id = self.symbols[symbol.0]
                .child_scope()
                .ok_or(SymbolLookupError::CantFindSymbolInThisScope)?;
            symbol = *self.scopes[scope_id.0]
                .value_bindings
                .get(path_segment)
                .ok_or(SymbolLookupError::CantFindSymbolInThisScope)?;

            self.record_reference(path_segment, symbol);
        }

        Ok(())
    }

    /// Add a reference to an existing symbol in the table.
    ///
    /// Note: to prevent hoisting missing symbols, declarations must be recorded first
    pub fn add_reference(&mut self, name: String) -> Result<(), SymbolLookupError> {
        let symbol = self.find_symbol_from_current_scope(&name)?;
        self.record_reference(&name, symbol);
        Ok(())
    }

    /// The symbol of a value declared at the top level of a prelude module
    pub fn prelude_symbol(&self, name: &str) -> Option<SymbolId> {
        self.scopes
            .iter()
            .filter(|scope| scope.kind() == ScopeKind::PreludeNamespace)
            .find_map(|scope| scope.value_bindings.get(name).copied())
    }

    /// The IR lowering phase might depend on functions that are never really referenced
    /// This function forces their reference
    pub fn add_prelude_reference(&mut self, name: &str) -> Result<(), SymbolLookupError> {
        let symbol = self
            .prelude_symbol(name)
            .ok_or(SymbolLookupError::CantFindSymbolInThisScope)?;

        self.record_reference(name, symbol);
        Ok(())
    }

    fn record_reference(&mut self, name: &str, symbol: SymbolId) {
        self.symbols[symbol.0].mark_referenced();
        self.references
            .push(Reference::new(name.to_string(), self.current_scope, symbol));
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
                "{:<6} {:<15.15} {:<8}",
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
                "{:<6} {:<15.15} {:<15.15} {:<8} {:<10}",
                symbol.id().0,
                symbol.name(),
                symbol.kind().to_string(),
                symbol.scope().0,
                symbol.is_referenced().to_string()
            );
        }

        println!();
        println!("References:");
        println!("{:<6} {:<15} {:<8}", "Symbol", "Name", "Scope");
        println!("{}", "-".repeat(32));
        for reference in &self.references {
            println!(
                "{:<6} {:<15.15} {:<8}",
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

        st.declare(
            "variableName".to_string(),
            SymbolKind::ValueVar,
            Span::dummy(),
            None,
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

        st.declare(
            "variableName".to_string(),
            SymbolKind::ValueVar,
            Span::dummy(),
            None,
        );

        st.enter_scope(ScopeKind::Block);

        let new_ref = st.add_reference("variableName".to_string());

        assert!(new_ref.is_ok());
    }

    #[test]
    fn it_picks_the_symbol_declared_in_the_inner_scope_when_shadowed() {
        let mut st = SymbolTable::new();

        st.declare(
            "variableName".to_string(),
            SymbolKind::ValueVar,
            Span::dummy(),
            None,
        );

        st.enter_scope(ScopeKind::Block);

        let inner_symbol = st.declare(
            "variableName".to_string(),
            SymbolKind::ValueFunction,
            Span::dummy(),
            None,
        );

        let new_ref = st.add_reference("variableName".to_string());

        assert!(new_ref.is_ok());

        let resolved_symbol = st.scope(st.current_scope).value_bindings["variableName"];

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

        let scope = st.scope(st.current_scope);

        assert_eq!(scope.type_bindings["TypeName"].0, type_symbol.0);
        assert!(!scope.value_bindings.contains_key("TypeName"));
        assert!(st.add_reference("TypeName".to_string()).is_err());
    }

    #[test]
    fn it_marks_the_symbol_as_referenced_when_adding_a_reference() {
        let mut st = SymbolTable::new();

        st.declare(
            "variableName".to_string(),
            SymbolKind::ValueVar,
            Span::dummy(),
            None,
        );

        assert_eq!(st.symbols_where(|symbol| symbol.is_referenced()).count(), 0);

        assert!(st.add_reference("variableName".to_string()).is_ok());

        let referenced: Vec<_> = st
            .symbols_where(|symbol| symbol.is_referenced())
            .map(|symbol| symbol.name().to_string())
            .collect();

        assert_eq!(referenced, vec!["variableName".to_string()]);
    }

    #[test]
    fn it_records_a_single_reference_and_marks_the_symbol_as_referenced() {
        let mut st = SymbolTable::new();

        let symbol = st.declare(
            "variableName".to_string(),
            SymbolKind::ValueVar,
            Span::dummy(),
            None,
        );

        st.record_reference("variableName", symbol);

        assert!(st.symbols[symbol.0].is_referenced());
        assert_eq!(st.references.len(), 1);
        assert_eq!(st.references[0].name(), "variableName");
        assert_eq!(st.references[0].symbol().0, symbol.0);
        assert_eq!(st.references[0].scope().0, st.current_scope.0);
    }

    #[test]
    fn it_marks_every_symbol_of_a_deeply_nested_path_as_referenced() {
        let mut st = SymbolTable::new();

        let object_symbol =
            st.declare("obj".to_string(), SymbolKind::ValueVar, Span::dummy(), None);
        let object_scope = st.enter_scope(ScopeKind::Object);
        st.symbols[object_symbol.0].set_child_scope(object_scope);

        let field_symbol = st.declare(
            "field1".to_string(),
            SymbolKind::ObjIdent,
            Span::dummy(),
            None,
        );
        let field_scope = st.enter_scope(ScopeKind::Object);
        st.symbols[field_symbol.0].set_child_scope(field_scope);

        let nested_symbol = st.declare(
            "nested".to_string(),
            SymbolKind::ObjIdent,
            Span::dummy(),
            None,
        );

        st.leave_scope();
        st.leave_scope();

        let path = vec![
            "obj".to_string(),
            "field1".to_string(),
            "nested".to_string(),
        ];

        assert!(st.add_nested_reference(&path).is_ok());
        assert!(st.symbols[object_symbol.0].is_referenced());
        assert!(st.symbols[field_symbol.0].is_referenced());
        assert!(st.symbols[nested_symbol.0].is_referenced());
    }
}
