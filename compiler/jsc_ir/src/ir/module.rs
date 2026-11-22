use std::fmt;

use la_arena::Arena;

use crate::{FuncId, Function, Global, GlobalId, Instruction, Local, LocalId, Terminator};

use super::{BasicBlock, BlockId};

/// Note: for now the whole program is a module
///
/// I'm thinking to use modules in the future to encapsulate the  
/// programs and all the rest of third party libraries (ie npm)
///
/// Module != JS Module
///
/// A Module can be a collection of Js Modules but in general is mean to allow in
/// the future to save compilation time of code that doesn't change.
///
/// ie. an npm module is a Module so the compilation can be saved for next compilations
#[derive(Clone, Debug)]
pub struct Module {
    name: String,
    globals: Arena<Global>,
    functions: Arena<Function>,
    locals: Arena<Local>,
    blocks: Arena<BasicBlock>,
}

impl Module {
    pub fn new(name: String) -> Self {
        Self {
            name,
            globals: Arena::default(),
            functions: Arena::default(),
            locals: Arena::default(),
            blocks: Arena::default(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn globals(&self) -> &Arena<Global> {
        &self.globals
    }

    pub fn functions(&self) -> &Arena<Function> {
        &self.functions
    }

    pub fn blocks(&self) -> &Arena<BasicBlock> {
        &self.blocks
    }

    pub fn block(&self, id: BlockId) -> &BasicBlock {
        &self.blocks[id]
    }

    pub fn block_mut(&mut self, id: BlockId) -> &mut BasicBlock {
        &mut self.blocks[id]
    }

    pub fn add_block(&mut self, func: FuncId, name: impl Into<String>) -> BlockId {
        let id = self.blocks.alloc(BasicBlock::new(name));
        self.functions[func].register_block(id);
        id
    }

    pub fn push_instruction(&mut self, block: BlockId, instruction: Instruction) {
        self.blocks[block].push_instruction(instruction);
    }

    pub fn set_block_terminator(&mut self, block: BlockId, terminator: Terminator) {
        self.blocks[block].set_terminator(terminator);
    }

    pub fn locals(&self) -> &Arena<Local> {
        &self.locals
    }

    pub fn function_mut(&mut self, id: FuncId) -> &mut Function {
        &mut self.functions[id]
    }

    pub fn add_global(&mut self, global: Global) -> GlobalId {
        self.globals.alloc(global)
    }

    pub fn add_local(&mut self, local: Local) -> LocalId {
        self.locals.alloc(local)
    }

    pub fn add_function(&mut self, function: Function) -> FuncId {
        self.functions.alloc(function)
    }
}

impl fmt::Display for Module {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "module {}", self.name)?;

        if !self.globals.is_empty() {
            writeln!(f)?;
            for (_, global) in self.globals.iter() {
                write!(f, "\n{global}")?;
            }
        }

        for (_, function) in self.functions.iter() {
            write!(f, "\n\n{}", function.display(self))?;
        }

        Ok(())
    }
}
