#!/bin/bash
cd /jsc/runtime/jsc_runtime && RUSTFLAGS="--crate-type=staticlib" cargo rustc --release -- --emit=obj && cd /jsc && cargo watch -x build --config opt-level=0 -w compiler/
