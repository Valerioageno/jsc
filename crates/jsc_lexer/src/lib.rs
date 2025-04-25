mod cursor;
mod token;
mod utils;

use cursor::Cursor;
use token::{Base, LiteralKind, Token, TokenKind};
use utils::{is_digit, is_id_continue, is_id_start, is_whitespace};

pub fn tokenize(source: &str) -> impl Iterator<Item = Token> {
    let mut cursor = Cursor::new(source);
    std::iter::from_fn(move || {
        let token = cursor.advance_token();
        if token.kind != TokenKind::Eof {
            Some(token)
        } else {
            None
        }
    })
}
