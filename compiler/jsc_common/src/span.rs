use std::fmt;
/// A byte offset. Keep this small (currently 32-bits), as AST contains
/// a lot of them.
///
///
/// # Reserved
///
///  - 0 is reserved for dummy spans. It means `BytePos(0)` means the `BytePos`
///    is synthesized by the compiler.
///
///  - Values larger than `u32::MAX - 2^16` are reserved for the comments.
///
/// `u32::MAX` is special value used to generate source map entries.
#[derive(Debug, Clone, Copy)]
pub struct BytePos(pub u32);

/// Spans represent a region of code, used for error reporting.
///
/// Positions in spans are *absolute* positions from the beginning of the `source_map`,
/// not positions relative to `SourceFile`s. Methods on the `SourceMap` can be used
/// to relate spans back to the original source.
/// You must be careful if the span crosses more than one file - you will not be
/// able to use many of the functions on spans in `source_map` and you cannot
/// assume that the length of the `span = hi - lo`; there may be space in the
/// `BytePos` range between files.
#[derive(Clone, Copy)]
pub struct Span {
    pub lo: BytePos,
    pub hi: BytePos,
}

impl Span {
    /// Create a new span from two byte positions
    pub fn new(lo: BytePos, hi: BytePos) -> Self {
        Span { lo, hi }
    }

    /// Create dummy span
    pub fn dummy() -> Self {
        Span {
            lo: BytePos(0),
            hi: BytePos(0),
        }
    }
}

impl fmt::Debug for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.lo.0, self.hi.0)
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.lo.0, self.hi.0)
    }
}

/// # Derive
/// This trait can be derived with `#[derive(Spanned)]`.
pub trait Spanned {
    /// Get span of `self`.
    fn span(&self) -> Span;

    fn span_lo(&self) -> BytePos {
        self.span().lo
    }

    fn span_hi(&self) -> BytePos {
        self.span().hi
    }
}
