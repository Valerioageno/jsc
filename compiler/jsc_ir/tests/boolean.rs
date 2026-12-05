mod utils;

#[test]
fn it_creates_global_booleans() {
    utils::assert_js_ir(
        r#"
        declare function myFunction(a: boolean, b: boolean): void;

        const x: boolean = true;
        const y: boolean = false;

        myFunction(x, y)
        "#,
        r#"
        module program

        global x: jsvalue = true
        global y: jsvalue = false

        declare function myFunction(a: jsvalue, b: jsvalue): void

        define function main(): void
          block entry:
            call function myFunction(global x, global y): void
            return void
        "#,
    );
}

#[test]
fn it_folds_logical_not_on_constants() {
    utils::assert_js_ir(
        r#"
        declare function myFunction(a: boolean): void;
        const x: boolean = !true;

        myFunction(x)
        "#,
        r#"
        module program

        global x: jsvalue = false

        declare function myFunction(a: jsvalue): void

        define function main(): void
          block entry:
            call function myFunction(global x): void
            return void
        "#,
    );
}

#[test]
fn it_lowers_logical_not_on_non_constants() {
    utils::assert_js_ir(
        r#"
        declare function myFunction(a: boolean): void;
        declare function returnBoolean(): boolean;

        myFunction(!returnBoolean())
        "#,
        r#"
        module program

        declare function myFunction(a: jsvalue): void
        declare function returnBoolean(): jsvalue

        define function main(): void
          block entry:
            local tmp0: jsvalue = call function returnBoolean(): jsvalue
            local tmp1: jsvalue = !local tmp0
            call function myFunction(local tmp1): void
            return void
        "#,
    );
}
