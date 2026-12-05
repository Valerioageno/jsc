use jsc_ast::Program;
use jsc_ast::swc::common::Span;
use jsc_ast::swc::common::{SourceMap, errors::Handler, sync::Lrc};
use jsc_ast::swc::visit::Visit;
use jsc_symbol_table::{ScopeKind, SymbolId, SymbolKind, SymbolTable};

/// The StaticAnalyzer responsibilities are to validate the correctness of a JS source and to
/// build the SymbolTable
pub struct StaticAnalyzer<'a> {
    program: &'a Program,
    pub(crate) source_map: Lrc<SourceMap>,
    handler: &'a Handler,
    pub(crate) symbol_table: SymbolTable,
    /// The symbol owning each function being analyzed, innermost last
    pub(crate) function_owners: Vec<Option<SymbolId>>,
    has_error: bool,
}

pub struct StaticAnalysisArtifacts {
    pub symbol_table: SymbolTable,
}

#[derive(Debug)]
pub enum StaticAnalysisError {
    UnknownError,
}

impl<'a> StaticAnalyzer<'a> {
    pub fn new(program: &'a Program, source_map: Lrc<SourceMap>, handler: &'a Handler) -> Self {
        Self {
            program,
            source_map,
            handler,
            symbol_table: SymbolTable::new(),
            function_owners: Vec::new(),
            has_error: false,
        }
    }

    pub fn analyze(&mut self) -> Result<StaticAnalysisArtifacts, StaticAnalysisError> {
        for (_, module) in &self.program.modules {
            self.visit_module(module);
        }

        if self.has_error {
            return Err(StaticAnalysisError::UnknownError);
        }

        for symbol in self.symbol_table.symbols_where(|sym| {
            !sym.is_referenced()
                && sym.kind() != SymbolKind::Namespace
                && self.symbol_table.scope(sym.scope()).kind() != ScopeKind::PreludeNamespace
        }) {
            self.warn(
                symbol.span(),
                &format!(
                    "{} \"{}\" is defined but never used",
                    symbol.kind(),
                    symbol.name()
                ),
            );
        }

        Ok(StaticAnalysisArtifacts {
            symbol_table: self.symbol_table.clone(),
        })
    }

    /// Emit an error on the console
    pub(crate) fn error(&mut self, span: Span, msg: &str) {
        self.has_error = true;
        self.handler.struct_span_err(span, msg).emit();
    }

    /// Emit a warning on the console
    pub(crate) fn warn(&self, span: Span, msg: &str) {
        self.handler.struct_span_warn(span, msg).emit();
    }
}
