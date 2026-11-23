mod utils;

#[test]
fn it_returns_undefined_on_missing_return() {
    utils::assert_js_ir(
        r#"
        declare function printNumber(value: number): void;

        function functionWithoutReturn() {
            printNumber(10)
        }

        functionWithoutReturn()
        "#,
        r#"
        module program

        declare function printNumber(value: jsvalue): void

        define function functionWithoutReturn(): jsvalue
          block entry:
            call function printNumber(10.0): void
            return undefined

        define function main(): void
          block entry:
            call function functionWithoutReturn(): jsvalue
            return void
        "#,
    );
}
