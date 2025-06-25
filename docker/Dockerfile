# ARGs obtained from the compose.yml file
ARG BASE_OS=bookworm
ARG RUST_VERSION=1.87

FROM rust:${RUST_VERSION}-${BASE_OS}

# llvm_sys crate require to set the correct prefix in order to 
# load the right `llvm-config` bin
ENV LLVM_SYS_201_PREFIX  "/lib/llvm-20"

RUN ["rustup", "default", "stable"]

RUN ["echo", "Using Rust version: $(rustc --version)"]

RUN ["/bin/bash", "-c", "apt-get update && apt-get install -y wget software-properties-common vim"]

# TODO: add `ll` alias to `ls -l`

# Download LLVM packages suite
RUN wget "https://apt.llvm.org/llvm.sh" && \
chmod +x llvm.sh && \
./llvm.sh 20 all

RUN ["rustup", "component", "add", "clippy"]

RUN ["rustup", "component", "add", "rustfmt"]

WORKDIR /jsc
COPY . .

RUN ["cargo", "build"]
ENV PATH=/jsc/target/debug:$PATH

