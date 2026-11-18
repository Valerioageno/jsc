mod utils;

#[test]
fn it_generates_a_basic_program() {
    utils::assert_js_llvm_ir(
        r#"
        declare function myFunction(a: number);

        const x = 10 + 5;

        myFunction(x)
        "#,
        r#"
        @x = global double 1.500000e+01

        declare void @myFunction(double)

        define void @main() {
        entry:
          %0 = load double, ptr @x, align 8
          call void @myFunction(double %0)
          ret void
        }
        "#,
    );
}

#[test]
fn it_generates_local_variables() {
    utils::assert_js_llvm_ir(
        r#"
        declare function externalFn(a: number);

        function myFunction() {
            const a = 10
            externalFn(a)
        }

        myFunction()
        "#,
        r#"
        declare void @externalFn(double)

        define void @myFunction() {
        entry:
            call void @externalFn(double 1.000000e+01)
            ret void
        }

        define void @main() {
        entry:
          call void @myFunction()
          ret void
        }
        "#,
    );
}

#[test]
fn it_generates_a_global_object() {
    utils::assert_js_llvm_ir(
        r#"
        declare function myFunction(obj: any);

        const x = { a: 10, b: 50 };

        myFunction(x)
        "#,
        r#"
        @x = global double 0.000000e+00

        @str = private unnamed_addr constant [2 x i8] c"a\00", align 1
        @str.1 = private unnamed_addr constant [2 x i8] c"b\00", align 1

        declare void @myFunction(double)

        define void @main() {
        entry:
          %0 = call double @gc_get_global_object_proto()
          %1 = call double @gc_alloc_object(double %0)

          %2 = call double @gc_add_key_value_to_obj(double %1, ptr @str, double 1.000000e+01)
          %3 = call double @gc_add_key_value_to_obj(double %1, ptr @str.1, double 5.000000e+01)

          store double %1, ptr @x, align 8

          %4 = load double, ptr @x, align 8
          call void @myFunction(double %4)

          ret void
        }
        "#,
    );
}

#[test]
fn it_generates_a_nested_global_object() {
    utils::assert_js_llvm_ir(
        r#"
        declare function myFunction(obj: any);

        const x = { a: 10, b: 50, c: { a: 40, b: 12 }};

        myFunction(x)
        "#,
        r#"
        @x = global double 0.000000e+00

        @str = private unnamed_addr constant [2 x i8] c"a\00", align 1
        @str.1 = private unnamed_addr constant [2 x i8] c"b\00", align 1
        @str.2 = private unnamed_addr constant [2 x i8] c"a\00", align 1
        @str.3 = private unnamed_addr constant [2 x i8] c"b\00", align 1
        // TODO: This should be optimized to just use @str again
        @str.4 = private unnamed_addr constant [2 x i8] c"c\00", align 1

        declare void @myFunction(double)

        define void @main() {
        entry:
          %0 = call double @gc_get_global_object_proto()
          %1 = call double @gc_alloc_object(double %0)

          %2 = call double @gc_add_key_value_to_obj(double %1, ptr @str, double 1.000000e+01)
          %3 = call double @gc_add_key_value_to_obj(double %1, ptr @str.1, double 5.000000e+01)

          %4 = call double @gc_get_global_object_proto()
          %5 = call double @gc_alloc_object(double %4)

          %6 = call double @gc_add_key_value_to_obj(double %5, ptr @str.2, double 4.000000e+01)
          %7 = call double @gc_add_key_value_to_obj(double %5, ptr @str.3, double 1.200000e+01)
          %8 = call double @gc_add_key_value_to_obj(double %1, ptr @str.4, double %5)

          store double %1, ptr @x, align 8

          %9 = load double, ptr @x, align 8
          call void @myFunction(double %9)

          ret void
        }
        "#,
    );
}

#[test]
fn it_pulls_a_prelude_module_function() {
    utils::assert_js_llvm_ir_modules(
        &[
            (
                "jsc://console",
                r#"
                declare function console_log(arg: number): void;

                export function log(arg: number): void {
                    console_log(arg);
                }
                "#,
            ),
            (
                "program.ts",
                r#"
                const x = 10
                console.log(x)
                "#,
            ),
        ],
        r#"
        @x = global double 1.000000e+01

        declare void @console_log(double)

        define void @log(double %arg) {
        entry:
          call void @console_log(double %arg)
          ret void
        }

        define void @main() {
        entry:
          %0 = load double, ptr @x, align 8
          call void @log(double %0)
          ret void
        }
        "#,
    );
}
