use crate::patterns::Pat;
use jsc_common::Span;

#[derive(Debug)]
pub enum Decl {
    Var(Box<VarDecl>),
    // Here functionm, class, etc. would be added
}

#[derive(Default, Debug)]
pub enum VarDeclKind {
    /// `var`
    #[default]
    Var,
    /// `let`
    Let,
    /// `const`
    Const,
}

#[derive(Debug)]
pub struct VarDecl {
    pub span: Span,
    pub kind: VarDeclKind,
    /// The declared variables.
    /// Is a Vec since JS allows multiple variable declarations in a single statement.
    pub decls: Vec<VarDeclarator>,
}

#[derive(Debug)]
pub struct VarDeclarator {
    pub span: Span,
    pub name: Pat,
}
