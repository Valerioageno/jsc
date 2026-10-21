mod utils;

#[test]
fn it_builds_a_global_variable() {
    utils::assert_js_ir(
        r#"
        const x = 10 + 5;
        "#,
        r#"
        module: program
        globals:
            x = 15
        functions:
        "#,
    );
}

#[test]
fn it_declares_a_function() {
    utils::assert_js_ir(
        r#"
        declare function myFunction();
        "#,
        r#"
        module: program
        globals:
        functions:
            declare myFunction(): void
        "#,
    );
}
