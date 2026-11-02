use std::ffi::NulError;

pub enum ModuleCodegenCompileErr {
    CStringNulError,
}

impl From<NulError> for ModuleCodegenCompileErr {
    fn from(_: NulError) -> Self {
        Self::CStringNulError
    }
}

pub type CompilationResult = Result<(), ModuleCodegenCompileErr>;
