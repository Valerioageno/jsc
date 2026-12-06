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
fn it_records_a_function_valued_property_as_a_function() {
    let artifacts =
        utils::analyze("const x = { myFn: function() {} }; x.myFn();").expect("Failed to analyze");

    let my_fn = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "myFn")
        .next()
        .expect("symbol `myFn` should be declared");

    assert_eq!(my_fn.kind(), SymbolKind::ValueFunction);
    assert!(my_fn.is_referenced());
}

#[test]
fn it_keeps_non_function_properties_as_object_identifiers() {
    let artifacts =
        utils::analyze("const x = { a: 10 }; const b = x.a;").expect("Failed to analyze");

    let a = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "a")
        .next()
        .expect("symbol `a` should be declared");

    assert_eq!(a.kind(), SymbolKind::ObjIdent);
}

#[test]
fn it_declares_the_parameters_of_an_object_function() {
    let artifacts =
        utils::analyze("const x = { myFn: function(n: number) { const a = n; } }; x.myFn(1);")
            .expect("Failed to analyze");

    let n = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "n")
        .next()
        .expect("symbol `n` should be declared");

    assert_eq!(n.kind(), SymbolKind::FunctionArgument);
    assert!(n.is_referenced());
}

#[test]
fn it_resolves_the_member_path_of_an_object_function() {
    let artifacts =
        utils::analyze("const x = { myFn: function() {} }; x.myFn();").expect("Failed to analyze");

    let x = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "x")
        .next()
        .expect("symbol `x` should be declared");

    let resolved = artifacts
        .symbol_table
        .resolve_member_path(x.id(), &["myFn".to_string()])
        .expect("`x.myFn` should resolve");

    assert_eq!(
        artifacts.symbol_table.symbol(resolved).kind(),
        SymbolKind::ValueFunction
    );
}

#[test]
fn it_finds_the_child_symbol_of_an_owner() {
    let artifacts =
        utils::analyze("const x = { myFn: function() {} }; x.myFn();").expect("Failed to analyze");

    let x = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "x")
        .next()
        .expect("symbol `x` should be declared");

    let child = artifacts
        .symbol_table
        .child_symbol(x.id(), "myFn")
        .expect("`myFn` should be a child of `x`");

    assert_eq!(
        artifacts.symbol_table.symbol(child).kind(),
        SymbolKind::ValueFunction
    );
}

#[test]
fn it_declares_a_function_assigned_to_an_empty_object_property() {
    let artifacts = utils::analyze("const x = {}; x.myFn = function() {}; x.myFn();")
        .expect("Failed to analyze");

    let my_fn = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "myFn")
        .next()
        .expect("symbol `myFn` should be declared");

    assert_eq!(my_fn.kind(), SymbolKind::ValueFunction);
    assert!(my_fn.is_referenced());
}

#[test]
fn it_declares_a_value_assigned_to_an_empty_object_property() {
    let artifacts =
        utils::analyze("const x = {}; x.a = 10; const b = x.a;").expect("Failed to analyze");

    let a = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "a")
        .next()
        .expect("symbol `a` should be declared");

    assert_eq!(a.kind(), SymbolKind::ObjIdent);
}
