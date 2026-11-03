use std::ops::Index;

use jsc_ir::{FuncId, Function, Global, GlobalId};

use crate::ir_codegen::module_codegen::ModuleCodegen;

impl ModuleCodegen<'_> {
    pub(crate) fn get_fn_by_id(&self, id: &FuncId) -> &Function {
        self.ir_module().functions().index(*id)
    }

    pub(crate) fn get_global_by_id(&self, id: &GlobalId) -> &Global {
        self.ir_module().globals().index(*id)
    }
}
