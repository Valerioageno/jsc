use std::fmt;

use jsc_ast::swc::ast::{FnDecl, Function as SwcFunction};

use crate::{BlockId, LocalId, Module, ModuleDisplay, Ty};

/// The Function IR node.
///
/// Note: A declared function means that the related binary is available at link time
#[derive(Clone, Debug)]
pub struct Function {
    name: String,
    declare: bool,
    return_type: Ty,
    parameters: Vec<LocalId>,
    blocks: Vec<BlockId>,
}

impl Function {
    pub fn new(name: impl Into<String>, declare: bool, return_type: Ty) -> Self {
        Self {
            name: name.into(),
            declare,
            return_type,
            parameters: Vec::new(),
            blocks: Vec::new(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn declare(&self) -> bool {
        self.declare
    }

    pub fn return_type(&self) -> Ty {
        self.return_type
    }

    pub fn parameters(&self) -> &[LocalId] {
        &self.parameters
    }

    pub fn blocks(&self) -> &[BlockId] {
        &self.blocks
    }

    pub(crate) fn register_block(&mut self, id: BlockId) {
        self.blocks.push(id);
    }
    pub fn add_parameter(&mut self, param: LocalId) {
        self.parameters.push(param);
    }

    pub fn display<'a>(&'a self, module: &'a Module) -> ModuleDisplay<'a, Self> {
        ModuleDisplay::new(self, module)
    }
}

impl fmt::Display for ModuleDisplay<'_, Function> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let function = self.item();

        let parameters = function
            .parameters()
            .iter()
            .map(|id| {
                let param = &self.module().locals()[*id];
                format!("{}: {}", param.name(), param.ty())
            })
            .collect::<Vec<_>>()
            .join(", ");

        if function.declare() {
            return write!(
                f,
                "declare function {}({parameters}): {}",
                function.name(),
                function.return_type()
            );
        }

        write!(
            f,
            "define function {}({parameters}): {}",
            function.name(),
            function.return_type()
        )?;

        for block_id in function.blocks() {
            write!(
                f,
                "\n{}",
                self.module().block(*block_id).display(self.module())
            )?;
        }
        Ok(())
    }
}

impl From<(&str, &SwcFunction, bool)> for Function {
    fn from((name, function, declare): (&str, &SwcFunction, bool)) -> Self {
        Function::new(name, declare, Ty::from(&function.return_type))
    }
}

impl From<(&str, &FnDecl)> for Function {
    fn from((name, decl): (&str, &FnDecl)) -> Self {
        Function::from((name, &*decl.function, decl.declare))
    }
}
