use jsc_ir::Ir;

use crate::module::Module;

use super::error::CompilationResult;
use super::module_codegen::ModuleCodegen;

/// LLVM codegen from IR to executable
pub struct IrCodegen<'ir> {
    ir: &'ir Ir,
    modules: Vec<Module>,
}

impl<'ir> IrCodegen<'ir> {
    pub fn new(ir: &'ir Ir) -> Self {
        Self {
            ir,
            modules: Vec::new(),
        }
    }

    pub fn compile(&mut self) -> CompilationResult {
        for module in &self.ir.modules {
            let llvm_module = Module::new();

            ModuleCodegen::new(&llvm_module, module).compile()?;

            self.modules.push(llvm_module);
        }
        Ok(())
    }

    pub fn get_last_module(&self) -> Option<&Module> {
        self.modules.last()
    }
}
