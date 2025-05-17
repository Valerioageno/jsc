use crate::error::{Error, ErrorKind, Result};
use crate::lexer::Lexer;
use crate::token::{Token, TokenType, TokenValue};
use std::borrow::Cow;

use jsc_atoms::Atom;

impl<'a> Lexer<'a> {
    pub(crate) fn read_number(&mut self) -> Result<Token> {
        let start_pos = self.start_pos;
        let start_idx = start_pos.0;

        // Check for leading dot (e.g. .123)
        let starts_with_dot = self.cursor.peek() == Some(b'.');
        if starts_with_dot {
            self.cursor.advance();

            // Make sure it's followed by a digit
            if !matches!(self.cursor.peek(), Some(b'0'..=b'9')) {
                // Just a dot, not a number
                return Ok(Token::new(
                    TokenType::Dot,
                    self.span(),
                    bool::from(self.had_line_break),
                    TokenValue::None,
                ));
            }

            // Read digits after the dot
            self.cursor
                .advance_while(|ch| matches!(ch, b'0'..=b'9' | b'_'));

            // Read exponent if present
            if matches!(self.cursor.peek(), Some(b'e') | Some(b'E')) {
                self.cursor.advance();

                // Optional sign
                if matches!(self.cursor.peek(), Some(b'+') | Some(b'-')) {
                    self.cursor.advance();
                }

                // Must have at least one digit in exponent
                if !matches!(self.cursor.peek(), Some(b'0'..=b'9')) {
                    let span = self.span();
                    return Err(Error {
                        kind: ErrorKind::InvalidNumber {
                            reason: "invalid numeric separator",
                        },
                        span,
                    });
                }

                // Read exponent digits
                self.cursor
                    .advance_while(|ch| matches!(ch, b'0'..=b'9' | b'_'));
            }

            // Parse as decimal
            let value = self.parse_decimal_number(start_idx, true);

            // Create the token
            let raw_str = self.extract_number_str(start_idx);
            let span = self.span();
            return Ok(Token::new(
                TokenType::Num,
                span,
                bool::from(self.had_line_break),
                TokenValue::Num {
                    value,
                    raw: Atom::from(raw_str),
                },
            ));
        }

        // First check for a binary, octal, or hex literal
        let mut is_binary = false;
        let mut is_octal = false;
        let mut is_hex = false;

        if !starts_with_dot && self.cursor.peek() == Some(b'0') {
            self.cursor.advance();

            match self.cursor.peek() {
                // Binary literal: 0b or 0B
                Some(b'b') | Some(b'B') => {
                    self.cursor.advance();
                    is_binary = true;

                    // Must have at least one binary digit
                    if !matches!(self.cursor.peek(), Some(b'0'..=b'1')) {
                        let span = self.span();
                        return Err(Error {
                            kind: ErrorKind::InvalidNumber {
                                reason: "expected binary digit",
                            },
                            span,
                        });
                    }
                }
                // Octal literal: 0o or 0O
                Some(b'o') | Some(b'O') => {
                    self.cursor.advance();
                    is_octal = true;

                    // Must have at least one octal digit
                    if !matches!(self.cursor.peek(), Some(b'0'..=b'7')) {
                        let span = self.span();
                        return Err(Error {
                            kind: ErrorKind::InvalidNumber {
                                reason: "expected octal digit",
                            },
                            span,
                        });
                    }
                }
                // Hex literal: 0x or 0X
                Some(b'x') | Some(b'X') => {
                    self.cursor.advance();
                    is_hex = true;

                    // Must have at least one hex digit
                    if !matches!(
                        self.cursor.peek(),
                        Some(b'0'..=b'9') | Some(b'a'..=b'f') | Some(b'A'..=b'F')
                    ) {
                        let span = self.span();
                        return Err(Error {
                            kind: ErrorKind::InvalidNumber {
                                reason: "expected hex digit",
                            },
                            span,
                        });
                    }
                }
                // Decimal literal starting with 0
                _ => {}
            }
        }

        // Read the rest of the digits
        if is_binary {
            // Binary literals: 0b[01]+
            self.cursor
                .advance_while(|ch| matches!(ch, b'0'..=b'1' | b'_'));
        } else if is_octal {
            // Octal literals: 0o[0-7]+
            self.cursor
                .advance_while(|ch| matches!(ch, b'0'..=b'7' | b'_'));
        } else if is_hex {
            // Hex literals: 0x[0-9a-fA-F]+
            self.cursor
                .advance_while(|ch| matches!(ch, b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F' | b'_'));
        } else {
            // Decimal literals

            // Read integer part
            if !starts_with_dot {
                self.cursor
                    .advance_while(|ch| matches!(ch, b'0'..=b'9' | b'_'));
            }

            // Read fractional part if present
            if self.cursor.peek() == Some(b'.')
                && (starts_with_dot || !matches!(self.cursor.peek_at(1), Some(b'.')))
            {
                // Consume the dot
                self.cursor.advance();

                // Read decimal digits after the dot
                self.cursor
                    .advance_while(|ch| matches!(ch, b'0'..=b'9' | b'_'));
            }

            // Read exponent part if present
            if matches!(self.cursor.peek(), Some(b'e') | Some(b'E')) {
                self.cursor.advance();

                // Optional sign
                if matches!(self.cursor.peek(), Some(b'+') | Some(b'-')) {
                    self.cursor.advance();
                }

                // Must have at least one digit in exponent
                if !matches!(self.cursor.peek(), Some(b'0'..=b'9')) {
                    let span = self.span();
                    return Err(Error {
                        kind: ErrorKind::InvalidNumber {
                            reason: "invalid numeric separator",
                        },
                        span,
                    });
                }

                // Read exponent digits
                self.cursor
                    .advance_while(|ch| matches!(ch, b'0'..=b'9' | b'_'));
            }
        }

        // Check if this is a BigInt literal (ends with n)
        let is_bigint = self.cursor.peek() == Some(b'n');
        if is_bigint {
            todo!("BigInt literals are not supported yet");
        }

        // Parse the number directly for faster processing
        let value = if is_binary {
            todo!("Binary literals are not supported yet");
        } else if is_octal {
            todo!("Octal literals are not supported yet");
        } else if is_hex {
            todo!("Hex literals are not supported yet");
        } else {
            self.parse_decimal_number(start_idx, starts_with_dot)
        };

        // Extract the raw string representation
        let raw_str = self.extract_number_str(start_idx);

        // Create and return the token
        let span = self.span();
        Ok(Token::new(
            TokenType::Num,
            span,
            bool::from(self.had_line_break),
            TokenValue::Num {
                value,
                raw: Atom::from(raw_str),
            },
        ))
    }

    /// Parse a decimal number
    fn parse_decimal_number(&self, start_idx: u32, starts_with_dot: bool) -> f64 {
        // Extract the raw string representation
        let raw_str = self.extract_number_str(start_idx);

        // Special case for dot-prefixed numbers
        if starts_with_dot {
            // High-performance parsing for .123 format
            // Use a stack-allocated buffer to avoid heap allocation
            const STACK_BUF_SIZE: usize = 32;
            if raw_str.len() < STACK_BUF_SIZE - 1 {
                // Create a stack-allocated buffer with a leading '0'
                let mut buffer = [0u8; STACK_BUF_SIZE];
                buffer[0] = b'0';

                // Fast memcpy of the original bytes (including the dot)
                let src_bytes = raw_str.as_bytes();
                let src_len = src_bytes.len();

                // SAFETY: We've checked that src_len < STACK_BUF_SIZE - 1
                unsafe {
                    std::ptr::copy_nonoverlapping(
                        src_bytes.as_ptr(),
                        buffer.as_mut_ptr().add(1),
                        src_len,
                    );
                    // Parse from the buffer - avoid allocation
                    return std::str::from_utf8_unchecked(&buffer[0..src_len + 1])
                        .parse::<f64>()
                        .unwrap_or(f64::NAN);
                }
            } else {
                // Fall back to string with capacity for very long numbers (rare case)
                let mut with_leading_zero = String::with_capacity(raw_str.len() + 1);
                with_leading_zero.push('0');
                with_leading_zero.push_str(&raw_str);
                return with_leading_zero.parse::<f64>().unwrap_or(f64::NAN);
            }
        }

        // Standard case - use Rust's parser
        raw_str.parse::<f64>().unwrap_or(f64::NAN)
    }

    /// Extract the raw string representation of a number
    fn extract_number_str(&self, start_idx: u32) -> Cow<'a, str> {
        let end_idx = self.cursor.position();
        let num_slice = unsafe { self.cursor.slice_unchecked(start_idx, end_idx) };
        // Filter out the underscore separators
        if num_slice.contains(&b'_') {
            let mut result = String::with_capacity(num_slice.len());
            for &byte in num_slice {
                if byte != b'_' {
                    result.push(byte as char);
                }
            }
            Cow::Owned(result)
        } else {
            // Fast path: no underscores
            Cow::Borrowed(unsafe { std::str::from_utf8_unchecked(num_slice) })
        }
    }
}
