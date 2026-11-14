use crate::codegen::CodeGen;
use std::ffi::{CStr, CString};

use crate::type_::Type;
use crate::value::Value;
use jsc_ast::visit::AstVisitor;

use super::symbol_table::Symbol;

use jsc_ast::swc::ast;

type CodegenResult<T> = Result<T, String>;

/// NaN-boxed tag bits for `true`, matching `TAG_TRUE` in `runtime/jsc_gc/src/js_value.rs`.
pub(super) const JS_TRUE_BITS: u64 = 0x7FFA_0000_0000_0000;

impl<'ast, 'llvm> AstVisitor<'ast, CodegenResult<Value<'llvm>>, CodegenResult<Type<'llvm>>>
    for CodeGen<'llvm>
{
    /// This is the entry point for code generation.
    /// All the initialization of the LLVM module and the main function
    /// happens here.
    ///
    /// This function cannot be called more than once per CodeGen instance.
    fn visit_program(&mut self, program: &'ast jsc_ast::Program) {
        // In order to keep the program simple as a script the whole program is a basic block.
        let main_fn_ret_type = self.module.type_i32();
        let i8_ty = self.module.type_i8();
        let i8_ptr_ty = self.module.type_ptr(i8_ty);
        let i8_ptr_ptr_ty = self.module.type_ptr(i8_ptr_ty);
        let fn_type = self.module.create_fn_types(
            main_fn_ret_type,
            &mut [
                self.module.type_i32().value_ref(),
                i8_ptr_ptr_ty.value_ref(),
            ],
        );
        let (main_fn, main_block) = self.module.add_fn_definition(fn_type, c"main");
        self.main_function = Some(main_fn);
        self.builder.pos_at_end(main_block);

        self.call_extern(c"gc_init", self.module.type_void(), &mut [], &mut []);

        self.visit_modules(&program.modules);

        self.module.declare_safepoint_poll();

        // TODO: Clear the heap before exiting the program.

        self.builder.ret(self.module.type_i32().const_i32(0));
    }

    fn visit_modules(&mut self, modules: &'ast [(String, ast::Module)]) {
        for (name, module) in modules {
            let global_scope = self.enter_scope();

            let symbol = Symbol::Module {
                name: name.to_string(),
                symbols: self.current_scope.clone(),
            };

            global_scope
                .borrow_mut()
                .add_symbol(name.to_string(), symbol);

            self.visit_module(module);

            self.exit_scope(global_scope);
        }
    }

    fn visit_module(&mut self, module: &'ast ast::Module) {
        for item in &module.body {
            self.visit_module_item(item);
        }
    }

    fn visit_module_item(&mut self, module_item: &'ast ast::ModuleItem) {
        match module_item {
            ast::ModuleItem::Stmt(stmt) => self.visit_stmt(stmt),
            ast::ModuleItem::ModuleDecl(_decl) => self.visit_module_decl(_decl),
        }
    }

    fn visit_module_decl(&mut self, decl: &'ast ast::ModuleDecl) {
        match decl {
            ast::ModuleDecl::ExportDecl(export_decl) => {
                self.visit_decl(&export_decl.decl);
            }
            _ => {
                todo!(
                    "visit_module_decl not implemented for this type of declaration {:?}",
                    decl
                );
            }
        }
    }

    fn visit_stmts(&mut self, stmts: &'ast [ast::Stmt]) {
        for stmt in stmts {
            self.visit_stmt(stmt);
        }
    }

    fn visit_stmt(&mut self, stmt: &'ast ast::Stmt) {
        match stmt {
            ast::Stmt::Expr(expr) => {
                _ = self.visit_expr(expr.expr.as_ref());
            }
            ast::Stmt::Decl(decl) => self.visit_decl(decl),
            ast::Stmt::Block(block) => {
                self.visit_block_stmt(block);
            }
            ast::Stmt::Return(ret_stmt) => {
                self.visit_return_stmt(ret_stmt);
            }
            ast::Stmt::If(if_stmt) => {
                self.visit_if_stmt(if_stmt);
            }
            _ => {
                todo!(
                    "visit_stmt not implemented for this type of statement {:?}",
                    stmt
                );
            }
        }
    }

    fn visit_return_stmt(&mut self, stmt: &'ast ast::ReturnStmt) {
        let ret_val = if let Some(arg) = &stmt.arg {
            self.visit_expr(arg.as_ref())
                .expect("Failed to visit_expr in visit_return_stmt")
        } else {
            // A bare `return;` yields JS `undefined`, which must be encoded as the
            // NaN-boxed f64 undefined value (not an LLVM `void`), since every JS
            // function returns `double` in our calling convention.
            self.module
                .type_f64()
                .const_f64(f64::from_bits(0x7FF8_0000_0000_0000))
        };

        self.builder.ret(ret_val);
    }

    fn visit_if_stmt(&mut self, stmt: &'ast ast::IfStmt) {
        let test_value = self
            .visit_expr(&stmt.test)
            .expect("Failed to visit_expr in visit_if_stmt");

        let condition = self.condition_to(test_value);

        let current_fn = self.enclosing_llvm_function();

        let then_bb = self.module.append_basic_block(current_fn, c"if.then");
        let merge_bb = self.module.append_basic_block(current_fn, c"if.merge");
        let else_bb = if stmt.alt.is_some() {
            self.module.append_basic_block(current_fn, c"if.else")
        } else {
            merge_bb
        };

        self.builder.cond_br(condition, then_bb, else_bb);

        self.builder.pos_at_end(then_bb);
        self.visit_stmt(&stmt.cons);
        if !self.builder.get_insert_block().has_terminator() {
            self.builder.br(merge_bb);
        }

        if let Some(alt) = &stmt.alt {
            self.builder.pos_at_end(else_bb);
            self.visit_stmt(alt);
            if !self.builder.get_insert_block().has_terminator() {
                self.builder.br(merge_bb);
            }
        }

        self.builder.pos_at_end(merge_bb);
    }

    fn visit_block_stmt(&mut self, block: &'ast ast::BlockStmt) {
        self.visit_stmts(&block.stmts);
    }

    fn visit_var_declarators(&mut self, decls: &'ast [ast::VarDeclarator]) {
        for decl in decls {
            self.visit_var_declarator(decl);
        }
    }

    fn visit_var_declarator(&mut self, decls: &'ast ast::VarDeclarator) {
        let name = decls.name.as_ident().unwrap().sym.to_string();

        self.current_scope.borrow_mut().add_symbol(
            decls.name.as_ident().unwrap().sym.to_string(),
            Symbol::Variable {
                name: name.clone(),
                symbols: None,
            },
        );

        let value = if let Some(init) = &decls.init {
            self.visit_expr(init.as_ref()).unwrap()
        } else {
            self.module.type_f64().const_f64(0.0)
        };

        // If `init` was an object literal, `visit_object_lit` stashed its
        // field-scope here; bind it to this variable's name now.
        if let Some(object_scope) = self.last_object_scope.take() {
            self.object_scopes.insert(name.clone(), object_scope);
        }

        let f64_ty = self.module.type_f64();
        let name_c = CString::new(name).unwrap();

        if self.is_top_level() {
            // Top-level `var` declarations live in the module's global scope, so
            // any nested function can read them. The initializer must be a
            // constant, so the global starts out zeroed and the (possibly
            // runtime-computed, e.g. an object literal) `value` is stored into
            // it right here, same as this script statement would run once.
            let global = self.module.add_global(f64_ty, name_c.as_c_str());
            self.module
                .set_global_initializer(global, &f64_ty.const_f64(0.0));
            self.builder.store(global, value);
        } else {
            self.builder
                .allocate_and_store(f64_ty, value, name_c.as_c_str());
        }
    }

    fn visit_decl(&mut self, decl: &'ast ast::Decl) {
        match decl {
            ast::Decl::Var(var_decl) => {
                self.visit_var_declarators(&var_decl.decls);
            }
            ast::Decl::Fn(fn_decl) => self.visit_fn_decl(fn_decl),
            _ => {
                todo!(
                    "visit_decl not implemented for this type of declaration {:?}",
                    decl
                );
            }
        }
    }

    fn visit_fn_decl(&mut self, fn_decl: &'ast ast::FnDecl) {
        if let Some(ret_type) = &fn_decl.function.return_type {
            let fn_name = CString::new(fn_decl.ident.sym.as_str()).unwrap();

            self.current_scope.borrow_mut().add_symbol(
                fn_decl.ident.sym.to_string(),
                Symbol::Function {
                    name: fn_name.to_string_lossy().to_string(),
                },
            );

            let ret_type = self.visit_ts_type_ann(ret_type).unwrap();

            let mut param_types: Vec<*mut llvm_sys::LLVMType> = fn_decl
                .function
                .params
                .iter()
                .map(|_| self.module.type_f64().value_ref())
                .collect();

            let fn_type = self.module.create_fn_types(ret_type, &mut param_types);

            // If the function is simply declared (without a body) we write the function
            // declaration in the LLVM module as if the function is defined in another
            // object file that will be linked ad link time.
            //
            // Declared functions are supposed to define jsc built-in functions developed the runtime.
            //
            // Example:
            // ```ts
            // declare function console_log(...args: any[]): void;
            // ```
            if fn_decl.declare {
                self.module.add_fn_declaration(fn_type, fn_name.as_c_str());
            } else {
                let (fn_value, fn_body) =
                    self.module.add_fn_definition(fn_type, fn_name.as_c_str());

                let wrapping_fn = self.current_function;
                self.current_function = Some(fn_value);

                let prev_bb = self.builder.get_insert_block();
                self.builder.pos_at_end(fn_body);

                if let Some(body) = &fn_decl.function.body {
                    self.visit_stmts(&body.stmts);
                    let current_bb = self.builder.get_insert_block();

                    if !current_bb.has_terminator() {
                        self.builder.ret(self.module.type_void().const_void());
                    }

                    self.current_function = wrapping_fn;
                    self.builder.pos_at_end(prev_bb);
                }
            }

            return;
        }

        todo!("Not supported empty type");
    }

    fn visit_fn_expr(
        &mut self,
        fn_expr: &'ast ast::FnExpr,
        name: &str,
    ) -> CodegenResult<Value<'llvm>> {
        let fn_name = CString::new(name).unwrap();
        let fn_type = self.callable_fn_type();
        let (fn_value, fn_body) = self.module.add_fn_definition(fn_type, fn_name.as_c_str());

        let wrapping_fn = self.current_function;
        self.current_function = Some(fn_value);

        let prev_bb = self.builder.get_insert_block();
        self.builder.pos_at_end(fn_body);

        let outer_scope = self.enter_scope();

        let f64_ty = self.module.type_f64();
        let argv = fn_value.get_param(1).expect("Failed to get argv param");

        for (index, param) in fn_expr.function.params.iter().enumerate() {
            let ast::Pat::Ident(binding_ident) = &param.pat else {
                todo!("visit_fn_expr only supports simple identifier parameters for now");
            };
            let param_name = binding_ident.id.sym.to_string();

            let slot_ptr =
                self.builder
                    .gep(f64_ty, argv, self.module.type_i32().const_i32(index as u64));
            let value = self.builder.load(f64_ty, slot_ptr);

            let param_name_c = CString::new(param_name.clone()).unwrap();
            self.builder
                .allocate_and_store(f64_ty, value, param_name_c.as_c_str());

            self.current_scope.borrow_mut().add_symbol(
                param_name.clone(),
                Symbol::Variable {
                    name: param_name,
                    symbols: None,
                },
            );
        }

        if let Some(body) = &fn_expr.function.body {
            self.visit_stmts(&body.stmts);
        }

        let current_bb = self.builder.get_insert_block();
        if !current_bb.has_terminator() {
            // NanBoxed undefined value defined in the runtime
            self.builder
                .ret(f64_ty.const_f64(f64::from_bits(0x7FF8_0000_0000_0000)));
        }

        self.exit_scope(outer_scope);
        self.current_function = wrapping_fn;
        self.builder.pos_at_end(prev_bb);

        let void_ptr_ty = self.module.type_ptr(self.module.type_i8());
        Ok(self.call_extern(
            c"gc_alloc_function",
            f64_ty,
            &mut [void_ptr_ty.value_ref()],
            &mut [fn_value.value_ref()],
        ))
    }

    fn visit_ts_type_ann(
        &mut self,
        return_type: &'ast ast::TsTypeAnn,
    ) -> CodegenResult<Type<'llvm>> {
        self.visit_ts_type(&return_type.type_ann)
    }

    fn visit_ts_type(&mut self, ts_type: &'ast ast::TsType) -> CodegenResult<Type<'llvm>> {
        match ts_type {
            ast::TsType::TsKeywordType(keywork_type) => self.visit_ts_keyword_type(keywork_type),
            _ => {
                todo!("visit_ts_type not implemented for this type {:?}", ts_type);
            }
        }
    }

    fn visit_ts_keyword_type(
        &mut self,
        keyword_type: &'ast ast::TsKeywordType,
    ) -> CodegenResult<Type<'llvm>> {
        match keyword_type.kind {
            ast::TsKeywordTypeKind::TsVoidKeyword => Ok(self.module.type_void()),
            ast::TsKeywordTypeKind::TsNumberKeyword => Ok(self.module.type_f64()),
            ast::TsKeywordTypeKind::TsAnyKeyword => Ok(self.module.type_f64()),
            _ => {
                todo!(
                    "visit_ts_keyword_type not implemented for this type {:?}",
                    keyword_type
                );
            }
        }
    }

    fn visit_pat(&mut self, pat: &'ast ast::Pat) -> CodegenResult<Value<'llvm>> {
        match pat {
            ast::Pat::Ident(binding_ident) => self.visit_ident(&binding_ident.id),
            ast::Pat::Assign(assign) => {
                //let left = self.visit_pat(&assign.left)?;
                let right = self.visit_expr(&assign.right)?;
                let value = self
                    .builder
                    .allocate_and_store(self.module.type_f64(), right, c"var");

                let name = value.name().unwrap().to_string_lossy().to_string();

                self.current_scope.borrow_mut().add_symbol(
                    name.clone(),
                    Symbol::Variable {
                        name,
                        symbols: None,
                    },
                );

                Ok(value)
            }
            _ => {
                todo!(
                    "visit_pat not implemented for this type of pattern {:?}",
                    pat
                );
            }
        }
    }

    fn visit_member_expr(
        &mut self,
        member_expr: &'ast ast::MemberExpr,
    ) -> CodegenResult<Value<'llvm>> {
        let id = match (*member_expr.obj).clone() {
            ast::Expr::Ident(ident) => ident.sym.to_string(),
            _ => {
                todo!(
                    "visit_member_expr not implemented for this type of expression {:?}",
                    member_expr.obj
                );
            }
        };
        // Fetch (and clone) the symbol, then drop the borrow immediately --
        // several match arms below need `&mut self` (e.g. via call_extern),
        // which would otherwise conflict with a borrow held for the whole
        // function body.
        let sy = self.current_scope.borrow().get_symbol(id);
        if let Some(sy) = sy {
            match sy {
                Symbol::Module { name: _, symbols } => {
                    let prop = match &member_expr.prop {
                        ast::MemberProp::Ident(ident) => ident.sym.to_string(),
                        _ => {
                            todo!(
                                "visit_member_expr not implemented for this type of member property {:?}",
                                member_expr.prop
                            );
                        }
                    };
                    let sym = symbols.clone().borrow().get_symbol(prop).unwrap();
                    unsafe {
                        self.module
                            .get_named_function(CStr::from_ptr(sym.name().as_ptr() as *const i8))
                            .map(|fn_value| fn_value.value())
                            .ok_or_else(|| "Function not found in the module".to_string())
                    }
                }
                Symbol::Variable { name, .. } => {
                    let prop = match &member_expr.prop {
                        ast::MemberProp::Ident(ident) => ident.sym.to_string(),
                        _ => return Err("unsupported member property".into()),
                    };

                    let alloca = self
                        .resolve_variable(&name)
                        .ok_or_else(|| "variable not found".to_string())?;
                    let tagged = self.builder.load(self.module.type_f64(), alloca);

                    if prop == "__proto__" {
                        let f64_ty = self.module.type_f64();
                        let result = self.call_extern(
                            c"gc_object_get_proto",
                            f64_ty,
                            &mut [f64_ty.value_ref()],
                            &mut [tagged.value_ref()],
                        );

                        return Ok(result);
                    }

                    let Some(obj_scope) = self.object_scopes.get(&name) else {
                        return Err("variable is not an object with tracked symbols".into());
                    };

                    if obj_scope.borrow().get_symbol(prop.clone()).is_none() {
                        return Err("object property not found in symbol table".into());
                    }

                    // Declare: gc_object_get(f64, i8*) -> f64  -- matches the actual Rust signature.
                    let f64_ty = self.module.type_f64();
                    let i8_ptr_type = self.module.type_ptr(self.module.type_i8());
                    let key_c = CString::new(prop).unwrap();
                    let key_ptr = self.builder.global_string_ptr(key_c.as_c_str());

                    // Pass the TAGGED value here -- gc_object_get expects a JSValue f64.
                    let result = self.call_extern(
                        c"gc_object_get",
                        f64_ty,
                        &mut [f64_ty.value_ref(), i8_ptr_type.value_ref()],
                        &mut [tagged.value_ref(), key_ptr.value_ref()],
                    );

                    Ok(result)
                }
                _ => {
                    panic!("Symbol is not a module");
                }
            }
        } else {
            panic!("Symbol not found in the current scope");
        }
    }

    fn visit_ident(&mut self, _ident: &'ast ast::Ident) -> CodegenResult<Value<'llvm>> {
        Ok(self.module.type_f64().const_f64(0.0))
    }

    fn visit_expr(&mut self, expr: &'ast ast::Expr) -> CodegenResult<Value<'llvm>> {
        match expr {
            ast::Expr::Bin(expr) => match expr.op {
                ast::BinaryOp::LogicalAnd | ast::BinaryOp::LogicalOr => {
                    let left = self.visit_expr(&expr.left)?;
                    let left_bb = self.builder.get_insert_block();
                    let condition = self.condition_to(left);

                    let current_fn = self.enclosing_llvm_function();
                    let rhs_bb = self.module.append_basic_block(current_fn, c"logical.rhs");
                    let merge_bb = self.module.append_basic_block(current_fn, c"logical.merge");

                    match expr.op {
                        ast::BinaryOp::LogicalAnd => {
                            self.builder.cond_br(condition, rhs_bb, merge_bb);
                        }
                        ast::BinaryOp::LogicalOr => {
                            self.builder.cond_br(condition, merge_bb, rhs_bb);
                        }
                        _ => unreachable!(),
                    }

                    self.builder.pos_at_end(rhs_bb);
                    let right = self.visit_expr(&expr.right)?;
                    let right_bb = self.builder.get_insert_block();
                    self.builder.br(merge_bb);

                    self.builder.pos_at_end(merge_bb);
                    Ok(self.builder.phi(
                        self.module.type_f64(),
                        &[(left, left_bb), (right, right_bb)],
                    ))
                }
                _ => {
                    let left = self.visit_expr(&expr.left)?;
                    let right = self.visit_expr(&expr.right)?;
                    match expr.op {
                        ast::BinaryOp::Add => {
                            let value = self.builder.fadd(left, right);
                            Ok(value)
                        }
                        ast::BinaryOp::Sub => {
                            let value = self.builder.fsub(left, right);
                            Ok(value)
                        }
                        ast::BinaryOp::Div => {
                            let value = self.builder.fdiv(left, right);
                            Ok(value)
                        }
                        ast::BinaryOp::EqEqEq => {
                            let f64_ty = self.module.type_f64();
                            let result = self.call_extern(
                                c"gc_strict_equals",
                                f64_ty,
                                &mut [f64_ty.value_ref(), f64_ty.value_ref()],
                                &mut [left.value_ref(), right.value_ref()],
                            );
                            Ok(result)
                        }
                        ast::BinaryOp::NotEqEq => {
                            let f64_ty = self.module.type_f64();
                            let result = self.call_extern(
                                c"gc_strict_not_equals",
                                f64_ty,
                                &mut [f64_ty.value_ref(), f64_ty.value_ref()],
                                &mut [left.value_ref(), right.value_ref()],
                            );
                            Ok(result)
                        }
                        _ => {
                            todo!(
                                "visit_expr not implemented for this binary operation {:?}",
                                expr.op
                            );
                        }
                    }
                }
            },
            ast::Expr::Lit(value) => match value {
                ast::Lit::Num(num) => Ok(self.module.type_f64().const_f64(num.value)),
                ast::Lit::Null(_) => Ok(self
                    .module
                    .type_f64()
                    // NanBoxed value defined in the runtime
                    .const_f64(f64::from_bits(0x7FF9_0000_0000_0000))),
                ast::Lit::Bool(val) => {
                    // NanBoxed value defined in the runtime
                    let bool_tag = if val.value {
                        JS_TRUE_BITS
                    } else {
                        0x7FFB_0000_0000_0000
                    };
                    Ok(self.module.type_f64().const_f64(f64::from_bits(bool_tag)))
                }
                _ => {
                    todo!(
                        "visit_expr not implemented for this literal type {:?}",
                        value
                    );
                }
            },
            ast::Expr::Unary(unary_expr) => match unary_expr.op {
                ast::UnaryOp::Minus => {
                    if let ast::Expr::Lit(ast::Lit::Num(num)) = unary_expr.arg.as_ref() {
                        Ok(self.module.type_f64().const_f64(-num.value))
                    } else {
                        todo!("Unary minus on non-literal")
                    }
                }
                ast::UnaryOp::Plus => {
                    if let ast::Expr::Lit(ast::Lit::Num(num)) = unary_expr.arg.as_ref() {
                        Ok(self.module.type_f64().const_f64(num.value.abs()))
                    } else {
                        todo!("Unary plus on non-literal")
                    }
                }
                ast::UnaryOp::Bang => {
                    let arg = self.visit_expr(&unary_expr.arg)?;
                    let f64_ty = self.module.type_f64();
                    let result = self.call_extern(
                        c"gc_logical_not",
                        f64_ty,
                        &mut [f64_ty.value_ref()],
                        &mut [arg.value_ref()],
                    );
                    Ok(result)
                }
                _ => todo!("Unary operator not implemented yet"),
            },
            ast::Expr::Ident(ident) => {
                let current_scope = self.current_scope.borrow();
                if let Some(symbol) = current_scope.get_symbol(ident.sym.to_string()) {
                    match symbol {
                        Symbol::Variable { .. } => {
                            let alloca = self
                                .resolve_variable(ident.sym.as_str())
                                .expect("variable not found");
                            Ok(self.builder.load(self.module.type_f64(), alloca))
                        }
                        _ => {
                            panic!("Only variables are supported as arguments to console.log")
                        }
                    }
                } else {
                    // Variable is not declared in the current scope.
                    if let Some(wrapping_fn) = self.current_function {
                        Ok(wrapping_fn.get_param(0).expect("Failed to get param"))
                    } else {
                        panic!("No current function to get parameter from");
                    }
                }
            }
            ast::Expr::Call(call_expr) => self.visit_call_expr(call_expr),
            ast::Expr::Object(obj) => self.visit_object_lit(obj),
            ast::Expr::Member(member_expr) => self.visit_member_expr(member_expr),
            ast::Expr::Assign(assign_expr) => self.visit_assign_expr(assign_expr),
            _ => {
                todo!(
                    "visit_expr not implemented for this type of expression {:?}",
                    expr
                );
            }
        }
    }

    fn visit_call_expr(&mut self, call_expr: &'ast ast::CallExpr) -> CodegenResult<Value<'llvm>> {
        if let ast::Callee::Expr(callee_expr) = &call_expr.callee
            && let ast::Expr::Member(member) = callee_expr.as_ref()
            && let ast::Expr::Ident(obj_ident) = member.obj.as_ref()
        {
            let object_name = obj_ident.sym.to_string();
            let is_runtime_object = matches!(
                self.current_scope.borrow().get_symbol(object_name.clone()),
                Some(Symbol::Variable { .. })
            );

            if is_runtime_object {
                return self.visit_indirect_call_expr(call_expr, member, &object_name);
            }
        }

        let mut args: Vec<*mut llvm_sys::LLVMValue> = call_expr
            .args
            .iter()
            .map(|arg| {
                self.visit_expr(arg.expr.as_ref())
                    .expect("Failed to visit_expr")
                    .value_ref()
            })
            .collect();

        let fn_name = match &call_expr.callee {
            ast::Callee::Expr(expr) => match expr.as_ref() {
                ast::Expr::Ident(ident) => CString::new(ident.sym.as_str())
                    .expect("Failed to convert identifier to CString"),
                ast::Expr::Member(member) => {
                    let id = match (*member.obj).clone() {
                        ast::Expr::Ident(ident) => ident.sym.to_string(),
                        _ => panic!("Unsupported member object"),
                    };
                    let prop = match &member.prop {
                        ast::MemberProp::Ident(ident) => ident.sym.to_string(),
                        _ => panic!("Unsupported member property"),
                    };
                    let scope = self.current_scope.borrow();
                    let symbols = match scope.get_symbol(id).expect("Module not found in scope") {
                        Symbol::Module { symbols, .. } => symbols.clone(),
                        _ => panic!("Symbol is not a module"),
                    };
                    let sym = symbols
                        .borrow()
                        .get_symbol(prop)
                        .expect("Function not found in module");
                    CString::new(sym.name()).expect("Failed to convert name to CString")
                }
                _ => {
                    todo!("only expressions are supported for function calls");
                }
            },
            _ => {
                todo!("only identifier are supported for function calls");
            }
        };

        let function = self
            .module
            .get_named_function(fn_name.as_c_str())
            .unwrap_or_else(|| {
                panic!(
                    "Function {} not found in the module",
                    fn_name.to_string_lossy()
                )
            });

        let fn_type = function.get_function_type();

        let fn_ret_type = fn_type.get_ret_type();

        let fn_name = if fn_ret_type.is_void() {
            CString::new("").expect("Failed to convert to CString")
        } else {
            fn_name
        };

        let call_result = self
            .builder
            .fn_call(fn_name.as_c_str(), fn_type, function, &mut args);

        Ok(call_result)
    }

    fn visit_indirect_call_expr(
        &mut self,
        call_expr: &'ast ast::CallExpr,
        member: &'ast ast::MemberExpr,
        object_name: &str,
    ) -> CodegenResult<Value<'llvm>> {
        let property_name = match &member.prop {
            ast::MemberProp::Ident(ident) => ident.sym.to_string(),
            _ => return Err("unsupported member property in call".into()),
        };

        let object_alloca = self
            .resolve_variable(object_name)
            .ok_or_else(|| "variable not found".to_string())?;
        let tagged_object = self.builder.load(self.module.type_f64(), object_alloca);

        let f64_ty = self.module.type_f64();
        let i8_ptr_type = self.module.type_ptr(self.module.type_i8());
        let key_c = CString::new(property_name).unwrap();
        let key_ptr = self.builder.global_string_ptr(key_c.as_c_str());

        let callee = self.call_extern(
            c"gc_object_get",
            f64_ty,
            &mut [f64_ty.value_ref(), i8_ptr_type.value_ref()],
            &mut [tagged_object.value_ref(), key_ptr.value_ref()],
        );

        let fn_ptr = self.call_extern(
            c"gc_object_get_fn_ptr",
            i8_ptr_type,
            &mut [f64_ty.value_ref()],
            &mut [callee.value_ref()],
        );

        let argc = call_expr.args.len();
        let argv = self.builder.array_alloca(
            f64_ty,
            self.module.type_i32().const_i32(argc as u64),
            c"argv",
        );

        for (index, arg) in call_expr.args.iter().enumerate() {
            let arg_value = self.visit_expr(arg.expr.as_ref())?;
            let slot_ptr =
                self.builder
                    .gep(f64_ty, argv, self.module.type_i32().const_i32(index as u64));
            self.builder.store(slot_ptr, arg_value);
        }

        let fn_type = self.callable_fn_type();
        let call_result = self.builder.indirect_call(
            c"call",
            fn_type,
            fn_ptr,
            &mut [
                self.module.type_i32().const_i32(argc as u64).value_ref(),
                argv.value_ref(),
            ],
        );

        Ok(call_result)
    }

    fn visit_object_lit(&mut self, obj: &'ast ast::ObjectLit) -> CodegenResult<Value<'llvm>> {
        let parent_scope = self.enter_scope();
        let i8_ptr_type = self.module.type_ptr(self.module.type_i8());
        let f64_ty = self.module.type_f64();

        let default_proto = self.call_extern(c"gc_global_object_proto", f64_ty, &mut [], &mut []);

        // 1) Ask runtime to allocate an object with the given proto.
        // declare: gc_alloc_object(f64 proto) -> f64 (already NaN-boxed --
        // matches the actual Rust ABI, no manual re-tagging needed here).
        let boxed = self.call_extern(
            c"gc_alloc_object",
            f64_ty,
            &mut [f64_ty.value_ref()],
            &mut [default_proto.value_ref()],
        );

        // 2) For each property, evaluate value and store via runtime helper
        // declare: gc_object_set(f64 obj, i8* key, f64 value) -> f64
        for prop in &obj.props {
            let ast::PropOrSpread::Prop(prop) = prop else {
                return Err("object spread is not supported yet".into());
            };

            let ast::Prop::KeyValue(kv) = prop.as_ref() else {
                return Err("only key/value object properties are supported".into());
            };

            let key_string = match &kv.key {
                ast::PropName::Ident(id) => id.sym.to_string(),
                ast::PropName::Str(s) => s.value.to_string_lossy().to_string(),
                _ => return Err("unsupported object key type".into()),
            };

            self.current_scope
                .borrow_mut()
                .add_symbol(key_string.clone(), Symbol::ObjectKey { symbols: None });

            let value = if let ast::Expr::Fn(fn_expr) = kv.value.as_ref() {
                self.visit_fn_expr(fn_expr, &key_string)?
            } else {
                self.visit_expr(&kv.value)?
            };

            // materialize key c-string in IR (global string helper if you have one)
            let key_c = CString::new(key_string).unwrap();
            let key_ptr = self.builder.global_string_ptr(key_c.as_c_str());

            self.call_extern(
                c"gc_object_set",
                f64_ty,
                &mut [
                    f64_ty.value_ref(),
                    i8_ptr_type.value_ref(),
                    f64_ty.value_ref(),
                ],
                &mut [boxed.value_ref(), key_ptr.value_ref(), value.value_ref()],
            );
        }

        // Hand this object's field-scope off to whichever caller binds it to
        // a name (e.g. visit_var_declarator). Note: if this object literal is
        // itself nested inside another (as a property value), this gets
        // overwritten once the outer visit_object_lit finishes -- nested
        // object field tracking isn't wired up yet.
        self.last_object_scope = Some(self.current_scope.clone());

        self.exit_scope(parent_scope);

        Ok(boxed)
    }

    fn visit_assign_expr(
        &mut self,
        assign_expr: &'ast ast::AssignExpr,
    ) -> CodegenResult<Value<'llvm>> {
        if assign_expr.op != ast::AssignOp::Assign {
            todo!(
                "visit_assign_expr not implemented for this assignment operator {:?}",
                assign_expr.op
            );
        }

        let ast::AssignTarget::Simple(ast::SimpleAssignTarget::Member(member_expr)) =
            &assign_expr.left
        else {
            todo!(
                "visit_assign_expr not implemented for this assignment target {:?}",
                assign_expr.left
            );
        };

        let object_name = match (*member_expr.obj).clone() {
            ast::Expr::Ident(ident) => ident.sym.to_string(),
            _ => {
                todo!(
                    "visit_assign_expr not implemented for this type of expression {:?}",
                    member_expr.obj
                );
            }
        };

        let property_name = match &member_expr.prop {
            ast::MemberProp::Ident(ident) => ident.sym.to_string(),
            _ => return Err("unsupported member property in assignment".into()),
        };

        let symbol = self.current_scope.borrow().get_symbol(object_name.clone());
        let Some(Symbol::Variable {
            name: object_name, ..
        }) = symbol
        else {
            return Err("assignment target is not a variable".into());
        };

        let object_alloca = self
            .resolve_variable(&object_name)
            .ok_or_else(|| "variable not found".to_string())?;
        let tagged_object = self.builder.load(self.module.type_f64(), object_alloca);

        let assigned_value = if let ast::Expr::Fn(fn_expr) = assign_expr.right.as_ref() {
            let fn_name = format!("{object_name}_{property_name}");
            self.visit_fn_expr(fn_expr, &fn_name)?
        } else {
            self.visit_expr(&assign_expr.right)?
        };

        let f64_ty = self.module.type_f64();
        let i8_ptr_type = self.module.type_ptr(self.module.type_i8());
        let key_c = CString::new(property_name.clone()).unwrap();
        let key_ptr = self.builder.global_string_ptr(key_c.as_c_str());

        self.call_extern(
            c"gc_object_set",
            f64_ty,
            &mut [
                f64_ty.value_ref(),
                i8_ptr_type.value_ref(),
                f64_ty.value_ref(),
            ],
            &mut [
                tagged_object.value_ref(),
                key_ptr.value_ref(),
                assigned_value.value_ref(),
            ],
        );

        if let Some(object_scope) = self.object_scopes.get(&object_name)
            && object_scope
                .borrow()
                .get_symbol(property_name.clone())
                .is_none()
        {
            object_scope
                .borrow_mut()
                .add_symbol(property_name, Symbol::ObjectKey { symbols: None });
        }

        Ok(assigned_value)
    }
}
