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
