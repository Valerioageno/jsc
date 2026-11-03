use std::ffi::CString;

use jsc_ir::{Function, Global, Module as IrModule};

use crate::builder::Builder;
use crate::module::Module;

use super::error::CompilationResult;

pub struct ModuleCodegen<'llvm> {
    module: &'llvm Module,
    _builder: Builder<'llvm>,
}

impl<'llvm> ModuleCodegen<'llvm> {
    pub fn new(module: &'llvm Module) -> Self {
        let builder = Builder::from(module);
        Self {
            module,
            _builder: builder,
        }
    }

    pub fn compile(&self, ir_module: &'llvm IrModule) -> CompilationResult {
        for (_, global) in ir_module.globals().iter() {
            self.build_global(global)?;
        }

        for (_, function) in ir_module.functions().iter() {
            self.build_function(function)?
        }
        Ok(())
    }

    fn build_global(&self, global: &Global) -> CompilationResult {
        let value_type = match &global.value_type() {
            jsc_ir::Ty::F64 => self.module.type_f64(),
            jsc_ir::Ty::Void => self.module.type_void(),
        };

        let initializer = match &global.value_type() {
            jsc_ir::Ty::F64 => &value_type.const_f64(global.value()),
            jsc_ir::Ty::Void => &value_type.const_void(),
        };

        let name_c = CString::new(global.name())?;

        let llvm_global = self.module.add_global(value_type, &name_c);

        self.module.set_global_initializer(llvm_global, initializer);

        Ok(())
    }

    fn build_function(&self, function: &Function) -> CompilationResult {
        if function.declare() {
            let fn_name = CString::new(function.name())?;

            let ret_type = match function.return_type() {
                jsc_ir::Ty::F64 => self.module.type_f64(),
                jsc_ir::Ty::Void => self.module.type_void(),
            };
            let mut param_types: Vec<*mut llvm_sys::LLVMType> = function
                .parameters()
                .iter()
                .map(|(_, ty)| match ty {
                    jsc_ir::Ty::F64 => self.module.type_f64().value_ref(),
                    jsc_ir::Ty::Void => self.module.type_void().value_ref(),
                })
                .collect();

            let fn_type = self.module.create_fn_types(ret_type, &mut param_types);
            self.module.add_fn_declaration(fn_type, fn_name.as_c_str());

            return Ok(());
        }
        Ok(())
    }
}
