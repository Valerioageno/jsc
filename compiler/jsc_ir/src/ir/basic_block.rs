use std::fmt;

use crate::{Instruction, Module, ModuleDisplay, Terminator};

#[derive(Clone, Debug, PartialEq)]
pub struct BasicBlock {
    name: String,
    instructions: Vec<Instruction>,
    terminator: Option<Terminator>,
}

impl BasicBlock {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            instructions: Vec::new(),
            terminator: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn instructions(&self) -> &[Instruction] {
        &self.instructions
    }

    pub fn terminator(&self) -> Option<Terminator> {
        self.terminator.clone()
    }

    pub fn push_instruction(&mut self, instruction: Instruction) {
        self.instructions.push(instruction);
    }

    pub fn set_terminator(&mut self, terminator: Terminator) {
        self.terminator = Some(terminator);
    }

    pub fn display<'a>(&'a self, module: &'a Module) -> ModuleDisplay<'a, Self> {
        ModuleDisplay::new(self, module)
    }
}

impl fmt::Display for ModuleDisplay<'_, BasicBlock> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let block = self.item();

        writeln!(f, "  block {}:", block.name())?;
        for instruction in block.instructions() {
            writeln!(f, "    {}", instruction.display(self.module()))?;
        }
        match block.terminator() {
            Some(terminator) => write!(f, "    {}", terminator.display(self.module())),
            None => write!(f, "    <unterminated>"),
        }
    }
}
