#!/bin/bash
cd /jsc/runtime/jsc_runtime && cargo rustc --release --no-default-features -- --emit=obj && cd /jsc && cargo build --config opt-level=0
