use crate::error::{Error, ErrorKind, Result};
use jsc_atoms::Atom;
use jsc_common::Span;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

type SymbolTableRef = Rc<RefCell<SymbolTable>>;

/// SymbolTable holding the symbols of a specific scope.
/// Every scope holds its own SymbolTable.
/// Every SymbolTable points to the parent scope's SymbolTable.
pub struct SymbolTable {
    symbols: HashMap<Atom, Symbol>,

    _parent: Option<SymbolTableRef>,
}

impl SymbolTable {
    /// Create a new empty SymbolTable
    pub fn new(parent: Option<SymbolTableRef>) -> Self {
        Self {
            symbols: HashMap::new(),
            _parent: parent,
        }
    }

    /// Adds a new Symbol to the current SymbolTable
    ///
    /// Returns a SyntaxError if the symbol already exist in the
    /// same scope
    pub fn add_symbol(&mut self, atom: Atom, symbol: Symbol, span: Span) -> Result<()> {
        if self.symbols.insert(atom.clone(), symbol).is_some() {
            return Err(Error::new(
                ErrorKind::DuplicateDeclaration {
                    message: format!("{atom} is already declared in the same scope"),
                },
                span,
            ));
        }

        Ok(())
    }

    /// Traverse the SymbolTable until it finds the searched Symbol
    /// in the current on in the upper scopes
    pub fn get_symbol(&self, _atom: Atom) -> Option<Symbol> {
        todo!("Return a symbol")
    }
}

pub enum ValueType {
    String,
    Number,
    Boolean,
    Unknown,
}

pub enum SymbolKind {
    /// Readonly set of methods or values
    Module,
    /// Readonly value
    Constant(ValueType),
    /// Function declaration
    Function,
}

pub struct Symbol {
    _kind: SymbolKind,
}

impl Symbol {
    pub fn new(kind: SymbolKind) -> Self {
        Self { _kind: kind }
    }
}
