use llvm_sys::core::{LLVMDisposeMemoryBuffer, LLVMGetBufferSize, LLVMGetBufferStart};
use llvm_sys::prelude::LLVMMemoryBufferRef;

use std::marker::PhantomData;

/// Wrapper on top of LLVMMemoryBuffer.
#[derive(Clone)]
#[repr(transparent)]
pub struct MemoryBuffer<'llvm>(LLVMMemoryBufferRef, PhantomData<&'llvm ()>);

impl<'llvm> MemoryBuffer<'llvm> {
    /// Creates a new empty memory buffer.
    pub fn new() -> Self {
        Self(std::ptr::null_mut(), PhantomData)
    }

    /// Returns a mutable reference to the underlying LLVMMemoryBufferRef.
    pub fn value_ref(&mut self) -> &mut LLVMMemoryBufferRef {
        &mut self.0
    }

    /// Get the memory buffer as bytes
    pub fn bytes(&self) -> &[u8] {
        if self.0.is_null() {
            return &[];
        }
        unsafe {
            let size = LLVMGetBufferSize(self.0);
            let data = LLVMGetBufferStart(self.0);
            std::slice::from_raw_parts(data as *const u8, size)
        }
    }
}

impl<'llvm> Default for MemoryBuffer<'llvm> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'llvm> Drop for MemoryBuffer<'llvm> {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                LLVMDisposeMemoryBuffer(self.0);
            }
        }
    }
}
