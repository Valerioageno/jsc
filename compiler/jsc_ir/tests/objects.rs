mod utils;

#[test]
fn it_builds_an_object() {
    utils::assert_js_ir(
        r#"
        declare function myFunction(obj: any): void;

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

#[test]
fn it_builds_a_nested_object() {
    utils::assert_js_ir(
        r#"
        declare function myFunction(obj: any): void;

        const x = { a: 10, b: 50, c: { a: 40, b: 12 }};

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

            // TODO: This call here can be removed to use tmp0 instead
            local tmp2: jsvalue = call function gc_get_global_object_proto(): jsvalue
            local tmp3: jsvalue = call function gc_alloc_object(local tmp2): jsvalue

            call function gc_add_key_value_to_obj(local tmp3, "a", 40.0): void
            call function gc_add_key_value_to_obj(local tmp3, "b", 12.0): void
            call function gc_add_key_value_to_obj(local tmp1, "c", local tmp3): void

            global x = store local tmp1

            call function myFunction(global x): void
            return void
        "#,
    );
}

#[test]
fn it_assigns_a_field_after_init() {
    utils::assert_js_ir(
        r#"
        declare function myFunction(obj: any): void;

        const x = { };

        x.a = 10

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

            global x = store local tmp1

            call function gc_add_key_value_to_obj(global x, "a", 10.0): void

            call function myFunction(global x): void
            return void
        "#,
    );
}

#[test]
fn it_calls_an_object_function_directly() {
    utils::assert_js_ir(
        r#"
        const x = { myFn: function() {} };

        x.myFn()
        "#,
        r#"
        module program

        global x: jsvalue = null

        define function main(): void
          block entry:
            local tmp0: jsvalue = call function gc_get_global_object_proto(): jsvalue
            local tmp1: jsvalue = call function gc_alloc_object(local tmp0): jsvalue

            call function gc_add_key_value_to_obj(local tmp1, "myFn", function x$myFn): void

            global x = store local tmp1

            call function x$myFn(): jsvalue
            return void

        define function x$myFn(): jsvalue
          block entry:
            return undefined
        "#,
    );
}

#[test]
fn it_assigns_a_function_to_an_object_property_and_calls_it_directly() {
    utils::assert_js_ir(
        r#"
        const x = {};

        x.myFn = function() {}

        x.myFn()
        "#,
        r#"
        module program

        global x: jsvalue = null

        define function main(): void
          block entry:
            local tmp0: jsvalue = call function gc_get_global_object_proto(): jsvalue
            local tmp1: jsvalue = call function gc_alloc_object(local tmp0): jsvalue

            global x = store local tmp1

            call function gc_add_key_value_to_obj(global x, "myFn", function x$myFn): void
            call function x$myFn(): jsvalue
            return void

        define function x$myFn(): jsvalue
          block entry:
            return undefined
        "#,
    );
}
