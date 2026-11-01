use std::fmt;

use jsc_ast::swc::ast::{TsKeywordType, TsKeywordTypeKind, TsType, TsTypeAnn};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    Void,
    F64,
}

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Void => write!(f, "void"),
            Self::F64 => write!(f, "f64"),
        }
    }
}

impl From<&TsKeywordType> for Ty {
    fn from(value: &TsKeywordType) -> Self {
        match value.kind {
            TsKeywordTypeKind::TsNumberKeyword => Self::F64,
            _ => Self::Void,
        }
    }
}

impl From<&Option<Box<TsTypeAnn>>> for Ty {
    fn from(value: &Option<Box<TsTypeAnn>>) -> Self {
        match value.as_deref().map(|annotation| &*annotation.type_ann) {
            Some(TsType::TsKeywordType(keyword)) => keyword.into(),
            _ => Self::Void,
        }
    }
}
