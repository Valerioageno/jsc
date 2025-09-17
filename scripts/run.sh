#!/bin/bash
cd /jsc/runtime && cargo build --release --target x86_64-unknown-linux-musl && cd /jsc && cargo build --config opt-level=0
