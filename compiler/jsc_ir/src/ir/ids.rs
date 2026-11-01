use la_arena::Idx;

use crate::{BasicBlock, Function, Global};

pub type BlockId = Idx<BasicBlock>;
pub type FuncId = Idx<Function>;
pub type GlobalId = Idx<Global>;
