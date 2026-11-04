use jsc_ast::swc::ast::CallExpr;
use jsc_ast::swc::transform_base::rename::RenamedVariable;

use crate::{Instruction, IrBuilder, Operand};

pub enum LoweredExpr {
    Number(f64),
    Unsupported,
}

impl IrBuilder<'_> {
    pub(crate) fn lower_call(&self, call: &CallExpr) -> Option<Instruction> {
        let callee_ident = call.callee.as_expr()?.as_ident()?;
        let callee_symbol = self
            .symbol_table
            .get_symbol_by_ast_id(callee_ident.sym.to_id())?;
        let callee = *self.functions.get(&callee_symbol.id())?;

        let args = call
            .args
            .iter()
            .map(|arg| {
                let ident = arg.expr.as_ident()?;
                let symbol = self.symbol_table.get_symbol_by_ast_id(ident.sym.to_id())?;
                self.locals
                    .get(&symbol.id())
                    .copied()
                    .map(Operand::Local)
                    .or_else(|| self.globals.get(&symbol.id()).copied().map(Operand::Global))
            })
            .collect::<Option<Vec<_>>>()?;

        Some(Instruction::Call { callee, args })
    }

    pub(crate) fn lower_expr(expr: &jsc_ast::swc::ast::Expr) -> LoweredExpr {
        match expr {
            jsc_ast::swc::ast::Expr::Lit(jsc_ast::swc::ast::Lit::Num(number)) => {
                LoweredExpr::Number(number.value)
            }
            jsc_ast::swc::ast::Expr::Paren(paren) => Self::lower_expr(&paren.expr),
            jsc_ast::swc::ast::Expr::Bin(binary) => match (
                Self::lower_expr(&binary.left),
                Self::lower_expr(&binary.right),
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
