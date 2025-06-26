use crate::identifiers::{BindingIdent, Ident};
use crate::literals::Lit;
use crate::operators::{AssignOp, BinaryOp};
use jsc_common::{Span, Spanned};

#[derive(Debug)]
pub enum Expr {
    Assign(AssignExpr),
    Bin(BinExpr),
    Ident(Ident),
    Paren(ParenExpr),
    Lit(Lit),
    Call(CallExpr),
    Member(MemberExpr),
}

#[derive(Debug)]
pub enum SimpleAssignTarget {
    Ident(BindingIdent),
    //Member(MemberExpr),
    //SuperProp(SuperPropExpr),
    //Paren(ParenExpr),
    //OptChain(OptChainExpr),
    //TsAs(TsAsExpr),
    //TsSatisfies(TsSatisfiesExpr),
    //TsNonNull(TsNonNullExpr),
    //TsTypeAssertion(TsTypeAssertion),
    //TsInstantiation(TsInstantiation),
    //Invalid(Invalid),
}

impl Spanned for Expr {
    fn span(&self) -> Span {
        match self {
            Expr::Assign(assign) => assign.span(),
            Expr::Bin(bin) => bin.span(),
            Expr::Lit(lit) => lit.span(),
            Expr::Ident(ident) => ident.span(),
            Expr::Paren(paren) => paren.span(),
            Expr::Call(call) => call.span(),
            Expr::Member(member) => member.span(),
        }
    }
}

#[derive(Debug)]
pub enum AssignTarget {
    Simple(SimpleAssignTarget),
    //Pat(AssignTargetPat),
}

#[derive(Debug)]
pub struct AssignExpr {
    pub span: Span,

    pub op: AssignOp,

    pub left: AssignTarget,

    pub right: Box<Expr>,
}

impl Spanned for AssignExpr {
    fn span(&self) -> Span {
        self.span
    }
}

#[derive(Debug)]
pub struct BinExpr {
    pub span: Span,

    pub op: BinaryOp,

    pub left: Box<Expr>,

    pub right: Box<Expr>,
}

impl Spanned for BinExpr {
    fn span(&self) -> Span {
        self.span
    }
}

#[derive(Debug)]
pub struct ParenExpr {
    pub span: Span,

    pub expr: Box<Expr>,
}

impl Spanned for ParenExpr {
    fn span(&self) -> Span {
        self.span
    }
}

#[derive(Debug)]
pub struct CallExpr {
    pub span: Span,
    pub callee: Callee,
    pub args: Vec<ExprOrSpread>,
}

impl Spanned for CallExpr {
    fn span(&self) -> Span {
        self.span
    }
}

#[derive(Debug)]
pub struct MemberExpr {
    pub span: Span,
    pub obj: Box<Expr>,
    pub prop: MemberProp,
}

impl Spanned for MemberExpr {
    fn span(&self) -> Span {
        self.span
    }
}

#[derive(Debug)]
pub enum MemberProp {
    Ident(Ident),
    //PrivateName(PrivateName),
    //Computed(ComputedPropName),
}

#[derive(Debug)]
pub enum Callee {
    //Super(Super),
    //Import(Import),
    Expr(Box<Expr>),
}

#[derive(Debug)]
pub struct ExprOrSpread {
    pub spread: Option<Span>,
    pub expr: Box<Expr>,
}
