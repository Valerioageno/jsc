use crate::{Global, GlobalInit, Instruction, IrBuilder, Operand, Ty};
use jsc_abi::JSValue;
use jsc_ast::swc::ast::Expr;
use jsc_symbol_table::Symbol;

use super::fn_ctx::FnCtx;
use super::lowering::LoweredExpr;

impl IrBuilder<'_> {
    /// Bind a global constant without deferred initialization
    pub(crate) fn bind_const_global(&mut self, sym: &Symbol, value: JSValue) {
        let g = self.create_global(Global::new(
            sym.name().into(),
            Ty::JsValue,
            GlobalInit::Value(value),
        ));
        self.globals.insert(sym.id(), g);
    }

    /// Bind a global variable. If the variable is a const
    /// it is automatically set. Otherwise it's set as `null` and
    /// initialized in the `main` function
    pub(crate) fn bind_global(&mut self, ctx: &mut FnCtx, sym: &Symbol, init: &Expr) {
        match self.lower_init(ctx, sym, init) {
            LoweredExpr::Const(n) => self.bind_const_global(sym, n),
            LoweredExpr::Value(op, ty) => {
                let g = self.create_global(Global::new(sym.name().into(), ty, GlobalInit::Null));
                self.globals.insert(sym.id(), g);
                self.append_instruction(ctx, Instruction::new_store_global(g, op));
            }
            LoweredExpr::Unsupported | LoweredExpr::Void => {}
        }
    }

    /// Initialize an expression initialization so that in case of nested object we keep track of
    /// the chain.
    fn lower_init(&mut self, ctx: &mut FnCtx, sym: &Symbol, init: &Expr) -> LoweredExpr {
        match init {
            Expr::Object(obj) => self.lower_object(ctx, obj, Some(sym.id())),
            _ => self.lower_expr(ctx, init),
        }
    }

    /// Bind a local variable within a funcion.
    pub(crate) fn bind_local(&mut self, ctx: &mut FnCtx, sym: &Symbol, init: &Expr) {
        let expr = self.lower_init(ctx, sym, init);
        self.bind_local_from_lowered_expr(ctx, sym, expr)
    }

    pub(crate) fn bind_local_from_lowered_expr(
        &mut self,
        ctx: &mut FnCtx,
        sym: &Symbol,
        expr: LoweredExpr,
    ) {
        match expr {
            LoweredExpr::Const(n) => {
                let local = self.create_local(ctx, sym.name().to_string(), Ty::JsValue);
                ctx.register_local(sym.id(), local);
                self.append_instruction(ctx, Instruction::new_local_binding(local, n));
            }
            LoweredExpr::Value(Operand::Local(local), _) => {
                ctx.register_local(sym.id(), local);
            }
            _ => {}
        }
    }
}
