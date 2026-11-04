use std::fmt;

use la_arena::Arena;

use crate::{FuncId, Function, Global, GlobalId, Local, LocalId};

/// Note: for now the whole program is a module
///
/// I'm thinking to use modules in the future to encapsulate the  
/// programs and all the rest of third party libraries (ie npm)
///
/// Module != JS Module
///
/// A Module can be a collection of Js Modules but in general is mean to allow in
/// the future to save compilation time of code that doesn't change.
///
/// ie. an npm module is a Module so the compilation can be saved for next compilations
#[derive(Clone, Debug)]
pub struct Module {
    name: String,
    globals: Arena<Global>,
    functions: Arena<Function>,
    locals: Arena<Local>,
}

impl Module {
    pub fn new(name: String) -> Self {
        Self {
            name,
            globals: Arena::default(),
            functions: Arena::default(),
            locals: Arena::default(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn globals(&self) -> &Arena<Global> {
        &self.globals
    }

    pub fn functions(&self) -> &Arena<Function> {
        &self.functions
    }

    pub fn locals(&self) -> &Arena<Local> {
        &self.locals
    }

    pub fn function_mut(&mut self, id: FuncId) -> &mut Function {
        &mut self.functions[id]
    }

    pub fn add_global(&mut self, global: Global) -> GlobalId {
        self.globals.alloc(global)
    }

    pub fn add_local(&mut self, local: Local) -> LocalId {
        self.locals.alloc(local)
    }

    pub fn add_function(&mut self, function: Function) -> FuncId {
        self.functions.alloc(function)
    }
}

impl fmt::Display for Module {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "module {}", self.name)?;

        if !self.globals.is_empty() {
            writeln!(f)?;
            for (_, global) in self.globals.iter() {
                write!(f, "\n{global}")?;
            }
        }

        for (_, function) in self.functions.iter() {
            write!(f, "\n\n{}", function.display(self))?;
        }

        Ok(())
    }
}
