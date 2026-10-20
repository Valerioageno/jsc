use std::fmt;

use super::{BasicBlockId, Instruction, Terminator};

#[derive(Default, Clone, Debug)]
pub struct BasicBlock {
    id: BasicBlockId,
    instructions: Vec<Instruction>,
    terminator: Terminator,
}

impl fmt::Display for BasicBlock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}:", self.id)?;
        for instruction in &self.instructions {
            writeln!(f, "  {instruction}")?;
        }
        write!(f, "  {}", self.terminator)
    }
}
