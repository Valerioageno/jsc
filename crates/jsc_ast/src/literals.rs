use jsc_atoms::Atom;
use jsc_common::{Span, Spanned};

#[derive(Debug)]
pub enum Lit {
    Num(Number),
}

impl Spanned for Lit {
    fn span(&self) -> Span {
        match self {
            Lit::Num(num) => num.span,
        }
    }
}

/// A numeric literal.
///
///
/// # Creation
///
/// All of `Box<Expr>`, `Expr`, `Lit`, `Number` implements `From<64>` and
/// `From<usize>`.
#[derive(Debug)]
pub struct Number {
    pub span: Span,
    /// **Note**: This should not be `NaN`. Use [crate::Ident] to represent NaN.
    ///
    /// If you store `NaN` in this field, a hash map will behave strangely.
    pub value: f64,

    /// Use `None` value only for transformations to avoid recalculate
    /// characters in number literal
    pub raw: Option<Atom>,
}
