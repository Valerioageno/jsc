use std::fmt;

use jsc_ast::swc::ast::{TsEntityName, TsKeywordType, TsKeywordTypeKind, TsType, TsTypeAnn};

/// These types are not a 1:1 representation of Js (TS) types, but rather a low level representation
/// that simplifies the LLVM IR build phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    /// LLVM IR -> void type
    Void,
    /// NanBoxed value. When this value is a pointer,
    /// the allocation/free logic is handled by the GC.
    ///
    /// At this stage, all data types (booleans, undefined, obj, etc) are JsValue. In the future, optimizations will include
    /// lowering more complex data into more appropriate data
    JsValue,
    /// This type is meant to be used (for now) by only the compiler
    /// and represents a raw pointer.
    ///
    /// ```ts
    /// // Example TS code
    /// declare function ffiFunction(pointer: ptr): void
    /// ```
    ///
    /// This type has nothing to do with Ty::JsValue which is instead
    /// a NanBoxed value
    Ptr,
    /// LLVM IR -> i1 type
    Bool,
}

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Void => write!(f, "void"),
            Self::JsValue => write!(f, "jsvalue"),
            Self::Ptr => write!(f, "ptr"),
            Self::Bool => write!(f, "bool"),
        }
    }
}

impl From<&TsKeywordType> for Ty {
    fn from(value: &TsKeywordType) -> Self {
        match value.kind {
            TsKeywordTypeKind::TsAnyKeyword
            | TsKeywordTypeKind::TsNumberKeyword
            | TsKeywordTypeKind::TsBooleanKeyword => Self::JsValue,
            TsKeywordTypeKind::TsVoidKeyword => Self::Void,
            _ => Self::JsValue,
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
            _ => Self::JsValue,
        }
    }
}
