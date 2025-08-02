use crate::builder::Builder;
use crate::memory_buffer::MemoryBuffer;
use crate::module::Module;
use crate::target_machine::TargetMachine;
use jsc_ast::visit::AstVisitor;
use llvm_sys::target_machine::{LLVMCodeGenFileType, LLVMTargetMachineEmitToMemoryBuffer};

pub struct CodeGen<'llvm> {
    pub(super) module: &'llvm Module,
    pub(super) builder: Builder<'llvm>,
}

impl<'llvm> CodeGen<'llvm> {
    /// Create a new `CodeGen` instance with the provided LLVM module.
    pub fn new(module: &'llvm Module) -> Self {
        let builder = Builder::from(module);
        CodeGen { module, builder }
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
