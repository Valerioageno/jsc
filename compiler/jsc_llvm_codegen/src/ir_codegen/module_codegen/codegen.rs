use std::ffi::CString;

use jsc_ir::{BasicBlock, Function, Global, Instruction, Module as IrModule, Operand, Terminator};

use crate::builder::Builder;
use crate::fn_value::FnValue;
use crate::ir_codegen::error::ModuleCodegenCompileErr;
use crate::module::Module;
use crate::type_::Type;

use crate::CompilationResult;
use crate::value::Value;

pub struct ModuleCodegen<'llvm> {
    module: &'llvm Module,
    builder: Builder<'llvm>,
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
        let fn_name = CString::new(function.name())?;

        let ret_type = match function.return_type() {
            jsc_ir::Ty::F64 => self.module.type_f64(),
            jsc_ir::Ty::Void => self.module.type_void(),
        };
        let param_types: Vec<Type> = function
            .parameters()
            .iter()
            .map(|(_, ty)| match ty {
                jsc_ir::Ty::F64 => self.module.type_f64(),
                jsc_ir::Ty::Void => self.module.type_void(),
            })
            .collect();

        let fn_type = self.module.v2_create_fn_types(ret_type, param_types);

        let llvm_function = self.module.add_fn_declaration(fn_type, fn_name.as_c_str());

        if !function.declare() {
            for (_, block) in function.blocks().iter() {
                self.build_basic_block(llvm_function, block)?
            }
        }

        Ok(())
    }

    fn build_basic_block(&self, function: FnValue, basic_block: &BasicBlock) -> CompilationResult {
        let block_name = CString::new(basic_block.name())?;
        let llvm_block = self
            .module
            .append_basic_block(function, block_name.as_c_str());

        self.builder.pos_at_end(llvm_block);

        for instruction in basic_block.instructions() {
            self.build_instruction(instruction)?;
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

    fn build_instruction(&self, instruction: &Instruction) -> CompilationResult {
        match instruction {
            Instruction::Call { callee, args } => {
                let function = self.get_fn_by_id(callee);

                let fn_name = CString::new(function.name())?;
                let ret_type = match function.return_type() {
                    jsc_ir::Ty::F64 => self.module.type_f64(),
                    jsc_ir::Ty::Void => self.module.type_void(),
                };
                let param_types: Vec<Type> = function
                    .parameters()
                    .iter()
                    .map(|(_, ty)| match ty {
                        jsc_ir::Ty::F64 => self.module.type_f64(),
                        jsc_ir::Ty::Void => self.module.type_void(),
                    })
                    .collect();

                let fn_type = self.module.v2_create_fn_types(ret_type, param_types);

                let llvm_function = self
                    .module
                    .get_named_function(fn_name.as_c_str())
                    .ok_or_else(|| {
                        ModuleCodegenCompileErr::LLVMFunctionNotFound(
                            fn_name.to_string_lossy().to_string(),
                        )
                    })?;

                let mut llvm_args: Vec<Value> = Vec::new();
                for arg in args {
                    match arg {
                        Operand::Global(id) => {
                            let global = self.get_global_by_id(id);
                            let global_name = CString::new(global.name())?;
                            let llvm_global =
                                self.module.get_named_global(&global_name).ok_or_else(|| {
                                    ModuleCodegenCompileErr::LLVMGlobalNotFound(
                                        global_name.to_string_lossy().to_string(),
                                    )
                                })?;

                            let global_type = match global.value_type() {
                                jsc_ir::Ty::F64 => self.module.type_f64(),
                                jsc_ir::Ty::Void => self.module.type_void(),
                            };

                            // Leaving the name empty let LLVM picking the name on our behalf
                            llvm_args.push(self.builder.v2_load(global_type, llvm_global, c""));
                        }
                    }
                }

                self.builder
                    .v2_fn_call(c"", fn_type, llvm_function, llvm_args);
            }
        }
        Ok(())
    }
}
