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

#[test]
fn it_reference_a_function_called_by_another_function() {
    let artifacts = utils::analyze(
        r#"
        declare function externalFn(a: number);

        function myFunction() {
            const a = 10
            externalFn(a)
        }

        myFunction()
        "#,
    )
    .expect("Failed to analyze");

    let external_fn = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "externalFn")
        .next()
        .expect("symbol `externalFn` should be declared");

    assert!(external_fn.is_referenced());
}

#[test]
fn it_marks_the_object_and_the_field_accessed_through_a_member_expression_as_referenced() {
    let artifacts =
        utils::analyze("const x = {a: 10, b: 20}; console.log(x.a);").expect("Failed to analyze");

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
