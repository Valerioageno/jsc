mod utils;

#[test]
fn it_pulls_a_prelude_module_function() {
    utils::assert_js_llvm_ir_modules(
        &[
            (
                "jsc://console",
                r#"
                declare function console_log(arg: number): void;

                export function log(arg: number): void {
                    console_log(arg);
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
        @x = global double 1.000000e+01

        declare void @console_log(double)

        define void @log(double %arg) {
        entry:
          call void @console_log(double %arg)
          ret void
        }

        define void @main() {
        entry:
          %0 = load double, ptr @x, align 8
          call void @log(double %0)
          ret void
        }
        "#,
    );
}
