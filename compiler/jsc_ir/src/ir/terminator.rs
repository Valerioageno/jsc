use std::fmt;

#[derive(Default, Clone, Debug)]
pub struct Terminator {}

impl fmt::Display for Terminator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unreachable")
    }
}
