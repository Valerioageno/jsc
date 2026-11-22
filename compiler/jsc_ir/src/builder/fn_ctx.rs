use jsc_symbol_table::SymbolId;
use std::collections::HashMap;

use crate::{BlockId, FuncId, LocalId};

/// Function context used for collecting function related
/// information during lowering.
pub struct FnCtx {
    id: FuncId,
    /// Current block references as current cursor
    current_block: BlockId,
    next_tmp: usize,
    locals: HashMap<SymbolId, LocalId>,
}

impl FnCtx {
    pub fn new(id: FuncId, block_id: BlockId) -> Self {
        Self {
            id,
            current_block: block_id,
            next_tmp: 0,
            locals: HashMap::new(),
        }
    }

    pub fn id(&self) -> FuncId {
        self.id
    }

    pub fn set_current_block(&mut self, block: BlockId) {
        self.current_block = block
    }

    pub fn current_block(&self) -> BlockId {
        self.current_block
    }

    pub fn get_next_tmp(&mut self) -> String {
        let res = format!("tmp{}", self.next_tmp);
        self.next_tmp += 1;
        res
    }

    pub fn register_local(&mut self, sym: SymbolId, local: LocalId) {
        self.locals.insert(sym, local);
    }

    pub fn local(&self, sym: SymbolId) -> Option<LocalId> {
        self.locals.get(&sym).copied()
    }
}
