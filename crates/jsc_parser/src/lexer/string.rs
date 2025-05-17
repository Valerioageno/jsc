use crate::error::Result;
use crate::lexer::Lexer;
use crate::token::Token;

impl Lexer<'_> {
    pub(crate) fn read_string(&mut self, _ch: u8) -> Result<Token> {
        todo!()
    }
}
