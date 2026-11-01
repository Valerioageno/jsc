use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terminator {
    ReturnVoid,
}

impl fmt::Display for Terminator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReturnVoid => write!(f, "return void"),
        }
    }
}
