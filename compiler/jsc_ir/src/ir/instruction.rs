use std::fmt;

#[derive(Default, Clone, Debug)]
pub struct Instruction {}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("nop")
    }
}
