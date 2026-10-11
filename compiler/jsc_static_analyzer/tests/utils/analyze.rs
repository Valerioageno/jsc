use jsc_ast::Program;
use jsc_ast::parser::Parser;
use jsc_ast::swc::common::errors::Handler;
use jsc_ast::swc::common::{SourceMap, sync::Lrc};
use jsc_static_analyzer::{StaticAnalysisArtifacts, StaticAnalysisError, StaticAnalyzer};

/// Parse and statically analyze a single module built from `source`
pub fn analyze(source: &str) -> Result<StaticAnalysisArtifacts, StaticAnalysisError> {
    let source_map: Lrc<SourceMap> = Default::default();
    let handler = Handler::with_emitter_writer(Box::new(Vec::new()), Some(source_map.clone()));

    let module = Parser::new(source_map.clone(), &handler)
        .parse_module_with_source("test.js", source)
        .expect("source should parse");

    let program = Program::new(vec![("test.js".to_string(), module)]);

    StaticAnalyzer::new(&program, source_map, &handler).analyze()
}
