use std::ffi::CString;

use jsc_abi::JSValue;
use jsc_ir::{
    BlockId, Function, Global, GlobalInit, Instruction, Module as IrModule, Operand, Terminator,
};

use crate::basic_block::BasicBlock;
use crate::builder::Builder;
use crate::ir_codegen::error::ModuleCodegenCompileErr;
use crate::module::Module;
use crate::type_::Type;
use crate::value::Value;

use crate::CompilationResult;

use super::fn_ctx::{FnCtx, LocalValue};

/// This implementation take a jsc_ir::Module and turn it
/// into an LLVM module
pub struct ModuleCodegen<'llvm> {
    /// The LLVM module
    module: &'llvm Module,
    /// The LLVM builder interface
    builder: Builder<'llvm>,
    /// The current compiled module
    ir_module: &'llvm IrModule,
}

impl<'llvm> ModuleCodegen<'llvm> {
    pub fn new(module: &'llvm Module, ir_module: &'llvm IrModule) -> Self {
        let builder = Builder::from(module);
        Self {
            module,
            builder,
            ir_module,
        }
    }

    pub(crate) fn ir_module(&self) -> &'llvm IrModule {
        self.ir_module
    }

    pub(crate) fn llvm_module(&self) -> &'llvm Module {
        self.module
    }

    fn llvm_block(
        &self,
        ctx: &FnCtx<'llvm>,
        id: BlockId,
    ) -> Result<BasicBlock<'llvm>, ModuleCodegenCompileErr> {
        ctx.get_block(id).ok_or_else(|| {
            ModuleCodegenCompileErr::LLVMBlockNotFound(
                self.ir_module().block(id).name().to_string(),
            )
        })
    }

    pub(crate) fn builder(&self) -> &Builder<'llvm> {
        &self.builder
    }

    pub fn compile(&self) -> CompilationResult {
        for (_, global) in self.ir_module.globals().iter() {
            self.build_global(global)?;
        }

        for (_, function) in self.ir_module.functions().iter() {
            self.declare_function(function)?
        }

        for (_, function) in self.ir_module.functions().iter() {
            self.build_function_body(function)?
        }
        Ok(())
    }

    pub(crate) fn condition_to(&self, value: Value<'llvm>) -> Value<'llvm> {
        let i64_ty = self.llvm_module().type_i64();
        let f64_ty = self.llvm_module().type_f64();

        let bits = self.builder().bitcast(value, i64_ty);
        let is_true_bool = self
            .builder()
            .icmp_eq(bits, i64_ty.const_i64(jsc_abi::JSValue::TRUE.bits()));
        let is_truthy_number = self.builder().fcmp_one(value, f64_ty.const_f64(0.0));

        self.builder().or(is_true_bool, is_truthy_number)
    }

    fn build_global(&self, global: &Global) -> CompilationResult {
        let value_type = self.convert_type_into_llvm_type(&global.value_type());

        let initializer = match &global.value_type() {
            jsc_ir::Ty::Void => &value_type.const_void(),
            jsc_ir::Ty::JsValue | jsc_ir::Ty::Bool => match global.value() {
                GlobalInit::Null => unsafe { &value_type.const_null() },
                GlobalInit::Value(val) => &value_type.const_f64(val.as_f64()),
            },
            jsc_ir::Ty::Ptr => unsafe { &value_type.const_null() },
        };

        let name_c = CString::new(global.name())?;

        let llvm_global = self.module.add_global(value_type, &name_c);

        self.module.set_global_initializer(llvm_global, initializer);

        Ok(())
    }

    fn declare_function(&self, function: &Function) -> CompilationResult {
        let fn_name = CString::new(function.name())?;
        let ret_type = self.convert_type_into_llvm_type(&function.return_type());

        let param_types: Vec<Type> = function
            .parameters()
            .iter()
            .map(|param_id| {
                let param = self.ir_module.locals()[*param_id].clone();
                self.convert_type_into_llvm_type(param.ty())
            })
            .collect();

        let fn_type = self.module.v2_create_fn_types(ret_type, param_types);
        self.module.add_fn_declaration(fn_type, fn_name.as_c_str());

        Ok(())
    }

    fn build_function_body(&self, function: &Function) -> CompilationResult {
        if function.declare() {
            return Ok(());
        }

        let fn_name = CString::new(function.name())?;
        let llvm_function = self
            .module
            .get_named_function(fn_name.as_c_str())
            .ok_or_else(|| {
                ModuleCodegenCompileErr::LLVMFunctionNotFound(fn_name.to_string_lossy().to_string())
            })?;

        let mut ctx = FnCtx::new();

        for (i, local_id) in function.parameters().iter().enumerate() {
            let value = llvm_function.get_param(i as u32);
            if let Some(value) = value {
                value.set_name(self.get_local_by_id(local_id).name());
                ctx.push_local(*local_id, LocalValue::Ssa(value));
            }
        }

        // Pass 1: create every LLVM block so branches can target later ones
        for block_id in function.blocks() {
            let name = CString::new(self.ir_module().block(*block_id).name())?;
            let llvm_block = self
                .module
                .append_basic_block(llvm_function, name.as_c_str());
            ctx.push_block(*block_id, llvm_block);
        }

        // Pass 2: emit instructions and terminators
        for block_id in function.blocks() {
            self.build_basic_block(*block_id, &mut ctx)?;
        }

        Ok(())
    }

    fn build_basic_block(&self, id: BlockId, ctx: &mut FnCtx<'llvm>) -> CompilationResult {
        let basic_block = self.ir_module().block(id);

        self.builder.pos_at_end(self.llvm_block(ctx, id)?);

        for instruction in basic_block.instructions() {
            self.build_instruction(instruction, ctx)?;
        }

        let terminator = basic_block.terminator().ok_or_else(|| {
            ModuleCodegenCompileErr::BasicBlockMissingTerminator(basic_block.name().to_string())
        })?;

        self.build_terminator(&terminator, ctx)
    }

    fn build_terminator(&self, term: &Terminator, ctx: &FnCtx<'llvm>) -> CompilationResult {
        match term {
            Terminator::Return { op } => {
                let value = self.build_operand(ctx, op)?;
                self.builder.ret(value);
            }
            Terminator::Jump { block } => {
                self.builder.br(self.llvm_block(ctx, *block)?);
            }
            Terminator::Branch {
                condition,
                if_then,
                if_else,
            } => {
                let condition = self.build_operand(ctx, condition)?;
                self.builder.cond_br(
                    condition,
                    self.llvm_block(ctx, *if_then)?,
                    self.llvm_block(ctx, *if_else)?,
                );
            }
        }

        Ok(())
    }

    fn build_instruction(
        &self,
        instruction: &Instruction,
        ctx: &mut FnCtx<'llvm>,
    ) -> CompilationResult {
        match instruction {
            Instruction::Call {
                callee,
                args,
                destination,
            } => self.build_fn_call_instruction(ctx, callee, args, destination)?,
            Instruction::LocalBinding { local, value } => {
                self.build_local_binding_instruction(ctx, local, &value.as_f64())?
            }
            Instruction::StoreGlobal { global, value } => {
                self.build_global_store_instruction(ctx, global, value)?
            }
            Instruction::ConvertType {
                value,
                destination,
                target_ty,
            } => self.build_convert_type_instruction(ctx, value, destination, target_ty)?,
            Instruction::BinaryOp {
                lhs,
                rhs,
                op_type,
                destination,
            } => self.build_binary_op_instruction(ctx, lhs, rhs, op_type, destination)?,
            Instruction::UnaryOp {
                operand,
                op_type,
                destination,
            } => self.build_unary_op_instruction(ctx, operand, op_type, destination)?,
        }
        Ok(())
    }

    pub(crate) fn build_operand(
        &self,
        ctx: &FnCtx<'llvm>,
        operand: &Operand,
    ) -> Result<Value<'llvm>, ModuleCodegenCompileErr> {
        Ok(match operand {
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
                let ty = self.convert_type_into_llvm_type(&global.value_type());

                self.builder().v2_load(ty, llvm_global, c"")
            }
            Operand::Local(id) => {
                let local = self.get_local_by_id(id);
                let local_value = ctx.get_local(*id).ok_or_else(|| {
                    ModuleCodegenCompileErr::LLVMLocalNotFound(local.name().to_string())
                })?;
                match local_value {
                    LocalValue::Ssa(value) => *value,
                    LocalValue::_Slot(ptr) => {
                        let ty = self.convert_type_into_llvm_type(local.ty());
                        self.builder().v2_load(ty, *ptr, c"")
                    }
                }
            }
            Operand::Str(value) => {
                let value = CString::new(value.as_str())?;
                self.builder().global_string_ptr(&value)
            }
            Operand::Func(id) => {
                let function = self.get_fn_by_id(id);
                let fn_name = CString::new(function.name())?;
                let llvm_function = self
                    .llvm_module()
                    .get_named_function(fn_name.as_c_str())
                    .ok_or_else(|| {
                        ModuleCodegenCompileErr::LLVMFunctionNotFound(
                            fn_name.to_string_lossy().to_string(),
                        )
                    })?;

                let i64_ty = self.llvm_module().type_i64();
                let f64_ty = self.llvm_module().type_f64();

                let address = self.builder().ptr_to_int(llvm_function.value(), i64_ty);
                let tagged = self
                    .builder()
                    .or(address, i64_ty.const_i64(jsc_abi::TAG_PTR));

                self.builder().bitcast(tagged, f64_ty)
            }
            Operand::Value(value) => self.llvm_module().type_f64().const_f64(value.as_f64()),
            Operand::Void => self.llvm_module().type_void().const_void(),
            Operand::Bool(value) => self
                .llvm_module()
                .type_f64()
                .const_f64(JSValue::from(*value).as_f64()),
        })
    }
}
