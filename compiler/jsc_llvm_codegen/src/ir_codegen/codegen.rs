use crate::memory_buffer::MemoryBuffer;
use crate::target_machine::TargetMachine;
use jsc_ir::Ir;
use llvm_sys::error::LLVMGetErrorMessage;
use llvm_sys::target_machine::{LLVMCodeGenFileType, LLVMTargetMachineEmitToMemoryBuffer};
use llvm_sys::transforms::pass_builder::{
    LLVMCreatePassBuilderOptions, LLVMDisposePassBuilderOptions, LLVMRunPasses,
};
use std::ffi::{CStr, CString};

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

    /// Run the LLVM optimization passes.
    pub fn run_optimization_passes(&self, target: &TargetMachine, opt_level: String) {
        for llvm_module in &self.modules {
            llvm_module.set_target(target.triple().clone());
            unsafe {
                llvm_module.set_data_layout(target.data_layout());
                let opts = LLVMCreatePassBuilderOptions();

                // TODO: Apparently without setting `debugify` pass as the first in the pipeline, the passes
                // after `place-safepoints` will fail to load returning a PassManager error.
                // Running `debugify` at every optimization level is a workaround until the issue is resolved.
                let pipeline = match opt_level.as_str() {
                    "O2" => {
                        "debugify,place-safepoints,rewrite-statepoints-for-gc,default<O2>,verify"
                    }
                    "O3" => {
                        "debugify,place-safepoints,rewrite-statepoints-for-gc,default<O3>,verify"
                    }
                    // Default optimization level
                    //_ => "debugify,place-safepoints,rewrite-statepoints-for-gc,default<O1>,verify",
                    _ => "default<O1>,verify",
                };

                let pipeline = CString::new(pipeline).unwrap();

                let err = LLVMRunPasses(
                    llvm_module.value_ref(),
                    pipeline.as_ptr(),
                    target.value_ref(),
                    opts,
                );
                if !err.is_null() {
                    let err_ptr = LLVMGetErrorMessage(err);
                    let c_str = CStr::from_ptr(err_ptr);
                    let error_message = c_str.to_string_lossy().into_owned();

                    eprintln!("Error during optimization passes: {error_message}");
                    // Handle the error appropriately, e.g., log it or panic.
                }
                LLVMDisposePassBuilderOptions(opts);
            }
        }
    }

    /// Compile the built modules to an object file and write it to the provided `buffer`.
    pub fn compile_to_obj(&self, buffer: &mut MemoryBuffer, target: TargetMachine) {
        for module in &self.modules {
            unsafe {
                let mut err_msg = std::ptr::null_mut();

                let res = LLVMTargetMachineEmitToMemoryBuffer(
                    target.value_ref(),
                    module.value_ref(),
                    LLVMCodeGenFileType::LLVMObjectFile,
                    &mut err_msg,
                    &mut *buffer.value_ref(),
                );
                if res != 0 {
                    todo!("Error during compilation to object file");
                }
            }
        }
    }

    pub fn get_last_module(&self) -> Option<&Module> {
        self.modules.last()
    }
}
