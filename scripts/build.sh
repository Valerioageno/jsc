#!/bin/bash
cd /jsc/runtime/jsc_runtime && RUSTFLAGS="--crate-type=staticlib" cargo rustc --release -- --emit=obj && cd /jsc && cargo build --release
