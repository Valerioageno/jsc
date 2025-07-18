#!/bin/bash
cd /jsc/runtime/jsc_runtime && cargo rustc --release -- --emit=obj && cd /jsc && cargo watch -x build --config opt-level=0 -w compiler/
