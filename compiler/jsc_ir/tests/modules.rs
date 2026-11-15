mod utils;

#[test]
fn it_pulls_a_prelude_module_function() {
    utils::assert_js_ir_modules(
        &[
            (
                "jsc://console",
                r#"
                declare function console_log(...args: any[]): void;

                export function log(args: any[]): void {
                    console_log(...args);
                }
                "#,
            ),
            (
                "program.ts",
                r#"
                console.log(10)
                "#,
            ),
        ],
        r#"
        module program

        define function main(): void
          block entry:
            return void
        "#,
    );
}
