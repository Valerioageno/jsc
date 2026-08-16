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

    /// Dump the whole symbol table for debugging purposes.
    /// (includes also the children symbol tables)
    pub fn dump(&self, parent_name: &str) {
        println!("{:<30} {:<25} Name", "Parent Symbol", "Type");
        println!("{}", "-".repeat(70));

        let mut parent_type = "<None>";

        if let Some(parent) = self.parent()
            && let Some(s) = parent.borrow().get_symbol(parent_name.to_string())
        {
            parent_type = s.type_name();
        }

        for symbol in self.symbols.values() {
            println!(
                "{:<30} {:<25} {}",
                format!("{} ({})", parent_name, parent_type),
                symbol.type_name(),
                symbol.name()
            );
        }

        println!();

        let child_modules: Vec<_> = self
            .symbols
            .values()
            .filter_map(|symbol| {
                if let Symbol::Module { name, symbols } = symbol {
                    Some((name, symbols))
                } else {
                    None
                }
            })
            .collect();

        for (name, symbols) in child_modules {
            symbols.borrow().dump(name);
        }
    }
}

impl std::fmt::Debug for SymbolTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (name, symbol) in &self.symbols {
            writeln!(f, "{} - {}", symbol.type_name(), name)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub enum Symbol {
    Variable {
        /// The name needs to be stored since every
        /// symbol gets renamed in order to avoid name clashes.
        name: String,
        /// In case the variable is an object it holds its own symbols
        symbols: Option<SymbolTableRef>,
    },
    ObjectKey {
        /// In case the key is an object it holds its own symbols
        symbols: Option<SymbolTableRef>,
    },
    /// The implicit `__proto__` link every object literal is given.
    Proto,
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
    pub fn type_name(&self) -> &'static str {
        match self {
            Symbol::Variable { .. } => "Variable",
            Symbol::Module { .. } => "Module",
            Symbol::Function { .. } => "Function",
            Symbol::ObjectKey { .. } => "ObjectKey",
            Symbol::Proto => "Proto",
        }
    }
    /// Get the name of the symbol.
    pub fn name(&self) -> &str {
        match self {
            Symbol::Variable { name, .. } => name,
            Symbol::Module { name, .. } => name,
            Symbol::Function { name } => name,
            Symbol::ObjectKey { .. } => "object key",
            Symbol::Proto => "__proto__",
        }
    }
}
