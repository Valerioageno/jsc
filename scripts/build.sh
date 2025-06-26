#!/bin/bash
cd /jsc/runtime/jsc_runtime && cargo rustc --release -- --emit=obj && cd /jsc && cargo build --release
