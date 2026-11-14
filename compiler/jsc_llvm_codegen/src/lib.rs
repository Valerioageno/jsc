mod basic_block;
mod builder;
mod fn_value;
mod ir_codegen;
mod type_;
mod value;

pub use ir_codegen::codegen::IrCodegen;
pub use ir_codegen::error::{CompilationResult, ModuleCodegenCompileErr};
pub mod codegen;
pub mod memory_buffer;
pub mod module;
pub mod target_machine;
