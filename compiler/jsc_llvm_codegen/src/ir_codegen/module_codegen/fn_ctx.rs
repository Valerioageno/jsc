use jsc_ir::LocalId;
use la_arena::ArenaMap;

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
}

impl<'llvm> FnCtx<'llvm> {
    pub fn new() -> Self {
        Self {
            locals: ArenaMap::new(),
        }
    }

    pub fn push_local(&mut self, id: LocalId, value: LocalValue<'llvm>) {
        self.locals.insert(id, value);
    }

    pub fn get_local(&self, id: LocalId) -> Option<&LocalValue<'llvm>> {
        self.locals.get(id)
    }
}
