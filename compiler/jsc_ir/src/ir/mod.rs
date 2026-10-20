mod basic_block;
mod function;
mod global;
mod ids;
mod instruction;
mod module;
mod program;
mod terminator;
pub mod visit;

pub use basic_block::BasicBlock;
pub use function::Function;
pub use global::Global;
pub use ids::BasicBlockId;
pub use instruction::Instruction;
pub use module::Module;
pub use program::Ir;
pub use terminator::Terminator;
