//! High-performance ECMAScript/TypeScript parser
//!
//! This crate is heavily inspired by the [swc_ecma_fast_parser](https://rustdoc.swc.rs/swc_ecma_fast_parser/index.html) crate.

#![cfg_attr(feature = "nightly", allow(internal_features))]
#![cfg_attr(feature = "nightly", feature(core_intrinsics))]

pub mod error;
mod lexer;
mod parser;
mod token;
mod utils;

pub use parser::Parser;
