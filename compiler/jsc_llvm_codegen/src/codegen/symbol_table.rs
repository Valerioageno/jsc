use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub type SymbolTableRef = Rc<RefCell<SymbolTable>>;

/// SymbolTable to store meaningful symbols for the codegeneration phase.
#[derive(Clone)]
pub struct SymbolTable {
    symbols: HashMap<String, Symbol>,
    parent: Option<SymbolTableRef>,
}

impl SymbolTable {
    pub fn new(parent: Option<SymbolTableRef>) -> Self {
        SymbolTable {
            symbols: HashMap::new(),
            parent,
        }
    }

    pub fn parent(&self) -> Option<SymbolTableRef> {
        self.parent.clone()
    }

    pub fn add_symbol(&mut self, name: String, symbol: Symbol) {
        self.symbols.insert(name, symbol);
    }
    pub fn get_symbol(&self, name: String) -> Option<Symbol> {
        if let Some(symbol) = self.symbols.get(&name) {
            Some(symbol.clone())
        } else if let Some(ref parent) = self.parent {
            parent.borrow().get_symbol(name)
        } else {
            None
        }
    }
}

impl std::fmt::Debug for SymbolTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "SymbolTable {{ symbols: {:?}, parent: {:?} }}",
            self.symbols.keys(),
            self.parent
        )
    }
}

#[derive(Debug, Clone)]
pub enum Symbol {
    Variable {
        /// The name needs to be stored since every
        /// symbol gets renamed in order to avoid name clashes.
        name: String,
    },
    Function {
        /// The name needs to be stored since every
        /// symbol gets renamed in order to avoid name clashes.
        name: String,
    },
    Module {
        /// The name needs to be stored since every
        /// symbol gets renamed in order to avoid name clashes.
        name: String,
        symbols: SymbolTableRef,
    },
}

impl Symbol {
    /// Get the name of the symbol.
    pub fn name(&self) -> &str {
        match self {
            Symbol::Variable { name } => name,
            Symbol::Module { name, .. } => name,
            Symbol::Function { name } => name,
        }
    }
}
