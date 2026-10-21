use std::fmt::{self};

use super::{Function, Global};

/// Note: for now the whole program is a module
///
/// I'm thinking to use modules in the future to encapsulate the  
/// programs and all the rest of third party libraries (ie npm)
#[derive(Default, Clone, Debug)]
pub struct Module {
    name: String,
    /// Variable available by the whole module
    ///
    /// They are init to `0.00` and the first instructions of the `main` function
    /// is to fill them with the right value
    pub globals: Vec<Global>,
    pub functions: Vec<Function>,
}

impl Module {
    pub fn new(name: String) -> Self {
        Self {
            name,
            globals: Vec::new(),
            functions: Vec::new(),
        }
    }
}

impl fmt::Display for Module {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = writeln!(f, "module: {}", self.name);

        writeln!(f, "globals:")?;
        for global in &self.globals {
            writeln!(f, "  {global}")?;
        }

        writeln!(f, "functions:")?;
        for function in &self.functions {
            writeln!(f, "  {function}")?;
        }
        write!(f, "")
    }
}
