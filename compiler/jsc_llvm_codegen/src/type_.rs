use crate::value::Value;
use llvm_sys::LLVMTypeKind::LLVMVoidTypeKind;
use llvm_sys::core::{
    LLVMConstInt, LLVMConstNull, LLVMConstReal, LLVMDumpType, LLVMGetReturnType, LLVMGetTypeKind,
};
use llvm_sys::prelude::LLVMTypeRef;
use std::marker::PhantomData;

/// Wrapper for a LLVM Type Reference.
///
/// The instances of the Type class are immutable: once they are created, they are never changed.
/// Also note that only one instance of a particular type is ever created.
/// Thus seeing if two types are equal is a matter of doing a trivial pointer comparison.
/// To enforce that no two equal instances are created,
/// Type instances can only be created via static factory methods in class
/// Type and in derived classes. Once allocated, Types are never free'd.
///
/// Source: https://llvm.org/doxygen/classllvm_1_1Type.html#details
#[derive(Copy, Clone, Debug)]
#[repr(transparent)]
pub struct Type<'llvm>(LLVMTypeRef, PhantomData<&'llvm ()>);

impl<'llvm> Type<'llvm> {
    /// Create a new LLVM Type
    pub fn new(type_ref: LLVMTypeRef) -> Self {
        Self(type_ref, PhantomData)
    }

    /// Dump the LLVM Type to stdout.
    pub fn dump(&self) {
        unsafe { LLVMDumpType(self.0) };
    }

    pub fn value_ref(self) -> LLVMTypeRef {
        self.0
    }

    /// Get the return type of a function type.
    pub fn get_ret_type(self) -> Type<'llvm> {
        unsafe {
            let ret_type = LLVMGetReturnType(self.0);
            Type::new(ret_type)
        }
    }

    /// Check if the type is a void type.
    pub fn is_void(self) -> bool {
        unsafe { LLVMVoidTypeKind == LLVMGetTypeKind(self.0) }
    }

    /// Get a value reference representing the const `f64` value.
    pub fn const_f64(self, n: f64) -> Value<'llvm> {
        let value_ref = unsafe { LLVMConstReal(self.0, n) };
        Value::new(value_ref)
    }

    pub fn const_i32(self, n: u64) -> Value<'llvm> {
        let value_ref = unsafe { LLVMConstInt(self.0, n, 0) }; // Assuming i32 is represented as a float
        Value::new(value_ref)
    }

    pub fn const_i64(self, n: u64) -> Value<'llvm> {
        let value_ref = unsafe { LLVMConstInt(self.0, n, 0) }; // Assuming i32 is represented as a float
        Value::new(value_ref)
    }

    /// Get null value of the given type.
    ///
    ///# Safety
    ///
    /// Type must be a pointer.
    pub unsafe fn const_null(self) -> Value<'llvm> {
        let value_ref = unsafe { LLVMConstNull(self.0) };
        Value::new(value_ref)
    }

    /// Get a value reference representing the const `void` type.
    pub fn const_void(self) -> Value<'llvm> {
        // In LLVM, void is represented as a null pointer.
        Value::new(std::ptr::null_mut())
    }
}
