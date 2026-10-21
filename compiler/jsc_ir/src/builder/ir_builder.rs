use jsc_ast::Program;
use jsc_ast::swc::visit::Visit;
use jsc_symbol_table::SymbolTable;

use crate::{Function, Global, Ir};

pub struct IrBuilder<'a> {
    ast: &'a Program,
    pub(crate) symbol_table: &'a SymbolTable,
    ir: Ir,
}

impl<'a> IrBuilder<'a> {
    pub fn new(ast: &'a Program, symbol_table: &'a SymbolTable) -> Self {
        Self {
            ast,
            symbol_table,
            ir: Ir::default(),
        }
    }

    pub fn build(&mut self) -> Ir {
        for (_, module) in &self.ast.modules {
            self.visit_module(module);
        }

        self.ir.clone()
    }

    pub(crate) fn append_function(&mut self, function: Function) {
        self.ir.append_function(function);
    }

    pub(crate) fn append_global(&mut self, global: Global) {
        self.ir.append_global(global);
    }
}
