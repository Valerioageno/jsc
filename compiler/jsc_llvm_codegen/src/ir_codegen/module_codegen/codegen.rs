use std::ffi::CString;

use jsc_ir::{
    BasicBlock, Function, Global, GlobalInit, Instruction, Module as IrModule, Terminator,
};

use crate::builder::Builder;
use crate::fn_value::FnValue;
use crate::ir_codegen::error::ModuleCodegenCompileErr;
use crate::module::Module;
use crate::type_::Type;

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

    pub(crate) fn builder(&self) -> &Builder<'llvm> {
        &self.builder
    }

    pub fn compile(&self) -> CompilationResult {
        for (_, global) in self.ir_module.globals().iter() {
            self.build_global(global)?;
        }

        for (_, function) in self.ir_module.functions().iter() {
            self.build_function(function)?
        }
        Ok(())
    }

    fn build_global(&self, global: &Global) -> CompilationResult {
        let value_type = self.convert_type_into_llvm_type(&global.value_type());

        let initializer = match &global.value_type() {
            jsc_ir::Ty::Void => &value_type.const_void(),
            jsc_ir::Ty::JsValue => match global.value() {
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

    fn build_function(&self, function: &Function) -> CompilationResult {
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

        let llvm_function = self.module.add_fn_declaration(fn_type, fn_name.as_c_str());

        if !function.declare() {
            let mut ctx = FnCtx::new();

            for (i, local_id) in function.parameters().iter().enumerate() {
                let value = llvm_function.get_param(i as u32);
                if let Some(value) = value {
                    value.set_name(self.get_local_by_id(local_id).name());
                    ctx.push_local(*local_id, LocalValue::Ssa(value));
                }
            }

            for (_, block) in function.blocks().iter() {
                self.build_basic_block(llvm_function, block, &mut ctx)?
            }
        }

        Ok(())
    }

    fn build_basic_block(
        &self,
        function: FnValue,
        basic_block: &BasicBlock,
        ctx: &mut FnCtx<'llvm>,
    ) -> CompilationResult {
        let block_name = CString::new(basic_block.name())?;
        let llvm_block = self
            .module
            .append_basic_block(function, block_name.as_c_str());

        self.builder.pos_at_end(llvm_block);

        for instruction in basic_block.instructions() {
            self.build_instruction(instruction, ctx)?;
        }

        self.build_terminator(&basic_block.terminator().ok_or_else(|| {
            ModuleCodegenCompileErr::BasicBlockMissingTerminator(basic_block.name().to_string())
        })?)?;

        Ok(())
    }

    fn build_terminator(&self, term: &Terminator) -> CompilationResult {
        match term {
            jsc_ir::Terminator::ReturnVoid => {
                self.builder.ret(self.module.type_void().const_void())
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
        }
        Ok(())
    }
}
