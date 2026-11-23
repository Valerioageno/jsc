use std::fmt;

use super::{BlockId, Module, ModuleDisplay, Operand};

#[derive(Clone, Debug, PartialEq)]
pub enum Terminator {
    /// TODO: Update this into `Return { ty: Ty }` to allow different return payloads
    Return { op: Operand },
    /// Jump on a given block according to a specific condition
    Branch {
        condition: Operand,
        if_then: BlockId,
        if_else: BlockId,
    },
    /// Jump to a block
    Jump { block: BlockId },
}

impl Terminator {
    pub fn display<'a>(&'a self, module: &'a Module) -> ModuleDisplay<'a, Self> {
        ModuleDisplay::new(self, module)
    }

    pub fn void() -> Self {
        Self::Return { op: Operand::Void }
    }
}

impl fmt::Display for ModuleDisplay<'_, Terminator> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.item() {
            Terminator::Return { op } => write!(f, "return {}", op.display(self.module())),
            Terminator::Branch {
                condition,
                if_then,
                if_else,
            } => {
                let if_then = self.module().block(*if_then);
                let if_else = self.module().block(*if_else);
                write!(
                    f,
                    "branch {}, block {}, block {}",
                    condition.display(self.module()),
                    if_then.name(),
                    if_else.name()
                )
            }
            Terminator::Jump { block } => {
                let block = self.module().block(*block);
                write!(f, "jump block {}", block.name())
            }
        }
    }
}
