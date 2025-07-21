use crate::error::{Error, ErrorKind, Result};
use crate::lexer::Lexer;
use crate::parser::module_graph::ModuleGraph;
use crate::parser::symbol_table::{SymbolTable, SymbolTableRef};
use crate::token::{Token, TokenType};

use jsc_ast::{Module, Stmt};
use jsc_common::Span;

/// High-performance parser for ECMAScript/TypeScript
///
/// This parser processes tokens from the lexer to build an AST.
pub struct Parser<'a> {
    pub lexer: Lexer<'a>,
    /// Golabl sybol table
    pub symbol_table: SymbolTableRef,
    /// Current accessed symbol table
    pub current_scope: SymbolTableRef,
    /// Graph of modules to resolve imports and exports
    pub module_graph: ModuleGraph,
}

impl<'a> Parser<'a> {
    /// Create a new parser instance
    pub fn new(source: &'a str) -> Self {
        let global_symbol_table = SymbolTable::new_global();

        let symbol_table = SymbolTable::new(Some(global_symbol_table.clone()));

        Self {
            lexer: Lexer::new(source),
            symbol_table: symbol_table.clone(),
            current_scope: symbol_table.clone(),
            module_graph: Default::default(),
        }
    }

    /// Parse the whole program and return the AST
    pub fn parse_module(&mut self) -> Result<Module> {
        let span_start = self.current_span().lo;
        let body = self.parse_module_items()?;
        let span = Span::new(span_start, self.current_span().hi);

        Ok(Module::new(span, body))
    }

    /// Expect a specific token type and advance to the next token
    pub fn expect(&mut self, token_type: TokenType) -> Result<()> {
        if self.is(token_type) {
            self.lexer.next_token()?;
            Ok(())
        } else {
            let span = self.current_span();
            Err(Error {
                kind: ErrorKind::UnexpectedToken {
                    expected: Some(token_type.as_str()),
                    got: self.current_token_type().as_str().to_string(),
                },
                span,
            })
        }
    }

    /// Get the current token
    pub fn current(&self) -> &Token {
        &self.lexer.current
    }

    /// Get the current token span
    pub fn current_span(&self) -> Span {
        self.lexer.current.span
    }

    /// Parse module items until end of input
    fn parse_module_items(&mut self) -> Result<Vec<Stmt>> {
        let mut items = Vec::new();

        while !self.is(TokenType::EOF) {
            let stmt = self.parse_stmt()?;
            items.push(stmt);
        }

        Ok(items)
    }
    /// Get the current token type
    pub fn current_token_type(&self) -> TokenType {
        self.current_token().token_type
    }

    /// Check if the current token is of the specified type
    pub fn is(&self, token_type: TokenType) -> bool {
        self.current_token_type() == token_type
    }

    /// Get current token
    pub fn current_token(&self) -> &Token {
        &self.lexer.current
    }
}
