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

#[test]
fn it_declares_a_function_assigned_to_an_object_field() {
    let artifacts = utils::analyze("const x = {}; x.myFn = function () {}; x.myFn();")
        .expect("Failed to analyze");

    let my_fn = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "myFn")
        .next()
        .expect("symbol `myFn` should be declared");

    assert_eq!(my_fn.kind(), SymbolKind::ObjIdent);
    assert!(my_fn.is_referenced());
}

#[test]
fn it_flags_a_function_assigned_to_a_field_that_uses_this() {
    let artifacts = utils::analyze(
        "const x = {}; x.usesThis = function () { return this; }; x.noThis = function () {};",
    )
    .expect("Failed to analyze");

    let uses_this = |name: &str| {
        artifacts
            .symbol_table
            .symbols_where(|s| s.name() == name)
            .next()
            .expect("symbol should be declared")
            .uses_this()
    };

    assert!(uses_this("usesThis"));
    assert!(!uses_this("noThis"));
}
