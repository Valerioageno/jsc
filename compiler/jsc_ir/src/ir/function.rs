use std::fmt;

use jsc_ast::swc::ast::FnDecl;
use la_arena::Arena;

use crate::{BasicBlock, BlockId, Instruction, Module, ModuleDisplay, Terminator, Ty};

/// The Function IR node.
///
/// Note: A declared function means that the related binary is available at link time
#[derive(Clone, Debug)]
pub struct Function {
    name: String,
    declare: bool,
    return_type: Ty,
    parameters: Vec<(String, Ty)>,
    blocks: Arena<BasicBlock>,
}

impl Function {
    pub fn new(name: impl Into<String>, declare: bool, return_type: Ty) -> Self {
        Self {
            name: name.into(),
            declare,
            return_type,
            parameters: Vec::new(),
            blocks: Arena::default(),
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

    pub fn parameters(&self) -> &[(String, Ty)] {
        &self.parameters
    }

    pub fn blocks(&self) -> &Arena<BasicBlock> {
        &self.blocks
    }

    pub fn add_parameter(&mut self, name: impl Into<String>, value_type: Ty) {
        self.parameters.push((name.into(), value_type));
    }

    pub fn add_block(&mut self, name: impl Into<String>) -> BlockId {
        self.blocks.alloc(BasicBlock::new(name))
    }

    pub fn push_instruction(&mut self, block: BlockId, instruction: Instruction) {
        self.blocks[block].push_instruction(instruction);
    }

    pub fn set_block_terminator(&mut self, block: BlockId, terminator: Terminator) {
        self.blocks[block].set_terminator(terminator);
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
            .map(|(name, value_type)| format!("{name}: {value_type}"))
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
        for (_, block) in function.blocks().iter() {
            write!(f, "\n{}", block.display(self.module()))?;
        }
        Ok(())
    }
}

impl From<(&str, &FnDecl)> for Function {
    fn from((name, decl): (&str, &FnDecl)) -> Self {
        let mut function = Function::new(name, decl.declare, Ty::from(&decl.function.return_type));

        for param in &decl.function.params {
            match param.pat.as_ident() {
                Some(ident) => {
                    function.add_parameter(ident.sym.to_string(), Ty::from(&ident.type_ann))
                }
                None => function.add_parameter("x", Ty::Void),
            }
        }

        function
    }
}
