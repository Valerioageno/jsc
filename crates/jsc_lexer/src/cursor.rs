use std::str::Chars;

use crate::{
    Base, LiteralKind, Token, TokenKind, is_digit, is_id_continue, is_id_start, is_whitespace,
};

/// Peekable iterator over a char sequence.
///
/// Next characters can be peeked via `first` method,
/// and position can be shifted forward via `bump` method.
pub struct Cursor<'a> {
    len_remaining: usize,
    chars: Chars<'a>,
    #[allow(dead_code)]
    prev: char,
}

const EOF_CHAR: char = '\0';

impl<'a> Cursor<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            len_remaining: source.len(),
            chars: source.chars(),
            prev: EOF_CHAR,
        }
    }
    /// Peeks the next symbol from the input stream without consuming it.
    /// If requested position doesn't exist, `EOF_CHAR` is returned.
    fn first(&self) -> char {
        // `.next()` optimizes better than `.nth(0)`
        self.chars.clone().next().unwrap_or(EOF_CHAR)
    }
    /// Moves to the next character.
    fn bump(&mut self) -> Option<char> {
        self.chars.next()
    }

    /// Eats symbols while predicate returns true or until the end of file is reached.
    fn eat_while(&mut self, mut predicate: impl FnMut(char) -> bool) {
        while predicate(self.first()) && !self.is_eof() {
            self.bump();
        }
    }

    /// Checks if there is nothing more to consume.
    fn is_eof(&self) -> bool {
        self.chars.as_str().is_empty()
    }

    pub fn advance_token(&mut self) -> Token {
        let first_char = match self.bump() {
            Some(c) => c,
            None => return Token::new(TokenKind::Eof, 0),
        };

        let token_kind = match first_char {
            // Slash or line comment
            '/' => match self.first() {
                '/' => {
                    self.eat_until(b'\n');
                    TokenKind::LineComment
                }
                _ => TokenKind::Slash,
            },
            // Whitespace sequence.
            c if is_whitespace(c) => self.whitespace(),
            c if is_id_start(c) => self.ident_or_unknown_prefix(),
            // Numeric literal.
            '0'..='9' => {
                let literal_kind = self.number();
                let suffix_start = self.pos_within_token();
                TokenKind::Literal {
                    kind: literal_kind,
                    suffix_start,
                }
            }
            '.' => TokenKind::Dot,
            ';' => TokenKind::Semi,
            '=' => TokenKind::Eq,
            '(' => TokenKind::OpenParen,
            ')' => TokenKind::CloseParen,
            '{' => TokenKind::OpenBrace,
            '}' => TokenKind::CloseBrace,
            '+' => TokenKind::Plus,
            '*' => TokenKind::Star,
            _ => TokenKind::Unknown,
        };

        Token::new(token_kind, self.pos_within_token())
    }

    fn number(&mut self) -> LiteralKind {
        self.eat_while(is_digit);
        LiteralKind::Int {
            base: Base::Decimal,
        }
    }

    fn ident_or_unknown_prefix(&mut self) -> TokenKind {
        // Start is already eaten, eat the rest of identifier.
        self.eat_while(is_id_continue);

        TokenKind::Ident
    }

    /// Returns amount of already consumed symbols.
    fn pos_within_token(&self) -> u32 {
        (self.len_remaining - self.chars.as_str().len()) as u32
    }

    fn whitespace(&mut self) -> TokenKind {
        self.eat_while(is_whitespace);
        TokenKind::Whitespace
    }

    fn eat_until(&mut self, byte: u8) {
        self.chars = match memchr::memchr(byte, self.chars.as_str().as_bytes()) {
            Some(index) => self.chars.as_str()[index..].chars(),
            None => "".chars(),
        }
    }
}
