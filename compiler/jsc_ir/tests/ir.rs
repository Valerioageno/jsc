mod utils;

#[test]
fn it_builds_a_basic_program() {
    utils::assert_js_ir(
        r#"
        declare function myFunction(a: number);

        const x = 10 + 5;

        myFunction(x)
        "#,
        r#"
        module program

        global x: jsvalue = 15.0

        declare function myFunction(a: jsvalue): void

        define function main(): void
          block entry:
            call function myFunction(global x): void
            return void
        "#,
    );
}

#[test]
fn it_ignores_not_referenced_globals() {
    utils::assert_js_ir(
        r#"
        declare function myFunction();

        // This const is not built
        const x = 10;

        myFunction()
        "#,
        r#"
        module program

        declare function myFunction(): void

        define function main(): void
          block entry:
            call function myFunction(): void
            return void
        "#,
    );
}

#[test]
fn it_ignores_not_referenced_fn() {
    utils::assert_js_ir(
        r#"
        declare function myFunction(a: number);

        // This fn is not built
        declare function notReferencedFn();

        const x = 10;

        myFunction(x)
        "#,
        r#"
        module program

        global x: jsvalue = 10.0

        declare function myFunction(a: jsvalue): void

        define function main(): void
          block entry:
            call function myFunction(global x): void
            return void
        "#,
    );
}

#[test]
fn it_build_local_variables() {
    utils::assert_js_ir(
        r#"
        declare function externalFn(a: number);

        function myFunction() {
            const a = 10
            externalFn(a)
        }

        myFunction()
        "#,
        r#"
        module program

        declare function externalFn(a: jsvalue): void

        define function myFunction(): void
          block entry:
            local a: jsvalue = 10.0
            call function externalFn(local a): void
            return void

        define function main(): void
          block entry:
            call function myFunction(): void
            return void
        "#,
    );
}
