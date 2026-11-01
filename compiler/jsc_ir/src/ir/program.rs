use std::fmt;

use crate::Module;

/// The IR entry point.
#[derive(Clone, Debug)]
pub struct Ir {
    /// For now only 1 module is supported
    pub modules: Vec<Module>,
}

impl Ir {
    pub fn current_module_mut(&mut self) -> &mut Module {
        self.modules
            .last_mut()
            .expect("the IR always contains at least one module")
    }
}

impl Default for Ir {
    fn default() -> Self {
        Self {
            // For now we consider the whole program 1 single module
            modules: vec![Module::new("program".to_string())],
        }
    }
}

impl fmt::Display for Ir {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let modules: Vec<String> = self.modules.iter().map(ToString::to_string).collect();
        f.write_str(&modules.join("\n\n"))
    }
}
