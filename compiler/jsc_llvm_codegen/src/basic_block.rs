use llvm_sys::core::LLVMGetBasicBlockName;
use llvm_sys::prelude::LLVMBasicBlockRef;
use std::marker::PhantomData;

/// LLVM Basic Block Representation.
///
/// A basic block is simply a container of instructions that execute sequentially.
/// Basic blocks are Values because they are referenced by instructions such
/// as branches and switch tables. The type of a BasicBlock is "Type::LabelTy"
/// because the basic block represents a label to which a branch can jump.
///
/// A well formed basic block is formed of a list of non-terminating instructions
/// followed by a single terminator instruction. Terminator instructions
/// may not occur in the middle of basic blocks, and must terminate the blocks.
/// The BasicBlock class allows malformed basic blocks to occur because it may
/// be useful in the intermediate stage of constructing or modifying a program.
/// However, the verifier will ensure that basic blocks are "well formed".
///
/// Source: https://llvm.org/doxygen/classllvm_1_1BasicBlock.html#details
#[derive(Copy, Clone)]
pub struct BasicBlock<'llvm>(LLVMBasicBlockRef, PhantomData<&'llvm ()>);

impl<'llvm> BasicBlock<'llvm> {
    pub fn new(bb_ref: LLVMBasicBlockRef) -> Self {
        BasicBlock(bb_ref, PhantomData)
    }

    /// Get the underlying LLVM Basic Block reference.
    pub fn value_ref(self) -> LLVMBasicBlockRef {
        self.0
    }

    /// Get the basic block name
    pub fn name(&self) -> String {
        unsafe {
            let name_ptr = llvm_sys::core::LLVMGetBasicBlockName(self.value_ref());
            std::ffi::CStr::from_ptr(name_ptr)
                .to_string_lossy()
                .into_owned()
        }
    }
}
