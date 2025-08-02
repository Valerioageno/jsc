use crate::type_::Type;
use crate::value::Value;
use llvm_sys::core::LLVMDisposeMessage;
use llvm_sys::core::LLVMGetTypeAttributeValue;
use llvm_sys::core::LLVMGlobalGetValueType;
use llvm_sys::core::LLVMPrintTypeToString;
use std::ffi::CStr;
use std::ops::Deref;

use llvm_sys::core::{LLVMDumpValue, LLVMGetElementType, LLVMTypeOf};
use llvm_sys::prelude::LLVMValueRef;

#[derive(Copy, Clone, Debug)]
#[repr(transparent)]
pub struct FnValue<'llvm>(Value<'llvm>);

impl<'llvm> Deref for FnValue<'llvm> {
    type Target = Value<'llvm>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'llvm> FnValue<'llvm> {
    /// Create a new FnValue instance.
    pub(super) fn new(value_ref: LLVMValueRef) -> Self {
        let value = Value::new(value_ref);

        Self(value)
    }

    pub fn value(self) -> Value<'llvm> {
        self.0
    }

    pub fn value_ref(self) -> LLVMValueRef {
        self.0.value_ref()
    }

    pub fn dump(&self) {
        unsafe {
            LLVMDumpValue(self.value_ref());
        }
    }

    /// Get the type of the function value.
    ///
    /// GitHub issue: https://github.com/llvm/llvm-project/issues/72798
    pub fn get_function_type(self) -> Type<'llvm> {
        unsafe {
            let type_ref = LLVMGlobalGetValueType(self.value_ref());

            Type::new(type_ref)
        }
    }
}
