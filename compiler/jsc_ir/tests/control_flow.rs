mod utils;

#[test]
fn it_defines_global_if_statement() {
    utils::assert_js_ir(
        r#"
        declare function printNumber(value: number): void;

        const x: boolean = true;

        if (x) {
            printNumber(10)
        } else {
            printNumber(0)
        }
        "#,
        r#"
        module program

        global x: jsvalue = true

        declare function printNumber(value: jsvalue): void

        define function main(): void
          block entry:
            local tmp0: bool = convert global x 

            branch local tmp0, block if.then.0, block if.else.0

          block if.then.0:
            call function printNumber(10.0): void
            jump block if.end.0

          block if.else.0:
            call function printNumber(0.0): void
            jump block if.end.0

          block if.end.0:
            return void
        "#,
    );
}
