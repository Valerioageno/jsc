use std::ffi::CString;

use crate::builder::Builder;
use crate::memory_buffer::MemoryBuffer;
use crate::module::Module;
use crate::target_machine::TargetMachine;
use crate::type_::Type;
use crate::value::Value;
use jsc_ast::visit::AstVisitor;
use llvm_sys::target_machine::{LLVMCodeGenFileType, LLVMTargetMachineEmitToMemoryBuffer};

use jsc_ast::swc::ast;

type CodegenResult<T> = Result<T, String>;

pub struct CodeGen<'llvm> {
    module: &'llvm Module,
    builder: Builder<'llvm>,
}

impl<'llvm> CodeGen<'llvm> {
    pub fn new(module: &'llvm Module) -> Self {
        let builder = Builder::from(module);
        CodeGen { module, builder }
    }

    pub fn dump_module(&self) {
        self.module.dump();
    }

    pub fn print_module(&self) -> String {
        self.module.print()
    }

    pub fn compile_ast(&mut self, program: &jsc_ast::Program) {
        self.visit_program(program);
        self.dump_module();
    }

    /// Compile the current module to an object file and write it to the provided `buffer`.
    pub fn compile_to_obj(&self, buffer: &mut MemoryBuffer, target: TargetMachine) {
        unsafe {
            self.module.set_target(target.triple().clone());

            let mut err_msg = std::ptr::null_mut();

            let res = LLVMTargetMachineEmitToMemoryBuffer(
                target.value_ref(),
                self.module.value_ref(),
                LLVMCodeGenFileType::LLVMObjectFile,
                &mut err_msg,
                &mut *buffer.value_ref(),
            );
            if res != 0 {
                todo!("Error during compilation to object file");
            }

            println!(">>> Size of object file: {}", buffer.bytes().len());
        }
    }
}

impl<'ast, 'llvm> AstVisitor<'ast, CodegenResult<Value<'llvm>>, CodegenResult<Type<'llvm>>>
    for CodeGen<'llvm>
{
    fn visit_program(&self, program: &'ast jsc_ast::Program) {
        let main_fn_ret_type = self.module.type_i32();
        let fn_type = self.module.create_fn_types(main_fn_ret_type, &mut []);
        // In order to keep the program simple as a script the whole program is a basic block.
        let main_block = self.module.add_fn_definition(fn_type, c"main");
        self.builder.pos_at_end(main_block);

        self.visit_modules(&program.modules);

        self.builder.ret(self.module.type_i32().const_i32(0));
    }

    fn visit_modules(&self, modules: &'ast [ast::Module]) {
        for module in modules {
            self.visit_module(module);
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
            ast::ModuleItem::ModuleDecl(_decl) => {
                todo!("Module item declaration not implemented yet")
            }
        };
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
            _ => {
                todo!(
                    "visit_stmt not implemented for this type of statement {:?}",
                    stmt
                );
            }
        }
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

            let ret_type = self.visit_ts_type_ann(ret_type).unwrap();

            // TODO: allow for dynamic arguments
            let arg_type = self.module.type_i32().value_ref();

            let fn_type = self.module.create_fn_types(ret_type, &mut [arg_type]);

            self.module.add_fn_declaration(fn_type, fn_name.as_c_str());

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
                let value = self.builder.store(self.module.type_f64(), right);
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

    fn visit_ident(&self, _ident: &'ast ast::Ident) -> CodegenResult<Value<'llvm>> {
        todo!("visit_ident not implemented yet")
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
            // TODO: handle console log from function declaration
            ast::Expr::Call(call_expr) => {
                if let ast::Callee::Expr(expr) = &call_expr.callee {
                    if let ast::Expr::Member(ref member_expr) = **expr {
                        if let ast::Expr::Ident(ref id) = *member_expr.obj {
                            if let ast::MemberProp::Ident(ref prop) = member_expr.prop {
                                if id.sym == "console" && prop.sym == "log" {
                                    let ret_type = self.module.type_void();
                                    let arg_type = self.module.type_i32().value_ref();

                                    let fn_type =
                                        self.module.create_fn_types(ret_type, &mut [arg_type]);

                                    let console_log =
                                        self.module.add_fn_declaration(fn_type, c"console_log");

                                    let first_arg = call_expr
                                        .args
                                        .first()
                                        .expect("console_log should have at least one argument")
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
                                        _ => 10,
                                    };
                                    let arg = self.module.type_i32().const_i32(first_arg);

                                    self.builder.fn_call(
                                        c"console_log",
                                        fn_type,
                                        console_log,
                                        &mut [arg.value_ref()],
                                    );

                                    return Ok(console_log.value());
                                };
                            }
                        }
                    }
                    return Err("Only console.log expression are callable".to_string());
                };

                Err("Only console.log expression are callable".to_string())
            }
            _ => {
                todo!(
                    "visit_expr not implemented for this type of expression {:?}",
                    expr
                );
            }
        }
    }
}
