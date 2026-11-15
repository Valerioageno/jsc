mod utils;

use jsc_symbol_table::SymbolKind;

const CONSOLE_PRELUDE: (&str, &str) = (
    "jsc://console",
    r#"
    declare function console_log(...args: any[]): void;

    export function log(args: any[]): void {
        console_log(...args);
    }
    "#,
);

#[test]
fn it_correctly_record_variables() {
    let artifacts = utils::analyze("const x = 10;").expect("Failed to analyze");

    let symbol = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "x")
        .next()
        .expect("symbol `x` should be declared");

    assert_eq!(symbol.kind(), SymbolKind::ValueVar);
}

#[test]
fn it_marks_only_the_referenced_variable() {
    let artifacts = utils::analyze("const x = 10; const a = x;").expect("Failed to analyze");

    let x = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "x")
        .next()
        .expect("symbol `x` should be declared");

    let a = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "a")
        .next()
        .expect("symbol `a` should be declared");

    assert!(x.is_referenced());
    assert!(!a.is_referenced());
}

#[test]
fn it_marks_the_variable_passed_as_argument_as_referenced() {
    let artifacts = utils::analyze_modules(&[
        CONSOLE_PRELUDE,
        ("test.ts", "const x = 10; console.log(x);"),
    ])
    .expect("Failed to analyze");

    let x = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "x")
        .next()
        .expect("symbol `x` should be declared");

    assert!(x.is_referenced());
}

#[test]
fn it_marks_the_object_and_the_field_accessed_through_a_member_expression_as_referenced() {
    let artifacts = utils::analyze_modules(&[
        CONSOLE_PRELUDE,
        ("test.ts", "const x = {a: 10, b: 20}; console.log(x.a);"),
    ])
    .expect("Failed to analyze");

    let x = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "x")
        .next()
        .expect("symbol `x` should be declared");

    let a = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "a")
        .next()
        .expect("symbol `a` should be declared");

    let b = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "b")
        .next()
        .expect("symbol `b` should be declared");

    assert!(x.is_referenced());
    assert!(a.is_referenced());
    assert!(!b.is_referenced());
}
