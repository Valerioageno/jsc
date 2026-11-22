use std::ffi::NulError;

#[derive(Debug)]
pub enum ModuleCodegenCompileErr {
    CStringNulError,
    LLVMFunctionNotFound(String),
    LLVMGlobalNotFound(String),
    BasicBlockMissingTerminator(String),
    LLVMLocalNotFound(String),
    LLVMBlockNotFound(String),
}

impl From<NulError> for ModuleCodegenCompileErr {
    fn from(_: NulError) -> Self {
        Self::CStringNulError
    }
}

pub type CompilationResult = Result<(), ModuleCodegenCompileErr>;
