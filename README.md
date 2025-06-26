# JSC - The Javascript Compiler

![CI workflow](https://github.com/Valerioageno/jsc/actions/workflows/CI.yml/badge.svg)

## Dev Environment

```bash
docker compose -f docker/compose.yml up --build -d
```

```bash
docker exec -it jsc-source-container /bin/bash
```

The main scripts are aliased in the container and are available by just running `run`, `build` or `clean`
