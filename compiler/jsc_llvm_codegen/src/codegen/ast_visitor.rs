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
        let fn_type = self.module.create_fn_types(main_fn_ret_type, &mut []);
        let main_block = self.module.add_fn_definition(fn_type, c"main");
        self.builder.pos_at_end(main_block);

        // Add static variable to hold the heap context.
        let heap = self.module.create_named_struct(c"JscContext");
        let heap_ptr_type = self.module.type_ptr(heap);
        let global_var = self.module.add_global(heap_ptr_type, c"jsc_heap");
        unsafe {
            self.module
                .set_global_initializer(global_var, &heap_ptr_type.const_null());
        }

        // Declare the external function to create a new heap context.
        self.module.add_fn_declaration(
            self.module.create_fn_types(
                self.module.type_ptr(heap),
                &mut [self.module.type_i32().value_ref()],
            ),
            c"__internal_jsc_context_new",
        );

        self.module.add_fn_declaration(
            self.module.create_fn_types(
                self.module.type_ptr(heap),
                &mut [
                    self.module.type_i32().value_ref(),
                    self.module.type_i32().value_ref(),
                ],
            ),
            c"__internal_jsc_string_new",
        );

        // Create a new heap and store it in the global variable.
        let initial_heap_size = self.module.type_i32().const_i32(1024 * 1024); // 1MB
        let jsc_context = self.builder.fn_call(
            c"__internal_jsc_context_new",
            self.module.create_fn_types(
                self.module.type_ptr(heap),
                &mut [self.module.type_i32().value_ref()],
            ),
            self.module
                .get_named_function(c"__internal_jsc_context_new")
                .expect("Function __internal_jsc_context_new not found in the module"),
            &mut [initial_heap_size.value_ref()],
        );
        self.builder.store(jsc_context, global_var);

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

    fn visit_module(&self, module: &'ast ast::Module) {
        for item in &module.body {
            self.visit_module_item(item);
        }
    }

    fn visit_module_item(&self, module_item: &'ast ast::ModuleItem) {
        match module_item {
            ast::ModuleItem::Stmt(stmt) => self.visit_stmt(stmt),
            ast::ModuleItem::ModuleDecl(_decl) => self.visit_module_decl(_decl),
        }
    }

    fn visit_module_decl(&self, decl: &'ast ast::ModuleDecl) {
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

    fn visit_stmts(&self, stmts: &'ast [ast::Stmt]) {
        for stmt in stmts {
            self.visit_stmt(stmt);
        }
    }

    fn visit_stmt(&self, stmt: &'ast ast::Stmt) {
        match stmt {
            ast::Stmt::Expr(expr) => {
                _ = self.visit_expr(expr.expr.as_ref());
            }
            ast::Stmt::Decl(decl) => self.visit_decl(decl),
            ast::Stmt::Block(block) => {
                self.visit_block_stmt(block);
            }
            _ => {
                todo!(
                    "visit_stmt not implemented for this type of statement {:?}",
                    stmt
                );
            }
        }
    }

    fn visit_block_stmt(&self, block: &'ast ast::BlockStmt) {
        self.visit_stmts(&block.stmts);
    }

    fn visit_decl(&self, decl: &'ast ast::Decl) {
        match decl {
            ast::Decl::Var(var_decl) => {
                _ = self.visit_pat(&var_decl.decls[0].name);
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

    fn visit_fn_decl(&self, fn_decl: &'ast ast::FnDecl) {
        if let Some(ret_type) = &fn_decl.function.return_type {
            let fn_name = CString::new(fn_decl.ident.sym.as_str()).unwrap();

            self.current_scope.borrow_mut().add_symbol(
                fn_decl.ident.sym.to_string(),
                Symbol::Function {
                    name: fn_name.to_string_lossy().to_string(),
                },
            );

            let ret_type = self.visit_ts_type_ann(ret_type).unwrap();

            // TODO: allow for dynamic arguments
            let arg_type = self.module.type_i32().value_ref();

            let fn_type = self.module.create_fn_types(ret_type, &mut [arg_type]);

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
                let fn_body = self.module.add_fn_definition(fn_type, fn_name.as_c_str());

                let prev_bb = self.builder.get_insert_block();
                self.builder.pos_at_end(fn_body);

                if let Some(body) = &fn_decl.function.body {
                    self.visit_block_stmt(body);
                    self.builder.ret(self.module.type_void().const_void());

                    self.builder.pos_at_end(prev_bb);
                }
            }

            return;
        }

        todo!("Not supported empty type");
    }

    fn visit_ts_type_ann(&self, return_type: &'ast ast::TsTypeAnn) -> CodegenResult<Type<'llvm>> {
        self.visit_ts_type(&return_type.type_ann)
    }

    fn visit_ts_type(&self, ts_type: &'ast ast::TsType) -> CodegenResult<Type<'llvm>> {
        match ts_type {
            ast::TsType::TsKeywordType(keywork_type) => self.visit_ts_keyword_type(keywork_type),
            _ => {
                todo!("visit_ts_type not implemented for this type {:?}", ts_type);
            }
        }
    }

    fn visit_ts_keyword_type(
        &self,
        keyword_type: &'ast ast::TsKeywordType,
    ) -> CodegenResult<Type<'llvm>> {
        match keyword_type.kind {
            ast::TsKeywordTypeKind::TsVoidKeyword => Ok(self.module.type_void()),
            _ => {
                todo!(
                    "visit_ts_keyword_type not implemented for this type {:?}",
                    keyword_type
                );
            }
        }
    }

    fn visit_pat(&self, pat: &'ast ast::Pat) -> CodegenResult<Value<'llvm>> {
        match pat {
            ast::Pat::Ident(binding_ident) => self.visit_ident(&binding_ident.id),
            ast::Pat::Assign(assign) => {
                //let left = self.visit_pat(&assign.left)?;
                let right = self.visit_expr(&assign.right)?;
                let value = self
                    .builder
                    .allocate_and_store(self.module.type_f64(), right);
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

    fn visit_member_expr(&self, member_expr: &'ast ast::MemberExpr) -> CodegenResult<Value<'llvm>> {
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

    fn visit_ident(&self, _ident: &'ast ast::Ident) -> CodegenResult<Value<'llvm>> {
        dbg!(&_ident);
        Ok(self.module.type_f64().const_f64(0.0))
    }

    fn visit_expr(&self, expr: &'ast ast::Expr) -> CodegenResult<Value<'llvm>> {
        match expr {
            ast::Expr::Bin(expr) => {
                let left = self.visit_expr(&expr.left)?;
                let right = self.visit_expr(&expr.right)?;
                match expr.op {
                    ast::BinaryOp::Add => {
                        let value = self.builder.fadd(left, right);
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
                _ => {
                    todo!(
                        "visit_expr not implemented for this literal type {:?}",
                        value
                    );
                }
            },
            ast::Expr::Call(call_expr) => self.visit_call_expr(call_expr),
            _ => {
                todo!(
                    "visit_expr not implemented for this type of expression {:?}",
                    expr
                );
            }
        }
    }

    fn visit_call_expr(&self, call_expr: &'ast ast::CallExpr) -> CodegenResult<Value<'llvm>> {
        let first_arg = call_expr
            .args
            .first()
            .expect("function should have at least one argument")
            .expr
            .as_ref();

        let first_arg: u64 = match first_arg {
            ast::Expr::Lit(val) => {
                if let ast::Lit::Num(int) = val {
                    int.value as u64
                } else {
                    todo!("console.log argument should be a number")
                }
            }
            _ => 5,
        };

        let arg = self.module.type_i32().const_i32(first_arg);

        let fn_name = match &call_expr.callee {
            ast::Callee::Expr(expr) => match expr.as_ref() {
                ast::Expr::Ident(ident) => CString::new(ident.sym.as_str())
                    .expect("Failed to convert identifier to CString"),
                ast::Expr::Member(member) => self.visit_member_expr(member)?.name().unwrap(),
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

        self.builder.fn_call(
            fn_name.as_c_str(),
            fn_type,
            function,
            &mut [arg.value_ref()],
        );

        Ok(function.value())
    }
}
