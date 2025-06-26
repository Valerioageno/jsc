mod cursor;
// Lexer's string reading implementation
mod string;
// Lexer's number reading implementation
mod number;
// Lexer's operators reading implementation
mod operators;
// Lexer's identifier reading implementation
mod identifier;
// Lexer's common shared utilities implementation
mod common;

#[allow(clippy::module_inception)]
mod lexer;

pub use cursor::Cursor;
pub use lexer::Lexer;
