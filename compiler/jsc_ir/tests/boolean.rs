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
