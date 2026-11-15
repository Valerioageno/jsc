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

const RUNTIME_PRELUDE: &str = r#"
    declare double @gc_get_global_object_proto()
    declare double @gc_alloc_object(double)
    declare double @gc_add_key_value_to_obj(double, ptr, double)
"#;

fn normalize(text: &str) -> String {
    let prelude: Vec<&str> = RUNTIME_PRELUDE.lines().map(str::trim).collect();

    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter(|line| {
            !HOST_DEPENDENT_PREFIXES
                .iter()
                .any(|prefix| line.starts_with(prefix))
        })
        .filter(|line| !prelude.contains(line))
        .filter(|line| !line.starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

const TEST_PRELUDE: (&str, &str) = (
    "jsc://test_prelude",
    r#"
    declare function gc_get_global_object_proto(): number;
    declare function gc_alloc_object(proto: number): number;
    declare function gc_add_key_value_to_obj(obj: number, key: ptr, value: number): number;
    "#,
);

pub fn assert_js_llvm_ir(source: &str, expected_llvm_ir: &str) {
    let source_map: Lrc<SourceMap> = Default::default();
    let handler = Handler::with_emitter_writer(Box::new(Vec::new()), Some(source_map.clone()));

    let parser = Parser::new(source_map.clone(), &handler);

    let mut prelude = parser
        .parse_module_with_source(TEST_PRELUDE.0, TEST_PRELUDE.1)
        .expect("prelude should parse");

    let mut module = parser
        .parse_module_with_source("test.js", source)
        .expect("source should parse");

    jsc_ast::resolve_modules([&mut prelude, &mut module]);

    let program = Program::new(vec![
        (TEST_PRELUDE.0.to_string(), prelude),
        ("test.js".to_string(), module),
    ]);

    let artifacts = StaticAnalyzer::new(&program, source_map, &handler)
        .analyze()
        .expect("analysis should succeed");

    let ir = IrBuilder::new(&program, &artifacts.symbol_table).build();

    let mut ir_codegen = IrCodegen::new(&ir);
    let compilation_result = ir_codegen.compile();

    assert!(compilation_result.is_ok());

    if let Some(compiled_module) = ir_codegen.get_last_module() {
        let actual = normalize(&compiled_module.print());
        let expected = normalize(expected_llvm_ir);

        // Printed with `{}` instead of `assert_eq!`'s `{:?}` so lines stay readable
        if actual != expected {
            panic!(
                "LLVM IR mismatch\n\n--- actual ---\n{actual}\n\n--- expected ---\n{expected}\n"
            );
        }
    } else {
        panic!("Last module not found")
    }
}
