use crate::CompilationResult;

use crate::ir_codegen::error::ModuleCodegenCompileErr;
use crate::ir_codegen::module_codegen::ModuleCodegen;
use crate::type_::Type;
use crate::value::Value;
use jsc_ir::{FuncId, Operand};
use std::ffi::CString;

impl ModuleCodegen<'_> {
    pub(crate) fn build_fn_call_instruction(
        &self,
        callee: &FuncId,
        args: &Vec<Operand>,
    ) -> CompilationResult {
        let function = self.get_fn_by_id(callee);

        let fn_name = CString::new(function.name())?;
        let ret_type = self.convert_type_into_llvm_type(&function.return_type());

        let param_types: Vec<Type> = function
            .parameters()
            .iter()
            .map(|(_, ty)| self.convert_type_into_llvm_type(ty))
            .collect();

        let fn_type = self.llvm_module().v2_create_fn_types(ret_type, param_types);

        let llvm_function = self
            .llvm_module()
            .get_named_function(fn_name.as_c_str())
            .ok_or_else(|| {
                ModuleCodegenCompileErr::LLVMFunctionNotFound(fn_name.to_string_lossy().to_string())
            })?;

        let mut llvm_args: Vec<Value> = Vec::new();
        for arg in args {
            match arg {
                Operand::Global(id) => {
                    let global = self.get_global_by_id(id);
                    let global_name = CString::new(global.name())?;
                    let llvm_global = self
                        .llvm_module()
                        .get_named_global(&global_name)
                        .ok_or_else(|| {
                            ModuleCodegenCompileErr::LLVMGlobalNotFound(
                                global_name.to_string_lossy().to_string(),
                            )
                        })?;

                    let global_type = self.convert_type_into_llvm_type(&global.value_type());

                    // Leaving the name empty let LLVM picking the name on our behalf
                    llvm_args.push(self.builder().v2_load(global_type, llvm_global, c""));
                }
            }
        }

        self.builder()
            .v2_fn_call(c"", fn_type, llvm_function, llvm_args);

        Ok(())
    }
}
