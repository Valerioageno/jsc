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

#[test]
fn it_returns_custom_value() {
    utils::assert_js_llvm_ir(
        r#"
        declare function printNumber(value: number): void;

        const x: number = 10

        function functionWithReturn(): number {
            return x
        }

        const retValue: number = functionWithReturn()

        printNumber(retValue)
        "#,
        r#"
        @x = global double 1.000000e+01
        @retValue = global double 0.000000e+00

        declare void @printNumber(double)

        define double @functionWithReturn() {
        entry:
          %0 = load double, ptr @x, align 8
          ret double %0
        }

        define void @main() {
        entry:
          %0 = call double @functionWithReturn()
          store double %0, ptr @retValue, align 8

          %1 = load double, ptr @retValue, align 8
          call void @printNumber(double %1)

          ret void
        }
        "#,
    );
}
