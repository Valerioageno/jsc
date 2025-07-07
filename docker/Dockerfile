# ARGs obtained from the compose.yml file
ARG BASE_OS=bookworm
ARG RUST_VERSION=1.87

FROM rust:${RUST_VERSION}-${BASE_OS}

RUN apt-get update && \
    apt-get install -y --no-install-recommends \
        cmake ninja-build python3 g++ git \
        ca-certificates && \
    rm -rf /var/lib/apt/lists/*

# Clone the whole LLVM project at specific version 20.1.0
RUN git clone --branch llvmorg-20.1.0 --depth=1 https://github.com/llvm/llvm-project.git /opt/llvm-project

# -------- Build LLVM as shared libraries --------
WORKDIR /opt/llvm-project/build-llvm-shared
RUN cmake -G Ninja ../llvm \
    -DLLVM_ENABLE_PROJECTS="llvm" \
    -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_SHARED_LIBS=ON \
    -DCMAKE_INSTALL_PREFIX=/usr/local/llvm-shared && \
    ninja install

# -------- Build LLD as static library, linking to shared LLVM --------
WORKDIR /opt/llvm-project/build-lld-static
RUN cmake -G Ninja ../llvm \
    -DLLVM_ENABLE_PROJECTS="lld" \
    -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_SHARED_LIBS=OFF \
    -DLLVM_DIR=/usr/local/llvm-shared/lib/cmake/llvm \
    -DCMAKE_INSTALL_PREFIX=/usr/local/lld-static && \
    ninja install

# Add installed binaries to PATH
ENV PATH="/usr/local/llvm-shared/bin:/usr/local/lld-static/bin:${PATH}"

# Show installed LLD static libs and LLVM shared libs (for debugging)
RUN ls -lh /usr/local/lld-static/lib/liblld* && \
    ls -lh /usr/local/llvm-shared/lib/libLLVM*so*

# Build header files
WORKDIR /opt/llvm-project/llvm
RUN ["mkdir", "build"]
WORKDIR /opt/llvm-project/llvm/build
RUN cmake .. -DCMAKE_BUILD_TYPE=Release

RUN ["rustup", "default", "stable"]
RUN ["echo", "Using Rust version: $(rustc --version)"]
RUN ["rustup", "component", "add", "clippy"]
RUN ["rustup", "component", "add", "rustfmt"]
RUN ["cargo", "install", "cargo-watch"]

RUN ["/bin/bash", "-c", "apt-get update && apt-get install -y wget software-properties-common vim"]

# Commont aliases for convenience
RUN /bin/bash -c "echo \"alias ll='ls -l'\" >> ~/.bashrc && \
echo \"alias lld='ld.lld-20'\" >> ~/.bashrc && \
echo \"alias run='~/../jsc/scripts/run.sh'\" >> ~/.bashrc && \
echo \"alias build='~/../jsc/scripts/build.sh'\" >> ~/.bashrc && \
echo \"alias clean='~/../jsc/scripts/clean.sh'\" >> ~/.bashrc && \
echo \"alias watch='~/../jsc/scripts/watch.sh'\" >> ~/.bashrc && \
echo \"alias jsc='~/../jsc/target/debug/jsc'\" >> ~/.bashrc && \
source ~/.bashrc"

# llvm_sys crate require to set the correct prefix in order to 
# load the right `llvm-config` bin
ENV LLVM_SYS_201_PREFIX="/usr/local/llvm-shared"
ENV LD_LIBRARY_PATH=/usr/local/llvm-shared/lib:$LD_LIBRARY_PATH

WORKDIR /jsc
COPY . .

#RUN ["/bin/bash", "-c", "./scripts/build.sh"]
ENV PATH=/jsc/target/debug:$PATH

