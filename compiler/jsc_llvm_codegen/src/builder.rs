use crate::basic_block::BasicBlock;
use crate::fn_value::FnValue;
use crate::module::Module;
use crate::type_::Type;
use crate::value::Value;
use llvm_sys::LLVMIntPredicate;
use llvm_sys::LLVMRealPredicate;
use llvm_sys::core::LLVMBuildPtrToInt;
use llvm_sys::core::{
    LLVMBuildBitCast, LLVMBuildBr, LLVMBuildCall2, LLVMBuildCondBr, LLVMBuildFCmp, LLVMBuildFDiv,
    LLVMBuildICmp, LLVMBuildLoad2, LLVMBuildOr, LLVMBuildRet, LLVMBuildSelect, LLVMBuildStore,
    LLVMCreateBuilderInContext, LLVMDisposeBuilder, LLVMPositionBuilderAtEnd,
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

    pub fn ptr_to_int(&self, value: Value<'llvm>, dest_ty: Type<'llvm>) -> Value<'llvm> {
        let value_ref = unsafe {
            LLVMBuildPtrToInt(
                self.builder,
                value.value_ref(),
                dest_ty.value_ref(),
                c"ptrtoint".as_ptr(),
            )
        };
        Value::new(value_ref)
    }

    pub fn fcmp_oeq(&self, lhs: Value<'llvm>, rhs: Value<'llvm>) -> Value<'llvm> {
        let value_ref = unsafe {
            LLVMBuildFCmp(
                self.builder,
                LLVMRealPredicate::LLVMRealOEQ,
                lhs.value_ref(),
                rhs.value_ref(),
                c"fcmp_oeq".as_ptr(),
            )
        };
        Value::new(value_ref)
    }

    /// Select a value given a condition
    pub fn select(
        &self,
        condition: Value<'llvm>,
        if_true: Value<'llvm>,
        if_false: Value<'llvm>,
    ) -> Value<'llvm> {
        let value_ref = unsafe {
            LLVMBuildSelect(
                self.builder,
                condition.value_ref(),
                if_true.value_ref(),
                if_false.value_ref(),
                c"select".as_ptr(),
            )
        };
        Value::new(value_ref)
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

    pub fn load(&self, ty: Type, ptr: Value<'llvm>, name: &CStr) -> Value<'llvm> {
        let value_ref =
            unsafe { LLVMBuildLoad2(self.builder, ty.value_ref(), ptr.value_ref(), name.as_ptr()) };

        Value::new(value_ref)
    }

    pub fn global_string_ptr(&self, s: &CStr) -> Value<'llvm> {
        unsafe {
            let v =
                llvm_sys::core::LLVMBuildGlobalString(self.builder, s.as_ptr(), c"str".as_ptr());
            Value::new(v)
        }
    }

    /// Store `value` at the address pointed to by `ptr`.
    pub fn store(&self, ptr: Value<'llvm>, value: Value<'llvm>) -> Value<'llvm> {
        let value_ref = unsafe { LLVMBuildStore(self.builder, value.value_ref(), ptr.value_ref()) };
        Value::new(value_ref)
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

    /// Emit an unconditional [br](https://llvm.org/docs/LangRef.html#br-instruction) instruction.
    pub fn br(&self, dest: BasicBlock<'llvm>) -> Value<'llvm> {
        let value_ref = unsafe { LLVMBuildBr(self.builder, dest.value_ref()) };
        Value::new(value_ref)
    }

    /// Emit a conditional [br](https://llvm.org/docs/LangRef.html#br-instruction) instruction.
    /// `cond` must be an `i1` value.
    pub fn cond_br(
        &self,
        cond: Value<'llvm>,
        then_bb: BasicBlock<'llvm>,
        else_bb: BasicBlock<'llvm>,
    ) -> Value<'llvm> {
        let value_ref = unsafe {
            LLVMBuildCondBr(
                self.builder,
                cond.value_ref(),
                then_bb.value_ref(),
                else_bb.value_ref(),
            )
        };
        Value::new(value_ref)
    }

    /// Reinterpret `value`'s bits as `dest_ty`, without any conversion.
    /// `dest_ty` must have the same bit width as `value`'s type.
    pub fn bitcast(&self, value: Value<'llvm>, dest_ty: Type<'llvm>) -> Value<'llvm> {
        let value_ref = unsafe {
            LLVMBuildBitCast(
                self.builder,
                value.value_ref(),
                dest_ty.value_ref(),
                c"bitcast".as_ptr(),
            )
        };
        Value::new(value_ref)
    }

    /// Emit an [icmp eq](https://llvm.org/docs/LangRef.html#icmp-instruction) instruction,
    /// yielding an `i1` value.
    pub fn icmp_eq(&self, lhs: Value<'llvm>, rhs: Value<'llvm>) -> Value<'llvm> {
        let value_ref = unsafe {
            LLVMBuildICmp(
                self.builder,
                LLVMIntPredicate::LLVMIntEQ,
                lhs.value_ref(),
                rhs.value_ref(),
                c"icmp_eq".as_ptr(),
            )
        };
        Value::new(value_ref)
    }

    /// Emit an [fcmp one](https://llvm.org/docs/LangRef.html#fcmp-instruction) instruction
    /// (ordered, not-equal -- `false` when either operand is `NaN`), yielding an `i1` value.
    pub fn fcmp_one(&self, lhs: Value<'llvm>, rhs: Value<'llvm>) -> Value<'llvm> {
        let value_ref = unsafe {
            LLVMBuildFCmp(
                self.builder,
                LLVMRealPredicate::LLVMRealONE,
                lhs.value_ref(),
                rhs.value_ref(),
                c"fcmp_one".as_ptr(),
            )
        };
        Value::new(value_ref)
    }

    /// Emit a boolean [or](https://llvm.org/docs/LangRef.html#or-instruction) instruction.
    /// `lhs`/`rhs` must be `i1` values.
    pub fn or(&self, lhs: Value<'llvm>, rhs: Value<'llvm>) -> Value<'llvm> {
        let value_ref = unsafe {
            LLVMBuildOr(
                self.builder,
                lhs.value_ref(),
                rhs.value_ref(),
                c"or".as_ptr(),
            )
        };
        Value::new(value_ref)
    }

    pub fn fn_call(
        &self,
        // The name of the returned value on the stack. Should be and empty string if the return type
        // of the function is `void`.
        name: &CStr,
        fn_type: Type<'llvm>,
        fn_value: FnValue<'llvm>,
        args: Vec<Value<'llvm>>,
    ) -> Value<'llvm> {
        let mut args: Vec<LLVMValueRef> = args.iter().map(|value| value.value_ref()).collect();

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
