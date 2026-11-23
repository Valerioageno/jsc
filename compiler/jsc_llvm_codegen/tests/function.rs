mod utils;

#[test]
fn it_returns_undefined_from_a_function_without_return() {
    utils::assert_js_llvm_ir(
        r#"
        declare function printNumber(value: number): void;

        function functionWithoutReturn() {
            printNumber(10)
        }

        functionWithoutReturn()
        "#,
        r#"
        declare void @printNumber(double)

        define double @functionWithoutReturn() {
        entry:
          call void @printNumber(double 1.000000e+01)
          ret double 0x7FF8000000000000
        }

        define void @main() {
        entry:
          %0 = call double @functionWithoutReturn()
          ret void
        }
        "#,
    );
}
