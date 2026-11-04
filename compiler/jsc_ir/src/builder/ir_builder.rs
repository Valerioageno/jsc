use std::collections::HashMap;

use jsc_ast::Program;
use jsc_ast::swc::ast::{ModuleItem, Stmt};
use jsc_ast::swc::visit::Visit;
use jsc_symbol_table::{SymbolId, SymbolTable};

use crate::{
    BlockId, FuncId, Function, Global, GlobalId, Instruction, Ir, Local, LocalId, Terminator, Ty,
};

fn node_is_declaration(item: &ModuleItem) -> bool {
    matches!(item, ModuleItem::Stmt(Stmt::Decl(_)))
}

#[derive(Clone, Copy)]
struct Cursor {
    function: FuncId,
    block: BlockId,
}

/// IR Builder for JS AST.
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
    pub(crate) locals: HashMap<SymbolId, LocalId>,
    ir: Ir,
    cursor: Option<Cursor>,
}

impl<'a> IrBuilder<'a> {
    pub fn new(ast: &'a Program, symbol_table: &'a SymbolTable) -> Self {
        Self {
            ast,
            symbol_table,
            functions: HashMap::new(),
            globals: HashMap::new(),
            locals: HashMap::new(),
            ir: Ir::default(),
            cursor: None,
        }
    }

    pub fn build(&mut self) -> Ir {
        // Declarations are lowered before the top level statements, so `main`
        // is created after every function and global it can reference
        for (_, module) in &self.ast.modules {
            for item in module.body.iter().filter(|item| node_is_declaration(item)) {
                self.visit_module_item(item);
            }
        }

        let main = self.create_function(Function::new("main", false, Ty::Void));
        let entry = self.create_block(main, "entry");
        self.position_at_end(main, entry);

        for (_, module) in &self.ast.modules {
            for item in module.body.iter().filter(|item| !node_is_declaration(item)) {
                self.visit_module_item(item);
            }
        }

        self.terminate(Terminator::ReturnVoid);

        self.ir.clone()
    }

    pub(crate) fn create_local(&mut self, name: String, ty: Ty) -> LocalId {
        let function = self.positioned_cursor().function;
        self.ir
            .current_module_mut()
            .add_local(Local::new(function, name, ty))
    }

    pub(crate) fn create_function(&mut self, function: Function) -> FuncId {
        self.ir.current_module_mut().add_function(function)
    }

    pub(crate) fn create_global(&mut self, global: Global) -> GlobalId {
        self.ir.current_module_mut().add_global(global)
    }

    pub(crate) fn create_block(&mut self, function: FuncId, name: impl Into<String>) -> BlockId {
        self.ir
            .current_module_mut()
            .function_mut(function)
            .add_block(name)
    }

    pub(crate) fn position_at_end(&mut self, function: FuncId, block: BlockId) {
        self.cursor = Some(Cursor { function, block });
    }

    pub(crate) fn append_instruction(&mut self, instruction: Instruction) {
        let cursor = self.positioned_cursor();

        self.ir
            .current_module_mut()
            .function_mut(cursor.function)
            .push_instruction(cursor.block, instruction);
    }

    pub(crate) fn terminate(&mut self, terminator: Terminator) {
        let cursor = self.positioned_cursor();

        self.ir
            .current_module_mut()
            .function_mut(cursor.function)
            .set_block_terminator(cursor.block, terminator);
    }

    fn positioned_cursor(&self) -> Cursor {
        self.cursor
            .expect("the cursor must be positioned at a block before emitting")
    }
}
