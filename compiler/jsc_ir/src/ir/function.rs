use std::fmt;

use super::BasicBlock;

#[derive(Default, Clone, Debug)]
pub struct Function {
    id: String,
    blocks: BasicBlock,
}

impl fmt::Display for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "fn {}() {{", self.id)?;
        for line in self.blocks.to_string().lines() {
            writeln!(f, "  {line}")?;
        }
        write!(f, "}}")
    }
}
