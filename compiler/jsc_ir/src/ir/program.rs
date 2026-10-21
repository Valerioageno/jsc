use std::fmt;

use super::{Function, Global, Module};

#[derive(Clone, Debug)]
pub struct Ir {
    modules: Vec<Module>,
}

impl Ir {
    pub fn append_global(&mut self, global: Global) {
        if let Some(module) = self.modules.last_mut() {
            module.globals.push(global);
        }
    }

    pub fn append_function(&mut self, function: Function) {
        if let Some(module) = self.modules.last_mut() {
            module.functions.push(function);
        }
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
