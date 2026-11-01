use crate::Module;

/// Pairs an IR item with its module.
/// Used for readable IR generation.
///
/// To be used in place of `impl fmt::Display` where the IR item
/// requires info about the its own [Module]
pub struct ModuleDisplay<'a, T> {
    item: &'a T,
    module: &'a Module,
}

impl<'a, T> ModuleDisplay<'a, T> {
    pub fn new(item: &'a T, module: &'a Module) -> Self {
        Self { item, module }
    }

    pub fn item(&self) -> &'a T {
        self.item
    }

    pub fn module(&self) -> &'a Module {
        self.module
    }
}
