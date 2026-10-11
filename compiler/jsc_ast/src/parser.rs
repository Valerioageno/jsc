use std::path::PathBuf;
use swc_common::SourceFile;
use swc_common::sync::Lrc;
use swc_common::{SourceMap, errors::Handler};
use swc_ecma_ast::Module;
use swc_ecma_parser::{Parser as SwcParser, StringInput, Syntax, lexer::Lexer};

#[derive(Debug)]
pub enum ParseError {
    FileLoad(std::io::Error),
    Syntax(swc_ecma_parser::error::Error),
}

pub struct Parser<'a> {
    source_map: Lrc<SourceMap>,
    handler: &'a Handler,
}

impl<'a> Parser<'a> {
    pub fn new(source_map: Lrc<SourceMap>, handler: &'a Handler) -> Self {
        Self {
            source_map,
            handler,
        }
    }

    fn parse_source_file(&self, file: &SourceFile, syntax: Syntax) -> Result<Module, ParseError> {
        let lexer = Lexer::new(syntax, Default::default(), StringInput::from(file), None);
        let mut parser = SwcParser::new_from(lexer);

        // Emit recoverable errors
        for e in parser.take_errors() {
            e.into_diagnostic(self.handler).emit();
        }

        parser.parse_module().map_err(|e| {
            // Emit unrecoverable errors
            e.clone().into_diagnostic(self.handler).emit();
            ParseError::Syntax(e)
        })
    }

    pub fn parse_module_with_source(&self, id: &str, source: &str) -> Result<Module, ParseError> {
        let file = self.source_map.new_source_file(
            swc_common::FileName::Custom(id.to_string()).into(),
            source.to_string(),
        );

        self.parse_source_file(&file, Syntax::Typescript(Default::default()))
    }

    pub fn parse_module(&self, id: &str) -> Result<Module, ParseError> {
        let file_path = PathBuf::from(id);
        let file = self
            .source_map
            .load_file(&file_path)
            .map_err(ParseError::FileLoad)?;

        let syntax = match file_path.extension() {
            Some(ext) if ext == "ts" => Syntax::Typescript(Default::default()),
            _ => Syntax::Es(Default::default()),
        };

        self.parse_source_file(&file, syntax)
    }
}
