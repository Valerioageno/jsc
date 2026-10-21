use std::fmt;

use jsc_ast::swc::ast::FnDecl;

use super::{BasicBlock, JsType};

#[derive(Default, Clone, Debug)]
pub struct Function {
    id: String,
    _blocks: Vec<BasicBlock>,
    declare: bool,
    return_type: JsType,
}

impl From<(&str, &FnDecl)> for Function {
    fn from(value: (&str, &FnDecl)) -> Self {
        Self {
            id: value.0.to_string(),
            _blocks: Vec::new(),
            declare: value.1.declare,
            return_type: JsType::from(&value.1.function.return_type),
        }
    }
}

impl fmt::Display for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.declare {
            writeln!(f, "declare {}(): {}", self.id, self.return_type)
        } else {
            writeln!(f)
        }
    }
}
