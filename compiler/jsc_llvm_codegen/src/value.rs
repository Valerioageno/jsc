use llvm_sys::core::{LLVMDumpValue, LLVMGetValueName2, LLVMSetValueName2};
use llvm_sys::prelude::LLVMValueRef;
use std::marker::PhantomData;

use std::ffi::CString;

/// LLVM Value Representation.
///
/// This is a very important LLVM class.
/// It is the base class of all values computed by a program
/// that may be used as operands to other values.
/// Value is the super class of other important classes such as
/// Instruction and Function. All Values have a Type.
/// Type is not a subclass of Value.
/// Some values can have a name and they belong to some Module.
/// Setting the name on the Value automatically updates the module's symbol table.
///
/// Every value has a "use list" that keeps track of which other Values are using this Value.
/// A Value can also have an arbitrary number of ValueHandle objects that
/// watch it and listen to RAUW and Destroy events. See llvm/IR/ValueHandle.h for details.
///
/// Source: https://llvm.org/doxygen/classllvm_1_1Value.html#details
#[derive(Copy, Clone, Debug)]
#[repr(transparent)]
pub struct Value<'llvm>(LLVMValueRef, PhantomData<&'llvm ()>);

impl<'llvm> Value<'llvm> {
    /// Create a new LLVM Value
    pub fn new(value: LLVMValueRef) -> Self {
        Self(value, PhantomData)
    }

    #[inline]
    pub fn value_ref(&self) -> LLVMValueRef {
        self.0
    }

    /// Dump the LLVM Value to stdout.
    pub fn dump(&self) {
        unsafe { LLVMDumpValue(self.value_ref()) };
    }

    pub fn set_name(&self, name: &str) {
        unsafe {
            LLVMSetValueName2(self.value_ref(), name.as_ptr() as *const _, name.len());
        }
    }

    /// Get the name of the LLVM Value as a CString.
    pub fn name(&self) -> Option<CString> {
        unsafe {
            let mut len: libc::size_t = 0;
            let name_ptr = LLVMGetValueName2(self.value_ref(), &mut len);
            if name_ptr.is_null() || len == 0 {
                None
            } else {
                let name_slice = std::slice::from_raw_parts(name_ptr as *const u8, len as usize);
                Some(CString::new(name_slice).unwrap())
            }
        }
    }
}
