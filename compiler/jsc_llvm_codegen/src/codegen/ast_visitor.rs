use crate::codegen::CodeGen;
use std::ffi::{CStr, CString};

use crate::type_::Type;
use crate::value::Value;
use jsc_ast::visit::AstVisitor;

use super::symbol_table::Symbol;

use jsc_ast::swc::ast;

type CodegenResult<T> = Result<T, String>;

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
        let main_block = self.module.add_fn_definition(fn_type, c"main").1;
        self.builder.pos_at_end(main_block);

        self.visit_modules(&program.modules);

        self.builder.pos_at_end(main_block);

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
            self.module.type_void().const_void()
        };

        self.builder.ret(ret_val);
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
            Symbol::Variable { name: name.clone() },
        );

        let value = if let Some(init) = &decls.init {
            self.visit_expr(init.as_ref()).unwrap()
        } else {
            self.module.type_f64().const_f64(0.0)
        };

        self.builder.allocate_and_store(
            self.module.type_f64(),
            value,
            CString::new(name).unwrap().as_c_str(),
        );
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
                    self.visit_block_stmt(body);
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

                self.current_scope
                    .borrow_mut()
                    .add_symbol(name.clone(), Symbol::Variable { name });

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
        let symbol_table = self.current_scope.borrow();

        let id = match (*member_expr.obj).clone() {
            ast::Expr::Ident(ident) => ident.sym.to_string(),
            _ => {
                todo!(
                    "visit_member_expr not implemented for this type of expression {:?}",
                    member_expr.obj
                );
            }
        };
        if let Some(sy) = symbol_table.get_symbol(id) {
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
            ast::Expr::Bin(expr) => {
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
                    _ => {
                        todo!(
                            "visit_expr not implemented for this binary operation {:?}",
                            expr.op
                        );
                    }
                }
            }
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
                        0x7FFA_0000_0000_0000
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
                _ => todo!("Unary operator not implemented yet"),
            },
            ast::Expr::Ident(ident) => {
                let current_scope = self.current_scope.borrow();
                if let Some(symbol) = current_scope.get_symbol(ident.sym.to_string()) {
                    match symbol {
                        Symbol::Variable { name: _ } => {
                            let current_bb = self.builder.get_insert_block();
                            Ok(self.builder.load(
                                self.module.type_f64(),
                                current_bb.find_value_by_name(ident.sym.as_str()).unwrap(),
                            ))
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
            _ => {
                todo!(
                    "visit_expr not implemented for this type of expression {:?}",
                    expr
                );
            }
        }
    }

    fn visit_call_expr(&mut self, call_expr: &'ast ast::CallExpr) -> CodegenResult<Value<'llvm>> {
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
}
