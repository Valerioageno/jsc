mod utils;

#[test]
fn it_declare_a_strict_equal_expr() {
    utils::assert_js_ir(
        r#"
        declare function log(arg: any): void;

        function printBool(arg1: number, arg2: number) {
            const test = arg1 === 10
            log(test)
            const test2 = arg1 === arg2
            log(test2)

        }

        printBool(10)
        "#,
        r#"
        module program
        declare function log(arg: jsvalue): void

        define function printBool(arg1: jsvalue, arg2: jsvalue): jsvalue
          block entry:
            local tmp0: jsvalue = local arg1 === 10.0 
            call function log(local tmp0): void

            local tmp1: jsvalue = local arg1 === local arg2 
            call function log(local tmp1): void

            return undefined

        define function main(): void
          block entry:
            call function printBool(10.0): jsvalue
            return void
        "#,
    );
}

#[test]
fn it_declares_a_division_expression() {
    utils::assert_js_ir(
        r#"
        declare function log(arg: number): void;

        function printBool(arg1: number) {
            const test = arg1 / 10
            log(test)
        }

        printBool(10)
        "#,
        r#"
        module program
        declare function log(arg: jsvalue): void

        define function printBool(arg1: jsvalue): jsvalue
          block entry:
            local tmp0: jsvalue = local arg1 / 10.0 
            call function log(local tmp0): void

            return undefined

        define function main(): void
          block entry:
            call function printBool(10.0): jsvalue
            return void
        "#,
    );
}

#[test]
fn it_declare_a_strict_not_equal_expr() {
    utils::assert_js_ir(
        r#"
        declare function log(arg: number): void;

        function printBool(arg1: number) {
            const test = arg1 !== 10
            log(test)
        }

        printBool(10)
        "#,
        r#"
        module program
        declare function log(arg: jsvalue): void

        define function printBool(arg1: jsvalue): jsvalue
          block entry:
            local tmp0: jsvalue = local arg1 !== 10.0 
            call function log(local tmp0): void

            return undefined

        define function main(): void
          block entry:
            call function printBool(10.0): jsvalue
            return void
        "#,
    );
}

#[test]
fn it_declare_a_logical_and_expr() {
    utils::assert_js_ir(
        r#"
        declare function log(arg: number): void;

        function printBool(arg: boolean): void {
            const test = arg && false;

            log(test)
        }

        printBool(true)
        "#,
        r#"
        module program
        declare function log(arg: jsvalue): void

        define function printBool(arg: jsvalue): void
          block entry:
            local tmp0: jsvalue = local arg && false
            call function log(local tmp0): void

            return void

        define function main(): void
          block entry:
            call function printBool(true): void
            return void
        "#,
    );
}

#[test]
fn it_declare_a_logical_or_expr() {
    utils::assert_js_ir(
        r#"
        declare function log(arg: number): void;

        function printBool(arg: boolean): void {
            const test = arg || false;

            log(test)
        }

        printBool(true)
        "#,
        r#"
        module program
        declare function log(arg: jsvalue): void

        define function printBool(arg: jsvalue): void
          block entry:
            local tmp0: jsvalue = local arg || false
            call function log(local tmp0): void

            return void

        define function main(): void
          block entry:
            call function printBool(true): void
            return void
        "#,
    );
}

#[test]
fn it_mixes_global_and_local_variables() {
    utils::assert_js_ir(
        r#"
        declare function log(arg: number): void;

        const x = true

        function printBool(arg: boolean): void {
            const test = arg && x;

            log(test)
        }

        printBool(true)
        "#,
        r#"
        module program
        global x: jsvalue = true
        declare function log(arg: jsvalue): void

        define function printBool(arg: jsvalue): void
          block entry:
            local tmp0: jsvalue = local arg && global x
            call function log(local tmp0): void

            return void

        define function main(): void
          block entry:
            call function printBool(true): void
            return void
        "#,
    );
}

#[test]
fn it_unwraps_complex_expressions() {
    utils::assert_js_ir(
        r#"
        declare function log(arg: number): void;

        function runCondition(a: number, b: number): void {
            let test =  a !== 0 || 1 / a === 1 / b && a !== b;

            log(test)
        }

        runCondition(2, 4)
        "#,
        r#"
        module program
        declare function log(arg: jsvalue): void
        define function runCondition(a: jsvalue, b: jsvalue): void
          block entry:
            local tmp0: jsvalue = local a !== 0.0
            local tmp1: jsvalue = 1.0 / local a
            local tmp2: jsvalue = 1.0 / local b
            local tmp3: jsvalue = local tmp1 === local tmp2
            local tmp4: jsvalue = local a !== local b
            local tmp5: jsvalue = local tmp3 && local tmp4
            local tmp6: jsvalue = local tmp0 || local tmp5

            call function log(local tmp6): void
            return void

        define function main(): void
          block entry:
            call function runCondition(2.0, 4.0): void
            return void
        "#,
    );
}
