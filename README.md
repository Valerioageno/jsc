# JSC - The Javascript Compiler

![CI workflow](https://github.com/Valerioageno/jsc/actions/workflows/CI.yml/badge.svg)

## Dev Environment

The environment is based on Docker and Docker Compose. To set up the development environment, run the following commands:

> The following commands build the LLVM and LLD dependencies from scratch; depending on your machine, this may take more than 1 hour.
> Consider using the pre-built image available on Github Container Registry: `docker pull ghcr.io/valerioageno/llvm_lld_build:0.1.0`
> and build only `Dockerfile.Dev`.

```bash
docker compose -f docker/compose.yml up --build -d
```

```bash
docker exec -it jsc-source-container /bin/bash
```

The main scripts are aliased in the container and are available by just running `run`, `build` or `clean`
