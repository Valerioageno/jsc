/// Parser's expression parsing implementation
mod expr;
mod module_graph;
#[allow(clippy::module_inception)]
mod parser;
/// Parser's pattern parsing implementation
mod pattern;
/// Parser's statement parsing implementation
mod stmt;
mod symbol_table;
mod utils;

pub use parser::Parser;
