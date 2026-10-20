mod utils;

#[test]
fn it_prints_an_empty_program() {
    utils::assert_js_ir(
        r#"
        const x = 10 + 5;
        "#,
        r#"
        module: program
        globals:
            x = 15
        "#,
    );
}
