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

# Download LLVM packages suite
RUN wget "https://apt.llvm.org/llvm.sh" && \
chmod +x llvm.sh && \
./llvm.sh 20 all

RUN ["rustup", "component", "add", "clippy"]

RUN ["rustup", "component", "add", "rustfmt"]


# Commont aliases for convenience
RUN /bin/bash -c "echo \"alias ll='ls -l'\" >> ~/.bashrc && \
echo \"alias lld='ld.lld-20'\" >> ~/.bashrc && \
echo \"alias run='~/../jsc/scripts/run.sh'\" >> ~/.bashrc && \
echo \"alias build='~/../jsc/scripts/build.sh'\" >> ~/.bashrc && \
echo \"alias clean='~/../jsc/scripts/clean.sh'\" >> ~/.bashrc && \
source ~/.bashrc"

WORKDIR /jsc
COPY . .

RUN ["/bin/bash", "-c", "./scripts/build.sh"]
ENV PATH=/jsc/target/debug:$PATH

