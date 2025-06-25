use std::ffi::CString;

use crate::basic_block::BasicBlock;
use crate::fn_value::FnValue;
use crate::type_::Type;
use llvm_sys::core::{
    LLVMAddFunction, LLVMAppendBasicBlockInContext, LLVMContextCreate, LLVMContextDispose,
    LLVMDisposeModule, LLVMDoubleTypeInContext, LLVMDumpModule, LLVMFunctionType,
    LLVMInt32TypeInContext, LLVMModuleCreateWithNameInContext, LLVMPrintModuleToString,
    LLVMSetTarget,
};

use llvm_sys::prelude::{LLVMContextRef, LLVMModuleRef};

/// Modules are the top level container of all other LLVM Intermediate
/// Representation (IR) objects. Each module directly contains a list
/// of globals variables, a list of functions, a list of libraries
/// (or other modules) this module depends on, a symbol table,
/// and various data about the target's characteristics.
///
/// A module maintains a GlobalList object that is used to hold all
/// constant references to global variables in the module.
/// When a global variable is destroyed, it should have no entries in the GlobalList. The main container class for the LLVM Intermediate Representation.
///
/// Source: https://llvm.org/doxygen/classllvm_1_1Module.html#details
pub struct Module {
    pub ctx: LLVMContextRef,
    module: LLVMModuleRef,
}

impl<'llvm> Module {
    /// Creates a new LLVM module with a unique name in the given context.
    pub fn new() -> Self {
        let (ctx, module) = unsafe {
            let c = LLVMContextCreate();
            let m = LLVMModuleCreateWithNameInContext(c"module".as_ptr().cast(), c);
            (c, m)
        };

        Module { ctx, module }
    }

    /// Append a Basic Block to the end of the function referenced by the value reference
    /// `fn_value`.
    pub fn append_basic_block(&'llvm self, fn_value: FnValue<'llvm>) -> BasicBlock<'llvm> {
        let block = unsafe {
            LLVMAppendBasicBlockInContext(self.ctx, fn_value.value_ref(), c"block".as_ptr())
        };

        BasicBlock::new(block)
    }

    pub fn print(&self) -> String {
        unsafe {
            let str_ptr = LLVMPrintModuleToString(self.module);
            std::ffi::CStr::from_ptr(str_ptr)
                .to_string_lossy()
                .into_owned()
        }
    }

    /// Add a function with the given `name` and `fn_type` to the module and return a value
    /// reference representing the function.
    pub fn add_fn(&'llvm self, fn_type: Type<'llvm>) -> FnValue<'llvm> {
        let fn_type = unsafe {
            LLVMFunctionType(
                fn_type.value_ref(),
                std::ptr::null_mut(), // No parameters for now
                0,                    // No parameters
                0,                    // Not variadic
            )
        };
        let value_ref = unsafe {
            LLVMAddFunction(
                self.module,
                // TODO: support custom function declarations
                c"main_function".as_ptr(),
                fn_type,
            )
        };
        FnValue::new(value_ref)
    }

    /// Set the target triple for the module.
    ///
    /// Setting the target in the module allows the LLD
    /// to correctly generate code for the specified target architecture.
    pub fn set_target(&self, target: CString) {
        unsafe {
            LLVMSetTarget(self.module, target.as_ptr());
        }
    }

    /// Get a type reference representing a `f64` float.
    pub fn type_f64(&self) -> Type<'llvm> {
        let type_ref = unsafe { LLVMDoubleTypeInContext(self.ctx) };
        Type::new(type_ref)
    }

    pub fn type_i32(&self) -> Type<'llvm> {
        let type_ref = unsafe { LLVMInt32TypeInContext(self.ctx) };
        Type::new(type_ref)
    }

    /// Dump LLVM IR emitted into the Module to stdout.
    pub fn dump(&self) {
        unsafe { LLVMDumpModule(self.module) };
    }

    /// Get the raw LLVM module reference.
    pub fn value_ref(&self) -> LLVMModuleRef {
        self.module
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        unsafe {
            LLVMDisposeModule(self.module);
            LLVMContextDispose(self.ctx);
        }
    }
}

impl Default for Module {
    fn default() -> Self {
        Self::new()
    }
}
