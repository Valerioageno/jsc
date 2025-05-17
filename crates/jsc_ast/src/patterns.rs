use crate::expressions::Expr;
use crate::identifiers::BindingIdent;
use jsc_common::{Span, Spanned};

#[derive(Debug)]
pub enum Pat {
    Assign(AssignPat),
    Ident(BindingIdent),
}

impl Spanned for Pat {
    fn span(&self) -> Span {
        match self {
            Pat::Assign(assign) => assign.span,
            Pat::Ident(ident) => ident.span(),
        }
    }
}

#[derive(Debug)]
pub struct AssignPat {
    pub span: Span,
    pub left: Box<Pat>,
    pub right: Box<Expr>,
}
