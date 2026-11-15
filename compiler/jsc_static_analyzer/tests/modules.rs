mod utils;

#[test]
fn it_references_functions_defined_in_prelude_modules() {
    let artifacts = utils::analyze_modules(&[
        (
            "jsc://console",
            r#"
            declare function console_log(...args: any[]): void;

            export function log(args: any[]): void {
                console_log(...args);
            }
            "#,
        ),
        ("test.ts", r#"console.log(10)"#),
    ])
    .expect("Failed to analyze");

    let log = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "log")
        .next()
        .expect("symbol `log` should be declared");

    assert!(log.is_referenced());

    let console_log = artifacts
        .symbol_table
        .symbols_where(|s| s.name() == "console_log")
        .next()
        .expect("symbol `console_log` should be declared");

    assert!(console_log.is_referenced());
}
