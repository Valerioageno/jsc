use std::fmt;

use crate::{FuncId, LocalId, Module, ModuleDisplay, Operand};

#[derive(Clone, Debug, PartialEq)]
pub enum Instruction {
    Call { callee: FuncId, args: Vec<Operand> },
    LocalBinding { local: LocalId, value: f64 },
}

impl Instruction {
    pub fn display<'a>(&'a self, module: &'a Module) -> ModuleDisplay<'a, Self> {
        ModuleDisplay::new(self, module)
    }

    pub fn new_local_binding(local: LocalId, value: f64) -> Self {
        Self::LocalBinding { local, value }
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
            Instruction::LocalBinding { local, value } => {
                let local = &self.module().locals()[*local];
                writeln!(f, "local {}: {} = {:?}", local.name(), local.ty(), value)
            }
        }
    }
}
