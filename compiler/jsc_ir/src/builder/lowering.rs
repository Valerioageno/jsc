use jsc_abi::JSValue;
use jsc_ast::swc::ast::{
    CallExpr, Decl, Expr, ExprStmt, FunctionBody, Lit, ObjectLit, PropName, PropOrSpread, Stmt,
    VarDecl,
};
use jsc_ast::swc::visit::Visit;
use jsc_symbol_table::ScopeKind;

use crate::{Instruction, IrBuilder, Operand, PreludeFn, Ty};

use super::fn_ctx::FnCtx;

pub enum LoweredExpr {
    Const(JSValue),
    Unsupported,
    Value(Operand, Ty),
}

fn as_key_value(prop: &PropOrSpread) -> Option<(String, &Expr)> {
    let kv = prop.as_prop()?.as_key_value()?;
    let key = match &kv.key {
        PropName::Ident(i) => i.sym.to_string(),
        PropName::Str(s) => s.value.to_string_lossy().to_string(),
        _ => return None,
    };
    Some((key, &kv.value))
}

impl IrBuilder<'_> {
    pub(crate) fn lower_call(&mut self, ctx: &mut FnCtx, call: &CallExpr) -> Option<Instruction> {
        let callee_symbol_id = match call.callee.as_expr()?.as_ref() {
            Expr::Ident(ident) => self.symbol_table.symbol_for_ident(ident)?.id(),
            Expr::Member(member) => {
                let mut path = Vec::new();
                jsc_ast::utils::collect_member_path(member, &mut path); // same helper the analyzer uses
                self.symbol_table.resolve_path(&path)?
            }
            _ => return None,
        };

        let callee = *self.functions.get(&callee_symbol_id)?;

        let args = call
            .args
            .iter()
            .map(|arg| match &*arg.expr {
                Expr::Ident(ident) => {
                    let symbol = self.symbol_table.symbol_for_ident(ident)?;
                    ctx.local(symbol.id())
                        .map(Operand::Local)
                        .or_else(|| self.globals.get(&symbol.id()).copied().map(Operand::Global))
                }
                expr => match self.lower_expr(ctx, expr) {
                    LoweredExpr::Const(n) => Some(Operand::Num(n.as_f64())),
                    LoweredExpr::Value(op, _) => Some(op),
                    LoweredExpr::Unsupported => None,
                },
            })
            .collect::<Option<Vec<_>>>()?;

        Some(Instruction::Call {
            callee,
            args,
            destination: None,
        })
    }

    pub(crate) fn lower_fn_body(&mut self, ctx: &mut FnCtx, body: &FunctionBody) {
        for stmt in &body.stmts {
            self.lower_stmt(ctx, stmt);
        }
    }

    pub(crate) fn lower_stmt(&mut self, ctx: &mut FnCtx, stmt: &Stmt) {
        match stmt {
            Stmt::Decl(Decl::Var(var_decl)) => self.lower_var_decl(ctx, var_decl),
            Stmt::Decl(Decl::Fn(fn_decl)) => self.visit_fn_decl(fn_decl),
            Stmt::Expr(expr_stmt) => self.lower_expr_stmt(ctx, expr_stmt),
            _ => {}
        }
    }

    pub(crate) fn lower_var_decl(&mut self, ctx: &mut FnCtx, var_decl: &VarDecl) {
        for declarator in &var_decl.decls {
            let Some(ident) = declarator.name.as_ident() else {
                continue;
            };
            let Some(sym) = self.is_symbol_reference(&ident.id) else {
                continue;
            };
            let Some(init) = &declarator.init else {
                continue;
            };

            match self.symbol_table.scope(sym.scope()).kind() {
                ScopeKind::Module => self.bind_global(ctx, &sym, init),
                ScopeKind::Function => self.bind_local(ctx, &sym, init),
                _ => {}
            }
        }
    }

    pub(crate) fn lower_expr_stmt(&mut self, ctx: &mut FnCtx, expr_stmt: &ExprStmt) {
        if let Expr::Call(call) = &*expr_stmt.expr
            && let Some(instruction) = self.lower_call(ctx, call)
        {
            self.append_instruction(ctx, instruction);
        }
    }

    pub(crate) fn lower_expr(&mut self, ctx: &mut FnCtx, expr: &Expr) -> LoweredExpr {
        match expr {
            Expr::Lit(lit) => match lit {
                Lit::Num(n) => LoweredExpr::Const(JSValue::from_f64(n.value)),
                Lit::Bool(b) => LoweredExpr::Const(JSValue::from(b.value)),
                _ => LoweredExpr::Unsupported,
            },
            Expr::Paren(p) => self.lower_expr(ctx, &p.expr),
            Expr::Object(obj) => self.lower_object(ctx, obj),
            Expr::Bin(binary) => match (
                self.lower_expr(ctx, &binary.left),
                self.lower_expr(ctx, &binary.right),
            ) {
                (LoweredExpr::Const(left), LoweredExpr::Const(right)) => match binary.op {
                    jsc_ast::swc::ast::BinaryOp::Add => LoweredExpr::Const(left + right),
                    jsc_ast::swc::ast::BinaryOp::Sub => LoweredExpr::Const(left - right),
                    jsc_ast::swc::ast::BinaryOp::Mul => LoweredExpr::Const(left * right),
                    jsc_ast::swc::ast::BinaryOp::Div => LoweredExpr::Const(left / right),
                    _ => LoweredExpr::Unsupported,
                },
                _ => LoweredExpr::Unsupported,
            },
            _ => LoweredExpr::Unsupported,
        }
    }

    pub(crate) fn lower_object(&mut self, ctx: &mut FnCtx, obj: &ObjectLit) -> LoweredExpr {
        let proto = self
            .call_prelude(ctx, PreludeFn::GetGlobalProto, vec![])
            .expect("gc_get_global_object_proto returns a value");
        let object = self
            .call_prelude(ctx, PreludeFn::AllocObject, vec![Operand::Local(proto)])
            .expect("gc_alloc_object returns a value");

        for prop in &obj.props {
            let Some((key, value)) = as_key_value(prop) else {
                continue;
            };

            let value = match self.lower_expr(ctx, value) {
                LoweredExpr::Const(n) => Operand::Num(n.as_f64()),
                LoweredExpr::Value(op, _) => op,
                LoweredExpr::Unsupported => continue,
            };

            self.call_prelude(
                ctx,
                PreludeFn::SetObjectField,
                vec![Operand::Local(object), Operand::Str(key), value],
            );
        }
        LoweredExpr::Value(Operand::Local(object), Ty::JsValue)
    }
}
