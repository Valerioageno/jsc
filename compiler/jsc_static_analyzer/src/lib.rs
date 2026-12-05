mod ast_visitor;
mod function_analysis;
mod object_analysis;
mod static_analyzer;

pub use static_analyzer::{StaticAnalysisArtifacts, StaticAnalysisError, StaticAnalyzer};
