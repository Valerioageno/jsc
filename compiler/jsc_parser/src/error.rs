use jsc_common::Span;
use std::fmt;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub struct Error {
    pub kind: ErrorKind,
    pub span: Span,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            ErrorKind::InvalidToken(value) => {
                write!(f, "Invalid \"{value}\" token at {}", self.span)
            }
            ErrorKind::UnexpectedToken { expected, got } => {
                write!(
                    f,
                    "Unexpected \"{got}\" token at {}. Expected: {}",
                    self.span,
                    expected.unwrap_or("none")
                )
            }
            ErrorKind::General { message } | ErrorKind::DuplicateDeclaration { message } => {
                write!(f, "{message}")
            }
            ErrorKind::InvalidString { reason } => {
                write!(f, "Invalid string: {reason} at {}", self.span)
            }
            ErrorKind::InvalidNumber { reason } => {
                write!(f, "Invalid number: {reason} at {}", self.span)
            }
        }
    }
}

impl std::error::Error for Error {}

impl Error {
    pub fn new(kind: ErrorKind, span: Span) -> Self {
        Self { kind, span }
    }
}

#[derive(Debug)]
pub enum ErrorKind {
    InvalidToken(&'static str),
    InvalidNumber {
        reason: &'static str,
    },
    UnexpectedToken {
        expected: Option<&'static str>,
        got: String,
    },
    General {
        message: String,
    },
    InvalidString {
        reason: &'static str,
    },
    DuplicateDeclaration {
        message: String,
    },
}
