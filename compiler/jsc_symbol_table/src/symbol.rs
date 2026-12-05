use core::fmt;

use jsc_ast::swc::common::Span;

use crate::scope::ScopeId;

const FLAG_IS_REFERENCED: u8 = 0b0000_0001;
const FLAG_USES_THIS: u8 = 0b0000_0010;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolKind {
    ValueVar,
    ValueFunction,
    ObjIdent,
    TsType,
    FunctionArgument,
    Namespace,
}

impl fmt::Display for SymbolKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SymbolKind::ValueVar => write!(f, "Variable"),
            SymbolKind::ValueFunction => write!(f, "Function"),
            SymbolKind::TsType => write!(f, "Type"),
            SymbolKind::ObjIdent => write!(f, "Object"),
            SymbolKind::FunctionArgument => write!(f, "Argument"),
            SymbolKind::Namespace => write!(f, "Namespace"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SymbolId(pub usize);

#[derive(Debug, Clone)]
pub struct Symbol {
    /// The Vec ID
    id: SymbolId,
    /// The name available in the source
    name: String,
    kind: SymbolKind,
    /// The scope where the symbol is declared
    scope: ScopeId,
    /// Object, Functions, etc define an inner scope
    child_scope: Option<ScopeId>,
    /// Custom flags
    flags: u8,

    span: Span,
}

impl Symbol {
    pub fn new(id: SymbolId, name: String, kind: SymbolKind, scope: ScopeId, span: Span) -> Self {
        Self {
            id,
            name,
            kind,
            scope,
            child_scope: None,
            flags: 0b0000_0000,
            span,
        }
    }

    pub fn id(&self) -> SymbolId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn is_referenced(&self) -> bool {
        (self.flags & FLAG_IS_REFERENCED) != 0
    }

    pub fn mark_referenced(&mut self) {
        self.flags |= FLAG_IS_REFERENCED
    }

    /// Whether the function body reads `this`
    pub fn uses_this(&self) -> bool {
        (self.flags & FLAG_USES_THIS) != 0
    }

    pub fn mark_uses_this(&mut self) {
        self.flags |= FLAG_USES_THIS
    }

    pub fn span(&self) -> Span {
        self.span
    }

    pub fn kind(&self) -> SymbolKind {
        self.kind
    }

    pub fn scope(&self) -> ScopeId {
        self.scope
    }

    pub fn child_scope(&self) -> Option<ScopeId> {
        self.child_scope
    }

    pub fn set_child_scope(&mut self, scope: ScopeId) {
        self.child_scope = Some(scope);
    }
}
