use core::fmt;

use crate::symbol::SymbolId;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
pub struct ScopeId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeKind {
    GlobalScope,
    PreludeNamespace,
    Module,
    Function,
    Block,
    Object,
}

impl fmt::Display for ScopeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScopeKind::GlobalScope => write!(f, "GlobalScope"),
            ScopeKind::PreludeNamespace => write!(f, "PreludeNamespace"),
            ScopeKind::Module => write!(f, "Module"),
            ScopeKind::Function => write!(f, "Function"),
            ScopeKind::Block => write!(f, "Block"),
            ScopeKind::Object => write!(f, "Object"),
        }
    }
}
#[derive(Debug, Clone)]
pub struct Scope {
    /// The Vec ID
    id: ScopeId,
    kind: ScopeKind,
    parent: Option<ScopeId>,
    /// Values bond within the current scope
    pub value_bindings: HashMap<String, SymbolId>,
    /// Types bond within the current scope
    pub type_bindings: HashMap<String, SymbolId>,
}

impl Scope {
    pub fn new(id: ScopeId, kind: ScopeKind, parent: Option<ScopeId>) -> Self {
        Self {
            id,
            kind,
            parent,
            value_bindings: HashMap::new(),
            type_bindings: HashMap::new(),
        }
    }

    pub fn new_global_scope() -> Self {
        Self {
            id: ScopeId(0),
            kind: ScopeKind::GlobalScope,
            parent: None,
            value_bindings: HashMap::new(),
            type_bindings: HashMap::new(),
        }
    }

    pub fn id(&self) -> ScopeId {
        self.id
    }

    pub fn kind(&self) -> ScopeKind {
        self.kind
    }

    pub fn parent(&self) -> Option<ScopeId> {
        self.parent
    }
}
