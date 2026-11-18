mod utils;

#[test]
fn it_pulls_a_prelude_module_function() {
    utils::assert_js_ir_modules(
        &[
            (
                "jsc://console",
                r#"
                declare function console_log(arg: any): void;

                export function log(arg: any): void {
                    console_log(...arg);
                }
                "#,
            ),
            (
                "program.ts",
                r#"
                const x = 10
                console.log(x)
                "#,
            ),
        ],
        r#"
        module program

        global x: jsvalue = 10.0

        declare function console_log(arg: jsvalue): void

        define function log(arg: jsvalue): void
          block entry:
            call function console_log(local arg): void
            return void

        define function main(): void
          block entry:
            call function log(global x): void
            return void
        "#,
    );
}
