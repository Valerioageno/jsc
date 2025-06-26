# jsc_parser

This crates includes the parser and the lexer for the JavaScript language.

## Notes

I kept for now the relationships between `Span` and `BytePos` to `SourceMap` even though they might not be required.

- For now NO functions are `#[inline]`. This optimization will be taken into account later.

> This crate takes inspiration from the the
> [swc_ecma_fast_parser](https://rustdoc.swc.rs/swc_ecma_fast_parser/index.html) crate.
