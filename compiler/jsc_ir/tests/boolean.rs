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
        const x: boolean = !true;
        "#,
        r#"
        module program

        global x: jsvalue = false
        "#,
    );
}

#[test]
fn it_lowers_logical_not_on_non_constants() {
    utils::assert_js_ir(
        r#"
        declare function myFunction(a: boolean): void;
        declare const flag: boolean;

        myFunction(!flag)
        "#,
        r#"
        module program

        declare function myFunction(a: jsvalue): void

        define function main(): void
          block entry:
            local tmp0: jsvalue = !global flag
            call function myFunction(local tmp0): void
            return void
        "#,
    );
}
