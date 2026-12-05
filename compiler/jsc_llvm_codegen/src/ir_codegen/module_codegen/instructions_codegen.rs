use crate::CompilationResult;

use crate::ir_codegen::error::ModuleCodegenCompileErr;
use crate::ir_codegen::module_codegen::ModuleCodegen;
use crate::type_::Type;
use crate::value::Value;
use jsc_abi::JSValue;
use jsc_ir::{FuncId, GlobalId, LocalId, OpType, Operand, Ty, UnaryOpType};
use std::ffi::CString;

use super::fn_ctx::{FnCtx, LocalValue};

impl<'llvm> ModuleCodegen<'llvm> {
    pub(crate) fn build_fn_call_instruction(
        &self,
        ctx: &mut FnCtx<'llvm>,
        callee: &FuncId,
        args: &[Operand],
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

        let llvm_args = args
            .iter()
            .map(|arg| self.build_operand(ctx, arg))
            .collect::<Result<Vec<_>, _>>()?;

        let call_value = self
            .builder()
            .v2_fn_call(c"", fn_type, llvm_function, llvm_args);

        if let Some(dest) = destination {
            ctx.push_local(*dest, LocalValue::Ssa(call_value))
        }

        Ok(())
    }

    pub(crate) fn build_convert_type_instruction(
        &self,
        ctx: &mut FnCtx<'llvm>,
        value: &Operand,
        destination: &LocalId,
        target_ty: &Ty,
    ) -> CompilationResult {
        let value = self.build_operand(ctx, value)?;

        let converted = match target_ty {
            Ty::Bool => self.condition_to(value),
            _ => value,
        };

        ctx.push_local(*destination, LocalValue::Ssa(converted));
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
            Ty::JsValue | Ty::Bool => ty.const_f64(*value),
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

    pub(crate) fn build_unary_op_instruction(
        &self,
        ctx: &mut FnCtx<'llvm>,
        operand: &Operand,
        op_type: &UnaryOpType,
        destination: &LocalId,
    ) -> CompilationResult {
        let operand = self.build_operand(ctx, operand)?;

        let result = match op_type {
            UnaryOpType::LogicalNot => self.build_logical_not(operand),
        };

        ctx.push_local(*destination, LocalValue::Ssa(result));
        Ok(())
    }

    fn build_logical_not(&self, operand: Value<'llvm>) -> Value<'llvm> {
        let f64_ty = self.llvm_module().type_f64();
        let operand_is_truthy = self.condition_to(operand);

        self.builder().select(
            operand_is_truthy,
            f64_ty.const_f64(JSValue::FALSE.as_f64()),
            f64_ty.const_f64(JSValue::TRUE.as_f64()),
        )
    }

    pub(crate) fn build_binary_op_instruction(
        &self,
        ctx: &mut FnCtx<'llvm>,
        lhs: &Operand,
        rhs: &Operand,
        op_type: &OpType,
        destination: &LocalId,
    ) -> CompilationResult {
        let lhs = self.build_operand(ctx, lhs)?;
        let rhs = self.build_operand(ctx, rhs)?;

        let result = match op_type {
            OpType::StrictEq => self.build_strict_equality(lhs, rhs, JSValue::TRUE, JSValue::FALSE),
            OpType::StrictNotEq => {
                self.build_strict_equality(lhs, rhs, JSValue::FALSE, JSValue::TRUE)
            }
            OpType::Div => self.builder().fdiv(lhs, rhs),
            OpType::LogicalAnd => self.build_logic_and(lhs, rhs),
            OpType::LogicalOr => self.build_logic_or(lhs, rhs),
        };

        ctx.push_local(*destination, LocalValue::Ssa(result));
        Ok(())
    }

    fn build_logic_or(&self, lhs: Value<'llvm>, rhs: Value<'llvm>) -> Value<'llvm> {
        let lhs_is_truthy = self.condition_to(lhs);
        self.builder().select(lhs_is_truthy, lhs, rhs)
    }

    fn build_logic_and(&self, lhs: Value<'llvm>, rhs: Value<'llvm>) -> Value<'llvm> {
        let lhs_is_truthy = self.condition_to(lhs);
        self.builder().select(lhs_is_truthy, rhs, lhs)
    }

    fn build_strict_equality(
        &self,
        lhs: Value<'llvm>,
        rhs: Value<'llvm>,
        when_equal: JSValue,
        when_not_equal: JSValue,
    ) -> Value<'llvm> {
        let i64_ty = self.llvm_module().type_i64();
        let f64_ty = self.llvm_module().type_f64();

        let numbers_equal = self.builder().fcmp_oeq(lhs, rhs);
        let lhs_bits = self.builder().bitcast(lhs, i64_ty);
        let rhs_bits = self.builder().bitcast(rhs, i64_ty);
        let tagged_equal = self.builder().icmp_eq(lhs_bits, rhs_bits);
        let is_equal = self.builder().or(numbers_equal, tagged_equal);

        self.builder().select(
            is_equal,
            f64_ty.const_f64(when_equal.as_f64()),
            f64_ty.const_f64(when_not_equal.as_f64()),
        )
    }
}
