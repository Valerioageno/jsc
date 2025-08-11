use crate::builder::Builder;
use crate::memory_buffer::MemoryBuffer;
use crate::module::Module;
use crate::target_machine::TargetMachine;
use jsc_ast::visit::AstVisitor;
use llvm_sys::target_machine::{LLVMCodeGenFileType, LLVMTargetMachineEmitToMemoryBuffer};

use llvm_sys::transforms::pass_builder::{LLVMCreatePassBuilderOptions, LLVMRunPasses};
use std::cell::RefCell;
use std::ffi::CString;
use std::rc::Rc;

use super::symbol_table::{SymbolTable, SymbolTableRef};

pub struct CodeGen<'llvm> {
    pub(super) module: &'llvm Module,
    pub(super) builder: Builder<'llvm>,
    #[allow(dead_code)]
    /// Used for keeping track of symbols in the top scope.
    pub(super) symbol_table: SymbolTableRef,
    pub(super) current_scope: SymbolTableRef,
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
        }
    }

    pub fn enter_scope(&mut self) -> SymbolTableRef {
        let old_scope = self.current_scope.clone();
        let new_scope = Rc::new(RefCell::new(SymbolTable::new(Some(old_scope.clone()))));
        self.current_scope = new_scope;
        old_scope
    }

    pub fn exit_scope(&mut self) -> SymbolTableRef {
        let exited_scope = self.current_scope.clone();
        if let Some(parent) = exited_scope.borrow().parent() {
            self.current_scope = parent;
        } else {
            panic!("Cannot exit scope: No parent scope available.");
        }

        exited_scope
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
        unsafe {
            let opts = LLVMCreatePassBuilderOptions();

            let pipeline = match opt_level.as_str() {
                "O2" => "default<O2>,place-safepoints,rewrite-statepoints-for-gc,verify",
                "O3" => "default<O3>,place-safepoints,rewrite-statepoints-for-gc,verify",
                // Default optimization level
                _ => "default<O1>,debugify,place-safepoints,rewrite-statepoints-for-gc,verify",
            };

            let pipeline = CString::new(pipeline).unwrap();

            let err = LLVMRunPasses(
                self.module.value_ref(),
                pipeline.as_ptr(),
                target.value_ref(),
                opts,
            );
            if !err.is_null() {
                println!("Error during optimization passes");
                // Handle the error appropriately, e.g., log it or panic.
            } else {
                println!("Optimization passes completed successfully.");
            }
        }
    }

    /// Compile the current module to an object file and write it to the provided `buffer`.
    pub fn compile_to_obj(&self, buffer: &mut MemoryBuffer, target: TargetMachine) {
        unsafe {
            self.module.set_target(target.triple().clone());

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
