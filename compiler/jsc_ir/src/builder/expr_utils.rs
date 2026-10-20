use crate::IrBuilder;

pub enum LoweredExpr {
    Number(f64),
    Unsupported,
}

impl IrBuilder<'_> {
    pub(crate) fn lower_expr(&mut self, expr: &jsc_ast::swc::ast::Expr) -> LoweredExpr {
        match expr {
            jsc_ast::swc::ast::Expr::Lit(jsc_ast::swc::ast::Lit::Num(number)) => {
                LoweredExpr::Number(number.value)
            }
            jsc_ast::swc::ast::Expr::Paren(paren) => self.lower_expr(&paren.expr),
            jsc_ast::swc::ast::Expr::Bin(binary) => match (
                self.lower_expr(&binary.left),
                self.lower_expr(&binary.right),
            ) {
                (LoweredExpr::Number(left), LoweredExpr::Number(right)) => match binary.op {
                    jsc_ast::swc::ast::BinaryOp::Add => LoweredExpr::Number(left + right),
                    jsc_ast::swc::ast::BinaryOp::Sub => LoweredExpr::Number(left - right),
                    jsc_ast::swc::ast::BinaryOp::Mul => LoweredExpr::Number(left * right),
                    jsc_ast::swc::ast::BinaryOp::Div => LoweredExpr::Number(left / right),
                    _ => LoweredExpr::Unsupported,
                },
                _ => LoweredExpr::Unsupported,
            },
            _ => LoweredExpr::Unsupported,
        }
    }
}
