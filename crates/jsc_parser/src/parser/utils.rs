use crate::token::{Token, TokenType, TokenValue};
use jsc_ast::{BindingIdent, Ident, Number};
use jsc_atoms::Atom;
use jsc_common::Span;

/// Convert a token value to an identifier
pub fn token_value_to_ident(token: &Token, span: Span) -> Ident {
    match &token.value {
        TokenValue::Str { value, .. } | TokenValue::Word(value) => {
            return Ident {
                span,
                sym: value.clone(),
            };
        }
        _ => {
            // Default to empty identifier if token is not a string
            Ident {
                span,
                sym: Atom::from(""),
            }
        }
    }
}

/// Convert a token value to a binding identifier
pub fn token_value_to_binding_ident(token: &Token, span: Span) -> BindingIdent {
    BindingIdent {
        id: token_value_to_ident(token, span),
    }
}

/// Check if a token type is a binary operator
pub fn is_binary_operator(token_type: TokenType) -> bool {
    matches!(
        token_type,
        TokenType::EqEq
            | TokenType::NotEq
            | TokenType::EqEqEq
            | TokenType::NotEqEq
            | TokenType::Lt
            | TokenType::LtEq
            | TokenType::Gt
            | TokenType::GtEq
            | TokenType::LShift
            | TokenType::RShift
            | TokenType::ZeroFillRShift
            | TokenType::Plus
            | TokenType::Minus
            | TokenType::Asterisk
            | TokenType::Slash
            | TokenType::Percent
            | TokenType::Pipe
            | TokenType::Ampersand
            | TokenType::Caret
            | TokenType::Exp
            | TokenType::LogicalOr
            | TokenType::LogicalAnd
            | TokenType::NullishCoalescing
            | TokenType::In
            | TokenType::InstanceOf
    )
}

/// Convert a token value to a number literal
pub fn token_value_to_number(token: &Token, span: Span) -> Number {
    if let TokenValue::Num { value, raw } = &token.value {
        Number {
            span,
            value: *value,
            raw: Some(raw.clone()),
        }
    } else {
        // Default to 0 if token is not a number
        Number {
            span,
            value: 0.0,
            raw: None,
        }
    }
}
