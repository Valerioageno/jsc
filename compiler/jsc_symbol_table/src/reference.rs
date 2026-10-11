use crate::scope::ScopeId;
use crate::symbol::SymbolId;

/// The rererence to another symbol.
/// Example:
/// ```js
/// let count = 0
/// let reference = count  // <- this is the reference
/// ```
#[derive(Debug, Clone)]
pub struct Reference {
    name: String,
    scope: ScopeId,
    symbol: SymbolId,
}

impl Reference {
    pub fn new(name: String, scope: ScopeId, symbol: SymbolId) -> Self {
        Self {
            name,
            scope,
            symbol,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn scope(&self) -> ScopeId {
        self.scope
    }

    pub fn symbol(&self) -> SymbolId {
        self.symbol
    }
}
