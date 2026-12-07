mod utils;

#[test]
fn it_declare_a_strict_equal_expr() {
    utils::assert_js_llvm_ir(
        r#"
        declare function log(arg: any): void;

        function printBool(arg: number) {
            const test = arg === 10
            log(test)
        }

        printBool(10)
        "#,
        r#"
        declare void @log(double)

        define double @printBool(double %arg) {
        entry:
          %fcmp_oeq = fcmp oeq double %arg, 1.000000e+01
          %bitcast = bitcast double %arg to i64
          %icmp_eq = icmp eq i64 %bitcast, 4621819117588971520
          %or = or i1 %fcmp_oeq, %icmp_eq
          %select = select i1 %or, double 0x7FFB000000000000, double 0x7FFC000000000000
          call void @log(double %select)
          ret double 0x7FF9000000000000
        }

        define void @main() {
        entry:
          %0 = call double @printBool(double 1.000000e+01)
          ret void
        }
        "#,
    );
}

#[test]
fn it_declare_a_division_expr() {
    utils::assert_js_llvm_ir(
        r#"
        declare function log(arg: any): void;

        function printHalf(arg: number) {
            const half = arg / 2
            log(half)
        }

        printHalf(10)
        "#,
        r#"
        declare void @log(double)

        define double @printHalf(double %arg) {
        entry:
          %fdiv = fdiv double %arg, 2.000000e+00
          call void @log(double %fdiv)
          ret double 0x7FF9000000000000
        }

        define void @main() {
        entry:
          %0 = call double @printHalf(double 1.000000e+01)
          ret void
        }
        "#,
    );
}

#[test]
fn it_declare_a_strict_not_equal_expr() {
    utils::assert_js_llvm_ir(
        r#"
        declare function log(arg: any): void;

        function printBool(arg: number) {
            const test = arg !== 10
            log(test)
        }

        printBool(10)
        "#,
        r#"
        declare void @log(double)

        define double @printBool(double %arg) {
        entry:
          %fcmp_oeq = fcmp oeq double %arg, 1.000000e+01
          %bitcast = bitcast double %arg to i64
          %icmp_eq = icmp eq i64 %bitcast, 4621819117588971520
          %or = or i1 %fcmp_oeq, %icmp_eq
          %select = select i1 %or, double 0x7FFC000000000000, double 0x7FFB000000000000
          call void @log(double %select)
          ret double 0x7FF9000000000000
        }

        define void @main() {
        entry:
          %0 = call double @printBool(double 1.000000e+01)
          ret void
        }
        "#,
    );
}

#[test]
fn it_declare_a_logical_and_expr() {
    utils::assert_js_llvm_ir(
        r#"
        declare function log(arg: any): void;

        function printAnd(arg: boolean) {
            const test = arg && false
            log(test)
        }

        printAnd(true)
        "#,
        r#"
        declare void @log(double)

        define double @printAnd(double %arg) {
        entry:
          %bitcast = bitcast double %arg to i64
          %icmp_eq = icmp eq i64 %bitcast, 9221964661971222528
          %fcmp_one = fcmp one double %arg, 0.000000e+00
          %or = or i1 %icmp_eq, %fcmp_one
          %select = select i1 %or, double 0x7FFC000000000000, double %arg
          call void @log(double %select)

          ret double 0x7FF9000000000000
        }

        define void @main() {
        entry:
          %0 = call double @printAnd(double 0x7FFB000000000000)
          ret void
        }
        "#,
    );
}

#[test]
fn it_declare_a_logical_or_expr() {
    utils::assert_js_llvm_ir(
        r#"
        declare function log(arg: any): void;

        function printAnd(arg: boolean) {
            const test = arg || false
            log(test)
        }

        printAnd(true)
        "#,
        r#"
        declare void @log(double)

        define double @printAnd(double %arg) {
        entry:
          %bitcast = bitcast double %arg to i64
          %icmp_eq = icmp eq i64 %bitcast, 9221964661971222528
          %fcmp_one = fcmp one double %arg, 0.000000e+00
          %or = or i1 %icmp_eq, %fcmp_one
          %select = select i1 %or, double %arg, double 0x7FFC000000000000
          call void @log(double %select)

          ret double 0x7FF9000000000000
        }

        define void @main() {
        entry:
          %0 = call double @printAnd(double 0x7FFB000000000000)
          ret void
        }
        "#,
    );
}
