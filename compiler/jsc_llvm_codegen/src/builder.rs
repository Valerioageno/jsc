use crate::basic_block::BasicBlock;
use crate::fn_value::FnValue;
use crate::module::Module;
use crate::type_::Type;
use crate::value::Value;
use llvm_sys::core::{
    LLVMBuildAlloca, LLVMBuildArrayAlloca, LLVMBuildCall2, LLVMBuildFAdd, LLVMBuildFDiv,
    LLVMBuildFSub, LLVMBuildGEP2, LLVMBuildLoad2, LLVMBuildRet, LLVMBuildStore,
    LLVMCreateBuilderInContext, LLVMDisposeBuilder, LLVMGetInsertBlock, LLVMPositionBuilderAtEnd,
};

use llvm_sys::prelude::{LLVMBuilderRef, LLVMValueRef};
use std::ffi::CStr;
use std::marker::PhantomData;

/// Wrapper for a LLVM IR Builder.
/// Source: https://llvm.org/doxygen/classllvm_1_1IRBuilderBase.html
pub struct Builder<'llvm> {
    builder: LLVMBuilderRef,
    _ctx: PhantomData<&'llvm ()>,
}

impl<'llvm> Builder<'llvm> {
    pub fn value_ref(&self) -> LLVMBuilderRef {
        self.builder
    }

    /// Position the IR Builder at the end of the given Basic Block.
    pub fn pos_at_end(&self, bb: BasicBlock<'llvm>) {
        unsafe {
            LLVMPositionBuilderAtEnd(self.builder, bb.value_ref());
        }
    }
    /// Emit a [ret](https://llvm.org/docs/LangRef.html#ret-instruction) instruction.
    pub fn ret(&self, ret: Value<'llvm>) {
        unsafe { LLVMBuildRet(self.builder, ret.value_ref()) };
    }

    pub fn load(&self, ty: Type, ptr: Value<'llvm>) -> Value<'llvm> {
        let value_ref = unsafe {
            LLVMBuildLoad2(
                self.builder,
                ty.value_ref(),
                ptr.value_ref(),
                c"load".as_ptr(),
            )
        };

        Value::new(value_ref)
    }

    pub fn global_string_ptr(&self, s: &CStr) -> Value<'llvm> {
        unsafe {
            let v =
                llvm_sys::core::LLVMBuildGlobalString(self.builder, s.as_ptr(), c"str".as_ptr());
            Value::new(v)
        }
    }

    pub fn allocate_and_store(&self, ty: Type, value: Value<'llvm>, name: &CStr) -> Value<'llvm> {
        let assign = self.alloca(ty, name);
        let value_ref =
            unsafe { LLVMBuildStore(self.builder, value.value_ref(), assign.value_ref()) };

        Value::new(value_ref)
    }

    /// Compute the address of the element at `index` within the array pointed to by `ptr`.
    pub fn gep(
        &self,
        elem_ty: Type<'llvm>,
        ptr: Value<'llvm>,
        index: Value<'llvm>,
    ) -> Value<'llvm> {
        let value = unsafe {
            LLVMBuildGEP2(
                self.builder,
                elem_ty.value_ref(),
                ptr.value_ref(),
                [index.value_ref()].as_mut_ptr(),
                1,
                c"gep".as_ptr(),
            )
        };
        Value::new(value)
    }

    fn alloca(&self, ty: Type, name: &CStr) -> Value<'llvm> {
        let value = unsafe { LLVMBuildAlloca(self.builder, ty.value_ref(), name.as_ptr()) };
        Value::new(value)
    }

    /// Allocate an array of `len` elements of type `ty` on the stack, returning
    /// a pointer to the first element.
    pub fn array_alloca(&self, ty: Type<'llvm>, len: Value<'llvm>, name: &CStr) -> Value<'llvm> {
        let value = unsafe {
            LLVMBuildArrayAlloca(self.builder, ty.value_ref(), len.value_ref(), name.as_ptr())
        };
        Value::new(value)
    }

    /// Store `value` at the address pointed to by `ptr`.
    pub fn store(&self, ptr: Value<'llvm>, value: Value<'llvm>) -> Value<'llvm> {
        let value_ref = unsafe { LLVMBuildStore(self.builder, value.value_ref(), ptr.value_ref()) };
        Value::new(value_ref)
    }

    /// Emit a [fadd](https://llvm.org/docs/LangRef.html#fadd-instruction) instruction.
    pub fn fadd(&self, lhs: Value<'llvm>, rhs: Value<'llvm>) -> Value<'llvm> {
        let value = unsafe {
            LLVMBuildFAdd(
                self.builder,
                lhs.value_ref(),
                rhs.value_ref(),
                c"fadd".as_ptr(),
            )
        };
        Value::new(value)
    }

    /// Emit a fsub instruction.
    pub fn fsub(&self, lhs: Value<'llvm>, rhs: Value<'llvm>) -> Value<'llvm> {
        let value = unsafe {
            LLVMBuildFSub(
                self.builder,
                lhs.value_ref(),
                rhs.value_ref(),
                c"fsub".as_ptr(),
            )
        };
        Value::new(value)
    }

    /// Emit a [fdiv](https://llvm.org/docs/LangRef.html#fdiv-instruction) instruction.
    pub fn fdiv(&self, lhs: Value<'llvm>, rhs: Value<'llvm>) -> Value<'llvm> {
        let value = unsafe {
            LLVMBuildFDiv(
                self.builder,
                lhs.value_ref(),
                rhs.value_ref(),
                c"fdiv".as_ptr(),
            )
        };
        Value::new(value)
    }

    /// Get the current insert block of the builder.
    pub fn get_insert_block(&self) -> BasicBlock<'llvm> {
        unsafe { BasicBlock::new(LLVMGetInsertBlock(self.builder)) }
    }

    /// Add a function call instruction to the IR.
    pub fn fn_call(
        &self,
        // The name of the returned value on the stack. Should be and empty string if the return type
        // of the function is `void`.
        name: &CStr,
        fn_type: Type<'llvm>,
        fn_value: FnValue<'llvm>,
        args: &mut [LLVMValueRef],
    ) -> Value<'llvm> {
        unsafe {
            Value::new(LLVMBuildCall2(
                self.value_ref(),
                fn_type.value_ref(),
                fn_value.value_ref(),
                args.as_mut_ptr(),
                args.len() as u32,
                name.as_ptr(),
            ))
        }
    }

    /// Call through a computed function pointer (e.g. a callee resolved at runtime),
    /// rather than a statically named `FnValue`. `fn_type` must match the callee's
    /// actual signature -- for a runtime-resolved callee that is `callable_fn_type`.
    pub fn indirect_call(
        &self,
        name: &CStr,
        fn_type: Type<'llvm>,
        callee: Value<'llvm>,
        args: &mut [LLVMValueRef],
    ) -> Value<'llvm> {
        unsafe {
            Value::new(LLVMBuildCall2(
                self.value_ref(),
                fn_type.value_ref(),
                callee.value_ref(),
                args.as_mut_ptr(),
                args.len() as u32,
                name.as_ptr(),
            ))
        }
    }
}

impl Drop for Builder<'_> {
    fn drop(&mut self) {
        unsafe { LLVMDisposeBuilder(self.builder) }
    }
}

impl<'llvm> From<&'llvm Module> for Builder<'llvm> {
    fn from(module: &'llvm Module) -> Self {
        let builder = unsafe { LLVMCreateBuilderInContext(module.ctx) };

        Builder {
            builder,
            _ctx: PhantomData,
        }
    }
}
