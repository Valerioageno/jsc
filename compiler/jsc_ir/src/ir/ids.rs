use std::fmt;

#[derive(Default, Clone, Debug)]
pub struct BasicBlockId(String);

impl fmt::Display for BasicBlockId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
