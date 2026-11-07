mod utils;

#[test]
fn it_builds_an_object() {
    utils::assert_js_ir(
        r#"
        declare function myFunction(obj: any);

        const x = { a: 10, b: 50 };

        myFunction(x)
        "#,
        r#"
        module program

        global x: jsvalue = null

        declare function myFunction(obj: jsvalue): void

        define function main(): void
          block entry:
            local tmp0: jsvalue = call function gc_get_global_object_proto(): jsvalue
            local tmp1: jsvalue = call function gc_alloc_object(local tmp0): jsvalue

            call function gc_add_key_value_to_obj(local tmp1, "a", 10.0): void
            call function gc_add_key_value_to_obj(local tmp1, "b", 50.0): void

            global x = store local tmp1

            call function myFunction(global x): void
            return void
        "#,
    );
}
