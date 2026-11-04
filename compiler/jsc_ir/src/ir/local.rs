use crate::{FuncId, Ty};

#[derive(Clone, Debug, PartialEq)]
pub struct Local {
    function: FuncId,
    name: String,
    ty: Ty,
}

impl Local {
    pub fn new(function: FuncId, name: String, ty: Ty) -> Self {
        Self { function, name, ty }
    }

    pub fn function(&self) -> FuncId {
        self.function
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn ty(&self) -> &Ty {
        &self.ty
    }
}
