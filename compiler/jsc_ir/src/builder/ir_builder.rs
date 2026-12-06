use std::collections::HashMap;

use jsc_ast::Program;
use jsc_ast::swc::ast::{Ident, MemberExpr, ModuleItem};
use jsc_ast::swc::visit::Visit;
use jsc_symbol_table::{Symbol, SymbolId, SymbolTable};

use super::fn_ctx::FnCtx;
use super::utils::is_pass_one;
use crate::{
    BlockId, FuncId, Function, Global, GlobalId, Instruction, Ir, Local, LocalId, Operand,
    PreludeFn, Terminator, Ty,
};

/// IR Builder for the JS AST.
///
/// The generated IR is deliberately closely matching the LLVM IR. This
/// in order to:
/// - Allow multiple future IRs before the LLVM IR codegen with a stable target IR
/// - Allow the LLVM IR to only focus on the codegen itself
pub struct IrBuilder<'a> {
    ast: &'a Program,
    pub(crate) symbol_table: &'a SymbolTable,
    pub(crate) functions: HashMap<SymbolId, FuncId>,
    pub(crate) globals: HashMap<SymbolId, GlobalId>,
    pub(crate) ir: Ir,
}

impl<'a> IrBuilder<'a> {
    pub fn new(ast: &'a Program, symbol_table: &'a SymbolTable) -> Self {
        Self {
            ast,
            symbol_table,
            functions: HashMap::new(),
            globals: HashMap::new(),
            ir: Ir::default(),
        }
    }

    /// Multi-pass build phase.
    ///
    /// Pass 1:
    ///    - declare functions
    ///    - setup main function
    ///    - constant global variables     
    ///
    /// Pass 2:
    ///    - init non-constant global variables
    ///    - fill functions with instructions and blocks
    pub fn build(&mut self) -> Ir {
        // Declarations are lowered before the top level statements, so `main`
        // is created after every function and global it can reference
        for (_, module) in &self.ast.modules {
            for item in module.body.iter().filter(|item| is_pass_one(item)) {
                self.visit_module_item(item);
            }
        }

        let main = self.create_function(Function::new("main", false, Ty::Void));
        let entry = self.create_block(main, "entry");

        let mut ctx = FnCtx::new(main, entry);

        for (_, module) in &self.ast.modules {
            for item in module.body.iter().filter(|item| !is_pass_one(item)) {
                if let ModuleItem::Stmt(stmt) = item {
                    self.lower_stmt(&mut ctx, stmt);
                }
            }
        }

        self.terminate(&ctx, Terminator::void());

        self.ir.clone()
    }

    pub(crate) fn append_instruction(&mut self, ctx: &FnCtx, ins: Instruction) {
        self.ir
            .current_module_mut()
            .push_instruction(ctx.current_block(), ins);
    }

    pub(crate) fn create_block(&mut self, function: FuncId, name: impl Into<String>) -> BlockId {
        self.ir.current_module_mut().add_block(function, name)
    }

    pub(crate) fn terminate(&mut self, ctx: &FnCtx, terminator: Terminator) {
        self.ir
            .current_module_mut()
            .set_block_terminator(ctx.current_block(), terminator);
    }

    pub(crate) fn create_local(&mut self, ctx: &FnCtx, name: String, ty: Ty) -> LocalId {
        self.ir
            .current_module_mut()
            .add_local(Local::new(ctx.id(), name, ty))
    }

    pub(crate) fn is_symbol_reference(&self, ident: &Ident) -> Option<Symbol> {
        self.symbol_table
            .symbol_for_ident(ident)
            .filter(|sym| sym.is_referenced())
    }

    pub(crate) fn create_function(&mut self, function: Function) -> FuncId {
        self.ir.current_module_mut().add_function(function)
    }

    pub(crate) fn create_global(&mut self, global: Global) -> GlobalId {
        self.ir.current_module_mut().add_global(global)
    }

    /// Emit a temporary variable within a function block
    pub(crate) fn create_tmp_local(&mut self, ctx: &mut FnCtx, ty: Ty) -> LocalId {
        let name = ctx.get_next_tmp();
        self.create_local(ctx, name, ty)
    }

    pub(crate) fn resolve_member_callee(&self, member: &MemberExpr) -> Option<SymbolId> {
        let root_ident = jsc_ast::utils::root_ident(member)?;
        let root = self.symbol_table.symbol_for_ident(root_ident)?.id();
        let mut path = Vec::new();
        jsc_ast::utils::collect_member_path(member, &mut path);
        self.symbol_table.resolve_member_path(root, &path[1..])
    }

    /// Emit a call to a prelude function.
    ///
    /// The function is built by the regular declaration pass: the static
    /// analyzer marks it as referenced, so it is expected to be in `functions`.
    /// Returns the destination local, which is `None` for `void` functions.
    pub(crate) fn call_prelude(
        &mut self,
        ctx: &mut FnCtx,
        function: PreludeFn,
        args: Vec<Operand>,
    ) -> Option<LocalId> {
        let callee = self
            .symbol_table
            .prelude_symbol(function.name())
            .and_then(|symbol| self.functions.get(&symbol).copied())
            .unwrap_or_else(|| panic!("the prelude function `{}` is not built", function.name()));

        let return_type = self.ir.current_module_mut().functions()[callee].return_type();

        let destination = match return_type {
            Ty::Void => None,
            ty => Some(self.create_tmp_local(ctx, ty)),
        };

        self.append_instruction(
            ctx,
            Instruction::Call {
                callee,
                args,
                destination,
            },
        );
        destination
    }
}
