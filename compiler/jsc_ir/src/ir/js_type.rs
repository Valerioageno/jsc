use core::fmt::Display;

use jsc_ast::swc::ast::TsTypeAnn;

#[derive(Debug, Clone, Copy, Default)]
pub enum JsType {
    #[default]
    Void,
}

impl From<&Option<Box<TsTypeAnn>>> for JsType {
    fn from(_: &Option<Box<TsTypeAnn>>) -> Self {
        Self::Void
    }
}

impl Display for JsType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JsType::Void => write!(f, "void"),
        }
    }
}
