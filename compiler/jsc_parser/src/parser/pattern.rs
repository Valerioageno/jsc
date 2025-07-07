use super::symbol_table::{Symbol, SymbolKind, ValueType};
use super::{Parser, utils};
use crate::error::{Error, ErrorKind, Result};
use crate::token::TokenType;
use jsc_ast::{AssignPat, Pat};

use jsc_common::{Span, Spanned};

impl Parser<'_> {
    /// Parse a pattern (destructuring pattern or binding identifier)
    pub fn parse_pat(&mut self) -> Result<Pat> {
        // Check if the pattern starts with a destructuring pattern
        match self.current_token_type() {
            TokenType::LBracket => self.parse_array_pat(),
            TokenType::LBrace => self.parse_object_pat(),
            TokenType::Ident => {
                // Parse a binding identifier
                let span = self.current_span();
                let ident = utils::token_value_to_binding_ident(self.current(), span);
                self.lexer.next_token()?; // Consume identifier

                // Check for assignment pattern
                if self.is(TokenType::Eq) {
                    self.lexer.next_token()?; // Consume '='
                    let right = self.parse_expr()?;
                    let ident_span = ident.span();
                    let right_span = right.span();
                    let span = Span::new(ident_span.lo, right_span.hi);

                    if self
                        .symbol_table
                        .borrow_mut()
                        .add_symbol(
                            ident.id.sym.clone(),
                            Symbol::new(SymbolKind::Variable {
                                v_type: ValueType::Unknown,
                                is_read_only: true,
                            }),
                        )
                        .is_err()
                    {
                        return Err(Error::new(
                            ErrorKind::DuplicateDeclaration {
                                message: format!(
                                    "{} is already declared in the same scope",
                                    ident.id.sym
                                ),
                            },
                            span,
                        ));
                    };

                    Ok(Pat::Assign(AssignPat {
                        span,
                        left: Box::new(Pat::Ident(ident)),
                        right,
                    }))
                } else {
                    Ok(Pat::Ident(ident))
                }
            }
            _ => {
                // Unexpected token
                let span = self.current_span();
                Err(Error {
                    kind: ErrorKind::UnexpectedToken {
                        expected: Some("pattern"),
                        got: self.current_token_type().as_str().to_string(),
                    },
                    span,
                })
            }
        }
    }
    /// Parse an array pattern
    fn parse_array_pat(&mut self) -> Result<Pat> {
        todo!("Implement array pattern parsing");
    }

    /// Parse an object pattern
    fn parse_object_pat(&mut self) -> Result<Pat> {
        todo!("Implement object pattern parsing");
    }
}
