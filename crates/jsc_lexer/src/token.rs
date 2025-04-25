/// Parsed token.
/// It doesn't contain information about data that has been parsed,
/// only the type of the token and its size.
#[derive(Debug)]
pub struct Token {
    pub kind: TokenKind,
    #[allow(dead_code)]
    len: u32,
}

impl Token {
    pub fn new(kind: TokenKind, len: u32) -> Self {
        Self { kind, len }
    }
}

/// Enum representing common lexeme types.
#[derive(Debug, PartialEq, Eq)]
pub enum TokenKind {
    Number,
    Eof,
    Ident,
    Whitespace,
    Unknown,
    Eq,
    OpenParen,
    CloseParen,
    OpenBrace,
    CloseBrace,
    Plus,
    Star,
    Slash,
    LineComment,
    Semi,
    Dot,
    Literal {
        kind: LiteralKind,
        suffix_start: u32,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum LiteralKind {
    Int { base: Base },
    Float { base: Base },
    String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Base {
    Decimal = 10, // TODO: Support more number bases
}
