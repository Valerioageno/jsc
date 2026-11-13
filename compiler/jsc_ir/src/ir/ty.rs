use std::fmt;

use jsc_ast::swc::ast::{TsEntityName, TsKeywordType, TsKeywordTypeKind, TsType, TsTypeAnn};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    Void,
    F64,
    JsValue,
    /// A raw string constant, passed to the runtime as a pointer
    Str,
    /// Core ts type `ptr` to refer to low level pointer usage.
    Ptr,
}

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Void => write!(f, "void"),
            Self::F64 => write!(f, "f64"),
            Self::JsValue => write!(f, "jsvalue"),
            Self::Str => write!(f, "str"),
            Self::Ptr => write!(f, "ptr"),
        }
    }
}

impl From<&TsKeywordType> for Ty {
    fn from(value: &TsKeywordType) -> Self {
        match value.kind {
            TsKeywordTypeKind::TsNumberKeyword => Self::F64,
            TsKeywordTypeKind::TsAnyKeyword => Self::JsValue,
            TsKeywordTypeKind::TsStringKeyword => Self::Str,
            _ => Self::Void,
        }
    }
}

impl From<&Option<Box<TsTypeAnn>>> for Ty {
    fn from(value: &Option<Box<TsTypeAnn>>) -> Self {
        match value.as_deref().map(|annotation| &*annotation.type_ann) {
            Some(TsType::TsKeywordType(keyword)) => keyword.into(),
            Some(TsType::TsTypeRef(type_ref)) => match &type_ref.type_name {
                // Declared new core type `ptr`
                TsEntityName::Ident(ident) if &*ident.sym == "ptr" => Self::Ptr,
                _ => Self::Void,
            },
            _ => Self::Void,
        }
    }
}
