use std::ops::Index;

use jsc_ir::{FuncId, Function, Global, GlobalId, Ty};

use crate::ir_codegen::module_codegen::ModuleCodegen;
use crate::type_::Type;

impl ModuleCodegen<'_> {
    pub(crate) fn get_fn_by_id(&self, id: &FuncId) -> &Function {
        self.ir_module().functions().index(*id)
    }

    pub(crate) fn get_global_by_id(&self, id: &GlobalId) -> &Global {
        self.ir_module().globals().index(*id)
    }

    pub(crate) fn convert_type_into_llvm_type(&self, ty: &Ty) -> Type<'_> {
        match ty {
            jsc_ir::Ty::F64 => self.llvm_module().type_f64(),
            jsc_ir::Ty::Void => self.llvm_module().type_void(),
        }
    }
}
