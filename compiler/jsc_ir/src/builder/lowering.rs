use jsc_abi::JSValue;
use jsc_ast::swc::ast::{
    AssignExpr, AssignOp, BinExpr, BlockStmt, CallExpr, Decl, Expr, ExprStmt, FnExpr,
    Function as JsFunction, FunctionBody, Ident, IfStmt, Lit, MemberExpr, ObjectLit, PropName,
    PropOrSpread, ReturnStmt, Stmt, VarDecl,
};
use jsc_ast::swc::visit::Visit;
use jsc_symbol_table::{ScopeKind, SymbolId};

use crate::{
    BlockId, FuncId, Function, Instruction, IrBuilder, OpType, Operand, PreludeFn, Terminator, Ty,
};

use super::fn_ctx::FnCtx;

#[derive(Debug)]
pub enum LoweredExpr {
    Const(JSValue),
    Unsupported,
    Value(Operand, Ty),
    /// The expression doesn't require any assignment
    Void,
}

impl LoweredExpr {
    pub fn into_operand(self) -> Option<Operand> {
        match self {
            Self::Value(op, _) => Some(op),
            Self::Const(value) => Some(Operand::Value(value)),
            Self::Unsupported | Self::Void => None,
        }
    }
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
    fn resolve_ident(&self, ctx: &FnCtx, ident: &Ident) -> Option<Operand> {
        let sym = self.symbol_table.symbol_for_ident(ident)?;
        let id = sym.id();
        let scope_kind = self.symbol_table.scope(sym.scope()).kind();

        if scope_kind == ScopeKind::GlobalScope || scope_kind == ScopeKind::Module {
            self.globals.get(&id).copied().map(Operand::Global)
        } else {
            ctx.local(id).map(Operand::Local)
        }
    }

    /// The function a call resolves to at compile time. Calls to functions only known
    /// at runtime (ie. stored in an object field) have no static callee.
    pub(crate) fn resolve_static_callee(&self, call: &CallExpr) -> Option<FuncId> {
        let callee_symbol_id = match call.callee.as_expr()?.as_ref() {
            Expr::Ident(ident) => self.symbol_table.symbol_for_ident(ident)?.id(),
            Expr::Member(member) => self.resolve_member_symbol(member)?,
            _ => return None,
        };

        self.functions.get(&callee_symbol_id).copied()
    }

    fn resolve_member_symbol(&self, member: &MemberExpr) -> Option<SymbolId> {
        let owner = match member.obj.as_ref() {
            Expr::Ident(ident) => self.symbol_table.symbol_for_ident(ident)?.id(),
            Expr::Member(inner) => self.resolve_member_symbol(inner)?,
            _ => return None,
        };
        let property = member.prop.as_ident()?;

        self.symbol_table.member_symbol(owner, &property.sym)
    }

    pub(crate) fn lower_call(&mut self, ctx: &mut FnCtx, call: &CallExpr) -> Option<Instruction> {
        let callee = self.resolve_static_callee(call)?;

        let args = call
            .args
            .iter()
            .map(|arg| self.lower_expr(ctx, &arg.expr).into_operand())
            .collect::<Option<Vec<_>>>()?;

        Some(Instruction::Call {
            callee,
            args,
            destination: None,
        })
    }

    pub(crate) fn lower_function(&mut self, function: FuncId, node: &JsFunction, declare: bool) {
        let block = self.create_block(function, "entry");

        let mut ctx = FnCtx::new(function, block);

        for param in &node.params {
            let Some(ident) = param.pat.as_ident() else {
                continue;
            };
            let name = ident.id.sym.to_string();
            let ty = Ty::from(&ident.type_ann);

            let local = self.create_local(&ctx, name, ty);

            self.ir
                .current_module_mut()
                .function_mut(function)
                .add_parameter(local);

            if let Some(sym) = self.symbol_table.symbol_for_ident(&ident.id) {
                ctx.register_local(sym.id(), local);
            }
        }

        if declare {
            return;
        }

        if let Some(body) = &node.body {
            self.lower_fn_body(&mut ctx, body);
        }

        if self
            .ir
            .current_module_mut()
            .block(block)
            .terminator()
            .is_none()
        {
            match Ty::from(&node.return_type) {
                Ty::Void => self.terminate(&ctx, Terminator::void()),
                _ => self.terminate(
                    &ctx,
                    Terminator::Return {
                        op: Operand::Value(JSValue::UNDEFINED),
                    },
                ),
            }
        }
    }

    fn lower_member_fn(
        &mut self,
        member: &MemberExpr,
        object: &Ident,
        key: &str,
        fn_expr: &FnExpr,
    ) -> LoweredExpr {
        let member_symbol = self
            .resolve_member_symbol(member)
            .expect("assigned member is declared by the analyzer");

        if self.symbol_table.symbol(member_symbol).uses_this() {
            return LoweredExpr::Unsupported;
        }

        let function = self.create_function(Function::new(
            &format!("{}_{key}", object.sym),
            false,
            Ty::from(&fn_expr.function.return_type),
        ));
        self.lower_function(function, &fn_expr.function, false);

        self.functions.insert(member_symbol, function);
        LoweredExpr::Void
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
            Stmt::If(if_stmt) => self.lower_if_stmt(ctx, if_stmt),
            Stmt::Block(block_stmt) => self.lower_block_stmt(ctx, block_stmt),
            Stmt::Return(ret_stmt) => self.lower_return_stmt(ctx, ret_stmt),
            _ => {}
        }
    }

    fn lower_return_stmt(&mut self, ctx: &mut FnCtx, stmt: &ReturnStmt) {
        if let Some(ret_expr) = &stmt.arg {
            match self.lower_expr(ctx, ret_expr) {
                LoweredExpr::Const(value) => {
                    self.terminate(
                        ctx,
                        Terminator::Return {
                            op: Operand::Value(value),
                        },
                    );
                }
                LoweredExpr::Value(op, _) => {
                    self.terminate(ctx, Terminator::Return { op });
                }
                // If the return statement is not valid, it gets automatically assigned given the
                // return type of the function
                LoweredExpr::Unsupported | LoweredExpr::Void => {}
            }
        }
    }

    fn lower_block_stmt(&mut self, ctx: &mut FnCtx, block: &BlockStmt) {
        for stmt in &block.stmts {
            self.lower_stmt(ctx, stmt);
        }
    }

    /// Close the current block with a jump unless it already has a terminator
    fn jump_if_open(&mut self, ctx: &FnCtx, target: BlockId) {
        let block = self.ir.current_module_mut().block_mut(ctx.current_block());
        if block.terminator().is_none() {
            block.set_terminator(Terminator::Jump { block: target });
        }
    }

    // TOOD: Add support for nested if statements
    fn lower_if_stmt(&mut self, ctx: &mut FnCtx, if_stmt: &IfStmt) {
        let test = self.lower_expr(ctx, &if_stmt.test);

        let test_tmp_local = self.create_tmp_local(ctx, Ty::Bool);
        let value = match test {
            LoweredExpr::Value(op, _) => op,
            LoweredExpr::Const(v) => Operand::Value(v),
            LoweredExpr::Unsupported | LoweredExpr::Void => return,
        };
        self.append_instruction(
            ctx,
            Instruction::ConvertType {
                value,
                destination: test_tmp_local,
                target_ty: Ty::Bool,
            },
        );

        let then_block = self.create_block(ctx.id(), "if.then.0");
        let else_block = if_stmt
            .alt
            .as_ref()
            .map(|_| self.create_block(ctx.id(), "if.else.0"));
        let end_block = self.create_block(ctx.id(), "if.end.0");

        self.terminate(
            ctx,
            Terminator::Branch {
                condition: Operand::Local(test_tmp_local),
                if_then: then_block,
                if_else: else_block.unwrap_or(end_block),
            },
        );

        ctx.set_current_block(then_block);
        self.lower_stmt(ctx, &if_stmt.cons);
        self.jump_if_open(ctx, end_block);

        if let (Some(alt), Some(else_block)) = (&if_stmt.alt, else_block) {
            ctx.set_current_block(else_block);
            self.lower_stmt(ctx, alt);
            self.jump_if_open(ctx, end_block);
        }

        ctx.set_current_block(end_block);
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
        match &*expr_stmt.expr {
            Expr::Call(call_expr) => {
                if let Some(instruction) = self.lower_call(ctx, call_expr) {
                    self.append_instruction(ctx, instruction);
                }
            }
            expr => {
                self.lower_expr(ctx, expr);
            }
        }
    }

    pub(crate) fn lower_bin_expr(&mut self, ctx: &mut FnCtx, bin_expr: &BinExpr) -> LoweredExpr {
        let left = self.lower_expr(ctx, &bin_expr.left);
        let right = self.lower_expr(ctx, &bin_expr.right);

        if let LoweredExpr::Const(left) = left
            && let LoweredExpr::Const(right) = right
        {
            return match bin_expr.op {
                jsc_ast::swc::ast::BinaryOp::Add => LoweredExpr::Const(left + right),
                jsc_ast::swc::ast::BinaryOp::Sub => LoweredExpr::Const(left - right),
                jsc_ast::swc::ast::BinaryOp::Mul => LoweredExpr::Const(left * right),
                jsc_ast::swc::ast::BinaryOp::Div => LoweredExpr::Const(left / right),
                jsc_ast::swc::ast::BinaryOp::EqEqEq => {
                    LoweredExpr::Const(JSValue::from(left.strict_equals(&right)))
                }
                _ => LoweredExpr::Unsupported,
            };
        }

        let op_type = match bin_expr.op {
            jsc_ast::swc::ast::BinaryOp::Div => OpType::Div,
            jsc_ast::swc::ast::BinaryOp::EqEqEq => OpType::StrictEq,
            jsc_ast::swc::ast::BinaryOp::NotEqEq => OpType::StrictNotEq,
            jsc_ast::swc::ast::BinaryOp::LogicalAnd => OpType::LogicalAnd,
            jsc_ast::swc::ast::BinaryOp::LogicalOr => OpType::LogicalOr,
            _ => return LoweredExpr::Unsupported,
        };

        let (Some(lhs), Some(rhs)) = (left.into_operand(), right.into_operand()) else {
            return LoweredExpr::Unsupported;
        };

        let destination = self.create_tmp_local(ctx, Ty::JsValue);

        self.append_instruction(
            ctx,
            Instruction::BinaryOp {
                lhs,
                rhs,
                op_type,
                destination,
            },
        );

        LoweredExpr::Value(Operand::Local(destination), Ty::JsValue)
    }

    pub(crate) fn lower_expr(&mut self, ctx: &mut FnCtx, expr: &Expr) -> LoweredExpr {
        match expr {
            Expr::Lit(lit) => match lit {
                Lit::Num(n) => LoweredExpr::Const(JSValue::from_f64(n.value)),
                Lit::Bool(b) => LoweredExpr::Const(JSValue::from(b.value)),
                _ => LoweredExpr::Unsupported,
            },
            Expr::Bin(bin_expr) => self.lower_bin_expr(ctx, bin_expr),
            Expr::Paren(p) => self.lower_expr(ctx, &p.expr),
            Expr::Object(obj) => self.lower_object(ctx, obj),
            Expr::Assign(assign_expr) => self.lower_assign(ctx, assign_expr),
            Expr::Call(call_expr) => {
                let Some(Instruction::Call { callee, args, .. }) = self.lower_call(ctx, call_expr)
                else {
                    return LoweredExpr::Unsupported;
                };
                let destination = self.create_tmp_local(ctx, Ty::JsValue);
                self.append_instruction(
                    ctx,
                    Instruction::Call {
                        callee,
                        args,
                        destination: Some(destination),
                    },
                );
                LoweredExpr::Value(Operand::Local(destination), Ty::JsValue)
            }
            Expr::Ident(ident) => self
                .resolve_ident(ctx, ident)
                .map_or(LoweredExpr::Unsupported, |op| {
                    LoweredExpr::Value(op, Ty::JsValue)
                }),
            _ => LoweredExpr::Unsupported,
        }
    }

    fn lower_assign(&mut self, ctx: &mut FnCtx, assign: &AssignExpr) -> LoweredExpr {
        if assign.op != AssignOp::Assign {
            return LoweredExpr::Unsupported;
        }
        let Some(member) = assign.left.as_simple().and_then(|s| s.as_member()) else {
            return LoweredExpr::Unsupported;
        };
        let Some(key) = member.prop.as_ident().map(|i| i.sym.to_string()) else {
            return LoweredExpr::Unsupported;
        };
        if let (Expr::Fn(fn_expr), Some(object)) = (assign.right.as_ref(), member.obj.as_ident()) {
            return self.lower_member_fn(member, object, &key, fn_expr);
        }
        let Some(object) = self.lower_expr(ctx, &member.obj).into_operand() else {
            return LoweredExpr::Unsupported;
        };
        let Some(value) = self.lower_expr(ctx, &assign.right).into_operand() else {
            return LoweredExpr::Unsupported;
        };

        self.call_prelude(
            ctx,
            PreludeFn::SetObjectField,
            vec![object, Operand::Str(key), value],
        );
        LoweredExpr::Void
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
                LoweredExpr::Const(n) => Operand::Value(n),
                LoweredExpr::Value(op, _) => op,
                LoweredExpr::Unsupported | LoweredExpr::Void => continue,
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
