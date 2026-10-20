use std::fmt;

#[derive(Default, Clone, Debug)]
pub struct Global {
    name: String,
    value: f64,
}

impl Global {
    pub fn new(name: String, value: f64) -> Self {
        Self { name, value }
    }
}

impl fmt::Display for Global {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{} = {}", self.name, self.value)
    }
}
