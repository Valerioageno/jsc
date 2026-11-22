mod utils;

#[test]
fn it_creates_global_booleans() {
    utils::assert_js_llvm_ir(
        r#"
        declare function myFunction(a: boolean, b: boolean): void;

        const x: boolean = true;
        const y: boolean = false;

        myFunction(x, y)
        "#,
        r#"
        @x = global double 0x7FFA000000000000
        @y = global double 0x7FFB000000000000

        declare void @myFunction(double, double)
        
        define void @main() {
        entry:
            %0 = load double, ptr @x, align 8
            %1 = load double, ptr @y, align 8
            call void @myFunction(double %0, double %1)

            ret void
        }
        "#,
    );
}
