use std::fmt;

use crate::{FuncId, Module, ModuleDisplay, Operand};

#[derive(Clone, Debug, PartialEq)]
pub enum Instruction {
    Call { callee: FuncId, args: Vec<Operand> },
}

impl Instruction {
    pub fn display<'a>(&'a self, module: &'a Module) -> ModuleDisplay<'a, Self> {
        ModuleDisplay::new(self, module)
    }
}

impl fmt::Display for ModuleDisplay<'_, Instruction> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.item() {
            Instruction::Call { callee, args } => {
                let callee = &self.module().functions()[*callee];

                write!(f, "call function {}(", callee.name())?;
                for (position, arg) in args.iter().enumerate() {
                    if position > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", arg.display(self.module()))?;
                }
                write!(f, "): {}", callee.return_type())
            }
        }
    }
}
