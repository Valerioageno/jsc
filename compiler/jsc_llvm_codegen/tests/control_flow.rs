mod utils;

#[test]
fn it_defines_global_if_statement() {
    utils::assert_js_llvm_ir(
        r#"
        declare function printNumber(value: number): void;

        const x: boolean = true;

        if (x) {
            printNumber(10)
        } else {
            printNumber(0)
        }
        "#,
        r#"
        @x = global double 0x7FFB000000000000

        declare void @printNumber(double)

        define void @main() {
        entry:
            %0 = load double, ptr @x, align 8
            %bitcast = bitcast double %0 to i64
            %icmp_eq = icmp eq i64 %bitcast, 9221964661971222528
            %fcmp_one = fcmp one double %0, 0.000000e+00
            %or = or i1 %icmp_eq, %fcmp_one
            br i1 %or, label %if.then.0, label %if.else.0

         if.then.0:
            call void @printNumber(double 1.000000e+01)
            br label %if.end.0

         if.else.0:
            call void @printNumber(double 0.000000e+00)
            br label %if.end.0

         if.end.0:
            ret void
         }
        "#,
    );
}
