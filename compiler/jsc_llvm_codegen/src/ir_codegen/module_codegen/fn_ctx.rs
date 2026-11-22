use jsc_ir::{BlockId, LocalId};
use la_arena::ArenaMap;

use crate::basic_block::BasicBlock;
use crate::value::Value;

/// Map a (local) Value<'llvm> to a temporary variable
/// or to an alloc/store variable
pub enum LocalValue<'llvm> {
    /// Generates a temporary variable
    Ssa(Value<'llvm>),
    /// Allocates an LLVM pointer
    _Slot(Value<'llvm>),
}

/// Holds function context to be shared during function codegen
#[derive(Default)]
pub(crate) struct FnCtx<'llvm> {
    /// The local variable within the function
    locals: ArenaMap<LocalId, LocalValue<'llvm>>,
    /// IR block -> LLVM block, filled before any code is emitted
    blocks: ArenaMap<BlockId, BasicBlock<'llvm>>,
}

impl<'llvm> FnCtx<'llvm> {
    pub fn new() -> Self {
        Self {
            locals: ArenaMap::new(),
            blocks: ArenaMap::new(),
        }
    }

    pub fn push_local(&mut self, id: LocalId, value: LocalValue<'llvm>) {
        self.locals.insert(id, value);
    }

    pub fn get_local(&self, id: LocalId) -> Option<&LocalValue<'llvm>> {
        self.locals.get(id)
    }

    pub fn push_block(&mut self, id: BlockId, block: BasicBlock<'llvm>) {
        self.blocks.insert(id, block);
    }

    pub fn get_block(&self, id: BlockId) -> Option<BasicBlock<'llvm>> {
        self.blocks.get(id).copied()
    }
}
