use crate::builder::Builder;
use crate::fn_value::FnValue;
use crate::memory_buffer::MemoryBuffer;
use crate::module::Module;
use crate::target_machine::TargetMachine;
use jsc_ast::visit::AstVisitor;
use llvm_sys::error::LLVMGetErrorMessage;
use llvm_sys::target_machine::{LLVMCodeGenFileType, LLVMTargetMachineEmitToMemoryBuffer};

use llvm_sys::transforms::pass_builder::{
    LLVMCreatePassBuilderOptions, LLVMDisposePassBuilderOptions, LLVMRunPasses,
};
use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::rc::Rc;

use super::symbol_table::{SymbolTable, SymbolTableRef};

pub struct CodeGen<'llvm> {
    pub(super) module: &'llvm Module,
    pub(super) builder: Builder<'llvm>,
    #[allow(dead_code)]
    /// Used for keeping track of symbols in the top scope.
    pub(super) symbol_table: SymbolTableRef,
    pub(super) current_scope: SymbolTableRef,
    pub(super) current_function: Option<FnValue<'llvm>>,
}

impl<'llvm> CodeGen<'llvm> {
    /// Create a new `CodeGen` instance with the provided LLVM module.
    pub fn new(module: &'llvm Module) -> Self {
        let builder = Builder::from(module);
        let symbol_table = Rc::new(RefCell::new(SymbolTable::new(None)));

        CodeGen {
            module,
            builder,
            symbol_table: symbol_table.clone(),
            current_scope: symbol_table.clone(),
            current_function: None,
        }
    }

    pub fn dump_symbol_table(&self) {
        println!(">>> Dumping Symbol Table:");
        self.symbol_table.borrow().dump("Global");
    }

    /// Enter a new scope and return the old scope.
    pub fn enter_scope(&mut self) -> SymbolTableRef {
        let old_scope = self.current_scope.clone();
        let new_scope = Rc::new(RefCell::new(SymbolTable::new(Some(old_scope.clone()))));

        self.current_scope = new_scope;
        old_scope
    }

    /// Exit the current scope and return to the parent scope.
    pub fn exit_scope(&mut self, current: SymbolTableRef) {
        self.current_scope = current
            .borrow()
            .parent()
            .unwrap_or(self.symbol_table.clone());
    }

    /// Print the LLVM IR of the module to stdout.
    pub fn dump_module(&self) {
        self.module.dump();
    }

    /// Print the LLVM IR of the module as a string.
    pub fn print_module(&self) -> String {
        self.module.print()
    }

    /// Compile the provided AST program into LLVM IR.
    pub fn compile_ast(&mut self, program: &jsc_ast::Program) {
        self.visit_program(program);
    }

    /// Run the optimization passes on the current module.
    pub fn run_optimization_passes(&self, target: &TargetMachine, opt_level: String) {
        self.module.set_target(target.triple().clone());
        unsafe {
            self.module.set_data_layout(target.data_layout());
            let opts = LLVMCreatePassBuilderOptions();

            // TODO: Apparently without setting `debugify` pass as the first in the pipeline, the passes
            // after `place-safepoints` will fail to load returning a PassManager error.
            // Running `debugify` at every optimization level is a workaround until the issue is resolved.
            let pipeline = match opt_level.as_str() {
                "O2" => "debugify,place-safepoints,rewrite-statepoints-for-gc,default<O2>,verify",
                "O3" => "debugify,place-safepoints,rewrite-statepoints-for-gc,default<O3>,verify",
                // Default optimization level
                //_ => "debugify,place-safepoints,rewrite-statepoints-for-gc,default<O1>,verify",
                // For development purpose we skip some passes.
                _ => "default<O1>,verify",
            };

            let pipeline = CString::new(pipeline).unwrap();

            let err = LLVMRunPasses(
                self.module.value_ref(),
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
            } else {
                println!("Optimization passes completed successfully.");
            }
            LLVMDisposePassBuilderOptions(opts);
        }
    }

    /// Compile the current module to an object file and write it to the provided `buffer`.
    pub fn compile_to_obj(&self, buffer: &mut MemoryBuffer, target: TargetMachine) {
        unsafe {
            let mut err_msg = std::ptr::null_mut();

            let res = LLVMTargetMachineEmitToMemoryBuffer(
                target.value_ref(),
                self.module.value_ref(),
                LLVMCodeGenFileType::LLVMObjectFile,
                &mut err_msg,
                &mut *buffer.value_ref(),
            );
            if res != 0 {
                todo!("Error during compilation to object file");
            }

            println!(">>> Size of object file: {}", buffer.bytes().len());
        }
    }
}
