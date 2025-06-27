# ARGs obtained from the compose.yml file
ARG BASE_OS=bookworm
ARG RUST_VERSION=1.87

FROM rust:${RUST_VERSION}-${BASE_OS}

# Install dependencies
RUN apt-get update && \
    apt-get install -y --no-install-recommends \
        cmake ninja-build python3 g++ git \
        ca-certificates && \
    rm -rf /var/lib/apt/lists/*

# Clone LLVM project (includes LLD)
RUN git clone --branch llvmorg-20.1.0 --depth=1 https://github.com/llvm/llvm-project.git /opt/llvm-project

WORKDIR /opt/llvm-project/build

# Configure and build LLD as shared libraries
RUN cmake -G Ninja ../llvm \
    -DLLVM_ENABLE_PROJECTS="lld" \
    -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_SHARED_LIBS=OFF && \
    ninja lld lldELF lldCOFF lldMachO && \
    ninja install

# Add LLVM and LLD tools to PATH
ENV PATH="/usr/local/bin:${PATH}"

# Print installed libraries and tools (for debugging)
RUN ls -lh /usr/local/lib/liblld* && \
ls -lh /usr/local/bin/llvm* /usr/local/bin/lld*

# Download LLVM built
RUN wget "https://apt.llvm.org/llvm.sh" && \
chmod +x llvm.sh && \
./llvm.sh 20 all

# Keeping the rest of the installations after LLVM to improve build caching
RUN ["rustup", "default", "stable"]
RUN ["echo", "Using Rust version: $(rustc --version)"]
RUN ["rustup", "component", "add", "clippy"]
RUN ["rustup", "component", "add", "rustfmt"]

RUN ["/bin/bash", "-c", "apt-get update && apt-get install -y wget software-properties-common vim"]

# Commont aliases for convenience
RUN /bin/bash -c "echo \"alias ll='ls -l'\" >> ~/.bashrc && \
echo \"alias lld='ld.lld-20'\" >> ~/.bashrc && \
echo \"alias run='~/../jsc/scripts/run.sh'\" >> ~/.bashrc && \
echo \"alias build='~/../jsc/scripts/build.sh'\" >> ~/.bashrc && \
echo \"alias clean='~/../jsc/scripts/clean.sh'\" >> ~/.bashrc && \
source ~/.bashrc"

# llvm_sys crate require to set the correct prefix in order to 
# load the right `llvm-config` bin
ENV LLVM_SYS_201_PREFIX  "/lib/llvm-20"

WORKDIR /jsc
COPY . .

RUN ["/bin/bash", "-c", "./scripts/build.sh"]
ENV PATH=/jsc/target/debug:$PATH

