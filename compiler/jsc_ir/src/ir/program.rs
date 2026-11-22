use std::fmt;

use crate::Module;

/// The IR of a Javascript source.
///
/// This IR must be considered a stable target. In case we are going to need more intermediate
/// representations they must eventually target this IR.
///
/// This IR must be as close as possible to the LLVM IR; this in order to leave the "build" logic here
/// and to allow the jsc_llvm_codegen crate to care only about emitting the LLVM IR (covering both
/// codegen and IR build in a single step leads to too messy code).
///
/// Optimizations at IR level are not necessary. The only used optimization engine is the LLVM
/// Optimizer after the LLVM IR generation.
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
