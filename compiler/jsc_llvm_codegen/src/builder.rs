use crate::basic_block::BasicBlock;
use crate::fn_value::FnValue;
use crate::module::Module;
use crate::type_::Type;
use crate::value::Value;
use llvm_sys::LLVMIntPredicate;
use llvm_sys::LLVMRealPredicate;
use llvm_sys::core::LLVMBuildPtrToInt;
use llvm_sys::core::{
    LLVMAddIncoming, LLVMBuildAlloca, LLVMBuildArrayAlloca, LLVMBuildBitCast, LLVMBuildBr,
    LLVMBuildCall2, LLVMBuildCondBr, LLVMBuildFAdd, LLVMBuildFCmp, LLVMBuildFDiv, LLVMBuildFSub,
    LLVMBuildGEP2, LLVMBuildICmp, LLVMBuildLoad2, LLVMBuildOr, LLVMBuildPhi, LLVMBuildRet,
    LLVMBuildSelect, LLVMBuildStore, LLVMCreateBuilderInContext, LLVMDisposeBuilder,
    LLVMGetInsertBlock, LLVMPositionBuilderAtEnd,
};

use llvm_sys::prelude::{LLVMBasicBlockRef, LLVMBuilderRef, LLVMValueRef};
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

    pub fn v2_load(&self, ty: Type, ptr: Value<'llvm>, name: &CStr) -> Value<'llvm> {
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

    /// Emit a [phi](https://llvm.org/docs/LangRef.html#phi-instruction) node of type `ty`,
    /// wired up with the given `(value, predecessor block)` incoming pairs.
    pub fn phi(
        &self,
        ty: Type<'llvm>,
        incoming: &[(Value<'llvm>, BasicBlock<'llvm>)],
    ) -> Value<'llvm> {
        let phi_ref = unsafe { LLVMBuildPhi(self.builder, ty.value_ref(), c"phi".as_ptr()) };

        let mut values: Vec<LLVMValueRef> = incoming.iter().map(|(v, _)| v.value_ref()).collect();
        let mut blocks: Vec<LLVMBasicBlockRef> =
            incoming.iter().map(|(_, bb)| bb.value_ref()).collect();

        unsafe {
            LLVMAddIncoming(
                phi_ref,
                values.as_mut_ptr(),
                blocks.as_mut_ptr(),
                incoming.len() as u32,
            );
        }

        Value::new(phi_ref)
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

    pub fn v2_fn_call(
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
