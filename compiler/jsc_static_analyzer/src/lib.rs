mod ast_visitor;
mod object_analysis;
mod static_analyzer;

pub use static_analyzer::{StaticAnalysisArtifacts, StaticAnalysisError, StaticAnalyzer};
