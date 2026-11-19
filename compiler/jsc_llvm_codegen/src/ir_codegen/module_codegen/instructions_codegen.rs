use crate::CompilationResult;

use crate::ir_codegen::error::ModuleCodegenCompileErr;
use crate::ir_codegen::module_codegen::ModuleCodegen;
use crate::type_::Type;
use crate::value::Value;
use jsc_abi::JSValue;
use jsc_ir::{FuncId, GlobalId, LocalId, Operand, Ty};
use std::ffi::CString;

use super::fn_ctx::{FnCtx, LocalValue};

impl<'llvm> ModuleCodegen<'llvm> {
    pub(crate) fn build_fn_call_instruction(
        &self,
        ctx: &mut FnCtx<'llvm>,
        callee: &FuncId,
        args: &Vec<Operand>,
        destination: &Option<LocalId>,
    ) -> CompilationResult {
        let function = self.get_fn_by_id(callee);

        let fn_name = CString::new(function.name())?;
        let ret_type = self.convert_type_into_llvm_type(&function.return_type());

        let param_types: Vec<Type> = function
            .parameters()
            .iter()
            .map(|param_id| {
                let param = self.ir_module().locals()[*param_id].clone();
                self.convert_type_into_llvm_type(param.ty())
            })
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
                Operand::Local(id) => {
                    let local = self.get_local_by_id(id);
                    let local_value = ctx.get_local(*id).ok_or_else(|| {
                        ModuleCodegenCompileErr::LLVMLocalNotFound(local.name().to_string())
                    })?;
                    match local_value {
                        LocalValue::Ssa(value) => {
                            llvm_args.push(*value);
                        }
                        LocalValue::_Slot(value) => {
                            let ty = self.convert_type_into_llvm_type(local.ty());
                            llvm_args.push(self.builder().v2_load(ty, *value, c""));
                        }
                    }
                }
                Operand::Str(value) => {
                    let value = CString::new(value.to_string())?;
                    llvm_args.push(self.builder().global_string_ptr(&value));
                }
                Operand::Num(value) => {
                    llvm_args.push(self.llvm_module().type_f64().const_f64(*value));
                }
                Operand::Bool(value) => {
                    llvm_args.push(
                        self.llvm_module()
                            .type_f64()
                            .const_f64(JSValue::from(*value).as_f64()),
                    );
                }
            }
        }

        let call_value = self
            .builder()
            .v2_fn_call(c"", fn_type, llvm_function, llvm_args);

        if let Some(dest) = destination {
            ctx.push_local(*dest, LocalValue::Ssa(call_value))
        }

        Ok(())
    }

    pub(crate) fn build_local_binding_instruction(
        &self,
        ctx: &mut FnCtx<'llvm>,
        local: &LocalId,
        value: &f64,
    ) -> CompilationResult {
        let local_info = self.get_local_by_id(local);
        let ty = self.convert_type_into_llvm_type(local_info.ty());
        let llvm_value = match local_info.ty() {
            Ty::Void => ty.const_void(),
            Ty::JsValue => ty.const_f64(*value),
            Ty::Ptr => unsafe { ty.const_null() },
        };

        ctx.push_local(*local, LocalValue::Ssa(llvm_value));

        Ok(())
    }

    pub(crate) fn build_global_store_instruction(
        &self,
        ctx: &mut FnCtx<'llvm>,
        global: &GlobalId,
        operand: &Operand,
    ) -> CompilationResult {
        let global = self.get_global_by_id(global);
        let global_name = CString::new(global.name())?;
        let llvm_global = self
            .llvm_module()
            .get_named_global(&global_name)
            .ok_or_else(|| {
                ModuleCodegenCompileErr::LLVMGlobalNotFound(
                    global_name.to_string_lossy().to_string(),
                )
            })?;

        match operand {
            Operand::Local(id) => {
                let local = self.get_local_by_id(id);
                let local_value = ctx.get_local(*id).ok_or_else(|| {
                    ModuleCodegenCompileErr::LLVMLocalNotFound(local.name().to_string())
                })?;

                if let LocalValue::Ssa(value) = local_value {
                    self.builder().store(llvm_global, *value);
                }
            }
            Operand::Global(_) => {}
            _ => {}
        }

        Ok(())
    }
}
