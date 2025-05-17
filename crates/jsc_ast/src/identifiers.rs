use jsc_atoms::Atom;
use jsc_common::{Span, Spanned};

/// Used for referencing identifiers in an assignment expression
/// ```ts
/// let x = 5;
///     ^
///```
#[derive(Debug)]
pub struct BindingIdent {
    pub id: Ident,
    // pub type_ann: Option<Box<TsTypeAnn>>,
}

impl Spanned for BindingIdent {
    fn span(&self) -> Span {
        self.id.span
    }
}

/// Used for referencing any identifier like
/// variable names, function names, class names, etc.
#[derive(Debug)]
pub struct Ident {
    pub span: Span,

    /// Symbol
    pub sym: Atom,
}

impl Spanned for Ident {
    fn span(&self) -> Span {
        self.span
    }
}
