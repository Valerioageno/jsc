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

#[test]
fn it_references_a_global_variable() {
    utils::assert_js_ir(
        r#"
        declare function printNumber(value: number): void;

        const x = 10

        function functionWithoutReturn() {
            printNumber(x)
        }

        functionWithoutReturn()
        "#,
        r#"
        module program

        global x: jsvalue = 10.0

        declare function printNumber(value: jsvalue): void

        define function functionWithoutReturn(): jsvalue
          block entry:
            call function printNumber(global x): void
            return undefined

        define function main(): void
          block entry:
            call function functionWithoutReturn(): jsvalue
            return void
        "#,
    );
}

#[test]
fn it_returns_custom_value() {
    utils::assert_js_ir(
        r#"
        declare function printNumber(value: number): void;

        const x: number = 10

        function functionWithReturn(): number {
            return x
        }

        const retValue: number = functionWithReturn()

        printNumber(retValue)
        "#,
        r#"
        module program

        global x: jsvalue = 10.0
        global retValue: jsvalue = null

        declare function printNumber(value: jsvalue): void

        define function functionWithReturn(): jsvalue
          block entry:
            return global x

        define function main(): void
          block entry:
            local tmp0: jsvalue = call function functionWithReturn(): jsvalue
            global retValue = store local tmp0

            call function printNumber(global retValue): void
            return void
        "#,
    );
}

#[test]
fn it_terminates_the_block_on_an_empty_return() {
    utils::assert_js_ir(
        r#"
        declare function printNumber(value: number): void;

        function f(a: boolean) {
          if (a) {
            return;
          }

          printNumber(2)
        }

        f(true)
        "#,
        r#"
        module program

        declare function printNumber(value: jsvalue): void

        define function f(a: jsvalue): jsvalue
          block entry:
            local tmp0: bool = convert local a

            branch local tmp0, block if.then.0, block if.end.0

          block if.then.0:
            return undefined

          block if.end.0:
            call function printNumber(2.0): void
            return undefined

        define function main(): void
          block entry:
            call function f(true): jsvalue
            return void
        "#,
    );
}
