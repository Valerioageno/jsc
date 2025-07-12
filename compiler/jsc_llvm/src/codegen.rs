use crate::builder::{self, Builder};
use crate::memory_buffer::MemoryBuffer;
use crate::module::Module;
use crate::target_machine::TargetMachine;
use crate::value::Value;
use llvm_sys::core::LLVMFunctionType;
use llvm_sys::target_machine::{LLVMCodeGenFileType, LLVMTargetMachineEmitToMemoryBuffer};

use jsc_ast::{AstVisitor, Callee, Expr, Ident, Lit, MemberProp, Program, Stmt};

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

    pub fn compile_ast(&self, program: &Program) {
        _ = program.visit(self).expect("Failed to compile AST");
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

impl<'ast, 'llvm> AstVisitor<'ast, CodegenResult<Value<'llvm>>> for CodeGen<'llvm> {
    fn visit_program(&self, program: &'ast Program) -> CodegenResult<Value<'llvm>> {
        let main_fn_ret_type = self.module.type_i32();
        let fn_type = self.module.create_fn_types(main_fn_ret_type, &mut []);
        // In order to keep the program simple as a script the whole program is a basic block.
        let main_block = self.module.add_fn_definition(fn_type, c"main");
        self.builder.pos_at_end(main_block);

        // Program accepts only one statement for now.
        let value = self.visit_stmt(&program.body[0]);

        self.builder.ret(self.module.type_i32().const_i32(0));

        value
    }

    fn visit_stmt(&self, stmt: &'ast Stmt) -> CodegenResult<Value<'llvm>> {
        match stmt {
            Stmt::Expr(expr) => self.visit_expr(expr.expr.as_ref()),
            Stmt::Decl(decl) => self.visit_decl(decl),
        }
    }

    fn visit_decl(&self, decl: &'ast jsc_ast::Decl) -> CodegenResult<Value<'llvm>> {
        match decl {
            jsc_ast::Decl::Var(var_decl) => self.visit_pat(&var_decl.decls[0].name),
        }
    }

    fn visit_pat(&self, pat: &'ast jsc_ast::Pat) -> CodegenResult<Value<'llvm>> {
        match pat {
            jsc_ast::Pat::Ident(binding_ident) => self.visit_ident(&binding_ident.id),
            jsc_ast::Pat::Assign(assign) => {
                //let left = self.visit_pat(&assign.left)?;
                let right = self.visit_expr(&assign.right)?;
                let value = self.builder.store(self.module.type_f64(), right);
                Ok(value)
            }
        }
    }

    fn visit_ident(&self, _ident: &'ast Ident) -> CodegenResult<Value<'llvm>> {
        todo!("visit_ident not implemented yet")
    }

    fn visit_expr(&self, expr: &'ast jsc_ast::Expr) -> CodegenResult<Value<'llvm>> {
        match expr {
            jsc_ast::Expr::Bin(expr) => {
                let left = self.visit_expr(&expr.left)?;
                let right = self.visit_expr(&expr.right)?;
                match expr.op {
                    jsc_ast::BinaryOp::Add => {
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
            jsc_ast::Expr::Lit(value) => match value {
                jsc_ast::Lit::Num(num) => Ok(self.module.type_f64().const_f64(num.value)),
            },
            jsc_ast::Expr::Call(call_expr) => {
                if let Callee::Expr(expr) = &call_expr.callee {
                    if let Expr::Member(ref member_expr) = **expr {
                        if let Expr::Ident(ref id) = *member_expr.obj
                            && let MemberProp::Ident(ref prop) = member_expr.prop
                        {
                            if id.sym == "console".into() && prop.sym == "log".into() {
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
                                    Expr::Lit(val) => {
                                        if let Lit::Num(int) = val {
                                            int.value as u64
                                        } else {
                                            10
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
