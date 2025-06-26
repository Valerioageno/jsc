use crate::utils::unlikely;
use jsc_common::BytePos;

pub struct Cursor<'a> {
    /// Current position in bytes
    pos: u32,

    /// Length of the input in bytes
    len: u32,

    /// Input source as bytes
    input: &'a [u8],
}

impl<'a> Cursor<'a> {
    /// Create a new cursor from a string
    pub fn new(input: &'a str) -> Self {
        let bytes = input.as_bytes();
        Self {
            input: bytes,
            pos: 0,
            len: bytes.len() as u32,
        }
    }

    /// Get the current position as BytePos
    pub fn pos(&self) -> BytePos {
        BytePos(self.pos)
    }

    /// Peek at the current byte without advancing
    pub fn peek(&self) -> Option<u8> {
        if unlikely(self.is_eof()) {
            None
        } else {
            // SAFETY: We've checked that pos < len
            Some(unsafe { *self.input.get_unchecked(self.pos as usize) })
        }
    }

    /// Check if the cursor is at the end of the input
    pub fn is_eof(&self) -> bool {
        self.pos >= self.len
    }

    /// Get slice from the current position to the end
    pub fn rest(&self) -> &'a [u8] {
        // SAFETY: pos is always <= len
        unsafe { self.input.get_unchecked(self.pos as usize..) }
    }
    /// Get the current position
    pub fn position(&self) -> u32 {
        self.pos
    }

    /// Advance the cursor by one byte
    pub fn advance(&mut self) {
        self.pos += 1;
    }

    /// Advance the cursor by n bytes
    pub fn advance_n(&mut self, n: u32) {
        self.pos += n;
    }
    /// Advance the cursor by one character
    #[inline(always)]
    pub fn advance_char(&mut self) {
        let byte = self.peek().unwrap();
        if byte.is_ascii() {
            self.advance();
        } else {
            let rest_str = unsafe { std::str::from_utf8_unchecked(self.rest()) };
            let ch = rest_str.chars().next().unwrap();
            self.advance_n(ch.len_utf8() as u32);
        }
    }

    /// Get a slice of the input without bounds checking.
    ///
    /// # Safety
    ///
    /// The caller must ensure that `start <= end <= self.len`.
    pub unsafe fn slice_unchecked(&self, start: u32, end: u32) -> &'a [u8] {
        unsafe { self.input.get_unchecked(start as usize..end as usize) }
    }

    /// Peek at multiple bytes without advancing
    pub fn peek_n(&self, n: u32) -> &[u8] {
        let end = (self.pos + n).min(self.len);
        // SAFETY: We've ensured end <= len
        unsafe { self.input.get_unchecked(self.pos as usize..end as usize) }
    }

    /// Peek at a byte at a specific offset from the current position
    pub fn peek_at(&self, offset: u32) -> Option<u8> {
        let target_pos = self.pos + offset;
        if unlikely(target_pos >= self.len) {
            None
        } else {
            // SAFETY: We've checked that target_pos < len
            Some(unsafe { *self.input.get_unchecked(target_pos as usize) })
        }
    }

    /// Peek at the current character without advancing
    pub fn peek_char(&self) -> Option<char> {
        self.peek().and_then(|b| {
            if b.is_ascii() {
                Some(b as char)
            } else {
                let rest_str = unsafe { std::str::from_utf8_unchecked(self.rest()) };
                rest_str.chars().next()
            }
        })
    }

    /// Advance until the predicate returns false or EOF is reached
    pub fn advance_while<F>(&mut self, predicate: F) -> u32
    where
        F: Fn(u8) -> bool,
    {
        let start = self.pos;

        self.advance_while_scalar(&predicate);

        self.pos - start
    }

    /// Scalar (non-SIMD) implementation of advance_while
    fn advance_while_scalar<F>(&mut self, predicate: &F)
    where
        F: Fn(u8) -> bool,
    {
        // Warning: Do not scalarize if we do not use SIMD
        // const BATCH_SIZE: u32 = 32;

        // // Process in batches if we have more than BATCH_SIZE bytes
        // while self.pos + BATCH_SIZE <= self.len {
        //     let mut should_stop = false;

        //     // Check all bytes in the batch
        //     for i in 0..BATCH_SIZE {
        //         // SAFETY: We've verified bounds above
        //         let byte = unsafe { *self.input.get_unchecked((self.pos + i) as
        // usize) };         if !predicate(byte) {
        //             should_stop = true;
        //             break;
        //         }
        //     }

        //     if should_stop {
        //         // Found stopping byte, switch to byte-by-byte
        //         break;
        //     }

        //     // Skip the entire batch
        //     self.pos += BATCH_SIZE;
        // }

        // Byte-by-byte for the remainder
        while let Some(byte) = self.peek() {
            if !predicate(byte) {
                break;
            }
            self.advance();
        }
    }
    /// Reset the cursor to a specific position
    pub fn reset_to(&mut self, pos: BytePos) {
        self.pos = pos.0;
    }
}
