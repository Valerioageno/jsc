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

        global x: f64 = 15.0

        declare function myFunction(a: f64): void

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

        global x: f64 = 10.0

        declare function myFunction(a: f64): void

        define function main(): void
          block entry:
            call function myFunction(global x): void
            return void
        "#,
    );
}
