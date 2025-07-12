use jsc_atoms::Atom;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub type SymbolTableRef = Rc<RefCell<SymbolTable>>;

/// SymbolTable holding the symbols of a specific scope.
/// Every scope holds its own SymbolTable.
/// Every SymbolTable points to the parent scope's SymbolTable.
pub struct SymbolTable {
    symbols: HashMap<Atom, Symbol>,

    parent: Option<SymbolTableRef>,
}

pub enum SymbolTableErr {
    SymbolAlreadyExisting,
}

impl SymbolTable {
    /// Create a new empty SymbolTable
    pub fn new(parent: Option<SymbolTableRef>) -> SymbolTableRef {
        Rc::new(RefCell::new(Self {
            symbols: HashMap::new(),
            parent,
        }))
    }

    /// Create a new global SymbolTable including all the prelude
    /// modules available as language built-ins (console, Math, etc)
    pub fn new_global() -> SymbolTableRef {
        let prelude = SymbolTable::new(None);

        let console_table = SymbolTable::new(Some(prelude.clone()));

        // console.log function
        _ = console_table.borrow_mut().add_symbol(
            "log".into(),
            Symbol::new(SymbolKind::Function {
                params: vec![ParamKind::Variadic("args".to_string(), ValueType::Unknown)],
                return_type: ValueType::Void,
                table: None,
            }),
        );

        _ = prelude.borrow_mut().add_symbol(
            Atom::new("console"),
            Symbol::new(SymbolKind::Module {
                table: SymbolTable::new(Some(console_table.clone())),
            }),
        );

        prelude
    }

    /// Adds a new Symbol to the current SymbolTable
    ///
    /// Returns a SyntaxError if the symbol already exist in the
    /// same scope
    pub fn add_symbol(&mut self, atom: Atom, symbol: Symbol) -> Result<(), SymbolTableErr> {
        // Symbol defined in the upper scopes are allowed
        if self.symbols.insert(atom.clone(), symbol).is_some() {
            return Err(SymbolTableErr::SymbolAlreadyExisting);
        }

        Ok(())
    }

    /// Traverse the SymbolTable until it finds the searched Symbol
    /// in the current on in the upper scopes
    pub fn get_symbol(&self, atom: &Atom) -> Option<Symbol> {
        if let Some(symbol) = self.symbols.get(atom) {
            Some(symbol.clone())
        } else if let Some(ref parent) = self.parent {
            parent.borrow().get_symbol(atom)
        } else {
            None
        }
    }
}

#[derive(Clone)]
pub enum ValueType {
    String,
    Number,
    Boolean,
    Unknown,
    Void,
}

#[derive(Clone)]
pub enum ParamKind {
    Normal(String, ValueType),
    Variadic(String, ValueType),
}

#[derive(Clone)]
pub enum SymbolKind {
    /// Readonly set of methods or values
    Module { table: SymbolTableRef },
    /// Readonly value
    Variable {
        v_type: ValueType,
        is_read_only: bool,
    },
    /// Function declaration
    Function {
        params: Vec<ParamKind>,
        return_type: ValueType,
        table: Option<SymbolTableRef>,
    },
}

#[derive(Clone)]
pub struct Symbol {
    kind: SymbolKind,
}

impl Symbol {
    pub fn new(kind: SymbolKind) -> Self {
        Self { kind }
    }

    pub fn get_table(&self) -> Option<SymbolTableRef> {
        match &self.kind {
            SymbolKind::Module { table } => Some(table.clone()),
            _ => None,
        }
    }
}
