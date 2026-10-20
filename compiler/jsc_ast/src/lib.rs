mod ast;
pub mod parser;

pub use ast::program::Program;
pub use ast::visit;

pub mod swc {
    pub use swc_common as common;
    pub use swc_ecma_ast as ast;
    pub use swc_ecma_transforms_base as transform_base;
    pub use swc_ecma_visit as visit;
}
