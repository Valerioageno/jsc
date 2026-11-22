use std::ops::Index;

use jsc_ir::{FuncId, Function, Global, GlobalId, Local, LocalId, Ty};

use crate::ir_codegen::module_codegen::ModuleCodegen;
use crate::type_::Type;

impl<'llvm> ModuleCodegen<'llvm> {
    pub(crate) fn get_fn_by_id(&self, id: &FuncId) -> &Function {
        self.ir_module().functions().index(*id)
    }

    pub(crate) fn get_global_by_id(&self, id: &GlobalId) -> &Global {
        self.ir_module().globals().index(*id)
    }

    pub(crate) fn get_local_by_id(&self, id: &LocalId) -> &Local {
        self.ir_module().locals().index(*id)
    }

    pub(crate) fn convert_type_into_llvm_type(&self, ty: &Ty) -> Type<'llvm> {
        match ty {
            // Objects in LLVM are NanBoxed f64 pointers
            jsc_ir::Ty::JsValue => self.llvm_module().type_f64(),
            jsc_ir::Ty::Void => self.llvm_module().type_void(),
            jsc_ir::Ty::Ptr => self.llvm_module().type_ptr(self.llvm_module().type_i8()),
            jsc_ir::Ty::Bool => self.llvm_module().type_i1(),
        }
    }
}
