use llvm_sys::target_machine::{
    LLVMCodeGenOptLevel, LLVMCodeModel, LLVMCreateTargetMachine, LLVMDisposeTargetMachine,
    LLVMGetDefaultTargetTriple, LLVMGetHostCPUName, LLVMGetTargetFromTriple, LLVMRelocMode,
    LLVMTargetMachineRef,
};

use llvm_sys::target::{
    LLVMCopyStringRepOfTargetData, LLVMInitializeX86AsmParser, LLVMInitializeX86AsmPrinter,
    LLVMInitializeX86Target, LLVMInitializeX86TargetInfo, LLVMInitializeX86TargetMC,
};
use llvm_sys::target_machine::LLVMCreateTargetDataLayout;

use llvm_sys::core::LLVMDisposeMessage;

use std::ffi::CString;

/// Wrapper on top of LLVMTargetMachineRef
#[derive(Clone)]
pub struct TargetMachine {
    target_machine: LLVMTargetMachineRef,
    triple: CString,
}

impl TargetMachine {
    /// Creates a new TargetMachine from the given LLVMTargetMachineRef.
    pub fn new(triple: CString, cpu: CString, features: CString) -> Self {
        unsafe {
            let mut target = std::ptr::null_mut();
            let mut error = std::ptr::null_mut();

            if LLVMGetTargetFromTriple(triple.as_ptr(), &mut target, &mut error) != 0 {
                if !error.is_null() {
                    let error_message = std::ffi::CStr::from_ptr(error).to_string_lossy();
                    eprintln!(
                        ">>> Error getting target from triple '{}': {}",
                        triple.to_string_lossy(),
                        error_message
                    );
                    LLVMDisposeMessage(error);
                } else {
                    eprintln!(
                        "Unknown error getting target from triple '{}'",
                        triple.to_string_lossy()
                    );
                }

                // TODO: need to dispose the message
            }

            let target_machine = LLVMCreateTargetMachine(
                target,
                triple.as_ptr(),
                cpu.as_ptr(),
                features.as_ptr(),
                LLVMCodeGenOptLevel::LLVMCodeGenLevelDefault,
                LLVMRelocMode::LLVMRelocDefault,
                LLVMCodeModel::LLVMCodeModelDefault,
            );

            Self {
                target_machine,
                triple: triple.clone(),
            }
        }
    }

    pub fn dump(&self) {}

    /// Returns the underlying LLVMTargetMachineRef.
    pub fn value_ref(&self) -> LLVMTargetMachineRef {
        self.target_machine
    }

    /// Returns the target triple as a CString.
    pub fn triple(&self) -> &CString {
        &self.triple
    }

    /// Returns the data layout of the target machine.
    pub fn data_layout(&self) -> *mut i8 {
        unsafe {
            let data_layout_ptr = LLVMCreateTargetDataLayout(self.target_machine);
            LLVMCopyStringRepOfTargetData(data_layout_ptr)
        }
    }
}

impl Default for TargetMachine {
    /// Creates a TargetMachine using the host's target triple and CPU info.
    fn default() -> Self {
        unsafe {
            let triple_ptr = LLVMGetDefaultTargetTriple();
            let triple = std::ffi::CStr::from_ptr(triple_ptr);

            let cpu_ptr = LLVMGetHostCPUName();
            let cpu = std::ffi::CStr::from_ptr(cpu_ptr);

            println!(">>> Default target triple: {}", triple.to_string_lossy());
            println!(">>> Host CPU name: {}", cpu.to_string_lossy());

            let target_machine = Self::new(
                triple.into(),
                cpu.into(),
                CString::new("").unwrap(), // No features for now
            );

            LLVMDisposeMessage(triple_ptr);
            LLVMDisposeMessage(cpu_ptr);

            target_machine
        }
    }
}

impl Drop for TargetMachine {
    fn drop(&mut self) {
        if !self.target_machine.is_null() {
            unsafe {
                LLVMDisposeTargetMachine(self.target_machine);
            }
        }
    }
}

/// Initializes the X86 target and its components.
pub fn init_targets() {
    unsafe {
        LLVMInitializeX86TargetInfo();
        LLVMInitializeX86Target();
        LLVMInitializeX86TargetMC();
        LLVMInitializeX86AsmPrinter();
        LLVMInitializeX86AsmParser();
    }
}
