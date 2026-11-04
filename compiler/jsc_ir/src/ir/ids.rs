use la_arena::Idx;

use crate::{BasicBlock, Function, Global, Local};

pub type BlockId = Idx<BasicBlock>;
pub type FuncId = Idx<Function>;
pub type GlobalId = Idx<Global>;
pub type LocalId = Idx<Local>;
