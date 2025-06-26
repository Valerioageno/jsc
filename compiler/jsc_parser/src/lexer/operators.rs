use crate::error::Result;
use crate::lexer::Lexer;
use crate::token::{Token, TokenType, TokenValue};

impl Lexer<'_> {
    /// Read a dot token (. or ... or numeric with leading dot)
    pub(crate) fn read_dot(&mut self) -> Result<Token> {
        self.cursor.advance(); // Skip the initial '.'

        // Check for spread operator '...'
        if self.cursor.peek() == Some(b'.') && self.cursor.peek_at(1) == Some(b'.') {
            self.cursor.advance_n(2);
            return Ok(Token::new(
                TokenType::DotDotDot,
                self.span(),
                self.had_line_break.into(),
                TokenValue::None,
            ));
        }

        // Check for numeric literal with leading dot (e.g. .123)
        if let Some(b'0'..=b'9') = self.cursor.peek() {
            // Backtrack to include the dot in the number
            self.cursor.reset_to(self.start_pos); // Reset cursor to start position
            return self.read_number();
        }

        // Just a single dot
        Ok(Token::new(
            TokenType::Dot,
            self.span(),
            self.had_line_break.into(),
            TokenValue::None,
        ))
    }

    pub(crate) fn read_equals(&mut self) -> Result<Token> {
        self.cursor.advance(); // Skip the initial '='

        match self.cursor.peek() {
            // Arrow function '=>'
            Some(b'>') => {
                self.cursor.advance();
                Ok(Token::new(
                    TokenType::Arrow,
                    self.span(),
                    self.had_line_break.into(),
                    TokenValue::None,
                ))
            }

            // Equality operator '=='
            Some(b'=') => {
                self.cursor.advance();

                // Check for strict equality '==='
                if self.cursor.peek() == Some(b'=') {
                    self.cursor.advance();
                    return Ok(Token::new(
                        TokenType::EqEqEq,
                        self.span(),
                        self.had_line_break.into(),
                        TokenValue::None,
                    ));
                }

                // Just non-strict equality
                Ok(Token::new(
                    TokenType::EqEq,
                    self.span(),
                    self.had_line_break.into(),
                    TokenValue::None,
                ))
            }

            // Just a single equals
            _ => Ok(Token::new(
                TokenType::Eq,
                self.span(),
                self.had_line_break.into(),
                TokenValue::None,
            )),
        }
    }
    /// Read a plus token (+ or ++ or +=)
    pub(crate) fn read_plus(&mut self) -> Result<Token> {
        self.cursor.advance(); // Skip the initial '+'

        match self.cursor.peek() {
            // Increment operator '++'
            Some(b'+') => {
                self.cursor.advance();
                Ok(Token::new(
                    TokenType::PlusPlus,
                    self.span(),
                    self.had_line_break.into(),
                    TokenValue::None,
                ))
            }

            // Addition assignment '+='
            Some(b'=') => {
                self.cursor.advance();
                Ok(Token::new(
                    TokenType::PlusEq,
                    self.span(),
                    self.had_line_break.into(),
                    TokenValue::None,
                ))
            }

            // Just a single plus
            _ => Ok(Token::new(
                TokenType::Plus,
                self.span(),
                self.had_line_break.into(),
                TokenValue::None,
            )),
        }
    }
    pub(crate) fn read_minus(&mut self) -> Result<Token> {
        todo!("Implement read_minus function")
    }
    pub(crate) fn read_slash(&mut self, _had_line_break: bool) -> Result<Token> {
        todo!("Implement read_slash function")
    }

    pub(crate) fn read_less_than(&mut self) -> Result<Token> {
        todo!("Implement read_less_than function")
    }

    pub(crate) fn read_greater_than(&mut self) -> Result<Token> {
        todo!("Implement read_greater_than function")
    }
    pub(crate) fn read_exclamation_mark(&mut self) -> Result<Token> {
        todo!("Implement read_exclamation_mark function")
    }
    pub(crate) fn read_question_mark(&mut self) -> Result<Token> {
        todo!("Implement read_question_mark function")
    }
    pub(crate) fn read_asterisk(&mut self) -> Result<Token> {
        todo!("Implement read_asterisk function")
    }
    pub(crate) fn read_percent(&mut self) -> Result<Token> {
        todo!("Implement read_percent function")
    }
    pub(crate) fn read_pipe(&mut self) -> Result<Token> {
        todo!("Implement read_pipe function")
    }
    pub(crate) fn read_ampersand(&mut self) -> Result<Token> {
        todo!("Implement read_ampersand function")
    }
    pub(crate) fn read_caret(&mut self) -> Result<Token> {
        todo!("Implement read_caret function")
    }
}
