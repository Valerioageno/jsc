use std::fmt;

use crate::{GlobalId, LocalId, Module, ModuleDisplay};

/// An instruction input
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Operand {
    Global(GlobalId),
    Local(LocalId),
}

impl Operand {
    pub fn display<'a>(&'a self, module: &'a Module) -> ModuleDisplay<'a, Self> {
        ModuleDisplay::new(self, module)
    }
}

impl fmt::Display for ModuleDisplay<'_, Operand> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.item() {
            Operand::Global(id) => write!(f, "global {}", self.module().globals()[*id].name()),
            Operand::Local(id) => write!(f, "local {}", self.module().locals()[*id].name()),
        }
    }
}
