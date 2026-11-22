mod utils;

#[test]
fn it_generates_a_basic_program() {
    utils::assert_js_llvm_ir(
        r#"
        declare function myFunction(a: number): void;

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
        declare function externalFn(a: number): void;

        function myFunction(): void {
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
