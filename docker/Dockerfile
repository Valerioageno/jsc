# ARGs obtained from the compose.yml file
ARG BASE_OS=bookworm
ARG RUST_VERSION=1.87

FROM rust:${RUST_VERSION}-${BASE_OS}

RUN ["rustup", "default", "stable"]

RUN ["echo", "Using Rust version: $(rustc --version)"]

# Download LLVM dependencies
RUN ["bash", "-c", "apt-get update && apt-get install -y wget software-properties-common vim"]

# Download LLVM packages suite
RUN wget "https://apt.llvm.org/llvm.sh" && \
chmod +x llvm.sh && \
./llvm.sh 20 all

## Copy project files into the container (excepted files/dir declared in .dockerignore) to /jsc directory

RUN ["rustup", "component", "add", "clippy"]

RUN ["rustup", "component", "add", "rustfmt"]

WORKDIR /jsc
COPY . .

## Compile and add the directory with compiled binaries to the PATH for direct access
RUN ["cargo", "build"]
ENV PATH=/jsc/target/debug:$PATH

