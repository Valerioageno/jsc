mod ast_visitor;
#[allow(clippy::module_inception)]
mod codegen;
mod symbol_table;

pub use codegen::*;
