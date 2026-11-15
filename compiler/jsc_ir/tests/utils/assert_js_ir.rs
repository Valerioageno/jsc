use jsc_ast::Program;
use jsc_ast::parser::Parser;
use jsc_ast::swc::common::errors::Handler;
use jsc_ast::swc::common::{SourceMap, sync::Lrc};
use jsc_ir::IrBuilder;
use jsc_static_analyzer::StaticAnalyzer;

const PRELUDE: (&str, &str) = (
    "jsc://test_prelude",
    r#"
    declare function gc_get_global_object_proto(): any;
    declare function gc_alloc_object(proto: any): any;
    declare function gc_add_key_value_to_obj(obj: any, key: string, value: any): void;
    "#,
);

/// The prelude declarations are always present, so they are skipped to keep
/// the expected IR focused on the tested source
fn normalize(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter(|line| !line.starts_with("declare function gc_"))
        .filter(|line| !line.starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn assert_js_ir(source: &str, expected_ir: &str) {
    let source_map: Lrc<SourceMap> = Default::default();
    let handler = Handler::with_emitter_writer(Box::new(Vec::new()), Some(source_map.clone()));

    let parser = Parser::new(source_map.clone(), &handler);

    let mut prelude = parser
        .parse_module_with_source(PRELUDE.0, PRELUDE.1)
        .expect("prelude should parse");

    let mut module = parser
        .parse_module_with_source("test.js", source)
        .expect("source should parse");

    jsc_ast::resolve_modules([&mut prelude, &mut module]);

    let program = Program::new(vec![
        (PRELUDE.0.to_string(), prelude),
        ("test.js".to_string(), module),
    ]);

    let artifacts = StaticAnalyzer::new(&program, source_map, &handler)
        .analyze()
        .expect("analysis should succeed");

    let ir = IrBuilder::new(&program, &artifacts.symbol_table).build();

    let actual = normalize(&ir.to_string());
    let expected = normalize(expected_ir);

    // Printed with `{}` instead of `assert_eq!`'s `{:?}` so lines stay readable
    if actual != expected {
        panic!("JSC IR mismatch\n\n--- actual ---\n{actual}\n\n--- expected ---\n{expected}\n");
    }
}
