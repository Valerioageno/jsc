#!/bin/bash
cd /jsc/runtime/jsc_runtime && cargo rustc --release -- --emit=obj && cd /jsc/compiler && cargo build --release
