use std::fmt;

use crate::Ty;

/// A Global is pretty much just an LLVM Global
#[derive(Clone, Debug)]
pub struct Global {
    name: String,
    value_type: Ty,
    value: f64,
}

impl Global {
    pub fn new(name: String, value_type: Ty, value: f64) -> Self {
        Self {
            name,
            value_type,
            value,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn value_type(&self) -> Ty {
        self.value_type
    }

    pub fn value(&self) -> f64 {
        self.value
    }
}

impl fmt::Display for Global {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "global {}: {} = {:?}",
            self.name, self.value_type, self.value
        )
    }
}
