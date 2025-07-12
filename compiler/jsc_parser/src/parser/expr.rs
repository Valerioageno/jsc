use super::Parser;
use super::utils;
use crate::error::{Error, ErrorKind, Result};
use crate::token::TokenType;
use jsc_ast::ExprOrSpread;
use jsc_ast::{
    BinExpr, BinaryOp, CallExpr, Callee, Expr, Ident, Lit, MemberExpr, MemberProp, ParenExpr,
};
use jsc_common::{Span, Spanned};

impl Parser<'_> {
    /// Parse an expression
    pub fn parse_expr(&mut self) -> Result<Box<Expr>> {
        self.parse_expr_with_precedence(0)
    }

    /// Parse an expression with the given precedence
    fn parse_expr_with_precedence(&mut self, precedence: u8) -> Result<Box<Expr>> {
        // Parse the left-hand side of the expression
        let mut left = self.parse_primary_expr()?;

        // Continue parsing binary operators as long as they have higher precedence
        while let Some(op_precedence) = self.get_binary_op_precedence() {
            if op_precedence < precedence {
                break;
            }

            // Parse the operator and right-hand side
            left = self.parse_binary_expr(left, op_precedence)?;
        }

        Ok(left)
    }

    /// Get the precedence of the current token if it's a binary operator
    fn get_binary_op_precedence(&self) -> Option<u8> {
        let token_type = self.current_token_type();

        // Check if the current token is a binary operator
        if !utils::is_binary_operator(token_type) {
            return None;
        }

        // Return the precedence of the operator
        Some(match token_type {
            // Precedence 1: Comma
            // (Handled separately in parse_sequence_expr)

            // Precedence 2: Assignment operators
            TokenType::Eq
            | TokenType::PlusEq
            | TokenType::MinusEq
            | TokenType::MulEq
            | TokenType::DivEq
            | TokenType::ModEq
            | TokenType::ExpEq
            | TokenType::BitOrEq
            | TokenType::BitXorEq
            | TokenType::BitAndEq
            | TokenType::LogicalOrEq
            | TokenType::LogicalAndEq
            | TokenType::NullishEq => 2,

            // Precedence 3: Conditional (ternary) operator
            // (Handled separately in parse_conditional_expr)

            // Precedence 4: Logical OR
            TokenType::LogicalOr => 4,

            // Precedence 5: Logical AND
            TokenType::LogicalAnd => 5,

            // Precedence 6: Nullish coalescing
            TokenType::NullishCoalescing => 6,

            // Precedence 7: Bitwise OR
            TokenType::Pipe => 7,

            // Precedence 8: Bitwise XOR
            TokenType::Caret => 8,

            // Precedence 9: Bitwise AND
            TokenType::Ampersand => 9,

            // Precedence 10: Equality
            TokenType::EqEq | TokenType::NotEq | TokenType::EqEqEq | TokenType::NotEqEq => 10,

            // Precedence 11: Relational
            TokenType::Lt
            | TokenType::Gt
            | TokenType::LtEq
            | TokenType::GtEq
            | TokenType::In
            | TokenType::InstanceOf => 11,

            // Precedence 12: Shift
            TokenType::LShift | TokenType::RShift | TokenType::ZeroFillRShift => 12,

            // Precedence 13: Additive
            TokenType::Plus | TokenType::Minus => 13,

            // Precedence 14: Multiplicative
            TokenType::Asterisk | TokenType::Slash | TokenType::Percent => 14,

            // Precedence 15: Exponentiation
            TokenType::Exp => 15,

            // This should never happen if is_binary_operator is correct
            _ => 0,
        })
    }

    /// Parse a binary expression
    fn parse_binary_expr(&mut self, left: Box<Expr>, precedence: u8) -> Result<Box<Expr>> {
        let token_type = self.current_token_type();
        let op_span = self.current_span();

        // Convert token type to binary operator
        let op = match token_type {
            TokenType::EqEq => BinaryOp::EqEq,
            TokenType::NotEq => BinaryOp::NotEq,
            TokenType::EqEqEq => BinaryOp::EqEqEq,
            TokenType::NotEqEq => BinaryOp::NotEqEq,
            TokenType::Lt => BinaryOp::Lt,
            TokenType::LtEq => BinaryOp::LtEq,
            TokenType::Gt => BinaryOp::Gt,
            TokenType::GtEq => BinaryOp::GtEq,
            TokenType::LShift => BinaryOp::LShift,
            TokenType::RShift => BinaryOp::RShift,
            TokenType::ZeroFillRShift => BinaryOp::ZeroFillRShift,
            TokenType::Plus => BinaryOp::Add,
            TokenType::Minus => BinaryOp::Sub,
            TokenType::Asterisk => BinaryOp::Mul,
            TokenType::Slash => BinaryOp::Div,
            TokenType::Percent => BinaryOp::Mod,
            TokenType::Pipe => BinaryOp::BitOr,
            TokenType::Ampersand => BinaryOp::BitAnd,
            TokenType::Caret => BinaryOp::BitXor,
            TokenType::Exp => BinaryOp::Exp,
            TokenType::LogicalOr => BinaryOp::LogicalOr,
            TokenType::LogicalAnd => BinaryOp::LogicalAnd,
            TokenType::NullishCoalescing => BinaryOp::NullishCoalescing,
            TokenType::In => BinaryOp::In,
            TokenType::InstanceOf => BinaryOp::InstanceOf,
            _ => {
                // This should never happen if is_binary_operator is correct
                return Err(Error {
                    kind: ErrorKind::General {
                        message: format!("Unexpected token: {token_type}"),
                    },
                    span: op_span,
                });
            }
        };

        // Consume the operator token
        self.lexer.next_token()?;

        // Parse the right-hand side with higher precedence to ensure
        // right-associativity for exponentiation and correct associativity for
        // other operators
        let right_precedence = if token_type == TokenType::Exp {
            precedence // Right-associative
        } else {
            precedence + 1 // Left-associative
        };

        let right = self.parse_expr_with_precedence(right_precedence)?;

        // Create the binary expression
        let left_span = left.span();
        let right_span = right.span();
        let span = Span::new(left_span.lo, right_span.hi);
        Ok(Box::new(Expr::Bin(BinExpr {
            span,
            op,
            left,
            right,
        })))
    }

    /// Parse a primary expression
    fn parse_primary_expr(&mut self) -> Result<Box<Expr>> {
        let token_type = self.current_token_type();

        // Check if the token can start an expression
        if token_type.starts_expr() {
            match token_type {
                TokenType::This => self.parse_this_expr(),
                TokenType::Ident => self.parse_identifier_expr(),
                TokenType::Str => self.parse_string_literal(),
                TokenType::Num => self.parse_number_literal(),
                TokenType::BigInt => self.parse_bigint_literal(),
                TokenType::True | TokenType::False => self.parse_boolean_literal(),
                TokenType::Null => self.parse_null_literal(),
                TokenType::LParen => self.parse_paren_expr(),
                TokenType::LBracket => self.parse_array_expr(),
                TokenType::LBrace => self.parse_object_expr(),
                TokenType::Function => self.parse_function_expr(),
                TokenType::Class => self.parse_class_expr(),
                TokenType::New => self.parse_new_expr(),
                TokenType::Super => self.parse_super_expr(),
                TokenType::BackQuote => self.parse_template_literal(),
                TokenType::Bang
                | TokenType::Tilde
                | TokenType::Plus
                | TokenType::Minus
                | TokenType::TypeOf
                | TokenType::Void
                | TokenType::Delete => self.parse_unary_expr(),
                TokenType::PlusPlus | TokenType::MinusMinus => self.parse_update_expr(),
                TokenType::Await => {
                    todo!("Implement await expression parsing");
                }
                TokenType::Yield => {
                    todo!("Implement yield expression parsing");
                }
                _ => {
                    // This should never happen if starts_expr is correct
                    let span = self.current_span();
                    Err(Error {
                        kind: ErrorKind::General {
                            message: format!("Unexpected token: {token_type}"),
                        },
                        span,
                    })
                }
            }
        } else {
            // Unexpected token
            let span = self.current_span();
            Err(Error {
                kind: ErrorKind::UnexpectedToken {
                    expected: Some("expression"),
                    got: token_type.as_str().to_string(),
                },
                span,
            })
        }
    }
    /// Parse a unary expression
    fn parse_unary_expr(&mut self) -> Result<Box<Expr>> {
        todo!("Implement unary expression parsing");
    }
    /// Parse an update expression
    fn parse_update_expr(&mut self) -> Result<Box<Expr>> {
        todo!("Implement update expression parsing");
    }
    /// Parse a this expression
    fn parse_this_expr(&mut self) -> Result<Box<Expr>> {
        todo!("Implement this expression parsing");
    }
    /// Parse an identifier expression
    fn parse_identifier_expr(&mut self) -> Result<Box<Expr>> {
        let span = self.current_span();
        let ident = utils::token_value_to_ident(self.current(), span);
        self.lexer.next_token()?; // Consume identifier

        // Check if it's a member expression
        if self.is(TokenType::Dot) {
            let symbol = self
                .current_scope
                .borrow()
                .get_symbol(&ident.sym)
                .expect("Symbol does not exist in current_scope");
            self.lexer.next_token()?;
            let member_expr = self.parse_member_expr(ident)?;
            if let Expr::Ident(id) = &member_expr {
                symbol
                    .get_table()
                    .expect("Current symbol is not a module")
                    .borrow()
                    .get_symbol(&id.sym)
                    .expect("member does not exist in the current symbol's table");
            }
            return Ok(Box::new(member_expr));
        }

        Ok(Box::new(Expr::Ident(ident)))
    }

    /// Parse a member expression
    fn parse_member_expr(&mut self, ident: Ident) -> Result<Expr> {
        let span = self.current_span();
        let member = utils::token_value_to_ident(self.current(), span);
        self.lexer.next_token()?; // Consume member identifier

        // TODO: Iterate here to check if there are chained members
        // ---

        if self.is(TokenType::LParen) {
            self.lexer.next_token()?;
            let callee = Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span,
                obj: Box::new(Expr::Ident(ident)),
                prop: MemberProp::Ident(member),
            })));
            let callee_expr = self.parse_callee_expr(callee)?;
            return Ok(*callee_expr);
        }

        todo!("Handle other member expressions");
    }

    /// Parse a callee expression
    fn parse_callee_expr(&mut self, callee: Callee) -> Result<Box<Expr>> {
        let span = self.current_span();
        let args = self.parse_fn_args()?;
        let callee_expr = CallExpr { span, callee, args };

        Ok(Box::new(Expr::Call(callee_expr)))
    }

    /// Parse function arguments
    fn parse_fn_args(&mut self) -> Result<Vec<ExprOrSpread>> {
        let mut args = Vec::new();

        // Check for closing parenthesis
        if self.is(TokenType::RParen) {
            self.lexer.next_token()?; // Consume ')'
            return Ok(args);
        }

        loop {
            // Parse the argument expression
            let arg = self.parse_expr()?;
            args.push(ExprOrSpread {
                expr: arg,
                // TODO: Handle spread operator in arguments
                spread: None,
            });

            // Check for comma or closing parenthesis
            if self.is(TokenType::Comma) {
                self.lexer.next_token()?; // Consume ','
            } else if self.is(TokenType::RParen) {
                self.lexer.next_token()?; // Consume ')'
                break;
            } else {
                return Err(Error {
                    kind: ErrorKind::UnexpectedToken {
                        expected: Some("comma or closing parenthesis"),
                        got: self.current().as_str().to_string(),
                    },
                    span: self.current_span(),
                });
            }
        }

        Ok(args)
    }

    /// Parse a string literal
    fn parse_string_literal(&mut self) -> Result<Box<Expr>> {
        todo!("Implement string literal parsing");
    }

    /// Parse a number literal
    fn parse_number_literal(&mut self) -> Result<Box<Expr>> {
        let span = self.current_span();
        let num_lit = utils::token_value_to_number(self.current(), span);
        self.lexer.next_token()?; // Consume number

        Ok(Box::new(Expr::Lit(Lit::Num(num_lit))))
    }

    /// Parse a bigint literal
    fn parse_bigint_literal(&mut self) -> Result<Box<Expr>> {
        todo!("Implement bigint literal parsing");
    }

    /// Parse a boolean literal
    fn parse_boolean_literal(&mut self) -> Result<Box<Expr>> {
        todo!("Implement boolean literal parsing");
    }

    /// Parse a null literal
    fn parse_null_literal(&mut self) -> Result<Box<Expr>> {
        todo!("Implement null literal parsing");
    }

    /// Parse a parenthesized expression
    fn parse_paren_expr(&mut self) -> Result<Box<Expr>> {
        let start_span = self.current_span();
        self.lexer.next_token()?; // Consume '('

        let expr = self.parse_expr()?;

        // Check for closing parenthesis
        let end_span = self.current_span();
        self.expect(TokenType::RParen)?;

        let span = Span::new(start_span.lo, end_span.hi);
        Ok(Box::new(Expr::Paren(ParenExpr { span, expr })))
    }

    /// Parse an array expression
    fn parse_array_expr(&mut self) -> Result<Box<Expr>> {
        todo!("Implement array expression parsing");
    }

    /// Parse an object expression
    fn parse_object_expr(&mut self) -> Result<Box<Expr>> {
        todo!("Implement object expression parsing");
    }

    /// Parse a function expression
    fn parse_function_expr(&mut self) -> Result<Box<Expr>> {
        todo!("Implement function expression parsing");
    }

    /// Parse a class expression
    fn parse_class_expr(&mut self) -> Result<Box<Expr>> {
        todo!("Implement class expression parsing");
    }

    /// Parse a new expression
    fn parse_new_expr(&mut self) -> Result<Box<Expr>> {
        todo!("Implement new expression parsing");
    }

    /// Parse a super expression
    fn parse_super_expr(&mut self) -> Result<Box<Expr>> {
        todo!("Implement super expression parsing");
    }

    /// Parse a template literal
    fn parse_template_literal(&mut self) -> Result<Box<Expr>> {
        todo!("Implement template literal parsing");
    }
}
