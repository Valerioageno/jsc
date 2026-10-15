mod utils;

use jsc_symbol_table::SymbolKind;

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
    let artifacts = utils::analyze("const x = 10; console.log(x);").expect("Failed to analyze");

    let x = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "x")
        .next()
        .expect("symbol `x` should be declared");

    assert!(x.is_referenced());
}
