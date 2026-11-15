#![allow(dead_code)]
use std::sync::{Arc, Mutex};

use jsc_ast::Program;
use jsc_ast::parser::Parser;
use jsc_ast::swc::common::errors::{DiagnosticBuilder, Emitter, Handler, Level};
use jsc_ast::swc::common::{SourceMap, sync::Lrc};
use jsc_static_analyzer::{StaticAnalysisArtifacts, StaticAnalysisError, StaticAnalyzer};

struct DiagnosticCollector {
    level: Level,
    messages: Arc<Mutex<Vec<String>>>,
}

impl Emitter for DiagnosticCollector {
    fn emit(&mut self, db: &mut DiagnosticBuilder<'_>) {
        if db.level == self.level {
            self.messages.lock().unwrap().push(db.message());
        }
    }
}

fn build_program(
    modules: &[(&str, &str)],
    source_map: &Lrc<SourceMap>,
    handler: &Handler,
) -> Program {
    let parser = Parser::new(source_map.clone(), handler);

    let parsed = modules
        .iter()
        .map(|(name, src)| {
            let module = parser
                .parse_module_with_source(name, src)
                .unwrap_or_else(|_| panic!("{name} should parse"));
            (name.to_string(), module)
        })
        .collect();

    Program::new(parsed)
}

fn analyze_collecting(
    modules: &[(&str, &str)],
    level: Level,
) -> (
    Result<StaticAnalysisArtifacts, StaticAnalysisError>,
    Vec<String>,
) {
    let source_map: Lrc<SourceMap> = Default::default();
    let messages = Arc::new(Mutex::new(Vec::new()));
    let handler = Handler::with_emitter(
        true,
        false,
        Box::new(DiagnosticCollector {
            level,
            messages: messages.clone(),
        }),
    );

    let program = build_program(modules, &source_map, &handler);
    let result = StaticAnalyzer::new(&program, source_map, &handler).analyze();
    let collected = messages.lock().unwrap().clone();

    (result, collected)
}

/// Parse and statically analyze `source`, returning the messages of the errors reported.
///
/// Panics if the analysis succeeds.
pub fn analyze_errors(source: &str) -> Vec<String> {
    let (result, errors) = analyze_collecting(&[("test.js", source)], Level::Error);

    assert!(result.is_err(), "analysis should have failed");

    errors
}

pub fn analyze_errors_modules(modules: &[(&str, &str)]) -> Vec<String> {
    let (result, errors) = analyze_collecting(modules, Level::Error);
    assert!(result.is_err(), "analysis should have failed");
    errors
}

/// Parse and statically analyze `source`, returning the messages of the warnings reported.
///
/// Panics if the analysis fails.
pub fn analyze_warnings(source: &str) -> Vec<String> {
    let (result, warnings) = analyze_collecting(&[("test.js", source)], Level::Warning);

    assert!(result.is_ok(), "analysis should have succeeded");

    warnings
}

pub fn analyze_warnings_modules(modules: &[(&str, &str)]) -> Vec<String> {
    let (result, warnings) = analyze_collecting(modules, Level::Warning);
    assert!(result.is_ok(), "analysis should have succeeded");
    warnings
}

/// Parse and statically analyze a list of modules
pub fn analyze_modules(
    modules: &[(&str, &str)],
) -> Result<StaticAnalysisArtifacts, StaticAnalysisError> {
    let source_map: Lrc<SourceMap> = Default::default();
    let handler = Handler::with_emitter_writer(Box::new(Vec::new()), Some(source_map.clone()));

    let program = build_program(modules, &source_map, &handler);
    StaticAnalyzer::new(&program, source_map, &handler).analyze()
}

/// Parse and statically analyze a single module built from `source`
pub fn analyze(source: &str) -> Result<StaticAnalysisArtifacts, StaticAnalysisError> {
    analyze_modules(&[("test.js", source)])
}
