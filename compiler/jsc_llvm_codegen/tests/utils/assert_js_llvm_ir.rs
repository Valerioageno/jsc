use jsc_ast::Program;
use jsc_ast::parser::Parser;
use jsc_ast::swc::common::errors::Handler;
use jsc_ast::swc::common::{SourceMap, sync::Lrc};
use jsc_ir::IrBuilder;
use jsc_llvm_codegen::IrCodegen;
use jsc_llvm_codegen::module::Module;
use jsc_static_analyzer::StaticAnalyzer;

const HOST_DEPENDENT_PREFIXES: [&str; 4] = [
    "; ModuleID",
    "source_filename",
    "target triple",
    "target datalayout",
];

fn normalize(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter(|line| {
            !HOST_DEPENDENT_PREFIXES
                .iter()
                .any(|prefix| line.starts_with(prefix))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn assert_js_llvm_ir(source: &str, expected_llvm_ir: &str) {
    let source_map: Lrc<SourceMap> = Default::default();
    let handler = Handler::with_emitter_writer(Box::new(Vec::new()), Some(source_map.clone()));

    let module = Parser::new(source_map.clone(), &handler)
        .parse_module_with_source("test.js", source)
        .expect("source should parse");

    let program = Program::new(vec![("test.js".to_string(), module)]);

    let artifacts = StaticAnalyzer::new(&program, source_map, &handler)
        .analyze()
        .expect("analysis should succeed");

    let ir = IrBuilder::new(&program, &artifacts.symbol_table).build();

    let mut ir_codegen = IrCodegen::new(&ir);
    let _ = ir_codegen.compile();
    if let Some(compiled_module) = ir_codegen.get_last_module() {
        assert_eq!(
            normalize(&compiled_module.print()),
            normalize(expected_llvm_ir)
        );
    } else {
        panic!("Last module not found")
    }
}
