use std::ffi::{CStr, CString};

use crate::basic_block::BasicBlock;
use crate::fn_value::FnValue;
use crate::type_::Type;
use crate::value::Value;
use llvm_sys::core::{
    LLVMAddAttributeAtIndex, LLVMAddFunction, LLVMAddGlobal, LLVMAppendBasicBlockInContext,
    LLVMContextCreate, LLVMContextDispose, LLVMCreateStringAttribute, LLVMDisposeModule,
    LLVMDoubleTypeInContext, LLVMDumpModule, LLVMFunctionType, LLVMGetNamedFunction,
    LLVMGetNamedGlobal, LLVMInt1TypeInContext, LLVMInt8TypeInContext, LLVMInt32TypeInContext,
    LLVMInt64TypeInContext, LLVMModuleCreateWithNameInContext, LLVMPointerType,
    LLVMPrintModuleToString, LLVMSetDataLayout, LLVMSetGC, LLVMSetInitializer, LLVMSetTarget,
    LLVMStructCreateNamed, LLVMVoidTypeInContext,
};

use llvm_sys::LLVMAttributeFunctionIndex;
use llvm_sys::LLVMLinkage;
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

    /// Add a global variable to the module.
    pub fn add_global(&'llvm self, value_type: Type<'llvm>, name: &CStr) -> Value<'llvm> {
        unsafe {
            Value::new(LLVMAddGlobal(
                self.module,
                value_type.value_ref(),
                name.as_ptr(),
            ))
        }
    }

    /// Get a global variable by its name from the module.
    pub fn get_named_global(&'llvm self, name: &CStr) -> Option<Value<'llvm>> {
        let value_ref = unsafe { LLVMGetNamedGlobal(self.module, name.as_ptr()) };

        if value_ref.is_null() {
            None
        } else {
            Some(Value::new(value_ref))
        }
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

    /// Declare the safepoint poll function (runtime fn).
    /// This function is used by the garbage collector to
    /// check if the references should be collected and if so collect them.
    pub fn declare_safepoint_poll(&'llvm self) {
        let fn_type = unsafe {
            Type::new(LLVMFunctionType(
                self.type_void().value_ref(),
                [].as_mut_ptr(),
                0,
                0,
            ))
        };

        let safepoint_fn = self.add_fn_declaration(fn_type, c"gc.safepoint_poll");

        safepoint_fn.set_linkage(LLVMLinkage::LLVMExternalLinkage);
        self.add_fn_attribute(safepoint_fn, b"gc-leaf-function", b"true");
        self.add_fn_attribute(safepoint_fn, b"nounwind", b"");
    }

    /// Add a function attribute.
    pub fn add_fn_attribute(
        &'llvm self,
        fn_value: FnValue<'llvm>,
        attr_name: &'static [u8],
        attr_value: &'static [u8],
    ) {
        unsafe {
            let attr = LLVMCreateStringAttribute(
                self.ctx,
                attr_name.as_ptr() as *const _,
                attr_name.len() as u32,
                attr_value.as_ptr() as *const _,
                attr_value.len() as u32,
            );
            LLVMAddAttributeAtIndex(fn_value.value_ref(), LLVMAttributeFunctionIndex, attr);
        }
    }

    /// Define a function with the given name and return type
    /// The method already appends the basic block
    pub fn add_fn_definition(
        &'llvm self,
        fn_type: Type<'llvm>,
        fn_name: &CStr,
    ) -> (FnValue<'llvm>, BasicBlock<'llvm>) {
        let fn_value = self.add_fn_declaration(fn_type, fn_name);

        unsafe {
            let gc_strategy = CString::new("statepoint-example")
                .expect("Failed to create CString for gc_strategy");
            LLVMSetGC(fn_value.value_ref(), gc_strategy.as_ptr());

            //Disable tail call optimization
            self.add_fn_attribute(fn_value, b"disable-tail-calls", b"true");
        }

        (fn_value, self.append_basic_block(fn_value, fn_name))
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

    pub fn v2_create_fn_types(
        &'llvm self,
        ret_type: Type<'llvm>,
        args: Vec<Type<'llvm>>,
    ) -> Type<'llvm> {
        let mut llvm_args: Vec<*mut llvm_sys::LLVMType> =
            args.iter().map(|ty| ty.value_ref()).collect();

        unsafe {
            Type::new(LLVMFunctionType(
                ret_type.value_ref(),
                llvm_args.as_mut_ptr(),
                args.len() as u32,
                0,
            ))
        }
    }

    /// Set the target triple for the module.
    ///
    /// Setting the target in the module allows the LLD and the GC passes
    /// to correctly generate code for the specified target architecture.
    pub fn set_target(&self, target: CString) {
        unsafe {
            LLVMSetTarget(self.module, target.as_ptr());
        }
    }

    /// Set the data layout for the module.
    ///
    /// # Safety
    /// data_layout gets deferenced.
    pub unsafe fn set_data_layout(&self, data_layout: *mut i8) {
        unsafe {
            LLVMSetDataLayout(self.module, data_layout);
        }
    }

    /// Set the initializer for a global variable.
    pub fn set_global_initializer(&self, global: Value<'llvm>, initializer: &Value<'llvm>) {
        unsafe {
            LLVMSetInitializer(global.value_ref(), initializer.value_ref());
        }
    }

    /// Create a named struct type in the module's context.
    pub fn create_named_struct(&self, name: &CStr) -> Type<'llvm> {
        let type_ref = unsafe { LLVMStructCreateNamed(self.ctx, name.as_ptr()) };
        Type::new(type_ref)
    }

    /// Get a type reference representing a `f64` float.
    pub fn type_f64(&self) -> Type<'llvm> {
        let type_ref = unsafe { LLVMDoubleTypeInContext(self.ctx) };
        Type::new(type_ref)
    }

    /// Get a pointer type to the given `pointee_type`.
    pub fn type_ptr(&self, pointee_type: Type<'llvm>) -> Type<'llvm> {
        let type_ref = unsafe { LLVMPointerType(pointee_type.value_ref(), 0) };
        Type::new(type_ref)
    }

    pub fn type_i1(&self) -> Type<'llvm> {
        let type_ref = unsafe { LLVMInt1TypeInContext(self.ctx) };
        Type::new(type_ref)
    }

    pub fn type_i8(&self) -> Type<'llvm> {
        let type_ref = unsafe { LLVMInt8TypeInContext(self.ctx) };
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
