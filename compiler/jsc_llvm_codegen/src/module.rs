use std::ffi::{CStr, CString};

use crate::basic_block::BasicBlock;
use crate::fn_value::FnValue;
use crate::type_::Type;
use llvm_sys::core::{
    LLVMAddFunction, LLVMAppendBasicBlockInContext, LLVMContextCreate, LLVMContextDispose,
    LLVMDisposeModule, LLVMDoubleTypeInContext, LLVMDumpModule, LLVMFunctionType,
    LLVMGetNamedFunction, LLVMInt32TypeInContext, LLVMInt64TypeInContext,
    LLVMModuleCreateWithNameInContext, LLVMPrintModuleToString, LLVMSetTarget,
    LLVMVoidTypeInContext,
};

use llvm_sys::prelude::{LLVMContextRef, LLVMModuleRef, LLVMTypeRef};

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
    pub fn append_basic_block(
        &'llvm self,
        fn_value: FnValue<'llvm>,
        block_name: &CStr,
    ) -> BasicBlock<'llvm> {
        let block = unsafe {
            LLVMAppendBasicBlockInContext(self.ctx, fn_value.value_ref(), block_name.as_ptr())
        };

        BasicBlock::new(block)
    }

    /// Get a function by its name from the module.
    pub fn get_named_function(&'llvm self, fn_name: &CStr) -> Option<FnValue<'llvm>> {
        let value_ref = unsafe { LLVMGetNamedFunction(self.module, fn_name.as_ptr()) };

        if value_ref.is_null() {
            None
        } else {
            Some(FnValue::new(value_ref))
        }
    }

    /// Returns a string representation of the module's contents.
    pub fn print(&self) -> String {
        unsafe {
            let str_ptr = LLVMPrintModuleToString(self.module);
            std::ffi::CStr::from_ptr(str_ptr)
                .to_string_lossy()
                .into_owned()
        }
    }

    /// Declare a new function with the given name and return type.
    /// If no basic blocks are appended on it the function will be simply declared
    /// leaving to the linker the duty of replacing it with the correct definition
    ///
    /// Use `add_fn_definition` to define a function
    pub fn add_fn_declaration(&'llvm self, fn_type: Type<'llvm>, fn_name: &CStr) -> FnValue<'llvm> {
        let value_ref =
            unsafe { LLVMAddFunction(self.module, fn_name.as_ptr(), fn_type.value_ref()) };
        FnValue::new(value_ref)
    }

    /// Define a function with the given name and return type
    /// The method already appends the basic block
    pub fn add_fn_definition(
        &'llvm self,
        fn_type: Type<'llvm>,
        fn_name: &CStr,
    ) -> BasicBlock<'llvm> {
        let fn_value = self.add_fn_declaration(fn_type, fn_name);
        self.append_basic_block(fn_value, fn_name)
    }

    /// Create all the types related to a function definition
    pub fn create_fn_types(
        &'llvm self,
        ret_type: Type<'llvm>,
        args: &mut [LLVMTypeRef],
    ) -> Type<'llvm> {
        unsafe {
            Type::new(LLVMFunctionType(
                ret_type.value_ref(),
                args.as_mut_ptr(),
                args.len() as u32,
                0,
            ))
        }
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

    pub fn type_i64(&self) -> Type<'llvm> {
        let type_ref = unsafe { LLVMInt64TypeInContext(self.ctx) };
        Type::new(type_ref)
    }

    pub fn type_void(&self) -> Type<'llvm> {
        let type_ref = unsafe { LLVMVoidTypeInContext(self.ctx) };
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
