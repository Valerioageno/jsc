mod utils;

#[test]
fn it_references_arguments_of_a_declared_functions() {
    let artifacts =
        utils::analyze("declare function console_log(x: any): void;").expect("Failed to analyze");

    let x = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "x")
        .next()
        .expect("symbol `x` should be declared");

    assert!(x.is_referenced());
}

#[test]
fn it_references_arguments_of_a_functions_when_used() {
    let artifacts =
        utils::analyze("function console_log(x: any): void { log(x) }").expect("Failed to analyze");

    let x = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "x")
        .next()
        .expect("symbol `x` should be declared");

    assert!(x.is_referenced());
}

#[test]
fn it_reports_a_warning_on_unused_arguments() {
    let warnings =
        utils::analyze_warnings("function console_log(x: any): void { log() } console_log()");
    assert_eq!(
        warnings,
        vec!["Argument \"x\" is defined but never used".to_string()]
    );
}

#[test]
fn it_reports_a_warning_on_unused_functions() {
    let warnings = utils::analyze_warnings("function console_log(x: any): void { log(x) }");
    assert_eq!(
        warnings,
        vec!["Function \"console_log\" is defined but never used".to_string()]
    );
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
fn it_reference_a_function_called_by_another_exported_function() {
    let artifacts = utils::analyze(
        r#"
        declare function externalFn(a: number);

        export function myFunction() {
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
fn it_references_arguments_used_in_a_return_statement() {
    let warnings = utils::analyze_warnings(
        r#"
        declare function inner(x: number): number;
        function outer(a: number): number { return inner(a) }
        outer(1)
        "#,
    );

    assert_eq!(warnings, Vec::<String>::new());
}
