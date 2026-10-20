use super::{Ir, Module};

pub trait VisitIr {
    fn visit_ir(&self, ir: &Ir);
    fn visit_modules(&self, modules: &[Module]);
    fn visit_module(&self, modules: &Module);
}
