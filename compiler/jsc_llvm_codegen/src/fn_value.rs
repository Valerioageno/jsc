use crate::type_::Type;
use crate::value::Value;
use llvm_sys::core::{LLVMDumpValue, LLVMGetParam, LLVMGlobalGetValueType, LLVMSetLinkage};
use std::ops::Deref;

use llvm_sys::LLVMLinkage;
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

    /// Return the underlying `Value` of the function value.
    pub fn value(self) -> Value<'llvm> {
        self.0
    }

    /// Get the underlying LLVM value reference.
    pub fn value_ref(self) -> LLVMValueRef {
        self.0.value_ref()
    }

    /// Print the LLVM IR of the function value to stdout.
    pub fn dump(&self) {
        unsafe {
            LLVMDumpValue(self.value_ref());
        }
    }

    /// Set the linkage of the function value.
    pub fn set_linkage(&self, linkage: LLVMLinkage) {
        unsafe {
            LLVMSetLinkage(self.value_ref(), linkage);
        }
    }

    /// Get function parameter
    pub fn get_param(&self, index: u32) -> Option<Value<'llvm>> {
        unsafe {
            let param_ref = LLVMGetParam(self.value_ref(), index);
            if param_ref.is_null() {
                None
            } else {
                Some(Value::new(param_ref))
            }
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
